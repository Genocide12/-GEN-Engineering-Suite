import { useEffect, useRef, useState } from "react";
import { extractLocalFrames, type ExtractedFrame } from "./local-video";

const fromFile = (file: File) =>
  file.type.startsWith("video/") || /\.(mp4|mov|webm|m4v|ogv)$/i.test(file.name);
type DisplayFrame = ExtractedFrame & { url: string };

export default function LocalVideoFrames() {
  const video = useRef<HTMLVideoElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const extraction = useRef<AbortController>();
  const framesRef = useRef<DisplayFrame[]>([]);
  const [frames, setFrames] = useState<DisplayFrame[]>([]);
  const [source, setSource] = useState<{ url: string; name: string }>();
  const [duration, setDuration] = useState(0);
  const [start, setStart] = useState("0");
  const [count, setCount] = useState("3");
  const [interval, setInterval] = useState("500");
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState("");

  function replaceFrames(value: DisplayFrame[]) {
    for (const frame of framesRef.current) URL.revokeObjectURL(frame.url);
    framesRef.current = value;
    setFrames(value);
  }

  useEffect(() => () => {
    extraction.current?.abort();
    for (const frame of framesRef.current) URL.revokeObjectURL(frame.url);
  }, []);
  useEffect(() => () => {
    if (source) URL.revokeObjectURL(source.url);
  }, [source]);

  function openVideo(file?: File) {
    if (!file) return;
    if (!fromFile(file) || !file.size || file.size > 256 * 1024 * 1024) {
      setStatus("Выберите непустое локальное видео размером до 256 МБ.");
      return;
    }
    replaceFrames([]);
    setDuration(0);
    setStart("0");
    setSource({ url: URL.createObjectURL(file), name: file.name });
    setStatus("Открываю видео…");
  }

  async function extract() {
    if (!video.current || extraction.current) return;
    const controller = new AbortController();
    extraction.current = controller;
    setBusy(true);
    setStatus("Извлекаю кадры…");
    replaceFrames([]);
    try {
      const output = await extractLocalFrames(video.current,
        start.trim() ? Number(start) : NaN, Number(count), Number(interval), controller.signal);
      if (controller.signal.aborted) return;
      replaceFrames(output.map(frame => ({ ...frame, url: URL.createObjectURL(frame.png) })));
      setStatus(`Извлечено кадров: ${output.length}.`);
    } catch {
      if (!controller.signal.aborted) {
        setStatus("Не удалось извлечь кадры. Проверьте диапазон времени и формат видео.");
      }
    } finally {
      if (extraction.current === controller) extraction.current = undefined;
      if (!controller.signal.aborted) setBusy(false);
    }
  }

  return <main className="video-frames">
    <h1>GenArt · Кадры из видео</h1>
    <p>Откройте видео с устройства и скачайте нужные кадры как PNG. Файл никуда не отправляется.</p>
    <input ref={input} type="file" accept="video/*,.mp4,.mov,.webm,.m4v,.ogv" hidden
      onChange={event => {
        openVideo(event.currentTarget.files?.[0]);
        event.currentTarget.value = "";
      }} />
    <button disabled={busy} onClick={() => input.current?.click()}>Открыть видео</button>
    {source && <>
      <p className="source-name">{source.name}</p>
      <video key={source.url} ref={video} src={source.url} controls={!busy} playsInline preload="auto"
        aria-label="Предпросмотр видео"
        onLoadedData={event => {
          const value = event.currentTarget.duration;
          if (!Number.isFinite(value) || value <= 0) {
            setStatus("Этот файл не сообщает длительность. Попробуйте обычный MP4 или WebM.");
            return;
          }
          setDuration(value);
          setStatus(`Видео открыто · ${value.toFixed(2)} с.`);
        }}
        onError={() => {
          setDuration(0);
          setStatus("Браузер не смог открыть видео. Попробуйте MP4 с H.264 или поддерживаемый WebM.");
        }} />
      <form className="controls frame-settings" onSubmit={event => {
        event.preventDefault();
        void extract();
      }}>
        <label>Начало, с <input type="number" step="any" min="0" max={duration || undefined}
          value={start} onChange={event => setStart(event.target.value)} disabled={busy} required /></label>
        <label>Кадров <input type="number" min="1" max="12"
          value={count} onChange={event => setCount(event.target.value)} disabled={busy} required /></label>
        <label>Интервал, мс <input type="number" min="50" max="60000"
          value={interval} onChange={event => setInterval(event.target.value)} disabled={busy} required /></label>
        <button type="button" disabled={busy || !duration} onClick={() => {
          if (video.current) setStart(String(Math.min(video.current.currentTime, duration - 0.001)));
        }}>Взять текущую позицию</button>
        <button type="submit" disabled={busy || !duration}>Извлечь кадры</button>
      </form>
    </>}
    <p role="status">{status}</p>
    <div className="frames-gallery" aria-label="Извлечённые кадры">
      {frames.map((frame, i) => <figure key={frame.url}>
        <img src={frame.url} alt={`Кадр ${i + 1} на отметке ${frame.requestedTime.toFixed(3)} с`} />
        <figcaption>{frame.requestedTime.toFixed(3)} с · <a href={frame.url}
          download={`genart-frame-${String(i + 1).padStart(2, "0")}.png`}>Скачать кадр {i + 1} (PNG)</a></figcaption>
      </figure>)}
    </div>
    <p>Поддержка кодека зависит от браузера. До 12 кадров за раз; большие кадры уменьшаются до безопасного для телефона размера.</p>
  </main>;
}
