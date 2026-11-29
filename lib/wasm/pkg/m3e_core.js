/* Fallback glue. `npm run build:wasm` overwrites this file with the real wasm-bindgen output.
 * Until then the same JSON protocol is served by the TypeScript core. */
export function thumbnail_svg(inputJson) {
  const fallback = globalThis.__m3eThumbnailFallback;
  if (typeof fallback !== "function") throw new Error("thumbnail core is not available");
  return fallback(inputJson);
}
