// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, expect, test, vi } from "vitest";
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
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Shake a window to restore all" })));
  expect((await desk.ask({ type: "getState" })).state.settings).toMatchObject({ shake: true });
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Throw windows to another display" })));
  expect((await desk.ask({ type: "getState" })).state.settings).toMatchObject({ magnet: false, throw: true });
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
  expect(labels()).toEqual(["Snap while dragging", "Show all open windows in the preview"]);
  expect(screen.queryByRole("button", { name: "Set shortcut" })).toBeNull();
});
