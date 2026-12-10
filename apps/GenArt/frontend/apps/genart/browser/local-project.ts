import type { LineNode } from "../../../libs/components/pagedraw/src/lib/stores/SceneState";

export const imageTypes = ["image/png", "image/jpeg", "image/webp"];
export const fileLimit = 12 * 1024 * 1024;
export const projectLimit = 24 * 1024 * 1024;
export const edgeLimit = 4096;

type LocalProject = {
  format: "genart-local-v1";
  image: string | null;
  strokes: LineNode[];
};

function bounded(value: unknown, min: number, max: number): value is number {
  return typeof value === "number" && Number.isFinite(value) && value >= min && value <= max;
}

export function parseLocalProject(text: string): LocalProject {
  const value = JSON.parse(text);
  if (!value || value.format !== "genart-local-v1" ||
      !Array.isArray(value.strokes) || value.strokes.length > 10_000 ||
      !(value.image === null || (
        typeof value.image === "string" &&
        value.image.length < fileLimit * 4 / 3 + 100 &&
        /^data:image\/(png|jpeg|webp);base64,[A-Za-z0-9+/=]+$/.test(value.image)
      ))) {
    throw new Error("Unsupported GenArt local project");
  }
  let pointCount = 0;
  const strokes = value.strokes.map((line: LineNode, index: number): LineNode => {
    if (!line || line.type !== "line" || !Array.isArray(line.points) ||
        (pointCount += line.points.length) > 400_000 ||
        line.points.length < 2 || line.points.length % 2 !== 0 ||
        !line.points.every(p => bounded(p, -10_000, 10_000)) ||
        (typeof line.stroke !== "string" || !/^#[0-9a-f]{6}$/i.test(line.stroke)) ||
        !bounded(line.strokeWidth, 0.1, 2000) || !bounded(line.opacity, 0, 1) ||
        !["source-over", "destination-out"].includes(line.globalCompositeOperation ?? "")) {
      throw new Error("Invalid GenArt stroke");
    }
    return {
      id: `local-line-${index}`, type: "line", points: line.points,
      stroke: line.stroke, strokeWidth: line.strokeWidth, opacity: line.opacity,
      globalCompositeOperation: line.globalCompositeOperation, draggable: true, x: 0, y: 0,
    };
  });
  return { format: "genart-local-v1", image: value.image, strokes };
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
