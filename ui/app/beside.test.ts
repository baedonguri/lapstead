import { expect, test } from "vitest";
import { placeBeside } from "../design";

const [size, stage] = [
  { w: 280, h: 420 },
  { w: 960, h: 680 },
];

test("the box stands next to its window while nothing is in the way", () => {
  const own = { x: 40, y: 130, w: 260, h: 300 };
  expect(placeBeside(size, stage, own, [])).toMatchObject({ x: 314, y: 70 });
  expect(placeBeside(size, stage, { ...own, x: 660 }, [])).toMatchObject({ x: 366, y: 70 });
});

test("it leaves a neighbour free when there is another place, and stays within the stage", () => {
  const own = { x: 340, y: 130, w: 260, h: 300 };
  const right = { x: 610, y: 130, w: 260, h: 300 };
  expect(placeBeside(size, stage, own, [right]).x).toBe(46);
  const full = placeBeside(size, stage, { x: 24, y: 24, w: 900, h: 400 }, []);
  expect(full.x).toBeGreaterThanOrEqual(0);
  expect(full.x + size.w).toBeLessThanOrEqual(stage.w);
  expect(full.y + size.h).toBeLessThanOrEqual(stage.h);
});

test("its own window stays in sight, even if that covers others", () => {
  const own = { x: 24, y: 130, w: 260, h: 300 };
  const others = [300, 560].map((x) => ({ x, y: 130, w: 250, h: 300 }));
  expect(placeBeside(size, stage, own, others).x).toBeGreaterThanOrEqual(own.x + own.w);
});

test("it stays where it is while its window can be seen", () => {
  const now = { x: 600, y: 200 };
  expect(placeBeside(size, stage, { x: 40, y: 130, w: 300, h: 300 }, [], now)).toMatchObject(now);
  expect(placeBeside(size, stage, { x: 600, y: 130, w: 300, h: 500 }, [], now)).not.toMatchObject(now);
});

test("it gets longer in place when there is more in it, and scrolls where there is no more room", () => {
  const own = { x: 40, y: 130, w: 300, h: 300 };
  const now = { x: 600, y: 200 };
  expect(placeBeside({ w: 280, h: 600 }, stage, own, [], now)).toEqual({ ...now, h: 466 });
});
