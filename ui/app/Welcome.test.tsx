// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, expect, test, vi } from "vitest";
import { fakeDesk } from "../bridge/fake";
import { App } from "./App";

// The app loads these dialogs when they open for the first time. A test shouldn't wait for that.
beforeAll(() => Promise.all([import("./WelcomeSteps"), import("./SettingsDialog")]));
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
  vi.spyOn(navigator, "languages", "get").mockReturnValue(["ko-KR"]);
  Element.prototype.scrollIntoView = () => {};
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  localStorage.clear();
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

const start = async (options: string) => {
  const desk = fakeDesk(new URLSearchParams(options));
  render(<App desk={desk} />);
  await act(async () => {});
  return desk;
};
const click = (name: string) => act(async () => void fireEvent.click(screen.getByRole("button", { name })));
const login = () => screen.getByRole("switch", { name: "Open at login" });
/** To the last step, from the first one. */
const goToEnd = async () => {
  for (const name of ["Continue", "Continue", "Continue", "Later"]) await click(name);
};
const title = () => screen.queryByRole("dialog")?.querySelector("h1")?.textContent;

test("the first start goes from the language to saved windows", async () => {
  await start("empty&no-access");
  expect(title()).toBe("Welcome to Lapstead");
  const field = () => screen.getByRole("combobox");
  expect(field().textContent).toBe("English");
  await act(async () => void fireEvent.keyDown(field(), { key: "Enter" }));
  expect(screen.getAllByRole("option").map((o) => o.textContent)).toEqual([
    "English",
    "한국어",
    "Deutsch",
    "Español",
    "Français",
    "Italiano",
    "日本語",
    "简体中文",
    "繁體中文",
  ]);
  await act(async () => void fireEvent.keyDown(screen.getByRole("option", { name: "한국어" }), { key: "Enter" }));
  expect(title()).toBe("Lapstead에 오신 것을 환영합니다");
  await act(async () => localStorage.setItem("language", "en"));
  cleanup();
  const desk = await start("empty&no-access");
  await click("Continue");
  await click("Continue");
  expect(title()).toBe("Allow Lapstead to move windows");
  expect(screen.queryByRole("button", { name: "Restart" })).toBeNull();
  await click("Open System Settings");
  screen.getByRole("button", { name: "Restart" });
  await act(async () => vi.advanceTimersByTime(2000));
  expect(title()).toBe("All set to move windows");
  await click("Continue");
  await click("Save 5 windows");
  expect((await desk.ask({ type: "getState" })).state.layouts.find((l) => l.connected)!.pins).toHaveLength(5);
  await click("Back");
  expect(title()).toBe("Your window positions are saved");
  await click("Continue");
  await act(async () => void fireEvent.click(screen.getByRole("radio", { name: /^Ask first/ })));
  expect((await desk.ask({ type: "getState" })).state.settings.auto).toBe("ask");
  expect(login().getAttribute("aria-checked")).toBe("true");
  expect(await desk.opensAtLogin()).toBe(false);
  await click("Get started");
  expect(title()).toBeUndefined();
  expect(await desk.opensAtLogin()).toBe(true);
});

test("opening at login is only a suggestion", async () => {
  const desk = await start("empty");
  await goToEnd();
  await act(async () => void fireEvent.click(login()));
  await click("Get started");
  expect(title()).toBeUndefined();
  expect(await desk.opensAtLogin()).toBe(false);
});

test("whoever opens the guide again finds opening at login as it is", async () => {
  localStorage.setItem("language", "en");
  const desk = await start("");
  await click("Settings");
  await click("Show");
  for (const name of ["Continue", "Continue", "Continue", "Continue"])
    await click(screen.queryByRole("button", { name }) ? name : "Later");
  expect(login().getAttribute("aria-checked")).toBe("false");
  await click("Get started");
  expect(await desk.opensAtLogin()).toBe(false);
});

test("when macOS refuses to open the app at login, the step says so once", async () => {
  const desk = fakeDesk(new URLSearchParams("empty"));
  render(<App desk={{ ...desk, setOpensAtLogin: () => Promise.reject({ code: "loginRefused" }) }} />);
  await act(async () => {});
  await goToEnd();
  await click("Get started");
  expect(screen.getByRole("dialog").textContent).toContain("login");
  expect(title()).toBeDefined();
  await click("Get started");
  expect(title()).toBeUndefined();
});

test("when macOS refuses to stop opening the app at login, the step says so too", async () => {
  localStorage.setItem("language", "en");
  localStorage.setItem("welcome", "settings");
  localStorage.setItem("welcome-again", "yes");
  const refuse = () => Promise.reject({ code: "loginRefused" });
  render(
    <App desk={{ ...fakeDesk(new URLSearchParams()), opensAtLogin: async () => true, setOpensAtLogin: refuse }} />,
  );
  await act(async () => {});
  await act(async () => void fireEvent.click(login()));
  await click("Get started");
  expect(title()).toBeDefined();
  await click("Get started");
  expect(title()).toBeUndefined();
});

test("it goes on where it was after a restart, and doesn't come back once it is over", async () => {
  await start("empty&no-access");
  await click("Continue");
  await click("Continue");
  cleanup();
  await start("empty");
  expect(title()).toBe("All set to move windows");
  await click("Continue");
  await click("Later");
  await click("Get started");
  expect(title()).toBeUndefined();
  cleanup();
  await start("empty");
  expect(title()).toBeUndefined();
});

test("whoever has saved workspaces doesn't get it, but can open it from the settings", async () => {
  localStorage.setItem("language", "en");
  await start("");
  expect(title()).toBeUndefined();
  await click("Settings");
  await click("Show");
  expect(title()).toBe("Welcome to Lapstead");
});

test("without access there is nothing to save, so that step is left out", async () => {
  await start("empty&no-access");
  await click("Continue");
  await click("Continue");
  await click("Later");
  expect(title()).toBe("What should happen when you connect these displays again?");
  await click("Back");
  expect(title()).toBe("Allow Lapstead to move windows");
});

test("on Windows nobody is asked for access", async () => {
  localStorage.setItem("language", "en");
  await start("empty&windows");
  await click("Continue");
  expect(title()).toBe("Save once, and windows come back");
  await click("Continue");
  expect(title()).toBe("Save your windows as they are now?");
  await click("Back");
  expect(title()).toBe("Save once, and windows come back");
});
