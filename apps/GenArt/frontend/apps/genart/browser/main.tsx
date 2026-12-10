import { useCallback, useLayoutEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import type Konva from "konva";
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

import { decodeImage, downloadBlob, fileLimit, imageTypes, parseLocalProject, projectLimit } from "./local-project";

function loadCanvas(image: HTMLImageElement | null, strokes: LineNode[] = []) {
  const scene = useSceneStore.getState();
  scene.RESET();
  const baseImageInfo = image
    ? { url: image.src, mediaToken: "local-image" }
    : { url: "", mediaToken: "local-blank", isBlankCanvas: true,
        blankCanvasWidth: 768, blankCanvasHeight: 768 };
  useSceneStore.setState({
    baseImageInfo, baseImageBitmap: image, drawNodes: strokes, activeTool: "draw",
  });
  if (strokes.length) useSceneStore.getState().saveState();
}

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
      const scale = currentStage.scaleX();
      context.drawImage(edits.toCanvas({
        x: currentStage.x(), y: currentStage.y(),
        width: canvas.width * scale, height: canvas.height * scale,
        pixelRatio: 1 / scale,
      }), 0, 0, canvas.width, canvas.height);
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
      loadCanvas(project.image ? await decodeImage(project.image) : null, project.strokes);
      setStatus("Проект открыт. Мазки остаются редактируемыми.");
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
        format: "genart-local-v1",
        image: editor.baseImageBitmap?.src ?? null,
        strokes: editor.drawNodes,
      });
      const project = new Blob([text], { type: "application/json" });
      if (project.size > projectLimit) throw new Error("Project size exceeded");
      parseLocalProject(text);
      downloadBlob(project, "genart.genart.json");
      setStatus("Локальный проект подготовлен. Мазки сохранены отдельно от фона.");
    } catch {
      setStatus("Не удалось сохранить проект. Попробуйте уменьшить число мазков или размер изображения.");
    }
  }

  return <>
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
        <label>Цвет <input type="color" value={brushColor}
          onChange={event => useSceneStore.getState().setBrushColor(event.target.value)} /></label>
        <label>Кисть <input type="range" min="1" max="60" value={brushSize}
          onChange={event => useSceneStore.getState().setBrushSize(Number(event.target.value))} /></label>
        <button onClick={() => useSceneStore.getState().undo()}>Отменить</button>
        <button onClick={() => useSceneStore.getState().redo()}>Повторить</button>
        <button onClick={fit}>Вписать</button>
        <button disabled={busy} onClick={saveProject}>Скачать проект</button>
        <button disabled={busy || (!bitmap && !documentInfo?.isBlankCanvas)} onClick={() => void saveImage()}>Скачать PNG</button>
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
  </>;
}

const root = createRoot(document.getElementById("root")!);
if (!document.createElement("canvas").getContext("2d") || !HTMLCanvasElement.prototype.toBlob) {
  root.render(<p role="alert">Для локального холста GenArt нужен браузер с Canvas 2D и экспортом PNG.</p>);
} else {
  loadCanvas(null);
  root.render(<Editor />);
}
