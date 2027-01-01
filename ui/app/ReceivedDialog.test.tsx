// @vitest-environment jsdom
import { act, cleanup, createEvent, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, expect, test, vi } from "vitest";
import type { ReceivedDesk } from "../bridge";
import { fakeDesk } from "../bridge/fake";
import { App } from "./App";
import { readCode } from "./qr";

vi.mock("./qr");
const LINK = "https://baedonguri.github.io/lapstead/#desk=AQ";

// The app loads a dialog when it opens for the first time. A test shouldn't wait for that.
beforeAll(() => Promise.all([import("./ReceivedDialog"), import("./SettingsDialog")]));
beforeEach(() => {
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
  vi.stubGlobal("matchMedia", () => ({ matches: true, addEventListener() {}, removeEventListener() {} }));
  const context = new Proxy({}, { get: () => () => ({ addColorStop() {} }), set: () => true });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(context as never);
  HTMLImageElement.prototype.decode = async () => {};
  vi.mocked(readCode).mockResolvedValue(LINK);
  localStorage.clear();
  localStorage.setItem("language", "en");
  localStorage.setItem("welcome", "done");
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const image = new File(["png"], "desk.png", { type: "image/png" });
const files = { types: ["Files"], files: [image] };
/** What the bridge does when somebody opens a link. */
let openLink: (link: string) => void;
const start = async (options = "") => {
  const desk = fakeDesk(new URLSearchParams(options));
  desk.onLink = (listener) => ((openLink = listener), () => {});
  render(<App desk={desk} />);
  await act(async () => {});
  return { desk, ask: vi.spyOn(desk, "ask") };
};
const drop = () => act(async () => void fireEvent.drop(window, { dataTransfer: files }));
const click = (name: string) => act(async () => void fireEvent.click(screen.getByRole("button", { name })));
const dialog = () => screen.queryByRole("dialog", { name: "Shared workspace" });
const asked = (ask: { mock: { calls: { type: string }[][] } }) => ask.mock.calls.map(([request]) => request!.type);

test("an image that is dropped shows its desk, and only the button adds it", async () => {
  const { ask } = await start();
  await drop();
  expect(dialog()!.textContent).toContain("1 window left out");
  expect(dialog()!.textContent).toContain("Left out because they aren't installed: Tool");
  expect(asked(ask)).toEqual(["readDesk"]);
  await click("Figma");
  await click("Add workspace");
  expect(ask).toHaveBeenLastCalledWith({ type: "addDesk", link: LINK, name: "Received", apps: ["zed", "chrome"] });
  expect(dialog()).toBeNull();
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Received");
});

test("closing the dialog leaves everything as it was", async () => {
  const { ask } = await start();
  await drop();
  await click("Close");
  expect(dialog()).toBeNull();
  expect(asked(ask)).toEqual(["readDesk"]);
});

test("an image can be pasted, or chosen for a new workspace", async () => {
  await start();
  await act(async () => void fireEvent.paste(window, { clipboardData: files }));
  expect(dialog()).not.toBeNull();
  await click("Close");
  await click("New workspace (⌘N)");
  await act(
    async () => void fireEvent.change(screen.getByLabelText("Open a shared image…"), { target: { files: [image] } }),
  );
  expect(dialog()).not.toBeNull();
});

test("an image without a desk says so", async () => {
  vi.mocked(readCode).mockResolvedValue(null);
  const { ask } = await start();
  await drop();
  expect(dialog()).toBeNull();
  expect(document.querySelector(".toasts")!.textContent).toMatch(/no Lapstead workspace/);
  expect(asked(ask)).toEqual([]);
});

test("while an image is held over the window it says what will happen, and text is left alone", async () => {
  await start();
  const over = (dataTransfer: object) => act(async () => fireEvent.dragOver(window, { dataTransfer }));
  await over({ types: ["text/plain"], files: [] });
  expect(document.querySelector(".status")!.textContent).not.toMatch(/Drop the image/);
  await over(files);
  expect(document.querySelector(".status")!.textContent).toMatch(/Drop the image/);
});

test("nothing is taken while another dialog is open", async () => {
  const { ask } = await start();
  await click("Settings");
  await drop();
  expect(asked(ask)).toEqual([]);
});

test("an app that is named like something every object has is not installed", async () => {
  const { desk } = await start();
  const sample = fakeDesk(new URLSearchParams());
  vi.spyOn(desk, "ask").mockImplementation((async (request: Parameters<typeof sample.ask>[0]) => {
    const reply = await sample.ask(request);
    if (request.type !== "readDesk") return reply;
    const { windows, ...found } = reply.value as unknown as ReceivedDesk;
    const [first, ...rest] = windows;
    return { ...reply, value: { ...found, windows: [{ ...first, bundleId: "constructor", app: "Odd" }, ...rest] } };
  }) as typeof sample.ask);
  await drop();
  expect(dialog()!.textContent).toMatch(/aren't installed: .*Odd/);
});

test("a desk that is read while another dialog opens waits until that one closes", async () => {
  let finish = (_: string) => {};
  vi.mocked(readCode).mockReturnValue(new Promise((resolve) => (finish = resolve)));
  await start();
  await drop();
  await click("Settings");
  await act(async () => finish(LINK));
  expect(dialog()).toBeNull();
  await click("Close");
  expect(dialog()).not.toBeNull();
});

const pasteText = (text: string, on: Element | Window = window) =>
  act(async () => void fireEvent.paste(on, { clipboardData: { files: [], getData: () => text } }));

test("a link can be pasted, with the message around it", async () => {
  const { ask } = await start();
  await pasteText(`Look at my desk: ${LINK}\nNice, isn't it?`);
  expect(ask).toHaveBeenCalledExactlyOnceWith({ type: "readDesk", link: LINK });
  expect(dialog()).not.toBeNull();
});

test("other text that is pasted does nothing, and a link in a text field stays there", async () => {
  const { ask } = await start();
  await pasteText("https://example.com/#section");
  const field = document.body.appendChild(document.createElement("input"));
  await pasteText(LINK, field);
  field.remove();
  expect(asked(ask)).toEqual([]);
});

test("a link that opens the app shows its desk and adds nothing", async () => {
  const { ask } = await start();
  await act(async () => openLink(LINK));
  expect(dialog()).not.toBeNull();
  expect(asked(ask)).toEqual(["readDesk"]);
});

test("a link that comes while another dialog is open waits until that one closes", async () => {
  await start();
  await click("Settings");
  await act(async () => openLink(LINK));
  expect(dialog()).toBeNull();
  await click("Close");
  expect(dialog()).not.toBeNull();
});

test("a second link takes the place of the first, with all of its apps", async () => {
  await start();
  await act(async () => openLink(LINK));
  await click("Figma");
  await act(async () => openLink(`${LINK}AA`));
  expect(screen.getByRole("button", { name: "Figma" }).getAttribute("aria-pressed")).toBe("true");
});

test("on Windows no desk of others is taken, and a dropped file doesn't replace the app", async () => {
  const { ask } = await start("windows");
  const event = createEvent.drop(window, { dataTransfer: files });
  await act(async () => void fireEvent(window, event));
  await act(async () => void fireEvent.paste(window, { clipboardData: files }));
  expect(event.defaultPrevented).toBe(true);
  expect(asked(ask)).toEqual([]);
  await click("New workspace (Ctrl+N)");
  expect(screen.queryByLabelText("Open a shared image…")).toBeNull();
});
