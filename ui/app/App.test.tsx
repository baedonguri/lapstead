// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fakeDesk } from "../bridge/fake";
import type { Desk } from "../bridge";
import { App } from "./App";

beforeEach(() => {
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  localStorage.clear();
  localStorage.setItem("language", "en");
  localStorage.setItem("welcome", "done");
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const start = async (options = "") => {
  render(<App desk={fakeDesk(new URLSearchParams(options))} />);
  await act(async () => {});
};
const click = (name: string | RegExp) =>
  act(async () => void fireEvent.click(screen.getAllByRole("button", { name })[0]!));
const view = (name: string) => {
  const tab = screen.getByRole("tab", { name: new RegExp(`^${name}`) });
  return act(async () => void fireEvent.mouseDown(tab, { button: 0 }));
};
const status = () => document.querySelector(".status")?.textContent;
const primaries = () => [...document.querySelectorAll("main .rt-variant-solid")];

/** The rules in docs/screen-rules.md. */
const check = () => {
  expect(primaries().length).toBeLessThanOrEqual(1);
  for (const button of primaries()) expect(button.closest("header, .start")).toBeTruthy();
  expect(document.querySelector(".status")!.closest(".stage")).toBeTruthy();
  expect([...document.querySelector("main")!.children].filter((e) => !e.matches("header, .banner, .stage"))).toEqual(
    [],
  );
};

test("the next step is always the one primary button in the header", async () => {
  await start("empty");
  check();
  expect(primaries()[0]!.textContent).toBe("Save 5 windows");
  await click(/^New workspace/);
  fireEvent.change(screen.getByLabelText("Name"), { target: { value: "Desk" } });
  await click("Save");
  check();
  expect(primaries()[0]!.textContent).toBe("Add 2 displays");
  await click("Add 2 displays");
  check();
  expect(primaries()[0]!.textContent).toBe("Save 5 windows");
  await click("Save 5 windows");
  check();
  expect(primaries()[0]!.textContent).toBe("Nothing to restore");
  await view("Arrange displays");
  check();
  await view("Position windows");
  await click(/^BenQ/);
  check();
  await click(/^Chrome/);
  check();
});

test("displays without a workspace can take the positions of a saved one, and undo gives them back", async () => {
  await start("new-displays");
  check();
  expect(primaries()[0]!.textContent).toBe("Arrange like Home");
  expect(screen.getByRole("button", { name: "Save 5 windows" })).toBeTruthy();
  await click("Arrange like Home");
  check();
  expect(primaries()[0]!.textContent).toBe("Nothing to restore");
  expect(screen.queryByRole("button", { name: "Arrange like Home" })).toBeNull();
  await click(/Undo/);
  expect(primaries()[0]!.textContent).toBe("Arrange like Home");
});

test("what the screen shows by itself gets no message", async () => {
  await start();
  const before = status();
  const notion = () => screen.getByRole("switch", { name: "Save position of Notion" });
  const flip = () => act(async () => void fireEvent.click(notion()));
  await flip();
  expect(status()).toBe(before);
  await flip();
  expect(status()).toBe(before);
  await click(/Undo/);
  expect(notion().getAttribute("aria-checked")).toBe("false");
});

test("deleting a workspace asks first, and starts on the answer that keeps it", async () => {
  await start();
  const ask = async () => {
    await click("Delete Office");
    return screen.getByRole("alertdialog", { name: "Delete workspace Office?" });
  };
  expect((await ask()).textContent).toMatch(/saved window position/);
  expect(document.activeElement?.textContent).toBe("Cancel");
  await click("Cancel");
  expect(screen.queryByRole("alertdialog")).toBeNull();
  await ask();
  await act(async () => void fireEvent.keyDown(document.activeElement!, { key: "Escape" }));
  expect(screen.queryByRole("alertdialog")).toBeNull();
  await ask();
  await click("Delete");
  expect(screen.queryByRole("button", { name: "Delete Office" })).toBeNull();
  expect(status()).toContain("Workspace Office deleted.");
});

test("a dropped display is saved at once, a burst of arrow keys once", async () => {
  const desk = fakeDesk(new URLSearchParams());
  const ask = vi.spyOn(desk, "ask");
  const arranged = () => ask.mock.calls.filter(([request]) => request.type === "arrange").length;
  render(<App desk={desk} />);
  await act(async () => {});
  await view("Arrange displays");
  const display = () => document.querySelector('.display[data-display="builtin"]')!;
  fireEvent.keyDown(display(), { key: "ArrowUp" });
  fireEvent.keyDown(display(), { key: "ArrowUp" });
  expect(arranged()).toBe(0);
  await view("Position windows");
  expect(arranged()).toBe(1);
});

test("saved windows are on top, display by display, and a switch moves a window between the two groups", async () => {
  await start();
  const flip = (app: string) =>
    act(async () => void fireEvent.click(screen.getByRole("switch", { name: `Save position of ${app}` })));
  const names = () =>
    [...document.querySelectorAll(".rows > *")].map((r) => r.querySelector(".lines > :first-child, h2")!.textContent);
  const before = names();
  expect(before).toEqual(["Position saved", "Chrome", "Zed", "Discord", "iTerm2", "Notion", "Not saved", "Figma"]);
  await flip("Zed");
  expect(names()).toEqual(["Position saved", "Chrome", "Discord", "iTerm2", "Notion", "Not saved", "Figma", "Zed"]);
  await flip("Zed");
  expect(names()).toEqual(before);
});

const panel = () => document.querySelector(".panel.right")!.textContent!;
const place = () => document.querySelector(".details .setting")!.textContent;

test("choosing a place for a window that had none saves it", async () => {
  await start();
  await click(/^Figma/);
  await click("Left half");
  expect(screen.getByRole("switch", { name: "Save position of Figma" }).getAttribute("aria-checked")).toBe("true");
  expect(place()).toContain("Left half, BenQ");
  await click("Built-in");
  expect(place()).toContain("Left half, Built-in");
  // Two choices, two steps back: the first one saved the window and moved it at once.
  await click(/Undo/);
  await click(/Undo/);
  expect(screen.getByRole("switch", { name: "Save position of Figma" }).getAttribute("aria-checked")).toBe("false");
});

test("pointing at a position shows on the map where the window would go, and saves nothing", async () => {
  await start();
  const zones = () => document.querySelectorAll(".overlay.zone").length;
  await click(/^Chrome ?Left/);
  const tile = () => screen.getByRole("button", { name: "Right half" });
  await act(async () => void fireEvent.pointerEnter(tile()));
  expect([zones(), tile().getAttribute("aria-pressed")]).toEqual([1, "false"]);
  await act(async () => void fireEvent.pointerLeave(tile()));
  expect(zones()).toBe(0);
  // The buttons can go away under the pointer, which then never leaves them.
  await act(async () => void fireEvent.pointerEnter(tile()));
  await act(async () => void fireEvent.keyDown(window, { key: "Escape" }));
  expect(zones()).toBe(0);
});

test("the right panel shows the details of what was clicked, and the list when nothing is", async () => {
  await start();
  const isList = () => screen.queryAllByRole("switch").length > 2;
  expect(isList()).toBe(true);
  await click(/^Chrome ?Left/);
  expect([isList(), panel().includes("Dashboard")]).toEqual([false, true]);
  fireEvent.keyDown(window, { key: "Escape" });
  expect(isList()).toBe(true);
  await click(/^BenQ/);
  expect(panel()).toContain("Divide between windows");
  await click("Show all displays");
  expect(isList()).toBe(true);
  await view("Workspace");
  expect(panel()).toContain("2 displays, 5 windows");
});

const openTab = () =>
  screen.getAllByRole("tab", { selected: true }).at(-1)!.getAttribute("aria-controls")!.split("-").at(-1);

test("the workspace has a tab of its own, and what was clicked opens in place of the list", async () => {
  await start();
  await click(/^Chrome ?Left/);
  expect(openTab()).toBe("list");
  await view("Workspace");
  expect([openTab(), panel().includes("2 displays, 5 windows")]).toEqual(["workspace", true]);
  await click(/^BenQ/);
  expect([openTab(), panel().includes("Divide between windows")]).toEqual(["list", true]);
  await click("Windows");
  expect(screen.queryAllByRole("switch").length).toBeGreaterThan(2);
  await view("Workspace");
  expect(screen.queryByRole("button", { name: "Show all displays" })).toBeNull();
  expect(panel()).toContain("2 displays, 5 windows");
});

test("windows that were moved are saved where they are in one step", async () => {
  await start();
  const zed = () => document.querySelector(".rows .row:has([aria-label*=Zed])")!.textContent;
  const save = () => screen.queryByRole("button", { name: "Save here" });
  expect(zed()).toContain("Moved");
  await click("Save here");
  check();
  expect([zed()!.includes("Moved"), save(), primaries()[0]!.textContent]).toEqual([false, null, "Nothing to restore"]);
  await click(/Undo/);
  expect(zed()).toContain("Moved");
  await click(/^Office/);
  expect([save(), document.querySelector("main header")!.textContent!.includes("Change displays")]).toEqual([
    null,
    false,
  ]);
});

test("windows that refuse are counted when the moved ones are saved", async () => {
  const desk = fakeDesk(new URLSearchParams());
  const ask = (async (request: Parameters<Desk["ask"]>[0]) => {
    const reply = await desk.ask(request);
    return request.type === "setPinRects" ? { ...reply, value: 1 } : reply;
  }) as Desk["ask"];
  render(<App desk={{ ...desk, ask }} />);
  await act(async () => {});
  await click("Save here");
  expect(status()).toMatch(/1 window/);
});

test("with the displays arranged differently, moved windows can only be restored", async () => {
  await start("displays-moved");
  expect(screen.queryByRole("button", { name: "Save here" })).toBeNull();
  expect(primaries()[0]!.textContent).toBe("Restore 1 window");
});

test("a second workspace for the same displays says which one is restored, and that can be changed", async () => {
  const desk = fakeDesk(new URLSearchParams());
  await desk.ask({ type: "addDesk", link: "", name: "Received", apps: ["zed"] });
  render(<App desk={desk} />);
  await act(async () => {});
  const preferred = () => screen.getByRole("switch", { name: "Restore without asking" });
  const isOn = () => preferred().getAttribute("aria-checked");
  await click(/^Received/);
  await view("Workspace");
  expect([isOn(), status()]).toEqual(["false", "Home is restored when these displays are connected."]);
  await act(async () => void fireEvent.click(preferred()));
  expect([isOn(), status()]).toEqual(["true", ""]);
  await act(async () => void fireEvent.click(preferred()));
  expect(status()).toMatch(/^Several workspaces have these displays/);
});
