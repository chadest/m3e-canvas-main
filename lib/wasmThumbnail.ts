/* Adapter between the canvas and the compute core. It has the same synchronous signature as the
 * TypeScript implementation, so callers never need to know whether Rust is loaded. The WASM module
 * is initialised once at app boot; until then (and if it fails) the TypeScript core answers. */

import { ThumbnailInput, buildThumbnailSvg } from "./thumbnailCore";

type Module = {
  thumbnail_svg: (json: string) => string;
  default?: () => Promise<unknown>;
};

let wasmFn: ((json: string) => string) | null = null;
let initPromise: Promise<void> | null = null;

/** Called from the app shell as early as possible; safe to call repeatedly. */
export function initThumbnailWasm(): Promise<void> {
  if (!initPromise) {
    initPromise = (async () => {
      if (typeof window === "undefined") return;
      try {
        const mod: Module = await import("./wasm/pkg/m3e_core.js");
        if (mod.default) await mod.default();
        wasmFn = mod.thumbnail_svg;
      } catch {
        /* offline, old browser, or Rust not installed here: the TS core takes over */
        wasmFn = null;
      }
    })();
  }
  return initPromise;
}

/** Whether the Rust core is serving the calls (shown in the event log / debugger). */
export const usingRustCore = () => wasmFn !== null;

export function thumbnailSvg(input: ThumbnailInput): string {
  const json = JSON.stringify(input);
  if (wasmFn) {
    try {
      return wasmFn(json);
    } catch {
      /* a broken module must never blank the dashboard */
    }
  }
  /* the committed fallback glue delegates back to the same TS core */
  (globalThis as { __m3eThumbnailFallback?: (json: string) => string }).__m3eThumbnailFallback = (value) =>
    buildThumbnailSvg(JSON.parse(value) as ThumbnailInput);
  return buildThumbnailSvg(input);
}
