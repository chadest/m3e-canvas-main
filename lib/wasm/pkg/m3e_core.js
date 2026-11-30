/* Fallback glue. `npm run build:wasm` overwrites this file with the real wasm-bindgen output.
 * Until then the same JSON protocols are served by the TypeScript reference cores. */
export const isRust = false;

export function thumbnail_svg(inputJson) {
  const fallback = globalThis.__m3eThumbnailFallback;
  if (typeof fallback !== "function") throw new Error("thumbnail core is not available");
  return fallback(inputJson);
}

export function plan_logic(graphJson, eventJson, variablesJson) {
  const fallback = globalThis.__m3eLogicFallback;
  if (typeof fallback !== "function") throw new Error("logic core is not available");
  return fallback(graphJson, eventJson, variablesJson);
}
