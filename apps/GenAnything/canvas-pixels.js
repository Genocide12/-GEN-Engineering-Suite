/*
 * eframe consumes ResizeObserver's device-pixel box to size the drawing surface.
 * Some Chromium high-DPI emulation paths return CSS pixels for both boxes. A
 * too-small buffer clips the editor and moves touch targets away from the paint.
 * Repair only the measured mismatch on the GenAnything canvas; other observers,
 * correct physical measurements, and fallback browsers keep their own values.
 */
(() => {
  const NativeObserver = window.ResizeObserver;
  if (!NativeObserver) return;

  window.ResizeObserver = class extends NativeObserver {
    constructor(callback) {
      super((entries, observer) => callback(entries.map((entry) => {
        if (entry.target.id !== "genanything_canvas") return entry;
        const css = entry.contentBoxSize?.[0];
        const pixel = entry.devicePixelContentBoxSize?.[0];
        const dpr = window.devicePixelRatio || 1;
        if (!css || !pixel || dpr <= 1 || css.inlineSize <= 0 || css.blockSize <= 0) return entry;
        // An integer device-size can differ from a fractional CSS size by <1px.
        if (Math.abs(css.inlineSize - pixel.inlineSize) >= 1 ||
            Math.abs(css.blockSize - pixel.blockSize) >= 1) return entry;
        const inlineSize = Math.round(css.inlineSize * dpr);
        const blockSize = Math.round(css.blockSize * dpr);
        if (Math.abs(inlineSize - pixel.inlineSize) < 2 ||
            Math.abs(blockSize - pixel.blockSize) < 2) return entry;

        const fixed = new Proxy(pixel, {
          get(target, key) {
            if (key === "inlineSize") return inlineSize;
            if (key === "blockSize") return blockSize;
            return Reflect.get(target, key, target);
          },
        });
        // Preserve the browser's entry/size prototypes for web_sys instanceof checks.
        return new Proxy(entry, {
          get(target, key) {
            if (key === "devicePixelContentBoxSize") return [fixed];
            return Reflect.get(target, key, target);
          },
        });
      }), observer));
    }
  };
})();
