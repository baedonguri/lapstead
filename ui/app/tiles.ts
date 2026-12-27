import type { Rect } from "../bridge";
import type { TileName } from "./strings";
import { keepInside, near, type Monitor } from "./geometry";

/** `part` is a share of the monitor's usable area, 0 to 1. */
export type Tile = { name: TileName; part: Rect };

const tile = (name: TileName, x: number, y: number, w: number, h: number): Tile => ({ name, part: { x, y, w, h } });
const third = 1 / 3;

/** The common ones, then the others. Shown in rows of three. */
export const TILES: Tile[][] = [
  [
    tile("fill", 0, 0, 1, 1),
    tile("leftHalf", 0, 0, 0.5, 1),
    tile("rightHalf", 0.5, 0, 0.5, 1),
    tile("center", 0.15, 0.1, 0.7, 0.8),
    tile("topHalf", 0, 0, 1, 0.5),
    tile("bottomHalf", 0, 0.5, 1, 0.5),
  ],
  [
    tile("leftThird", 0, 0, third, 1),
    tile("middleThird", third, 0, third, 1),
    tile("rightThird", 2 * third, 0, third, 1),
    tile("leftTwoThirds", 0, 0, 2 * third, 1),
    tile("rightTwoThirds", third, 0, 2 * third, 1),
    tile("topLeft", 0, 0, 0.5, 0.5),
    tile("topRight", 0.5, 0, 0.5, 0.5),
    tile("bottomLeft", 0, 0.5, 0.5, 0.5),
    tile("bottomRight", 0.5, 0.5, 0.5, 0.5),
  ],
];
const all = TILES.flat();

export const RATIOS = [
  ["16:9", 16 / 9],
  ["4:3", 4 / 3],
  ["1:1", 1],
  ["9:16", 9 / 16],
] as const;

/** Edges are rounded, not sizes, so neighbors meet without a gap. */
export function tileRect({ part }: Pick<Tile, "part">, { visible: v }: Monitor): Rect {
  const [x0, y0] = [Math.round(v.x + v.w * part.x), Math.round(v.y + v.h * part.y)];
  return {
    x: x0,
    y: y0,
    w: Math.round(v.x + v.w * (part.x + part.w)) - x0,
    h: Math.round(v.y + v.h * (part.y + part.h)) - y0,
  };
}

export const tileOf = (r: Rect, m: Monitor) => all.find((t) => near(tileRect(t, m), r));

/** Keeps the width and changes the height, unless that would not fit. */
export function withRatio(r: Rect, ratio: number, { visible: v }: Monitor): Rect {
  const w = Math.min(r.w, v.w, v.h * ratio);
  return keepInside({ x: r.x, y: r.y, w: Math.round(w), h: Math.round(w / ratio) }, v);
}

/** The tile for a pointer at the edge of a monitor. `reach` is how close counts, in points. */
export function tileAt(x: number, y: number, { frame: f }: Monitor, reach: number): Tile | undefined {
  const [top, low] = [y < f.y + f.h / 4, y > f.y + (f.h * 3) / 4];
  const name: TileName | undefined =
    x < f.x + reach
      ? top
        ? "topLeft"
        : low
          ? "bottomLeft"
          : "leftHalf"
      : x > f.x + f.w - reach
        ? top
          ? "topRight"
          : low
            ? "bottomRight"
            : "rightHalf"
        : y < f.y + reach
          ? "fill"
          : y > f.y + f.h - reach
            ? "bottomHalf"
            : undefined;
  return all.find((t) => t.name === name);
}
