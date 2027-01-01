import type { Rect } from "../bridge";
import type { Scene } from "../design";
import { bounds, monitorOf, spread, type Monitor } from "./geometry";
import { isExternal } from "./setups";

/** How high a monitor stands above the desk, and the space between displays, as shares of the width of them all. */
const STAND = 0.046;
const GAP = 0.028;

/** Even a little is enough: side by side on the desk they would cover each other. */
const overlaps = (a: Rect, b: Rect) => Math.min(a.x + a.w, b.x + b.w) > Math.max(a.x, b.x);

/**
 * The displays as they stand on a desk, whose top is at y = 0. macOS only knows where they touch, so a laptop
 * next to a tall monitor would hang in the air. Here everything comes down until it stands on something.
 */
export function sceneOf(monitors: Monitor[], pins: { bundleId: string; rect: Rect; fullScreen?: boolean }[]): Scene {
  const wide = bounds(monitors.map((m) => m.frame)).w;
  const [stand, gap] = [wide * STAND, wide * GAP];
  const drawn = spread(monitors, gap);
  const placed: { key: string; from: Rect; rect: Rect; laptop: boolean }[] = [];
  for (const m of [...drawn].sort((a, b) => b.frame.y + b.frame.h - (a.frame.y + a.frame.h))) {
    const below = placed.filter((o) => o.from.y >= m.frame.y + m.frame.h && overlaps(o.rect, m.frame));
    const laptop = !isExternal(m);
    const foot = Math.min(laptop ? 0 : -stand, ...below.map((o) => o.rect.y - gap));
    placed.push({ key: m.key, from: m.frame, rect: { ...m.frame, y: foot - m.frame.h }, laptop });
  }
  const windows = pins.flatMap(({ bundleId, rect, fullScreen = false }) => {
    const on = monitorOf(rect, monitors);
    const to = placed.find((d) => d.key === on?.key);
    if (!on || !to) return [];
    return [
      {
        app: bundleId,
        rect: { ...rect, x: rect.x - on.frame.x + to.rect.x, y: rect.y - on.frame.y + to.rect.y },
        on: to.rect,
        full: fullScreen,
      },
    ];
  });
  const around = bounds(placed.map((d) => d.rect));
  return { area: { ...around, h: -around.y }, displays: placed.map(({ rect, laptop }) => ({ rect, laptop })), windows };
}
