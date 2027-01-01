// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, expect, test, vi } from "vitest";
import type { AppState, Desk } from "../bridge";
import { fakeDesk } from "../bridge/fake";
import { App } from "./App";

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

/** The first one: every shortcut has the same buttons, and the one that restores the windows comes first. */
const button = (name: string) => screen.getAllByRole("button", { name })[0]!;
const click = (name: string) => act(async () => void fireEvent.click(button(name)));
/** Radix answers to the press, not to the click after it. */
const pick = (name: string) =>
  act(async () => void fireEvent.mouseDown(screen.getByRole("tab", { name: new RegExp(`^${name}`) })));
const press = (key: string, more = {}) =>
  act(async () => void fireEvent.keyDown(document.activeElement!, { key, ...more }));
const R = { code: "KeyR", keyCode: 82, ctrlKey: true, altKey: true };
const dialog = () => screen.getByRole("dialog", { name: "Settings" });
const all = async (desk: Desk) => (await desk.ask({ type: "getState" })).state.settings.shortcuts;
const saved = async (desk: Desk) => (await all(desk)).restore;

/** Opens the settings of an app whose Rust side is changed by `edit`. */
async function openSettings(edit: (desk: Desk) => Partial<Desk> = () => ({})) {
  const desk = fakeDesk(new URLSearchParams());
  render(<App desk={{ ...desk, ...edit(desk) }} />);
  await act(async () => {});
  await click("Settings");
  await pick("Restore windows");
  return desk;
}

test("the keys pressed next become the shortcut, until it is removed", async () => {
  const desk = await openSettings();
  await click("Set shortcut");
  await press("Control", { code: "ControlLeft", keyCode: 17, ctrlKey: true });
  expect(await saved(desk)).toBeUndefined();
  await press("®", R);
  expect(dialog().textContent).toContain("⌃⌥R");
  expect(await saved(desk)).toEqual({ key: "KeyR", label: "R", ctrl: true, alt: true, shift: false, meta: false });
  await click("Remove");
  expect(await saved(desk)).toBeUndefined();
  expect(button("Set shortcut")).toBeTruthy();
});

test("a shortcut for something else leaves the first one as it is", async () => {
  const desk = await openSettings();
  await click("Set shortcut");
  await press("®", R);
  await click("Set shortcut");
  await press("¥", { ...R, code: "KeyY", keyCode: 89 });
  const { restore, switch: next } = await all(desk);
  expect([restore?.label, next?.label]).toEqual(["R", "Y"]);
});

test("Escape ends the recording first, then closes the settings", async () => {
  const desk = await openSettings();
  await click("Set shortcut");
  await press("Escape");
  expect(button("Set shortcut")).toBeTruthy();
  await press("®", R);
  expect(await saved(desk)).toBeUndefined();
  await press("Escape");
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("a refused shortcut says why and waits for another one", async () => {
  let taken = true;
  const desk = await openSettings((desk) => ({
    ask: (request) =>
      request.type === "changeSettings" && taken ? Promise.reject({ code: "shortcutRefused" }) : desk.ask(request),
  }));
  await click("Set shortcut");
  await press("®", R);
  expect(dialog().textContent).toContain("That shortcut can't be used.");
  taken = false;
  await press("®", R);
  expect(dialog().textContent).not.toContain("That shortcut can't be used.");
  expect((await saved(desk))?.label).toBe("R");
});

test("the settings say when the saved shortcut went to another app", async () => {
  const shortcut = { key: "KeyR", label: "R", ctrl: true, alt: true, shift: false, meta: false };
  const refused = (state: AppState) => ({
    ...state,
    settings: { ...state.settings, shortcuts: { restore: shortcut } },
    refusedShortcuts: ["restore" as const],
  });
  await openSettings((desk) => ({
    ask: (request) => desk.ask(request).then((reply) => ({ ...reply, state: refused(reply.state) })),
  }));
  expect(dialog().textContent).toContain("⌃⌥R");
  expect(dialog().textContent).toContain("That shortcut can't be used.");
});
