import type { Rect } from "../bridge";
import type { Edge, Monitor } from "./geometry";

export type Guide = { axis: "x" | "y"; at: number };
const PARTS = [0, 1 / 3, 1 / 2, 2 / 3, 1];

/** Pulls the moving edges to halves and thirds of a monitor, or to the edges of other windows. */
export function snap(
  r: Rect,
  edge: Edge | undefined,
  monitors: Monitor[],
  others: Rect[],
  reach: number,
): { rect: Rect; guides: Guide[] } {
  const xs = [
    ...monitors.flatMap((m) => PARTS.map((p) => m.visible.x + m.visible.w * p)),
    ...others.flatMap((o) => [o.x, o.x + o.w]),
  ];
  const ys = [
    ...monitors.flatMap((m) => PARTS.map((p) => m.visible.y + m.visible.h * p)),
    ...others.flatMap((o) => [o.y, o.y + o.h]),
  ];
  const [left, right, top, bottom] = [r.x, r.x + r.w, r.y, r.y + r.h];
  const x = closest(!edge ? [left, right] : edge.includes("e") ? [right] : edge.includes("w") ? [left] : [], xs, reach);
  const y = closest(!edge ? [top, bottom] : edge.includes("s") ? [bottom] : edge.includes("n") ? [top] : [], ys, reach);
  const rect = { ...r };
  const guides: Guide[] = [];
  if (x) {
    if (!edge || edge.includes("w")) rect.x += x.by;
    if (edge) rect.w += edge.includes("w") ? -x.by : x.by;
    guides.push({ axis: "x", at: x.at });
  }
  if (y) {
    if (!edge || edge === "n") rect.y += y.by;
    if (edge) rect.h += edge === "n" ? -y.by : y.by;
    guides.push({ axis: "y", at: y.at });
  }
  return { rect, guides };
}

function closest(edges: number[], lines: number[], reach: number) {
  let best: { by: number; at: number } | undefined;
  for (const edge of edges) {
    for (const at of lines) {
      const by = at - edge;
      if (Math.abs(by) <= reach && (!best || Math.abs(by) < Math.abs(best.by))) best = { by, at };
    }
  }
  return best;
}
