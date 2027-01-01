// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { Desk, Request } from "../bridge";
import { fakeDesk } from "../bridge/fake";
import { Peek } from "./Peek";

beforeEach(() => {
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      disconnect() {}
    },
  );
  // jsdom has no pointer capture and no layout: every element is 1000 pixels wide.
  HTMLElement.prototype.setPointerCapture = () => {};
  HTMLElement.prototype.scrollIntoView = () => {};
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 0, 1000, 500));
  localStorage.clear();
  localStorage.setItem("language", "en");
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

type Move = Extract<Request, { type: "moveOpen" }>;

async function open(params = "") {
  const desk = fakeDesk(new URLSearchParams(params));
  const moves: Move[] = [];
  let letGo = () => {};
  const ask: Desk["ask"] = (request) => {
    if (request.type === "moveOpen") moves.push(request);
    return desk.ask(request);
  };
  const onLetGo = (listener: () => void) => ((letGo = listener), () => {});
  render(<Peek desk={{ ...desk, ask, onLetGo }} />);
  await act(async () => {});
  return { desk, moves, letGo: () => act(async () => letGo()) };
}

const face = () => screen.getByRole("button", { name: /^Zed/ });
const pointer = (type: "pointerDown" | "pointerMove" | "pointerUp", x: number, y: number, more = {}) =>
  act(async () => void fireEvent[type](face(), { pointerId: 1, buttons: 1, clientX: x, clientY: y, ...more }));

test("the real window follows the drag, and nothing is saved", async () => {
  const { desk, moves } = await open();
  const saved = async () =>
    (await desk.ask({ type: "getState" })).state.layouts.flatMap((l) => l.pins.map((pin) => pin.rect));
  const before = await saved();
  await pointer("pointerDown", 500, 200);
  await pointer("pointerMove", 520, 210);
  await pointer("pointerMove", 540, 220);
  await pointer("pointerUp", 540, 220);
  expect(moves.map((m) => m.goesOn)).toEqual([true, true, false]);
  expect(new Set(moves.map((m) => m.window)).size).toBe(1);
  expect(moves[1]!.rect.x).toBeGreaterThan(moves[0]!.rect.x);
  expect(await saved()).toEqual(before);
});

test("letting go of the keys leaves the window where it is dragged to", async () => {
  const { moves, letGo } = await open();
  await pointer("pointerDown", 500, 200);
  await pointer("pointerMove", 540, 220);
  await letGo();
  await pointer("pointerMove", 700, 220);
  await pointer("pointerUp", 700, 220);
  expect(moves.map((m) => m.goesOn)).toEqual([true, false]);
  await letGo();
  expect(moves).toHaveLength(2);
});

test("Option belongs to the shortcut, so it doesn't turn snapping off", async () => {
  const { moves } = await open();
  await pointer("pointerDown", 500, 200);
  await pointer("pointerMove", 2, 200, { altKey: true });
  expect(document.querySelector(".overlay.zone")).toBeTruthy();
  await pointer("pointerUp", 2, 200, { altKey: true });
  expect(moves.at(-1)!.rect.w).not.toBe(moves[0]!.rect.w);
});

test("there is nothing to press but the windows", async () => {
  await open();
  const names = screen.getAllByRole<HTMLButtonElement>("button").filter((b) => !b.disabled);
  expect(names.length).toBeGreaterThan(2);
  expect(names.every((b) => b.classList.contains("face"))).toBe(true);
});

test("without access it says what is missing", async () => {
  await open("no-access");
  expect(document.body.textContent).toContain("Accessibility");
  expect(document.querySelector(".window")).toBeNull();
});

const choices = () => screen.getAllByRole<HTMLButtonElement>("button").map((b) => b.title);
const picked = () => screen.getByRole("button", { pressed: true }).title;

test("the workspaces for these displays show while the other shortcut is held, and a click picks one", async () => {
  await open("more-at-home&switching");
  expect(choices()).toEqual(["Home", "Meeting", "Review"]);
  expect(picked()).toBe("Meeting");
  expect(screen.getByRole("button", { name: /Home/ }).textContent).toContain("In use");
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: /Review/ })));
  expect(picked()).toBe("Review");
  expect(document.body.textContent).toContain("Esc to cancel");
});

test("Esc is not named when it doesn't work with the keys of the shortcut", async () => {
  await open("more-at-home&switching&no-esc");
  expect(document.body.textContent).not.toContain("Esc");
});

test("with a single workspace it says what it takes to change", async () => {
  await open("switching");
  expect(choices()).toEqual(["Home"]);
  expect(document.body.textContent).toContain("another workspace");
});
