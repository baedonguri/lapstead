import type { Rect } from "../bridge";
import { near, type Monitor } from "./geometry";
import type { SplitName } from "./strings";
import { tileRect } from "./tiles";

/** A way to divide one monitor among several windows. Parts are shares of its usable area. */
export type Split = { name: SplitName; parts: Rect[] };

const part = (x: number, y: number, w: number, h: number): Rect => ({ x, y, w, h });
const list = <T>(n: number, make: (i: number) => T) => Array.from({ length: n }, (_, i) => make(i));

/** The splits that give each of `n` windows one part. */
export function splits(n: number): Split[] {
  if (n < 2) return [];
  const main = n === 2 ? 2 / 3 : 1 / 2;
  const others = n - 1;
  const out: Split[] = [];
  if (n <= 4) out.push({ name: "columns", parts: list(n, (i) => part(i / n, 0, 1 / n, 1)) });
  if (n <= 3) out.push({ name: "rows", parts: list(n, (i) => part(0, i / n, 1, 1 / n)) });
  if (n >= 4) {
    const top = Math.ceil(n / 2);
    const row = (count: number, y: number) => list(count, (i) => part(i / count, y, 1 / count, 1 / 2));
    out.push({ name: "grid", parts: [...row(top, 0), ...row(n - top, 1 / 2)] });
  }
  out.push(
    {
      name: "mainLeft",
      parts: [part(0, 0, main, 1), ...list(others, (i) => part(main, i / others, 1 - main, 1 / others))],
    },
    {
      name: "mainRight",
      parts: [part(1 - main, 0, main, 1), ...list(others, (i) => part(0, i / others, 1 - main, 1 / others))],
    },
  );
  return out;
}

const gap = (a: Rect, b: Rect) => Math.hypot(a.x + a.w / 2 - b.x - b.w / 2, a.y + a.h / 2 - b.y - b.h / 2);

/** Where each window goes: every part takes the closest window that is left. In the order of `windows`. */
export function assign(split: Split, windows: Rect[], monitor: Monitor): Rect[] {
  const out: Rect[] = [];
  const left = new Set(windows.keys());
  for (const p of split.parts) {
    const to = tileRect({ part: p }, monitor);
    const closest = [...left].reduce((a, b) => (gap(windows[b]!, to) < gap(windows[a]!, to) ? b : a));
    left.delete(closest);
    out[closest] = to;
  }
  return out;
}

export const isSplit = (split: Split, windows: Rect[], monitor: Monitor) =>
  assign(split, windows, monitor).every((to, i) => near(to, windows[i]!));
