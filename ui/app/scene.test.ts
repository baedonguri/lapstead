import { expect, test } from "vitest";
import type { Rect } from "../bridge";
import { sceneOf } from "./scene";
import { inOrder } from "./setups";

const r = (x: number, y: number, w: number, h: number): Rect => ({ x, y, w, h });
const monitor = (key: string, frame: Rect) => ({ key, name: key, frame, visible: frame });
const LAPTOP = monitor("builtin", r(0, 0, 1512, 982));
const bottom = (rect: Rect) => rect.y + rect.h;
const standing = (...monitors: ReturnType<typeof monitor>[]) => {
  const { displays } = sceneOf(monitors, []);
  const laptop = displays.find((d) => d.laptop)!.rect;
  return { laptop, others: displays.filter((d) => !d.laptop).map((d) => d.rect) };
};

test("a laptop stands on the desk, however high macOS has it next to a tall monitor", () => {
  const { laptop, others } = standing(LAPTOP, monitor("tall", r(1512, -900, 2560, 2880)));
  expect(bottom(laptop)).toBe(0);
  expect(bottom(others[0]!)).toBeLessThan(0);
  expect(others[0]!.x).toBeGreaterThan(laptop.x + laptop.w);
});

test("monitors next to each other stand equally high", () => {
  const { others } = standing(LAPTOP, monitor("a", r(1512, -400, 2560, 1440)), monitor("b", r(4072, -900, 1920, 1080)));
  expect(bottom(others[0]!)).toBe(bottom(others[1]!));
});

test("a monitor above the laptop stays above it", () => {
  const { laptop, others } = standing(LAPTOP, monitor("up", r(-500, -1440, 2560, 1440)));
  expect(bottom(laptop)).toBe(0);
  expect(bottom(others[0]!)).toBeLessThan(laptop.y);
});

test("a monitor only a little above the laptop stays above it too, so neither covers the other", () => {
  const { laptop, others } = standing(LAPTOP, monitor("up", r(1300, -1440, 2560, 1440)));
  expect(bottom(others[0]!)).toBeLessThan(laptop.y);
});

test("windows keep their place on their display", () => {
  const up = monitor("up", r(-500, -1440, 2560, 1440));
  const { displays, windows } = sceneOf([LAPTOP, up], [{ bundleId: "zed", rect: r(-400, -1400, 800, 600) }]);
  const on = displays.find((d) => !d.laptop)!.rect;
  expect(windows).toEqual([{ app: "zed", on, rect: r(on.x + 100, on.y + 40, 800, 600), full: false }]);
});

test("the area holds every display and reaches down to the desk", () => {
  const { area, displays } = sceneOf([monitor("only", r(0, 0, 2560, 1440))], []);
  expect(bottom(area)).toBe(0);
  expect(area.y).toBe(displays[0]!.rect.y);
  expect(area.w).toBe(2560);
});

test("the small pictures draw a window in full screen last, so it covers the others", () => {
  const pin = (id: string, fullScreen: boolean) => ({ id, fullScreen });
  expect(inOrder([pin("film", true), pin("zed", false), pin("mail", false)]).map((p) => p.id)).toEqual([
    "zed",
    "mail",
    "film",
  ]);
});
