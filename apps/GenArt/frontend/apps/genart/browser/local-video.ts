export type ExtractedFrame = { png: Blob; requestedTime: number };
const maxPixels = 1920 * 1080;
const maxEdge = 1920;

function waitForVideo(
  video: HTMLVideoElement, event: "seeked" | "canplay", signal: AbortSignal,
  begin?: () => void,
): Promise<void> {
  signal.throwIfAborted();
  return new Promise((resolve, reject) => {
    const stop = (error?: unknown) => {
      clearTimeout(timer);
      video.removeEventListener(event, ready);
      video.removeEventListener("error", failure);
      signal.removeEventListener("abort", abort);
      if (error) reject(error);
      else resolve();
    };
    const ready = () => stop();
    const failure = () => stop(new Error("Video decode failed"));
    const abort = () => stop(signal.reason ?? new DOMException("Aborted", "AbortError"));
    const timer = window.setTimeout(() => stop(new Error("Video decode timeout")), 8000);
    video.addEventListener(event, ready, { once: true });
    video.addEventListener("error", failure, { once: true });
    signal.addEventListener("abort", abort, { once: true });
    try { begin?.(); } catch (error) { stop(error); }
  });
}

async function seek(video: HTMLVideoElement, time: number, signal: AbortSignal) {
  // Setting the already displayed time need not emit seeked. Real seeks do
  // not always update the video frame canvas draws on the same event tick.
  if (video.seeking || Math.abs(video.currentTime - time) > 0.0001) {
    let presentationId: number | undefined;
    let presentationTimeout: number | undefined;
    const supportsPresentation = typeof video.requestVideoFrameCallback === "function";
    const presented = supportsPresentation ? new Promise<void>(resolve => {
      const verify = () => {
        if (!video.seeking && Math.abs(video.currentTime - time) < 0.02) resolve();
        else presentationId = video.requestVideoFrameCallback(verify);
      };
      presentationId = video.requestVideoFrameCallback(verify);
    }) : undefined;
    try {
      await waitForVideo(video, "seeked", signal, () => { video.currentTime = time; });
      if (presented) {
        // A paused or backgrounded video may not produce a compositor
        // callback; don't hang if the decoded frame is available without one.
        await Promise.race([presented, new Promise<void>(resolve => {
          presentationTimeout = window.setTimeout(resolve, 250);
        })]);
      }
      // Give browsers that update the decoded frame on a later tick one
      // paint opportunity, while leaving a bound for background tabs.
      await new Promise<void>(resolve => {
        const timeout = window.setTimeout(done, 60);
        let frame = window.requestAnimationFrame(() => { frame = window.requestAnimationFrame(done); });
        function done() {
          window.clearTimeout(timeout);
          window.cancelAnimationFrame(frame);
          resolve();
        }
      });
    } finally {
      if (presentationId !== undefined) video.cancelVideoFrameCallback(presentationId);
      if (presentationTimeout !== undefined) window.clearTimeout(presentationTimeout);
    }
  }
  if (video.readyState < HTMLMediaElement.HAVE_CURRENT_DATA) {
    await waitForVideo(video, "canplay", signal);
  }
  signal.throwIfAborted();
}

export async function extractLocalFrames(
  video: HTMLVideoElement, start: number, count: number, stepMs: number, signal: AbortSignal,
): Promise<ExtractedFrame[]> {
  const { duration, videoWidth, videoHeight, currentTime, paused } = video;
  if (!Number.isFinite(duration) || duration <= 0 || !videoWidth || !videoHeight ||
      !Number.isFinite(start) || start < 0 || start >= duration ||
      !Number.isInteger(count) || count < 1 || count > 12 ||
      !Number.isFinite(stepMs) || stepMs < 50 || stepMs > 60_000) {
    throw new Error("Invalid extraction range");
  }

  // The desktop extractor uses the same seek -> canvas -> PNG pipeline.
  // Limit mobile canvas memory and encode lazily rather than using data URLs.
  const canvas = document.createElement("canvas");
  const scale = Math.min(1, maxEdge / Math.max(videoWidth, videoHeight),
    Math.sqrt(maxPixels / (videoWidth * videoHeight)));
  canvas.width = Math.max(1, Math.floor(videoWidth * scale));
  canvas.height = Math.max(1, Math.floor(videoHeight * scale));
  const context = canvas.getContext("2d");
  if (!context) throw new Error("Canvas 2D is unavailable");

  video.pause();
  const frames: ExtractedFrame[] = [];
  try {
    for (let i = 0; i < count; i++) {
      const requestedTime = start + i * stepMs / 1000;
      if (requestedTime >= duration) break;
      await seek(video, requestedTime, signal);
      context.drawImage(video, 0, 0, canvas.width, canvas.height);
      const png = await new Promise<Blob>((resolve, reject) =>
        canvas.toBlob(blob => blob ? resolve(blob) : reject(new Error("PNG encode failed")), "image/png"),
      );
      signal.throwIfAborted();
      frames.push({ png, requestedTime });
    }
  } finally {
    canvas.width = canvas.height = 0;
    if (!signal.aborted && !video.error) {
      // Restore the preview without blocking delivery of captured frames if
      // an individual format cannot seek back to its end.
      try { await seek(video, currentTime, signal); } catch { /* preview only */ }
      if (!paused && !signal.aborted) void video.play().catch(() => undefined);
    }
  }
  return frames;
}
