// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { Request } from "../bridge";
import { fakeDesk } from "../bridge/fake";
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
  localStorage.setItem("panel", "open");
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

/** Opens the details of a workspace, and answers with the sample desk. */
async function details(workspace: RegExp, desk = fakeDesk(new URLSearchParams())) {
  render(<App desk={desk} />);
  await act(async () => {});
  await click(workspace);
  await openDetails();
  return desk;
}
const openDetails = () =>
  act(async () => void fireEvent.mouseDown(screen.getByRole("tab", { name: /^Workspace/ }), { button: 0 }));
const click = (name: string | RegExp, place = within(document.body)) =>
  act(async () => void fireEvent.click(place.getAllByRole("button", { name })[0]!));
const wallpaper = () => within(screen.getByRole("region", { name: "Wallpaper" }));
const pressed = () => wallpaper().getByRole("button", { pressed: true }).textContent;
const pictured = () => document.querySelectorAll(".screen.pictured").length;

test("a chosen picture shows on every display, and undo takes it back", async () => {
  await details(/^Home/);
  expect(pressed()).toBe("Leave as is");
  expect(pictured()).toBe(0);
  await click(/^Choose a picture/, wallpaper());
  expect(pressed()).toBe("Dawn");
  expect(pictured()).toBe(2);
  await click(/^Undo/);
  expect(pressed()).toBe("Leave as is");
  expect(pictured()).toBe(0);
});

test("a display can have a picture of its own", async () => {
  await details(/^Home/);
  await click("Sea", wallpaper());
  await click(/^BenQ/);
  expect(pressed()).toBe("Sea");
  await click("Leave as is", wallpaper());
  expect(pressed()).toBe("Leave as is");
  await click("Show all displays");
  await openDetails();
  expect(wallpaper().queryByRole("button", { pressed: true })).toBeNull();
  expect(screen.getByText("Different on each display")).toBeTruthy();
});

test("closing the file dialog without a picture changes nothing", async () => {
  const desk = await details(/^Home/);
  desk.choosePicture = async () => null;
  const ask = vi.spyOn(desk, "ask");
  await click(/^Choose a picture/, wallpaper());
  expect(ask.mock.calls.map(([request]: [Request]) => request.type)).toEqual([]);
});

test("says before the first change that the wallpaper can't come back", async () => {
  await details(/^Home/);
  const warning = () => screen.queryByText(/^Undo can't bring back the wallpaper/);
  expect(warning()).toBeTruthy();
  await click("Sea", wallpaper());
  expect(warning()).toBeNull();
});

test("a missing output stays chosen and says when it is used", async () => {
  const desk = fakeDesk(new URLSearchParams());
  await desk.ask({ type: "setSound", layout: "home", sound: { id: "pods", name: "AirPods Pro" } });
  const output = () => screen.getByRole("combobox", { name: "Where sound comes out" }).textContent;
  const hint = () => screen.queryByText("It is used as soon as it is connected.");
  await details(/^Home/, desk);
  expect(output()).toBe("AirPods Pro (not connected)");
  expect(hint()).toBeTruthy();
  await click(/^Office/);
  await openDetails();
  expect(output()).toBe("AirPods Pro (not connected)");
  expect(hint()).toBeNull();
});

test("the speaker in the list mutes a workspace without opening it", async () => {
  await details(/^Home/);
  const toggle = () => screen.getByRole("switch", { name: "Mute" }).getAttribute("aria-checked");
  expect(toggle()).toBe("false");
  await click("Mute Home");
  expect(toggle()).toBe("true");
  await click("Unmute Home");
  expect(toggle()).toBe("false");

  expect(screen.getByRole("button", { name: "Unmute Office" })).toBeTruthy();
  await click("Unmute Office");
  expect(screen.getByRole("button", { name: "Mute Office" })).toBeTruthy();
  expect(screen.getByRole("button", { name: /^Home/ }).getAttribute("aria-current")).toBe("true");
});
