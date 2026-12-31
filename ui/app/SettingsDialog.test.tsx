// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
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

test("the scene can be turned off, and is no question while nothing is restored by itself", async () => {
  const desk = fakeDesk(new URLSearchParams());
  render(<App desk={desk} />);
  await act(async () => {});
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: /^Settings/ })));
  const animate = () => screen.queryByRole("switch", { name: "Animate windows" });
  await act(async () => void fireEvent.click(animate()!));
  expect((await desk.ask({ type: "getState" })).state.settings).toMatchObject({ auto: "on", animate: false });
  await act(async () => void fireEvent.click(screen.getByRole("radio", { name: "Ask" })));
  expect(animate()).toBeNull();
});

test("the light for dragged windows can be turned off", async () => {
  const desk = fakeDesk(new URLSearchParams());
  render(<App desk={desk} />);
  await act(async () => {});
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: /^Settings/ })));
  await act(async () => void fireEvent.click(screen.getByRole("switch", { name: "Snap dragged windows into place" })));
  expect((await desk.ask({ type: "getState" })).state.settings).toMatchObject({ magnet: false });
});
