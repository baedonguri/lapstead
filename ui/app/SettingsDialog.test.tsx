// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, expect, test, vi } from "vitest";
import type { Desk } from "../bridge";
import { fakeDesk } from "../bridge/fake";
import { App } from "./App";

/** Radix answers to the press, not to the click after it. */
const pick = (name: string) =>
  act(async () => void fireEvent.mouseDown(screen.getByRole("tab", { name: new RegExp(`^${name}`) })));

// The app loads this dialog when it opens for the first time. A test shouldn't wait for that.
beforeAll(() => import("./SettingsDialog"));
beforeEach(() => {
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
  localStorage.clear();
  localStorage.setItem("language", "en");
  localStorage.setItem("welcome", "done");
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

test("the scene can be turned off, and is no question while nothing is restored by itself", async () => {
  const desk = fakeDesk(new URLSearchParams());
  render(<App desk={desk} />);
  await act(async () => {});
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: /^Settings/ })));
  await pick("Restore windows");
  const animate = () => screen.queryByRole("switch", { name: "Animate windows" });
  await act(async () => void fireEvent.click(animate()!));
  expect((await desk.ask({ type: "getState" })).state.settings).toMatchObject({ auto: "on", animate: false });
  await act(async () => void fireEvent.click(screen.getByRole("radio", { name: "Ask" })));
  expect(animate()).toBeNull();
});

test("the settings start with the app itself, and with the updates while a newer version waits", async () => {
  const shown = async (options: string) => {
    render(<App desk={fakeDesk(new URLSearchParams(options))} />);
    await act(async () => {});
    await act(async () => void fireEvent.click(screen.getByRole("button", { name: /^Settings/ })));
    const { textContent } = document.querySelector(".settings-groups h2")!;
    cleanup();
    return textContent;
  };
  expect(await shown("")).toBe("General");
  expect(await shown("update")).toBe("Updates");
});

test("the group stays while the settings close, and they start with the first one again", async () => {
  // Nothing animates here, so the last group on the page is the one that was there when the dialog went.
  const drawn: (string | null)[] = [];
  render(<App desk={fakeDesk(new URLSearchParams())} />);
  await act(async () => {});
  const open = () => act(async () => void fireEvent.click(screen.getByRole("button", { name: /^Settings/ })));
  await open();
  await pick("Restore windows");
  const heading = document.querySelector(".settings-groups h2")!;
  const watch = new MutationObserver(() => drawn.push(heading.textContent));
  watch.observe(heading, { childList: true, characterData: true, subtree: true });
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: "Close" })));
  watch.disconnect();
  expect(drawn).toEqual([]);
  await open();
  expect(document.querySelector(".settings-groups h2")!.textContent).toBe("General");
});

test("what happens to dragged windows can be chosen", async () => {
  const desk = fakeDesk(new URLSearchParams());
  render(<App desk={desk} />);
  await act(async () => {});
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: /^Settings/ })));
  await pick("Position windows");
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Snap dragged windows into place" })));
  expect((await desk.ask({ type: "getState" })).state.settings).toMatchObject({ magnet: false, throw: false });
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Throw windows to another display" })));
  expect((await desk.ask({ type: "getState" })).state.settings).toMatchObject({ magnet: false, throw: true });
  // It restores, so it stands with the other ways to do that.
  await pick("Restore windows");
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Shake a window to restore all" })));
  expect((await desk.ask({ type: "getState" })).state.settings).toMatchObject({ throw: true, shake: true });
});

test("hiding apps can be chosen once there is a shortcut for changing the workspace", async () => {
  const desk = fakeDesk(new URLSearchParams());
  const keys = { key: "KeyW", label: "W", ctrl: true, alt: true, shift: false, meta: false };
  const open = async () => {
    render(<App desk={desk} />);
    await act(async () => {});
    await act(async () => void fireEvent.click(screen.getByRole("button", { name: /^Settings/ })));
    await pick("Restore windows");
    return screen.queryByRole("switch", { name: "Hide other apps when changing the workspace" });
  };
  expect(await open()).toBeNull();
  cleanup();
  await desk.ask({ type: "changeSettings", change: { shortcuts: { switch: keys } } });
  const toggle = await open();
  await act(async () => void fireEvent.click(toggle!));
  expect((await desk.ask({ type: "getState" })).state.settings.hide).toBe(false);
});

test("the settings leave out what Windows can't do yet", async () => {
  render(<App desk={fakeDesk(new URLSearchParams("windows"))} />);
  await act(async () => {});
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: /^Settings/ })));
  const labels = () => screen.queryAllByRole("switch").map((s) => s.getAttribute("aria-label"));
  await pick("Restore windows");
  expect(screen.getByRole("radio", { name: "Ask" })).toBeTruthy();
  expect(labels()).not.toContain("Animate windows");
  expect(screen.getAllByRole("button", { name: "Set shortcut" })).toHaveLength(2);
  await pick("Position windows");
  expect(labels()).toEqual(["Snap while dragging in the preview", "Show all open windows in the preview"]);
  expect(screen.queryByRole("button", { name: "Set shortcut" })).toBeNull();
});

test("a choice made before the answer to the one before doesn't take that one back", async () => {
  const desk = fakeDesk(new URLSearchParams());
  const slow = {
    ...desk,
    ask: (async (r) => (await new Promise((done) => setTimeout(done, 20)), desk.ask(r))) as Desk["ask"],
  };
  render(<App desk={slow} />);
  const wait = () => act(() => new Promise((done) => setTimeout(done, 60)));
  await wait();
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: /^Settings/ })));
  await pick("Position windows");
  await act(async () => {
    fireEvent.click(screen.getByRole("switch", { name: "Snap dragged windows into place" }));
    fireEvent.click(screen.getByRole("switch", { name: "Throw windows to another display" }));
  });
  await wait();
  expect((await desk.ask({ type: "getState" })).state.settings).toMatchObject({ magnet: false, throw: true });
});

test("whoever wants to be asked hears that notifications are off, until they are on", async () => {
  vi.useFakeTimers();
  render(<App desk={fakeDesk(new URLSearchParams("no-notices"))} />);
  await act(async () => {});
  const warnings = () => screen.queryAllByText(/Notifications are off/).length;
  expect(warnings()).toBe(0);
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: /^Settings/ })));
  await pick("Restore windows");
  expect(warnings()).toBe(1);
  await act(async () => void fireEvent.click(screen.getByRole("radio", { name: "Ask" })));
  expect(warnings()).toBe(2);
  await act(async () => void fireEvent.click(screen.getAllByRole("button", { name: "Open System Settings" }).at(-1)!));
  await act(async () => vi.advanceTimersByTimeAsync(2000));
  expect(warnings()).toBe(0);
  vi.useRealTimers();
});

test("choosing to be asked asks for permission at once", async () => {
  const desk = fakeDesk(new URLSearchParams());
  render(<App desk={desk} />);
  await act(async () => {});
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: /^Settings/ })));
  await pick("Restore windows");
  expect(await desk.notices()).toBe("unasked");
  await act(async () => void fireEvent.click(screen.getByRole("radio", { name: "Ask" })));
  expect(await desk.notices()).toBe("allowed");
});

test("settings that can't be read are said, and a new choice ends that", async () => {
  render(<App desk={fakeDesk(new URLSearchParams("settings-error"))} />);
  await act(async () => {});
  const warnings = () => screen.queryAllByText(/^Your settings couldn't be read/).length;
  expect(warnings()).toBe(1);
  await act(async () => void fireEvent.click(screen.getAllByRole("button", { name: /^Settings/ }).at(-1)!));
  expect(document.querySelector(".settings-groups h2")!.textContent).toBe("Restore windows");
  expect(screen.getAllByRole("radio").filter((r) => r.getAttribute("aria-checked") === "true")).toEqual([]);
  // Another choice leaves that one open.
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Move windows when an app opens" })));
  expect(warnings()).toBe(2);
  // What holds meanwhile has to be a choice as well.
  await act(async () => void fireEvent.click(screen.getByRole("radio", { name: "Off" })));
  expect(warnings()).toBe(0);
});
