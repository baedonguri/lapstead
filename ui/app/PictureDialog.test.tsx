// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, expect, test, vi } from "vitest";
import type { AppState, DeskError } from "../bridge";
import { fakeDesk } from "../bridge/fake";
import { App } from "./App";

const PNG = new Blob(["png"], { type: "image/png" });
/** Every text in the picture. */
let written: string[] = [];
let drawnImages = 0;

/** jsdom can't draw, so this takes every call and remembers what a test wants to know. */
const context = new Proxy(
  {},
  {
    get: (_, name) => {
      if (name === "fillText" || name === "strokeText") return (text: string) => written.push(text);
      if (name === "drawImage") return () => (drawnImages += 1);
      return () => ({ addColorStop() {} });
    },
    set: () => true,
  },
);

// The app loads this dialog when it opens for the first time. A test shouldn't wait for that.
beforeAll(() => import("./PictureDialog"));
beforeEach(() => {
  written = [];
  drawnImages = 0;
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
  // Without motion the whole picture is there at once.
  vi.stubGlobal("matchMedia", () => ({ matches: true, addEventListener() {}, removeEventListener() {} }));
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(context as never);
  vi.spyOn(HTMLCanvasElement.prototype, "toBlob").mockImplementation((done) => done(PNG));
  HTMLImageElement.prototype.decode = async () => {};
  localStorage.clear();
  localStorage.setItem("language", "en");
  localStorage.setItem("welcome", "done");
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const click = (name: string) => act(async () => void fireEvent.click(screen.getByRole("button", { name })));
const open = async () => {
  const desk = fakeDesk(new URLSearchParams());
  render(<App desk={desk} />);
  await act(async () => {});
  await click("Share as picture");
  return desk;
};
/** Like `open`, and lets a test send a state as Rust does. */
const openAndListen = async () => {
  const listen = vi.fn<(state: AppState) => void>();
  const desk = fakeDesk(new URLSearchParams());
  const { state } = await desk.ask({ type: "getState" });
  desk.onState = (listener) => (listen.mockImplementation(listener), () => {});
  render(<App desk={desk} />);
  await act(async () => {});
  await click("Share as picture");
  let { revision } = state;
  const push = (layouts: AppState["layouts"]) =>
    act(async () => listen(structuredClone({ ...state, layouts, revision: (revision += 10) })));
  return { layouts: state.layouts, push };
};

test("the only words in the picture are the name of the app and where to find it", async () => {
  await open();
  expect(new Set(written)).toEqual(new Set(["Lapstead", "github.com/baedonguri/lapstead"]));
});

test("an app that is turned off leaves the picture, and can come back", async () => {
  await open();
  const count = async (name?: string) => {
    drawnImages = 0;
    if (name) await click(name);
    return drawnImages;
  };
  const chrome = () => screen.getByRole("button", { name: "Chrome" }).getAttribute("aria-pressed");
  expect(chrome()).toBe("true");
  const without = await count("Chrome");
  expect(chrome()).toBe("false");
  expect(await count("Chrome")).toBe(without + 1);
  expect(chrome()).toBe("true");
});

test("copying hands over the picture and says so on the button", async () => {
  const desk = await open();
  const copy = vi.spyOn(desk, "copyPicture").mockResolvedValue();
  await click("Copy picture");
  expect(copy).toHaveBeenCalledWith(PNG);
  expect(screen.getByRole("button", { name: "Copied" })).toBeTruthy();
});

test("a failure is told in the dialog and goes away with the next try", async () => {
  const desk = await open();
  const save = vi.spyOn(desk, "savePicture");
  save.mockRejectedValueOnce({ code: "pictureFailed" } satisfies DeskError);
  await click("Save as file");
  expect(screen.getByRole("alert").textContent).toMatch(/couldn't be copied or saved/);
  save.mockResolvedValueOnce();
  await click("Save as file");
  expect(screen.queryByRole("alert")).toBeNull();
});

test("a workspace without saved windows has no picture to share", async () => {
  render(<App desk={fakeDesk(new URLSearchParams("empty"))} />);
  await act(async () => {});
  expect(screen.queryByRole("button", { name: "Share as picture" })).toBeNull();
});

test("a picture that is copied while the windows still come in is finished", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  // No frame ever comes, so nothing is drawn on screen.
  vi.stubGlobal("requestAnimationFrame", () => 0);
  const desk = await open();
  vi.spyOn(desk, "copyPicture").mockResolvedValue();
  drawnImages = 0;
  await click("Copy picture");
  // The five icons of the workspace, the logo, and what is behind the windows.
  expect(drawnImages).toBe(7);
});

test("a second file dialog can't be opened while the first one waits", async () => {
  const desk = await open();
  const save = vi.spyOn(desk, "savePicture").mockReturnValue(new Promise(() => {}));
  await click("Save as file");
  await click("Save as file");
  await click("Copy picture");
  expect(save).toHaveBeenCalledTimes(1);
  expect(screen.getByRole("button", { name: "Copy picture" })).toHaveProperty("disabled", true);
});

test("the picture is not drawn again when windows move", async () => {
  const { layouts, push } = await openAndListen();
  drawnImages = 0;
  await push(layouts);
  expect(drawnImages).toBe(0);
});

test("the dialog goes away with its workspace and does not come back by itself", async () => {
  const { layouts, push } = await openAndListen();
  const connect = (id: string) => push(layouts.map((l) => ({ ...l, connected: l.id === id })));
  const dialog = () => screen.queryByRole("dialog", { name: "A picture of your desk" });
  expect(dialog()).not.toBeNull();
  await connect("office");
  expect(dialog()).toBeNull();
  await connect("home");
  expect(dialog()).toBeNull();
});
