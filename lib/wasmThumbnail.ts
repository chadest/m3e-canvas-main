/* Adapter between the canvas and the compute core. Same synchronous signature as the TypeScript
 * implementation, so callers never need to know whether Rust is loaded. */

import { ThumbnailInput, buildThumbnailSvg } from "./thumbnailCore";
import { getComputeModule, initComputeWasm, usingRustCore } from "./wasmCompute";

export function initThumbnailWasm(): Promise<void> {
  return initComputeWasm();
}
export { usingRustCore };

export function thumbnailSvg(input: ThumbnailInput): string {
  const mod = getComputeModule();
  if (mod?.thumbnail_svg) {
    try {
      return mod.thumbnail_svg(JSON.stringify(input));
    } catch {
      /* a broken module must never blank the dashboard */
    }
  }
  /* the committed fallback glue delegates back to the same TS core */
  (globalThis as { __m3eThumbnailFallback?: (json: string) => string }).__m3eThumbnailFallback = (value) =>
    buildThumbnailSvg(JSON.parse(value) as ThumbnailInput);
  return buildThumbnailSvg(input);
}
