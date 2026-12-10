import { Node } from "../../../libs/components/pagedraw/src/lib/Node";
import type { LineNode } from "../../../libs/components/pagedraw/src/lib/stores/SceneState";

export const imageTypes = ["image/png", "image/jpeg", "image/webp"];
export const fileLimit = 12 * 1024 * 1024;
export const projectLimit = 24 * 1024 * 1024;
export const edgeLimit = 4096;
export const shapeTypes = ["rectangle", "circle", "triangle"] as const;
export type ShapeKind = typeof shapeTypes[number];

type LocalProject = { image: string | null; elements: (LineNode | Node)[] };

function bounded(value: unknown, min: number, max: number): value is number {
  return typeof value === "number" && Number.isFinite(value) && value >= min && value <= max;
}
function color(value: unknown): value is string {
  return typeof value === "string" && /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.test(value);
}

export function parseLocalProject(text: string): LocalProject {
  const value = JSON.parse(text);
  const elements = value?.format === "genart-local-v1" ? value.strokes :
    value?.format === "genart-local-v2" ? value.elements : null;
  if (!Array.isArray(elements) || elements.length > 10_000 ||
      !(value.image === null || (
        typeof value.image === "string" &&
        value.image.length < fileLimit * 4 / 3 + 100 &&
        /^data:image\/(png|jpeg|webp);base64,[A-Za-z0-9+/=]+$/.test(value.image)
      ))) {
    throw new Error("Unsupported GenArt local project");
  }
  let pointCount = 0;
  const nodes = elements.map((entry, index): LineNode | Node => {
    const id = `local-node-${index}`;
    if (entry?.type === "line") {
      if (!Array.isArray(entry.points) || (pointCount += entry.points.length) > 400_000 ||
          entry.points.length < 2 || entry.points.length % 2 !== 0 ||
          !entry.points.every((p: unknown) => bounded(p, -10_000, 10_000)) || !color(entry.stroke) ||
          !bounded(entry.strokeWidth, 0.1, 2000) || !bounded(entry.opacity, 0, 1) ||
          !["source-over", "destination-out"].includes(entry.globalCompositeOperation)) {
        throw new Error("Invalid GenArt stroke");
      }
      const transform = {
        x: entry.x ?? 0, y: entry.y ?? 0, rotation: entry.rotation ?? 0,
        scaleX: entry.scaleX ?? 1, scaleY: entry.scaleY ?? 1,
        offsetX: entry.offsetX ?? 0, offsetY: entry.offsetY ?? 0,
      };
      if (!bounded(transform.x, -10_000, 10_000) || !bounded(transform.y, -10_000, 10_000) ||
          !bounded(transform.rotation, -3600, 3600) || !bounded(transform.scaleX, -100, 100) ||
          !bounded(transform.scaleY, -100, 100) || !bounded(transform.offsetX, -10_000, 10_000) ||
          !bounded(transform.offsetY, -10_000, 10_000)) throw new Error("Invalid GenArt stroke transform");
      return {
        id, type: "line", ...transform, points: entry.points,
        stroke: entry.stroke, strokeWidth: entry.strokeWidth, opacity: entry.opacity,
        globalCompositeOperation: entry.globalCompositeOperation, draggable: true, locked: false,
      };
    }
    if (!entry || value.format !== "genart-local-v2" || !shapeTypes.includes(entry.type) ||
        !bounded(entry.x, -10_000, 10_000) || !bounded(entry.y, -10_000, 10_000) ||
        !bounded(entry.width, 0, edgeLimit * 2) || !bounded(entry.height, 0, edgeLimit * 2) ||
        !bounded(entry.rotation, -3600, 3600) ||
        !bounded(entry.scaleX, -100, 100) || !bounded(entry.scaleY, -100, 100) ||
        !bounded(entry.offsetX, -10_000, 10_000) || !bounded(entry.offsetY, -10_000, 10_000) ||
        !color(entry.fill) || !color(entry.stroke) || !bounded(entry.strokeWidth, 0, 100)) {
      throw new Error("Invalid GenArt shape");
    }
    return new Node({
      id, type: entry.type, x: entry.x, y: entry.y, width: entry.width, height: entry.height,
      fill: entry.fill, stroke: entry.stroke, strokeWidth: entry.strokeWidth,
      rotation: entry.rotation, scaleX: entry.scaleX, scaleY: entry.scaleY,
      offsetX: entry.offsetX, offsetY: entry.offsetY, draggable: true,
    });
  });
  return { image: value.image, elements: nodes };
}

export async function decodeImage(url: string) {
  const image = new Image();
  image.src = url;
  await image.decode();
  if (Math.max(image.naturalWidth, image.naturalHeight) > edgeLimit) {
    throw new Error("Image dimensions exceed GenArt local limit");
  }
  return image;
}

export function downloadBlob(file: Blob, name: string) {
  const link = document.createElement("a");
  const url = URL.createObjectURL(file);
  link.href = url;
  link.download = name;
  document.body.append(link);
  link.click();
  link.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}
