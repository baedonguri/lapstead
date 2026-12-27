import { expect, test } from "vitest";
import { drop, nudge } from "./arrange";
import type { Monitor } from "./geometry";
import { assign, splits } from "./splits";

const r = (x: number, y: number, w: number, h: number) => ({ x, y, w, h });
const m = (key: string, x: number, y: number, w = 1000, h = 800): Monitor => ({
  key,
  name: key,
  frame: r(x, y, w, h),
  visible: r(x, y + 30, w, h - 30),
});
const places = (list: Monitor[]) => list.map((m) => [m.frame.x, m.frame.y]);

test("a dropped display lands right beside another one, lined up when close", () => {
  const two = [m("a", 0, 0), m("b", 1000, 0)];
  expect(places(drop(two, "b", r(1400, 60, 1000, 800)))).toEqual([
    [0, 0],
    [1000, 0],
  ]);
  expect(places(drop(two, "b", r(30, -900, 1000, 800)))[1]).toEqual([0, -800]);
  expect(places(drop(two, "b", r(-1200, 300, 1000, 800)))[1]).toEqual([-1000, 300]);
  // Dropped on top of the other one, it goes to the nearest side.
  expect(places(drop(two, "b", r(-600, 0, 1000, 800)))[1]).toEqual([-1000, 0]);
});

test("the usable area moves along", () => {
  expect(drop([m("a", 0, 0), m("b", 1000, 0)], "b", r(0, -800, 1000, 800))[1]!.visible).toEqual(r(0, -770, 1000, 770));
});

test("the others close the gap when the display between them is taken out", () => {
  const three = [m("a", 0, 0), m("b", 1000, 0), m("c", 2000, 0)];
  expect(places(drop(three, "b", r(500, -820, 1000, 800)))).toEqual(
    [
      [0, 0],
      [500, -800],
      [2000, 0],
    ].map((p, i) => (i === 2 ? [1000, 0] : p)),
  );
  expect(places(drop(three, "b", r(1010, 10, 1000, 800)))).toEqual(places(three));
});

test("every drop leaves an arrangement macOS can use", () => {
  const three = [m("a", 0, 0, 1512, 982), m("b", 1512, -399, 3200, 1800), m("c", 4712, -967, 2560, 2880)];
  for (const key of ["a", "b", "c"]) {
    for (let x = -4000; x < 8000; x += 700) {
      for (let y = -4000; y < 4000; y += 700) {
        const { w, h } = three.find((o) => o.key === key)!.frame;
        const out = drop(three, key, r(x, y, w, h)).map((o) => o.frame);
        const shared = (a: (typeof out)[0], b: (typeof out)[0]) => [
          Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x),
          Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y),
        ];
        const pairs = [
          [0, 1],
          [0, 2],
          [1, 2],
        ].map(([i, j]) => shared(out[i!]!, out[j!]!));
        expect(pairs.some(([w, h]) => w! > 0 && h! > 0)).toBe(false);
        // Three displays are joined when at least two pairs touch.
        const touching = pairs.filter(([w, h]) => (w === 0 && h! > 0) || (h === 0 && w! > 0));
        expect(touching.length).toBeGreaterThanOrEqual(2);
      }
    }
  }
});

test("arrow keys slide a display along and then around the other one", () => {
  const two = [m("a", 0, 0), m("b", 1000, 0)];
  expect(places(nudge(two, "b", [0, 1]))[1]![1]).toBeGreaterThan(0);
  expect(places(nudge(two, "b", [-1, 0]))[1]![0]).toBeLessThan(1000);
});

test("splits cover the display once and give every window a part", () => {
  const on = m("a", 0, 0);
  for (let n = 2; n <= 7; n++) {
    const windows = Array.from({ length: n }, (_, i) => r(i * 50, i * 30, 300, 200));
    for (const split of splits(n)) {
      expect(split.parts.reduce((sum, p) => sum + p.w * p.h, 0)).toBeCloseTo(1);
      const to = assign(split, windows, on);
      expect(new Set(to.map((p) => `${p.x},${p.y}`)).size).toBe(n);
    }
  }
  expect(splits(1)).toEqual([]);
});

test("a window goes to the part it is closest to", () => {
  const columns = splits(2)[0]!;
  expect(assign(columns, [r(700, 100, 200, 200), r(10, 100, 200, 200)], m("a", 0, 0)).map((p) => p.x)).toEqual([
    500, 0,
  ]);
});
