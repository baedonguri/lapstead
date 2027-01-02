// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fakeDesk } from "../bridge/fake";
import type { Desk } from "../bridge";
import { App } from "./App";

beforeEach(() => {
  Element.prototype.scrollIntoView = () => {};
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
  localStorage.setItem("panel", "open");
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
const toast = () => document.querySelector(".toasts")?.textContent;
const primaries = () => [...document.querySelectorAll("main .rt-variant-solid")];

/** The rules in docs/screen-rules.md. */
const check = () => {
  expect(primaries().length).toBeLessThanOrEqual(1);
  for (const button of primaries()) expect(button.closest("header, .start")).toBeTruthy();
  expect(document.querySelector(".status")!.closest(".stage")).toBeTruthy();
  expect([...document.querySelector("main")!.children].filter((e) => !e.matches("header, .banner, .work"))).toEqual([]);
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
  expect(status()).toBe("The windows can be arranged like in Home, fitted to these displays.");
  expect(screen.getByRole("button", { name: "Save 5 windows" })).toBeTruthy();
  await click("Arrange like Home");
  check();
  expect(primaries()[0]!.textContent).toBe("Nothing to restore");
  expect(screen.queryByRole("button", { name: "Arrange like Home" })).toBeNull();
  await click(/Undo/);
  expect(primaries()[0]!.textContent).toBe("Arrange like Home");
});

test("without access displays that could be fitted still have one first button", async () => {
  await start("new-displays&no-access");
  expect(primaries().map((button) => button.textContent)).toEqual(["Arrange like Home"]);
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
  expect(toast()).toContain("Workspace Office deleted.");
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
  const save = () => screen.queryByRole("button", { name: /^Save current position/ });
  expect(zed()).toContain("Moved");
  await click(/^Save current position/);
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
  await click(/^Save current position/);
  expect(toast()).toMatch(/1 window/);
});

test("with the displays arranged differently, moved windows can only be restored", async () => {
  await start("displays-moved");
  expect(screen.queryByRole("button", { name: /^Save current position/ })).toBeNull();
  expect(primaries()[0]!.textContent).toBe("Restore 1 window");
});

test("a second workspace for the same displays leaves the first one in charge", async () => {
  await start();
  expect(status()).toBe("");
  await click(/^New workspace/);
  fireEvent.change(screen.getByLabelText("Name"), { target: { value: "Meeting" } });
  await click("Save");
  await click("Add 2 displays");
  await click("Save 5 windows");
  expect(status()).toBe("Home is restored when these displays are connected.");
  await click(/^Home/);
  expect(status()).toBe("");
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

test("nothing promises a question while notifications are off", async () => {
  const desk = fakeDesk(new URLSearchParams("no-notices"));
  const received = await desk.ask({ type: "addDesk", link: "", name: "Received", apps: ["zed"] });
  for (const { id } of received.state.layouts.filter((l) => l.shared))
    await desk.ask({ type: "setPreferred", layout: id, preferred: false });
  render(<App desk={desk} />);
  await act(async () => {});
  await click(/^Received/);
  expect(status()).toMatch(/can't ask which one to restore while notifications are off/);
  await view("Workspace");
  const row = screen.getByRole("switch", { name: "Restore without asking" }).closest(".setting")!;
  expect(row.textContent).toMatch(/Notifications are off, so Lapstead can't ask/);
  cleanup();
  await desk.ask({ type: "changeSettings", change: { auto: "ask" } });
  render(<App desk={desk} />);
  await act(async () => {});
  await click(/^Office/);
  expect(status()).toBe("");
  expect(screen.getByText("Notifications are off, so Lapstead can't ask whether to restore a workspace.")).toBeTruthy();
});

const rows = () => [...document.querySelectorAll(".panel.left .row.layout")].map((r) => r.textContent);
const inUse = () => [...document.querySelectorAll(".row:has(.connected)")].map((r) => r.textContent);
const title = () => document.querySelector("h1")!.textContent;

test("the default layout is apart from the others, and every layout opens to look at", async () => {
  await start("new-displays");
  expect(rows()).toEqual(["Laptop only", "LS32A70ConnectedNot saved yet", "Home", "Office", "Studio"]);
  const before = rows();
  for (const [row, name, windows] of [
    [/^Laptop only/, "Laptop only", 5],
    [/^Office/, "Office", 5],
    [/^LS32A70/, "LS32A70", 5],
  ] as const) {
    await click(row);
    check();
    expect([title(), document.querySelectorAll(".window").length]).toEqual([name, windows]);
  }
  expect(rows()).toEqual(before);
});

test("the displays in use become a layout with the first change, and stay where they are in the list", async () => {
  await start("new-displays");
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Save position of Figma" })));
  expect(rows().slice(0, 3)).toEqual(["Laptop only", "LS32A70Connected", "Home"]);
  expect(title()).toBe("LS32A70");
  await click(/Undo/);
  expect(rows()[1]).toBe("LS32A70ConnectedNot saved yet");
});

test("displays like saved ones show whose positions they use, until the first change", async () => {
  await start("another-desk");
  check();
  expect(rows()[1]).toBe("Home 2ConnectedNot saved yet");
  expect([title(), primaries()[0]!.textContent]).toEqual(["Home 2", "Restore 1 window"]);
  expect(status()).toContain("These positions come from Home");
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Save position of Notion" })));
  expect(rows()[1]).toBe("Home 2Connected");
  expect(status()).toBe("");
});

test("the list always says which displays are connected", async () => {
  const desk = fakeDesk(new URLSearchParams());
  render(<App desk={desk} />);
  await act(async () => {});
  expect(inUse()).toEqual(["HomeConnected"]);
  expect(status()).toBe("");
  await click(/^Laptop only/);
  await click("Save 5 windows");
  expect(status()).toBe("Disconnect the other displays and this workspace is restored automatically.");
  await act(async () => desk.unplug());
  expect(inUse()).toEqual(["Laptop onlyConnected"]);
  expect(title()).toBe("Laptop only");
  await act(async () => desk.unplug());
  expect(inUse()).toEqual(["HomeConnected"]);
  expect(title()).toBe("Home");
});

test("the picture of a workspace names the apps with a saved window, each once", async () => {
  await start();
  const apps = () => screen.queryAllByRole("img", { name: /Chrome/ }).map((e) => e.ariaLabel);
  expect(apps()).toContain("Chrome, Zed, Notion, iTerm2, Discord");
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Save position of Figma" })));
  expect(apps()).toContain("Chrome, Zed, Notion, iTerm2, Discord, Figma");
});

test("the list of workspaces has a short form, chosen in the settings, that still says what is connected", async () => {
  await start();
  const pictures = () => document.querySelectorAll(".panel.left .scene").length;
  expect(pictures()).toBe(4);
  await click("Settings");
  await screen.findByRole("button", { name: "Names" });
  await click("Names");
  expect(pictures()).toBe(0);
  expect(rows()).toEqual([
    "Laptop onlyWith no other display",
    "Home2 displaysConnected",
    "Office3 displays",
    "Studio2 displays",
  ]);
  expect(localStorage.getItem("workspaces")).toBe("brief");
});

const room = () => document.querySelector("main")!.className.match(/at-(\w+)/)![1];

test("every workspace has a room of its own, and the one picked for it stays", async () => {
  await start();
  const all = [];
  for (const name of [/^Laptop only/, /^Home/, /^Office/, /^Studio/]) {
    await click(name);
    all.push(room());
  }
  expect(all).toEqual(["green", "wood", "white", "red"]);
  await click(/^New workspace/);
  fireEvent.change(screen.getByLabelText("Name"), { target: { value: "Cafe" } });
  await click("Red");
  await click("Save");
  expect([title(), room()]).toEqual(["Cafe", "red"]);
  cleanup();
  await start();
  await click(/^Office/);
  expect(room()).toBe("white");
});

test("a dialog is as light as the app, also over the red room", async () => {
  await start();
  await click(/^Studio/);
  expect(document.querySelector("main")!.classList).toContain("dark");
  await click("Settings");
  const dialog = await screen.findByRole("dialog");
  expect(dialog.closest(".radix-themes")!.classList).toContain("light");
});

test("what is set for the workspace opens next to its name, and the box of a window can be closed", async () => {
  localStorage.removeItem("panel");
  await start();
  await click("Workspace settings");
  expect(panel()).toContain("Sound output");
  await click("Windows panel");
  expect(panel()).not.toContain("Sound output");
  await click("Workspace settings");
  await click("Workspace settings");
  expect(document.querySelector(".panel.right")).toBeNull();
  const chrome = document.querySelector<HTMLElement>('.window [aria-label^="Chrome"]')!;
  for (const close of [
    () => click("Close"),
    async () => void fireEvent.keyDown(screen.getByRole("button", { name: "Close" }), { key: "Escape" }),
  ]) {
    await act(async () => void fireEvent.pointerDown(chrome, { button: 0, pointerId: 1 }));
    await act(async () => void fireEvent.pointerUp(chrome, { pointerId: 1 }));
    await act(close);
    expect(screen.queryByRole("region", { name: "Chrome" })).toBeNull();
    expect(document.activeElement).toBe(chrome);
  }
});

test("with the list of windows closed, a window is set next to it and the others wait in the corner", async () => {
  localStorage.removeItem("panel");
  await start();
  check();
  const beside = () => screen.queryByRole("region", { name: "Chrome" });
  expect([document.querySelector(".panel.right"), beside()]).toEqual([null, null]);
  await click("Save position of Figma");
  expect(screen.queryByRole("button", { name: "Save position of Figma" })).toBeNull();
  const chrome = document.querySelector('.window [aria-label^="Chrome"]')!;
  await act(async () => void fireEvent.pointerDown(chrome, { button: 0, pointerId: 1 }));
  await act(async () => void fireEvent.pointerUp(chrome, { pointerId: 1 }));
  expect(beside()!.textContent).toContain("Dashboard");
  await click("Windows panel");
  expect([beside(), panel().includes("Dashboard")]).toEqual([null, true]);
  expect(localStorage.getItem("panel")).toBe("open");
});

test("nothing in the box next to a window changes places while it is used", async () => {
  localStorage.removeItem("panel");
  await start();
  const zed = document.querySelector('.window [aria-label^="Zed"]')!;
  await act(async () => void fireEvent.pointerDown(zed, { button: 0, pointerId: 1 }));
  await act(async () => void fireEvent.pointerUp(zed, { pointerId: 1 }));
  const box = () => screen.getByRole("region", { name: "Zed" });
  const order = () => [...box().querySelectorAll("section")].map((s) => s.getAttribute("aria-label"));
  const before = order();
  expect(box().querySelector(".notice")).toBeTruthy();
  const width = screen.getByRole<HTMLInputElement>("textbox", { name: "Width" });
  width.focus();
  fireEvent.change(width, { target: { value: "1000" } });
  await act(async () => void fireEvent.keyDown(width, { key: "Enter" }));
  // Zed is no longer moved, so the note is gone. The height can be typed next.
  expect(box().querySelector(".notice")).toBeNull();
  expect(order()).toEqual(before);
  expect(document.activeElement).toBe(width);
});

test("the delete key takes the chosen window off the map, wherever it was chosen", async () => {
  await start();
  const onMap = (app: string) => [...document.querySelectorAll(".window")].some((w) => w.textContent!.startsWith(app));
  const press = (key: string) => act(async () => void fireEvent.keyDown(document.body, { key }));
  const saved = (app: string) =>
    screen.getByRole("switch", { name: `Save position of ${app}` }).getAttribute("aria-checked");
  await click(/^Chrome ?Left/);
  await press("Backspace");
  expect([onMap("Chrome"), saved("Chrome")]).toEqual([false, "false"]);
  await click(/Undo/);
  expect([onMap("Chrome"), saved("Chrome")]).toEqual([true, "true"]);
  await press("Backspace");
  expect(onMap("Chrome")).toBe(true);
  await click("Don't save position of Chrome");
  expect(onMap("Chrome")).toBe(false);
});

test("a window taken off a new layout is not saved with the others", async () => {
  await start("empty");
  await click(/^New workspace/);
  fireEvent.change(screen.getByLabelText("Name"), { target: { value: "Desk" } });
  await click("Save");
  await click("Add 2 displays");
  await act(async () => void fireEvent.click(document.querySelector(".rows .row:has([aria-label*=Figma]) .row-main")!));
  await act(async () => void fireEvent.keyDown(document.body, { key: "Delete" }));
  expect(document.querySelectorAll(".window").length).toBe(4);
  expect(primaries()[0]!.textContent).toBe("Save 4 windows");
});

test("a failed request says why, in the language of the app", async () => {
  localStorage.setItem("language", "ko");
  const desk = fakeDesk(new URLSearchParams());
  const ask: Desk["ask"] = (request) =>
    request.type === "restore" ? Promise.reject({ code: "notConnected", detail: "Home" }) : desk.ask(request);
  render(<App desk={{ ...desk, ask }} />);
  await act(async () => {});
  await click(/복원$/);
  expect(toast()).toBe("'Home' 작업 공간의 디스플레이가 연결되어 있지 않습니다.");
});

test("choices an older version kept in the screen are handed to the app once, before it may act by itself", async () => {
  localStorage.setItem("arrivals", "ask");
  localStorage.setItem("placing", "off");
  const desk = fakeDesk(new URLSearchParams());
  const order: string[] = [];
  const ask: Desk["ask"] = (request) => (order.push(request.type), desk.ask(request));
  const setArrivals = async () => void order.push("words");
  render(<App desk={{ ...desk, ask, setArrivals }} />);
  await act(async () => {});
  expect((await desk.ask({ type: "getState" })).state.settings).toEqual({
    auto: "ask",
    animate: true,
    place: false,
    magnet: true,
    shake: false,
    hide: true,
    throw: false,
    shortcuts: {},
    updates: false,
  });
  expect(order.indexOf("adoptSettings")).toBeLessThan(order.indexOf("words"));
  expect([localStorage.getItem("arrivals"), localStorage.getItem("placing")]).toEqual([null, null]);
});

test("on Windows commands are given with the Ctrl key", async () => {
  await start("windows");
  const newWorkspace = () => screen.queryByRole("dialog", { name: "New workspace" });
  await act(async () => void fireEvent.keyDown(document.body, { key: "n", metaKey: true }));
  expect(newWorkspace()).toBeNull();
  await act(async () => void fireEvent.keyDown(document.body, { key: "n", ctrlKey: true }));
  expect(newWorkspace()).toBeTruthy();
});

const key = (key: string, more = {}) => act(async () => void fireEvent.keyDown(document.body, { key, ...more }));

test("taking a window off the map says so, with a way back", async () => {
  await start();
  await click("Don't save position of Chrome");
  expect(toast()).toContain("Position of Chrome is no longer saved.");
  await click(/Undo/);
  expect([toast(), screen.queryAllByRole("button", { name: "Don't save position of Chrome" }).length]).toEqual(["", 1]);
});

test("an undo in a workspace that is not on screen says where, and the same key with Shift does it again", async () => {
  await start();
  await click("Don't save position of Chrome");
  await click(/^Office/);
  await key("z", { metaKey: true });
  expect(toast()).toBe("Undid the last change to Home.");
  await key("Z", { metaKey: true, shiftKey: true });
  expect(toast()).toBe("Redid the last change to Home.");
  await click(/^Home/);
  await key("z", { metaKey: true });
  expect(toast()).toBe("");
});

test("redo is offered only after an undo", async () => {
  await start();
  const redo = () => screen.queryByRole("button", { name: /^Redo/ });
  await click("Don't save position of Chrome");
  expect(redo()).toBeNull();
  await click(/^Undo \(/);
  await click(/^Redo/);
  expect([redo(), screen.queryByRole("button", { name: "Don't save position of Chrome" })]).toEqual([null, null]);
});

test("workspaces that can't be read come with a way to the file and another try", async () => {
  await start("store-error");
  expect(screen.getByRole("button", { name: "Show File" })).toBeTruthy();
  await click("Try Again");
  expect(toast()).toContain("still can't be read");
  await click(/^New workspace/);
  expect(screen.getByRole("dialog").textContent).toContain("can't be read");
});

test("without access nobody is told to click a window", async () => {
  await start("empty&no-access");
  expect(status()).toBe("");
});

test("a name that is taken stays in the field, which says so", async () => {
  await start();
  fireEvent.contextMenu(screen.getAllByRole("button", { name: /^Studio/ })[0]!);
  await act(async () => void fireEvent.click(screen.getByRole("menuitem", { name: "Rename" })));
  const field = screen.getByRole("textbox", { name: "Workspace name" });
  fireEvent.change(field, { target: { value: "home" } });
  fireEvent.keyDown(field, { key: "Enter" });
  expect((screen.getByRole("textbox", { name: "Workspace name" }) as HTMLInputElement).value).toBe("home");
  expect(field.closest(".row")!.textContent).toContain("Name already in use");
});

test("the toast after one that went away under the mouse still goes", async () => {
  await start();
  await click("Don't save position of Chrome");
  vi.useFakeTimers();
  try {
    fireEvent.pointerEnter(document.querySelector(".toast")!);
    await click(/Undo/);
    await click("Don't save position of Chrome");
    expect(toast()).toContain("no longer saved");
    await act(async () => void vi.advanceTimersByTime(6100));
    expect(toast()).toBe("");
  } finally {
    vi.useRealTimers();
  }
});

test("a click on a toast leaves the dialog open, also one on Undo", async () => {
  await start();
  await click("Don't save position of Chrome");
  await click(/^New workspace/);
  await act(async () => new Promise((r) => setTimeout(r)));
  const press = (el: Element) => act(async () => void (fireEvent.pointerDown(el), fireEvent.click(el)));
  await press(document.querySelector(".toast > span")!);
  expect(screen.queryByRole("dialog")).not.toBeNull();
  await press(document.querySelector(".toast > button")!);
  expect([toast(), !!screen.queryByRole("dialog")]).toEqual(["", true]);
});

/** Picks a window in the list. On the map that takes a pointer. */
const openDetails = (app: string) =>
  act(async () => {
    const rows = [...document.querySelectorAll<HTMLElement>(".panel.right button")];
    rows.find((row) => row.textContent!.startsWith(app))!.click();
  });

test("full screen is a choice for a saved window, and its size is none as long as it is on", async () => {
  await start();
  const fullScreen = () => screen.queryByRole("switch", { name: "Full screen" });
  await openDetails("iTerm2");
  expect(screen.getByRole("textbox", { name: "Width" })).toBeTruthy();
  await act(async () => void fireEvent.click(fullScreen()!));
  expect(fullScreen()!.getAttribute("aria-checked")).toBe("true");
  expect(screen.queryByRole("textbox", { name: "Width" })).toBeNull();
  expect(document.querySelector(".details")!.textContent).toContain("Full screen, Built-in");
  // Half of the display ends it.
  await click("Left half");
  expect(fullScreen()!.getAttribute("aria-checked")).toBe("false");
  await click(/Undo/);
  expect(fullScreen()!.getAttribute("aria-checked")).toBe("true");
});

test("a system without full screen doesn't offer it", async () => {
  await start("windows");
  await openDetails("iTerm2");
  expect(screen.queryByRole("switch", { name: "Full screen" })).toBeNull();
});
