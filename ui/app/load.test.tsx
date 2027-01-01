// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { ComponentProps } from "react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type * as Design from "../design";
import { fakeDesk } from "../bridge/fake";
import { App } from "./App";

/** How often the parts that there are many of were drawn. */
const drawn = vi.hoisted(() => ({ rows: 0, windows: 0 }));
vi.mock("../design", async (original) => {
  const design = await original<typeof Design>();
  return {
    ...design,
    WindowRow: (props: ComponentProps<typeof Design.WindowRow>) => (drawn.rows++, (<design.WindowRow {...props} />)),
    MapWindow: (props: ComponentProps<typeof Design.MapWindow>) => (drawn.windows++, (<design.MapWindow {...props} />)),
  };
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  // jsdom has no pointer capture.
  HTMLElement.prototype.setPointerCapture = () => {};
  localStorage.clear();
  localStorage.setItem("language", "en");
  localStorage.setItem("welcome", "done");
  localStorage.setItem("panel", "open");
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const start = async () => {
  const desk = fakeDesk(new URLSearchParams("many"));
  const ask = vi.spyOn(desk, "ask");
  render(<App desk={desk} />);
  await act(async () => {});
  const sent = (type: string) => ask.mock.calls.filter(([request]) => request.type === type);
  return { sent };
};
const zed = () => screen.getByRole("button", { name: "Zed, lapstead" });
const press = (key: string, more = {}) => act(async () => void fireEvent.keyDown(zed(), { key, ...more }));
const wait = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
/** What is drawn while `what` happens. */
const during = (what: () => void) => {
  Object.assign(drawn, { rows: 0, windows: 0 });
  what();
  return { ...drawn };
};

test("a held arrow key moves the window on screen at once and is sent twice, not every time", async () => {
  const { sent } = await start();
  const box = () => zed().closest<HTMLElement>(".window")!.style.top;
  const before = box();
  for (let i = 0; i < 5; i++) {
    fireEvent.keyDown(zed(), { key: "ArrowDown" });
    await wait(90);
  }
  expect(box()).not.toBe(before);
  expect(sent("setPinRects")).toHaveLength(1);
  await wait(400);
  expect(sent("setPinRects")).toHaveLength(2);
  // Every press counts, not only the last one.
  const [{ rects }] = sent("setPinRects")[1] as unknown as [{ rects: [string, { y: number }][] }];
  expect(rects[0]![1].y).toBe(330 + 5 * 20);
});

test("what comes after the arrow keys is also sent after them", async () => {
  const { sent } = await start();
  await press("ArrowDown");
  await press("ArrowDown");
  fireEvent.keyDown(document.body, { key: "Meta" });
  expect(sent("setPinRects")).toHaveLength(2);
  await press("z", { metaKey: true });
  expect(sent("undo")).toHaveLength(1);
  await wait(1000);
  expect(sent("setPinRects")).toHaveLength(2);
});

test("a window that was just moved with the keys can be taken off the map", async () => {
  localStorage.setItem("unpinned", "on");
  const { sent } = await start();
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Save position of Zed" })));
  await press("ArrowDown");
  expect(sent("pinAt")).toHaveLength(1);
  await press("Delete");
  expect(sent("unpin")).toHaveLength(2);
});

test("dragging a window draws that window alone", async () => {
  await start();
  const el = zed().closest(".window")!;
  const move = (x: number) => fireEvent.pointerMove(el, { pointerId: 1, buttons: 1, clientX: x, clientY: x });
  fireEvent.pointerDown(el, { pointerId: 1, button: 0, buttons: 1, clientX: 0, clientY: 0 });
  move(10);
  expect(
    during(() => {
      for (let i = 1; i <= 10; i++) move(10 + i);
    }),
  ).toEqual({ rows: 0, windows: 10 });
});

test("pointing at a window draws it and its row", async () => {
  await start();
  expect(during(() => fireEvent.pointerEnter(zed().closest(".window")!))).toEqual({ rows: 1, windows: 1 });
});
