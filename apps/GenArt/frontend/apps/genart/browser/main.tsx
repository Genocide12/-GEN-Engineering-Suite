import { lazy, Suspense, useCallback, useLayoutEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import type Konva from "konva";
import type { Node } from "../../../libs/components/pagedraw/src/lib/Node";
import {
  DRAW_LAYER_ID,
  PaintSurface,
} from "../../../libs/components/pagedraw/src/lib/PaintSurface";
import {
  convertFileToBase64,
  type LineNode,
  useSceneStore,
} from "../../../libs/components/pagedraw/src/lib/stores/SceneState";
import "./style.css";

import { decodeImage, downloadBlob, fileLimit, imageTypes, parseLocalProject, projectLimit, shapeTypes, type ShapeKind } from "./local-project";

function loadCanvas(image: HTMLImageElement | null, elements: (LineNode | Node)[] = []) {
  const scene = useSceneStore.getState();
  scene.RESET();
  const baseImageInfo = image
    ? { url: image.src, mediaToken: "local-image" }
    : { url: "", mediaToken: "local-blank", isBlankCanvas: true,
        blankCanvasWidth: 768, blankCanvasHeight: 768 };
  useSceneStore.setState({
    baseImageInfo, baseImageBitmap: image, drawNodes: elements, activeTool: "draw",
  });
  if (elements.length) useSceneStore.getState().saveState();
}

const shapeLabels: Record<ShapeKind, string> = {
  rectangle: "Прямоугольник", circle: "Эллипс", triangle: "Треугольник",
};

function Editor() {
  const stage = useRef<Konva.Stage>(null);
  const baseImage = useRef<Konva.Image>(null);
  const transformers = useRef<Record<string, Konva.Transformer>>({});
  const area = useRef<HTMLElement>(null);
  const fileInput = useRef<HTMLInputElement>(null);
  const projectInput = useRef<HTMLInputElement>(null);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState("");
  const drawNodes = useSceneStore(s => s.drawNodes);
  const selectedNodeIds = useSceneStore(s => s.selectedNodeIds);
  const currentShape = useSceneStore(s => s.currentShape);
  const shapeColor = useSceneStore(s => s.shapeColor);
  const activeTool = useSceneStore(s => s.activeTool);
  const brushColor = useSceneStore(s => s.brushColor);
  const brushSize = useSceneStore(s => s.brushSize);
  const bitmap = useSceneStore(s => s.baseImageBitmap);
  const documentInfo = useSceneStore(s => s.baseImageInfo);

  const fit = useCallback(() => {
    if (!stage.current || !area.current) return;
    const { width, height } = useSceneStore.getState().getAspectRatioDimensions();
    const available = area.current.getBoundingClientRect();
    const scale = Math.min(1, (available.width - 16) / width, (available.height - 16) / height);
    if (scale <= 0) return;
    stage.current.scale({ x: scale, y: scale });
    stage.current.position({
      x: (available.width - width * scale) / 2,
      y: (available.height - height * scale) / 2,
    });
    stage.current.batchDraw();
  }, []);

  useLayoutEffect(() => {
    if (!area.current) return;
    let frame = requestAnimationFrame(fit);
    if (typeof ResizeObserver === "undefined") {
      window.addEventListener("resize", fit);
      return () => {
        cancelAnimationFrame(frame);
        window.removeEventListener("resize", fit);
      };
    }
    const observer = new ResizeObserver(() => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(fit);
    });
    observer.observe(area.current);
    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
    };
  }, [bitmap, documentInfo, fit]);

  async function openImage(file?: File) {
    if (!file) return;
    if (!imageTypes.includes(file.type) || file.size > fileLimit) {
      setStatus("Выберите PNG, JPEG или WebP размером до 12 МБ.");
      return;
    }
    setBusy(true);
    try {
      loadCanvas(await decodeImage(await convertFileToBase64(file)));
      setStatus("Изображение открыто. Исходный файл не изменён.");
    } catch {
      setStatus("Не удалось открыть изображение. Максимальный размер: 4096 × 4096 пикселей.");
    } finally {
      setBusy(false);
    }
  }

  async function saveImage() {
    const currentStage = stage.current;
    const image = baseImage.current;
    const editor = useSceneStore.getState();
    const edits = currentStage?.findOne<Konva.Layer>("#" + DRAW_LAYER_ID);
    if (!currentStage || !image || !edits) return;
    if (!editor.baseImageBitmap && !editor.baseImageInfo?.isBlankCanvas) return;
    setBusy(true);
    try {
      const canvas = document.createElement("canvas");
      canvas.width = image.width();
      canvas.height = image.height();
      const context = canvas.getContext("2d");
      if (!context) throw new Error("2D canvas is unavailable");
      if (editor.baseImageBitmap) {
        context.drawImage(editor.baseImageBitmap, 0, 0, canvas.width, canvas.height);
      } else {
        context.fillStyle = "white";
        context.fillRect(0, 0, canvas.width, canvas.height);
      }
      // Render a detached copy at document scale, independent of pan, zoom
      // and the live stage's resize/paint timing. Only persisted nodes belong
      // in the PNG, not interactive paint/selection previews.
      const snapshot = edits.clone();
      try {
        const originals = new Map(editor.drawNodes.map(node => [node.id, node]));
        for (const child of [...snapshot.getChildren()]) {
          const node = originals.get(child.id());
          if (!node) {
            child.destroy();
          } else if (node.type === "line") {
            child.setAttrs({ opacity: node.opacity ?? 1, strokeWidth: node.strokeWidth });
          } else {
            // The desktop surface animates newly mounted shapes; exports
            // should contain the final pixels even immediately after opening.
            child.opacity(1);
          }
        }
        context.drawImage(snapshot.toCanvas({
          x: 0, y: 0, width: canvas.width, height: canvas.height, pixelRatio: 1,
        }), 0, 0);
      } finally {
        snapshot.destroy();
      }
      const file = await new Promise<Blob>((resolve, reject) =>
        canvas.toBlob(blob => blob ? resolve(blob) : reject(new Error("PNG encode failed")), "image/png"),
      );
      downloadBlob(file, "genart.png");
      setStatus("PNG подготовлен для скачивания.");
    } catch {
      setStatus("Не удалось подготовить PNG.");
    } finally {
      setBusy(false);
    }
  }

  async function openProject(file?: File) {
    if (!file) return;
    if (file.size > projectLimit) {
      setStatus("Проект превышает 24 МБ.");
      return;
    }
    setBusy(true);
    try {
      const project = parseLocalProject(await file.text());
      loadCanvas(project.image ? await decodeImage(project.image) : null, project.elements);
      setStatus("Проект открыт. Слои остаются редактируемыми.");
    } catch {
      setStatus("Не удалось открыть локальный проект GenArt.");
    } finally {
      setBusy(false);
    }
  }

  function saveProject() {
    try {
      const editor = useSceneStore.getState();
      const text = JSON.stringify({
        format: "genart-local-v2",
        image: editor.baseImageBitmap?.src ?? null,
        elements: editor.drawNodes,
      });
      const project = new Blob([text], { type: "application/json" });
      if (project.size > projectLimit) throw new Error("Project size exceeded");
      parseLocalProject(text);
      downloadBlob(project, "genart.genart.json");
      setStatus("Локальный проект подготовлен. Слои сохранены отдельно от фона.");
    } catch {
      setStatus("Не удалось сохранить проект. Попробуйте уменьшить число слоёв или размер изображения.");
    }
  }

  const selectedShape = drawNodes.find((node): node is Node =>
    node.type !== "line" && selectedNodeIds.includes(node.id),
  );
  const chooseShape = (shape: ShapeKind) => {
    const state = useSceneStore.getState();
    state.selectNode(null);
    state.setCurrentShape(shape);
    state.setActiveTool("shape");
    setStatus("Проведите по холсту, чтобы нарисовать фигуру.");
  };
  const nudgeShape = (dx: number, dy: number) => {
    if (!selectedShape) return;
    useSceneStore.getState().updateNode(selectedShape.id, {
      x: selectedShape.x + dx, y: selectedShape.y + dy,
    });
    setStatus("Фигура перемещена.");
  };

  return <div className="draw-shell">
    <header>
      <h1>GenArt · Локальный холст</h1>
      <p>Рисование на устройстве. ИИ, аккаунты и облако в этой версии недоступны.</p>
      <div className="controls" aria-label="Инструменты холста">
        <input ref={fileInput} type="file" accept={imageTypes.join(",")} hidden onChange={event => {
          void openImage(event.currentTarget.files?.[0]);
          event.currentTarget.value = "";
        }} />
        <button disabled={busy} onClick={() => {
          if ((drawNodes.length || bitmap) && !window.confirm("Заменить текущий холст?")) return;
          fileInput.current?.click();
        }}>Открыть изображение</button>
        <input ref={projectInput} type="file" accept=".json,application/json" hidden onChange={event => {
          void openProject(event.currentTarget.files?.[0]);
          event.currentTarget.value = "";
        }} />
        <button disabled={busy} onClick={() => {
          if ((drawNodes.length || bitmap) && !window.confirm("Заменить текущий холст?")) return;
          projectInput.current?.click();
        }}>Открыть проект</button>
        <button disabled={busy} onClick={() => {
          if ((drawNodes.length || bitmap) && !window.confirm("Очистить текущий холст?")) return;
          loadCanvas(null);
          setStatus("Новый холст.");
        }}>Новый холст</button>
        <button onClick={() => useSceneStore.getState().setActiveTool("draw")}
          aria-pressed={activeTool === "draw"}>Кисть</button>
        <button onClick={() => useSceneStore.getState().setActiveTool("eraser")}
          aria-pressed={activeTool === "eraser"}>Ластик</button>
        {shapeTypes.map(shape => (
          <button key={shape} aria-pressed={activeTool === "shape" && currentShape === shape}
            onClick={() => chooseShape(shape)}>{shapeLabels[shape]}</button>
        ))}
        <label>{activeTool === "shape" ? "Цвет фигуры" : "Цвет кисти"} <input
          type="color" value={activeTool === "shape" ? shapeColor : brushColor}
          onChange={event => {
            const state = useSceneStore.getState();
            if (activeTool === "shape") state.setShapeColor(event.target.value);
            else state.setBrushColor(event.target.value);
          }} /></label>
        <label>Кисть <input type="range" min="1" max="60" value={brushSize}
          onChange={event => useSceneStore.getState().setBrushSize(Number(event.target.value))} /></label>
        <button onClick={() => useSceneStore.getState().undo()}>Отменить</button>
        <button onClick={() => useSceneStore.getState().redo()}>Повторить</button>
        <button onClick={fit}>Вписать</button>
        <button disabled={busy} onClick={saveProject}>Скачать проект</button>
        <button disabled={busy || (!bitmap && !documentInfo?.isBlankCanvas)} onClick={() => void saveImage()}>Скачать PNG</button>
      </div>
        <div className="controls layers" aria-label="Слои и положение фигуры">
          <label>Слой <select disabled={!drawNodes.some(node => node.type !== "line")} value={selectedShape?.id ?? ""} onChange={event => {
            const state = useSceneStore.getState();
            state.selectNode(event.target.value || null);
            if (event.target.value) state.setActiveTool("select");
          }}>
            <option value="">Не выбран</option>
            {[...drawNodes].reverse().map((node, index) => node.type !== "line" && node.type !== "image" && (
              <option value={node.id} key={node.id}>{index + 1} · {shapeLabels[node.type]}</option>
            ))}
          </select></label>
          <button disabled={!selectedShape} onClick={() => {
            useSceneStore.getState().bringToFront(selectedNodeIds); setStatus("Слой на переднем плане.");
          }}>Наверх слоя</button>
          <button disabled={!selectedShape} onClick={() => {
            useSceneStore.getState().sendToBack(selectedNodeIds); setStatus("Слой на заднем плане.");
          }}>Вниз слоя</button>
          <button disabled={!selectedShape} onClick={() => nudgeShape(-12, 0)} aria-label="Сдвинуть влево">←</button>
          <button disabled={!selectedShape} onClick={() => nudgeShape(12, 0)} aria-label="Сдвинуть вправо">→</button>
          <button disabled={!selectedShape} onClick={() => nudgeShape(0, -12)} aria-label="Сдвинуть вверх">↑</button>
          <button disabled={!selectedShape} onClick={() => nudgeShape(0, 12)} aria-label="Сдвинуть вниз">↓</button>
          <button disabled={!selectedShape} onClick={() => {
            useSceneStore.getState().deleteSelectedItems(); setStatus("Слой удалён.");
          }}>Удалить слой</button>
        </div>
      <p role="status">{status}</p>
    </header>
    <main ref={area} aria-label="Холст GenArt">
      <PaintSurface
        drawNodes={drawNodes}
        inpaintLineNodes={[]}
        selectedNodeIds={selectedNodeIds}
        activeTool={activeTool}
        brushColor={brushColor}
        brushSize={brushSize}
        stageRef={stage}
        transformerRefs={transformers}
        baseImageRef={baseImage}
        showMaskLayer={false}
        touchPainting
        fillParentHeight
      />
    </main>
  </div>;
}

const LocalVideoFrames = lazy(() => import("./LocalVideoFrames"));

function GenArt() {
  const [video, setVideo] = useState(false);
  return <div className={video ? "genart-shell mode-frames" : "genart-shell mode-canvas"}>
    <nav className="controls modes" aria-label="Режимы GenArt">
      <button onClick={() => setVideo(false)} aria-pressed={!video}>Холст</button>
      <button onClick={() => setVideo(true)} aria-pressed={video}>Кадры из видео</button>
    </nav>
    {video ? <Suspense fallback={<p role="status">Открываю режим извлечения кадров…</p>}>
      <LocalVideoFrames />
    </Suspense> : <Editor />}
  </div>;
}

const root = createRoot(document.getElementById("root")!);
if (!document.createElement("canvas").getContext("2d") || !HTMLCanvasElement.prototype.toBlob) {
  root.render(<p role="alert">Для локального холста GenArt нужен браузер с Canvas 2D и экспортом PNG.</p>);
} else {
  loadCanvas(null);
  root.render(<GenArt />);
}
