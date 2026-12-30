// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { DeskError } from "../bridge";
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
      if (name === "fillText") return (text: string) => written.push(text);
      if (name === "drawImage") return () => (drawnImages += 1);
      return () => ({ addColorStop() {} });
    },
    set: () => true,
  },
);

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
