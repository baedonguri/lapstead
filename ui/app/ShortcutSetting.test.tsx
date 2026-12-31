// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { AppState, Desk } from "../bridge";
import { fakeDesk } from "../bridge/fake";
import { App } from "./App";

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

const click = (name: string) => act(async () => void fireEvent.click(screen.getByRole("button", { name })));
/** Radix answers to the press, not to the click after it. */
const pick = (name: string) =>
  act(async () => void fireEvent.mouseDown(screen.getByRole("tab", { name: new RegExp(`^${name}`) })));
const press = (key: string, more = {}) =>
  act(async () => void fireEvent.keyDown(document.activeElement!, { key, ...more }));
const R = { code: "KeyR", keyCode: 82, ctrlKey: true, altKey: true };
const dialog = () => screen.getByRole("dialog", { name: "Settings" });
const saved = async (desk: Desk) => (await desk.ask({ type: "getState" })).state.settings.shortcut;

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
  expect(await saved(desk)).toBeNull();
  await press("®", R);
  expect(dialog().textContent).toContain("⌃⌥R");
  expect(await saved(desk)).toEqual({ key: "KeyR", label: "R", ctrl: true, alt: true, shift: false, meta: false });
  await click("Remove");
  expect(await saved(desk)).toBeNull();
  expect(screen.getByRole("button", { name: "Set shortcut" })).toBeTruthy();
});

test("Escape ends the recording first, then closes the settings", async () => {
  const desk = await openSettings();
  await click("Set shortcut");
  await press("Escape");
  expect(screen.getByRole("button", { name: "Set shortcut" })).toBeTruthy();
  await press("®", R);
  expect(await saved(desk)).toBeNull();
  await press("Escape");
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("a refused shortcut says why and waits for another one", async () => {
  let taken = true;
  const desk = await openSettings((desk) => ({
    ask: (request) =>
      request.type === "setSettings" && taken ? Promise.reject({ code: "shortcutRefused" }) : desk.ask(request),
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
    settings: { ...state.settings, shortcut },
    shortcutRefused: true,
  });
  await openSettings((desk) => ({
    ask: (request) => desk.ask(request).then((reply) => ({ ...reply, state: refused(reply.state) })),
  }));
  expect(dialog().textContent).toContain("⌃⌥R");
  expect(dialog().textContent).toContain("That shortcut can't be used.");
});
