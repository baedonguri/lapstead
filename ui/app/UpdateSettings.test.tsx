// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, expect, test, vi } from "vitest";
import type { Desk, Reply, Version } from "../bridge";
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

const button = (name: string | RegExp) => screen.queryByRole<HTMLButtonElement>("button", { name });
const click = (name: string | RegExp) => act(async () => void fireEvent.click(button(name)!));
/** Radix answers to the press, not to the click after it. */
const pick = (name: string) =>
  act(async () => void fireEvent.mouseDown(screen.getByRole("tab", { name: new RegExp(`^${name}`) })));
const settings = () => screen.getByRole("dialog", { name: "Settings" }).textContent;

/** An app with version 0.2.0 and its settings open. Each request waits until the test answers it. */
async function openSettings(options = "") {
  const desk = fakeDesk(new URLSearchParams(options));
  const state = async (update: Version | null): Promise<Reply> => {
    const reply = await desk.ask({ type: "getState" });
    return { ...reply, state: { ...reply.state, update } };
  };
  const requests: { done: (reply: Reply) => void; fail: (why: unknown) => void }[] = [];
  const request = () => new Promise<Reply>((done, fail) => requests.push({ done, fail }));
  const openDownloadPage = vi.fn<Desk["openDownloadPage"]>(async () => {});
  render(<App desk={{ ...desk, lookForUpdate: request, installUpdate: request, openDownloadPage }} />);
  await act(async () => {});
  await click(/^Settings/);
  await pick("Updates");
  return {
    desk,
    openDownloadPage,
    found: (update: Version | null) => act(async () => requests.at(-1)!.done(await state(update))),
    fail: (code: string) => act(async () => requests.at(-1)!.fail({ code })),
  };
}

test("without a newer version the settings say so until they are closed", async () => {
  const { found } = await openSettings();
  expect(settings()).toContain("Version 0.2.0");
  await click("Check now");
  expect(button("Checking…")!.disabled).toBe(true);
  await found(null);
  expect(settings()).toContain("Version 0.2.0 is the latest version.");
  await click("Close");
  expect(button("Settings")).toBeTruthy();
  await click("Settings");
  await pick("Updates");
  expect(settings()).not.toContain("is the latest version");
});

test("a newer version is installed with one click, also while the settings are closed", async () => {
  const { found, fail, openDownloadPage } = await openSettings();
  await click("Check now");
  await found("0.10.0");
  expect(settings()).toContain("Version 0.10.0 is available. You have 0.2.0.");
  await click("Install and restart");
  await click("Close");
  await click(/^Settings.*Update available/);
  expect(button("Installing…")!.disabled).toBe(true);
  // Trying again would not help, so there is another way.
  await fail("updateBlocked");
  expect(settings()).toContain("macOS didn't let Lapstead replace itself.");
  await click("Open download page");
  expect(openDownloadPage).toHaveBeenCalledOnce();
});

test("an update that fails while the settings are closed says so under the map", async () => {
  const { found, fail } = await openSettings();
  await click("Check now");
  await found("0.10.0");
  await click("Install and restart");
  await click("Close");
  await fail("updateUnreachable");
  expect(screen.getByRole("status").textContent).toContain("Check your internet connection");
});

test("the rest of the app can be used meanwhile", async () => {
  const waiting = () => [...document.querySelectorAll("button:disabled")].map((b) => b.textContent);
  const { found } = await openSettings();
  const before = waiting();
  await click("Check now");
  expect(waiting()).toEqual([...before, "Checking…"]);
  await found("0.10.0");
  await click("Install and restart");
  expect(waiting()).toEqual([...before, "Installing…"]);
});

test("without a connection it can be tried again", async () => {
  const { found, fail } = await openSettings();
  await click("Check now");
  await fail("updateUnreachable");
  expect(settings()).toContain("Check your internet connection");
  await click("Check now");
  expect(settings()).not.toContain("Check your internet connection");
  await found(null);
});

test("the app only looks by itself once that is turned on", async () => {
  const { desk } = await openSettings();
  const chosen = async () => (await desk.ask({ type: "getState" })).state.settings.updates;
  expect(await chosen()).toBe(false);
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Check for updates automatically" })));
  expect(await chosen()).toBe(true);
});

test("on Windows a newer version is downloaded from its page", async () => {
  const { found, openDownloadPage } = await openSettings("windows");
  await click("Check now");
  await found("0.10.0");
  expect(button("Install and restart")).toBeNull();
  await click("Open download page");
  expect(openDownloadPage).toHaveBeenCalledOnce();
});
