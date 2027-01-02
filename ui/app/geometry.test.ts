import { expect, test } from "vitest";
import { bounds, drag, monitorOf, scaleOf, spread, spreadToFit, type Monitor } from "./geometry";
import { layoutItems, toMap, toReal } from "./items";
import { tileAt, tileOf, TILES, tileRect, withRatio } from "./tiles";
import { snap } from "./snap";

const r = (x: number, y: number, w: number, h: number) => ({ x, y, w, h });
const m = (key: string, x: number, y: number, w: number, h: number): Monitor => ({
  key,
  name: key,
  frame: r(x, y, w, h),
  visible: r(x, y + 30, w, h - 30),
});
const laptop = m("laptop", 0, 0, 1512, 982);
const wide = m("wide", 1512, -400, 2560, 1440);
const above = m("above", 0, -1440, 1512, 1440);

test("bounds covers monitors at negative positions", () => {
  expect(bounds([r(0, 0, 1512, 982), r(-1158, -2160, 3840, 2160)])).toEqual(r(-1158, -2160, 3840, 3142));
});

test("dragging an edge keeps the opposite edge still", () => {
  const w = r(-100, 50, 400, 300);
  expect(drag(w, 30, 20)).toEqual(r(-70, 70, 400, 300));
  expect(drag(w, 30, 20, "sw")).toEqual(r(-70, 50, 370, 320));
  expect(drag(w, 9999, 9999, "w").x).toBe(300 - 160);
  expect(drag(w, 0, 9999, "n")).toEqual(r(-100, 230, 400, 120));
});

test("touching monitors are drawn apart and rects survive the round trip", () => {
  const real = [laptop, wide, above];
  const drawn = spread(real, 100);
  expect(drawn.map((d) => [d.dx, d.dy])).toEqual([
    [0, 100],
    [100, 0],
    [0, 0],
  ]);
  for (const w of [r(100, 100, 600, 400), r(1600, -300, 900, 900), r(200, -1300, 500, 500)]) {
    expect(toReal(toMap(w, real, drawn), drawn)).toEqual(w);
  }
});

test("a monitor below another always has room for its name", () => {
  for (const box of [
    { w: 620, h: 560 },
    { w: 1400, h: 300 },
  ]) {
    const [low, high] = spreadToFit([laptop, above], box, 44);
    const scale = scaleOf(bounds([low!.frame, high!.frame]), box);
    expect((low!.frame.y - high!.frame.y - high!.frame.h) * scale).toBeCloseTo(44, 0);
  }
});

test("a window belongs to the monitor under its center, or the closest", () => {
  expect(monitorOf(r(1400, 0, 600, 400), [laptop, wide])?.key).toBe("wide");
  expect(monitorOf(r(-900, 0, 200, 200), [laptop, wide])?.key).toBe("laptop");
});

test("tiles stay below the menu bar and thirds meet without a gap", () => {
  const thirds = TILES[1]!.slice(0, 3).map((t) => tileRect(t, laptop));
  expect(thirds[0]).toEqual(r(0, 30, 504, 952));
  expect(thirds[0]!.x + thirds[0]!.w).toBe(thirds[1]!.x);
  expect(thirds[2]!.x + thirds[2]!.w).toBe(1512);
  expect(tileOf(thirds[1]!, laptop)?.name).toBe("middleThird");
});

test("a ratio keeps the width unless it would not fit", () => {
  expect(withRatio(r(0, 30, 800, 100), 16 / 9, laptop)).toEqual(r(0, 30, 800, 450));
  const tall = withRatio(r(0, 30, 1512, 952), 9 / 16, laptop);
  expect([tall.h, tall.w]).toEqual([952, 536]);
});

test("the edges of a monitor stand for tiles", () => {
  expect(tileAt(5, 500, laptop, 20)?.name).toBe("leftHalf");
  expect(tileAt(1500, 20, laptop, 20)?.name).toBe("topRight");
  expect(tileAt(700, 5, laptop, 20)?.name).toBe("fill");
  expect(tileAt(700, 500, laptop, 20)).toBeUndefined();
});

test("edges snap to halves and to other windows, moving or resizing", () => {
  expect(snap(r(748, 100, 300, 300), undefined, [laptop], [], 12)).toEqual({
    rect: r(756, 100, 300, 300),
    guides: [{ axis: "x", at: 756 }],
  });
  expect(snap(r(100, 200, 390, 300), "e", [laptop], [r(500, 0, 50, 50)], 12).rect.w).toBe(400);
  expect(snap(r(110, 200, 400, 300), "w", [laptop], [r(50, 40, 55, 50)], 12).rect).toEqual(r(105, 200, 405, 300));
});

test("a moved window is shown where it is, with its home next to it", () => {
  const w = { id: 7, bundleId: "a", app: "A", title: "", rect: r(300, 300, 200, 200), fullScreen: false };
  const pin = { id: "f", bundleId: "a", app: "A", title: "", rect: r(0, 30, 400, 400), fullScreen: false };
  const view = {
    id: "p",
    name: "P",
    icon: null,
    openApps: false,
    isDefault: false,
    saved: true,
    borrowedFrom: null,
    fitting: null,
    connected: true,
    displaysMoved: false,
    sound: null,
    muted: false,
    silent: false,
    wallpapers: {},
    oneWayWallpapers: [],
    surroundingsDiffer: false,
    shared: null,
    monitors: [laptop],
    open: [],
    pins: [
      { ...pin, now: w, guessed: false, status: "moved" as const },
      { ...pin, id: "g", now: null, guessed: false, status: "notRunning" as const },
    ],
  };
  const [a, b] = layoutItems(view, spread([laptop], 0));
  expect([a!.key, a!.rect, a!.home]).toEqual(["w7", w.rect, pin.rect]);
  expect([b!.away, b!.rect, b!.home]).toEqual([true, pin.rect, undefined]);
});
