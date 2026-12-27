import type { Rect } from "../bridge";

export type Edge = "n" | "s" | "e" | "w" | "sw" | "se";
export type Monitor = { key: string; name: string; frame: Rect; visible: Rect };
/** A monitor drawn on the map, moved by `dx`, `dy` so that neighbors don't touch. */
export type Drawn = Monitor & { dx: number; dy: number };

export const MIN_WIDTH = 160;
export const MIN_HEIGHT = 120;
/** How far one press of an arrow key goes, in points. */
export const ARROWS: Record<string, [number, number]> = {
  ArrowLeft: [-20, 0],
  ArrowRight: [20, 0],
  ArrowUp: [0, -20],
  ArrowDown: [0, 20],
};

const right = (r: Rect) => r.x + r.w;
const bottom = (r: Rect) => r.y + r.h;
const clamp = (v: number, min: number, max: number) => Math.max(min, Math.min(max, v));

export const shift = (r: Rect, dx: number, dy: number): Rect => ({ ...r, x: r.x + dx, y: r.y + dy });
export const near = (a: Rect, b: Rect, tolerance = 4) =>
  (["x", "y", "w", "h"] as const).every((k) => Math.abs(a[k] - b[k]) <= tolerance);

export function bounds(rects: Rect[]): Rect {
  if (!rects.length) return { x: 0, y: 0, w: 1, h: 1 };
  const x = Math.min(...rects.map((r) => r.x));
  const y = Math.min(...rects.map((r) => r.y));
  return { x, y, w: Math.max(...rects.map(right)) - x, h: Math.max(...rects.map(bottom)) - y };
}

/** Real monitors touch. On the map each one is pushed away from those left of it and above it. */
export function spread(monitors: Monitor[], gapX: number, gapY = gapX): Drawn[] {
  const steps = (m: Monitor, before: (a: Rect, b: Rect) => boolean): number =>
    Math.max(0, ...monitors.filter((o) => before(o.frame, m.frame)).map((o) => steps(o, before) + 1));
  const overlap = (a0: number, a1: number, b0: number, b1: number) => Math.min(a1, b1) > Math.max(a0, b0);
  return monitors.map((m) => {
    const dx = gapX * steps(m, (a, b) => right(a) <= b.x && overlap(a.y, bottom(a), b.y, bottom(b)));
    const dy = gapY * steps(m, (a, b) => bottom(a) <= b.y && overlap(a.x, right(a), b.x, right(b)));
    return { ...m, dx, dy, frame: shift(m.frame, dx, dy), visible: shift(m.visible, dx, dy) };
  });
}

export type Size = { w: number; h: number };
/** Pixels on the map for one point on a monitor. */
export const scaleOf = (area: Rect, box: Size) => Math.min(box.w / area.w, box.h / area.h);

/** Pixels between monitors side by side, so their frames never touch. */
const SIDE = 18;

/** Like `spread`, but leaves `label` pixels above every monitor once the map is scaled into `box`. */
export function spreadToFit(monitors: Monitor[], box: Size, label: number): Drawn[] {
  const wide = bounds(monitors.map((m) => m.frame)).w * 0.03;
  let drawn = spread(monitors, wide);
  // A wider gap makes the map smaller, which needs a wider gap again. This settles in a few rounds.
  for (let i = 0; i < 12; i++) {
    const scale = scaleOf(bounds(drawn.map((m) => m.frame)), box);
    drawn = spread(monitors, Math.max(wide, SIDE / scale), label / scale);
  }
  return drawn;
}

const distance = (r: Rect, m: Rect) => {
  const [x, y] = [r.x + r.w / 2, r.y + r.h / 2];
  return Math.hypot(x - clamp(x, m.x, right(m)), y - clamp(y, m.y, bottom(m)));
};

/** The monitor under the center of a rect, or the closest one. */
export function monitorOf<M extends Monitor>(r: Rect, monitors: M[]): M | undefined {
  return monitors.reduce<M | undefined>(
    (a, b) => (!a || distance(r, b.frame) < distance(r, a.frame) ? b : a),
    undefined,
  );
}

export function keepInside(r: Rect, area: Rect): Rect {
  const [w, h] = [Math.min(r.w, area.w), Math.min(r.h, area.h)];
  return { x: clamp(r.x, area.x, right(area) - w), y: clamp(r.y, area.y, bottom(area) - h), w, h };
}

export const round = (r: Rect): Rect => ({
  x: Math.round(r.x),
  y: Math.round(r.y),
  w: Math.round(r.w),
  h: Math.round(r.h),
});

/** Moves the whole rect, or only the given edges. Edges stop at the minimum size. */
export function drag(r: Rect, dx: number, dy: number, edge?: Edge): Rect {
  if (!edge) return shift(r, dx, dy);
  let { x, y, w, h } = r;
  if (edge.includes("e")) w = Math.max(MIN_WIDTH, r.w + dx);
  if (edge.includes("s")) h = Math.max(MIN_HEIGHT, r.h + dy);
  if (edge.includes("w")) {
    w = Math.max(MIN_WIDTH, r.w - dx);
    x = r.x + r.w - w;
  }
  if (edge.includes("n")) {
    h = Math.max(MIN_HEIGHT, r.h - dy);
    y = r.y + r.h - h;
  }
  return { x, y, w, h };
}
