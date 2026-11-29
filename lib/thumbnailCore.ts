/* The pure part of the thumbnail: given already-computed rectangles and colors, produce the SVG.
 * The same algorithm is implemented in Rust (rust/m3e-core); this TypeScript version is the
 * fallback used before the WASM module is ready, in tests, and when Rust is not installed. */

export type ThumbnailInput = {
  frames: { x: number; y: number; w: number; h: number }[];
  items: { x: number; y: number; w: number; h: number; fill: string; opacity: string }[];
  colors: {
    surface: string;
    container: string;
    outline: string;
    primary: string;
    secondaryContainer: string;
    high: string;
  };
  w: number;
  h: number;
};

const PHONE_W = 412;
const PHONE_H = 892;

/** Mirrors JavaScript's Number.toFixed(1) for the values the canvas produces. */
const f1 = (value: number) => value.toFixed(1);

export function buildThumbnailSvg(input: ThumbnailInput): string {
  const pad = 12;
  let l = Infinity;
  let r = -Infinity;
  let t = Infinity;
  let b = -Infinity;
  for (const frame of input.frames) {
    l = Math.min(l, frame.x);
    t = Math.min(t, frame.y);
    r = Math.max(r, frame.x + frame.w);
    b = Math.max(b, frame.y + frame.h);
  }
  if (!Number.isFinite(l)) {
    l = 0;
    r = PHONE_W;
    t = 0;
    b = PHONE_H;
  }
  const worldW = Math.max(1, r - l);
  const worldH = Math.max(1, b - t);
  const scale = Math.min((input.w - pad * 2) / worldW, (input.h - pad * 2) / worldH);
  const ox = (input.w - worldW * scale) / 2;
  const oy = (input.h - worldH * scale) / 2;
  const X = (x: number) => (x - l) * scale + ox;
  const Y = (y: number) => (y - t) * scale + oy;

  const parts: string[] = [];
  for (const frame of input.frames) {
    const fw = frame.w * scale;
    const fh = frame.h * scale;
    parts.push(
      `<rect x="${f1(X(frame.x))}" y="${f1(Y(frame.y))}" width="${f1(Math.max(2, fw))}" height="${f1(Math.max(2, fh))}" rx="${f1(Math.min(12, fw / 8))}" fill="${input.colors.container}" stroke="${input.colors.outline}" stroke-width="1"/>`,
    );
  }
  for (const item of input.items) {
    parts.push(
      `<rect x="${f1(X(item.x))}" y="${f1(Y(item.y))}" width="${f1(Math.max(2, item.w * scale))}" height="${f1(Math.max(2, item.h * scale))}" rx="${f1(Math.min(4, (item.h * scale) / 2))}" fill="${item.fill}" opacity="${item.opacity}"/>`,
    );
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${input.w}" height="${input.h}" viewBox="0 0 ${input.w} ${input.h}" role="img"><rect width="${input.w}" height="${input.h}" fill="${input.colors.surface}"/>${parts.join("")}</svg>`;
}
