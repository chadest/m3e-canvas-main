/* One loader for the Rust compute core. The app initialises it once; every domain adapter then
 * asks for the module and falls back to its TypeScript reference implementation if needed. */

export type ComputeModule = {
  thumbnail_svg?: (json: string) => string;
  plan_logic?: (graph: string, event: string, variables: string) => string;
  default?: () => Promise<unknown>;
  /** only present on the committed TypeScript fallback glue */
  isRust?: boolean;
};

let module: ComputeModule | null = null;
let promise: Promise<void> | null = null;

/** Safe to call repeatedly; called from the landing and studio shells. */
export function initComputeWasm(): Promise<void> {
  if (!promise) {
    promise = (async () => {
      if (typeof window === "undefined") return;
      try {
        const mod = (await import("./wasm/pkg/m3e_core.js")) as ComputeModule;
        if (mod.default) await mod.default();
        module = mod;
      } catch {
        /* offline, old browser, or Rust not installed here: the TS cores take over */
        module = null;
      }
    })();
  }
  return promise;
}

export const getComputeModule = () => module;
/** True only when the real wasm-bindgen module answered, not the committed stub. */
export const usingRustCore = () => !!module && module.isRust !== false;
