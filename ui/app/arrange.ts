import type { Rect } from "../bridge";
import { shift, type Monitor } from "./geometry";

/** Monitors share at least this much of an edge, in points, so the pointer can cross. */
const LEAST = 100;
/** How close to an edge of another monitor an edge lines up with it, in points. */
const REACH = 90;

const overlaps = (a: Rect, b: Rect) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
const isBeside = (a: Rect, b: Rect) => {
  const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x);
  const h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
  return (w === 0 && h > 0) || (h === 0 && w > 0);
};

/** macOS allows neither gaps nor overlaps. */
function isJoined(rects: Rect[]): boolean {
  const reached = new Set(rects.slice(0, 1));
  for (const from of reached) for (const r of rects) if (isBeside(from, r)) reached.add(r);
  return reached.size === rects.length && !rects.some((a, i) => rects.slice(0, i).some((b) => overlaps(a, b)));
}

/** The closest place for `r` right beside one of the others. */
export function dock(r: Rect, others: Rect[]): Rect {
  let best = { cost: Infinity, x: r.x, y: r.y };
  const consider = (x: number, y: number, isAligned: boolean) => {
    const cost = Math.hypot(x - r.x, y - r.y) - (isAligned ? REACH : 0);
    if (cost < best.cost && !others.some((o) => overlaps({ ...r, x, y }, o))) best = { cost, x, y };
  };
  /** Positions along an edge: as dropped, lined up with an edge, or just clear of another monitor. */
  const along = (at: "x" | "y", size: "w" | "h", o: Rect): [number, boolean][] => {
    const least = Math.min(LEAST, r[size] / 2, o[size] / 2);
    const [min, max] = [o[at] - r[size] + least, o[at] + o[size] - least];
    const lined = [o[at], o[at] + o[size] - r[size], Math.round(o[at] + (o[size] - r[size]) / 2)];
    const clear = others.flatMap((p) => [p[at] - r[size], p[at] + p[size]]);
    return [
      [Math.max(min, Math.min(max, r[at])), false],
      ...lined.map((v): [number, boolean] => [v, true]),
      ...clear.filter((v) => v >= min && v <= max).map((v): [number, boolean] => [v, false]),
    ];
  };
  for (const o of others) {
    for (const x of [o.x - r.w, o.x + o.w]) for (const [y, isAligned] of along("y", "h", o)) consider(x, y, isAligned);
    for (const y of [o.y - r.h, o.y + o.h]) for (const [x, isAligned] of along("x", "w", o)) consider(x, y, isAligned);
  }
  return { ...r, x: Math.round(best.x), y: Math.round(best.y) };
}

const put = (m: Monitor, to: Rect): Monitor => {
  const [dx, dy] = [to.x - m.frame.x, to.y - m.frame.y];
  return { ...m, frame: shift(m.frame, dx, dy), visible: shift(m.visible, dx, dy) };
};

/** All monitors after one was dropped at `to`. If it held the others together, they close the gap first. */
export function drop(monitors: Monitor[], key: string, to: Rect): Monitor[] {
  const others = monitors.filter((m) => m.key !== key);
  if (!others.length) return monitors;
  const settle = (rest: Monitor[]) => {
    const landed = dock(
      to,
      rest.map((m) => m.frame),
    );
    return monitors.map((m) => (m.key === key ? put(m, landed) : rest.find((o) => o.key === m.key)!));
  };
  const simple = settle(others);
  if (isJoined(simple.map((m) => m.frame))) return simple;

  const placed = others.slice(0, 1);
  const left = others.slice(1);
  while (left.length) {
    const next = left.map((m) => put(m, dockUnlessBeside(m.frame, placed)));
    const way = next.map((m, i) => Math.hypot(m.frame.x - left[i]!.frame.x, m.frame.y - left[i]!.frame.y));
    const nearest = way.indexOf(Math.min(...way));
    placed.push(next[nearest]!);
    left.splice(nearest, 1);
  }
  return settle(placed);
}

const dockUnlessBeside = (r: Rect, placed: Monitor[]) => {
  const rects = placed.map((m) => m.frame);
  return rects.some((o) => isBeside(r, o)) && !rects.some((o) => overlaps(r, o)) ? r : dock(r, rects);
};

const STEP = 60;
/** One press of an arrow key: along its neighbor, or to the other side when it can't go further. */
export function nudge(monitors: Monitor[], key: string, [dx, dy]: [number, number]): Monitor[] {
  const at = (list: Monitor[]) => list.find((m) => m.key === key)!.frame;
  const from = at(monitors);
  const isAhead = (list: Monitor[]) => (at(list).x - from.x) * dx + (at(list).y - from.y) * dy > 0;
  for (const by of [STEP, STEP * 3]) {
    const next = drop(monitors, key, shift(from, dx * by, dy * by));
    if (isAhead(next)) return next;
  }
  const others = monitors.filter((m) => m.key !== key).map((m) => m.frame);
  const beyond = others
    .map((o) =>
      dx ? { ...from, x: dx > 0 ? o.x + o.w : o.x - from.w } : { ...from, y: dy > 0 ? o.y + o.h : o.y - from.h },
    )
    .map((r) => drop(monitors, key, r))
    .filter(isAhead);
  return beyond[0] ?? monitors;
}

/** The one with the menu bar. macOS keeps it at 0, 0. */
export const mainOf = (monitors: Monitor[]) => (monitors.find((m) => !m.frame.x && !m.frame.y) ?? monitors[0])?.key;
