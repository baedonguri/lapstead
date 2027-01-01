// @vitest-environment jsdom
import { afterEach, expect, test, vi } from "vitest";
import { codeOf, readCode } from "./qr";
import { read } from "./qr.worker";

const LINK = `https://baedonguri.github.io/lapstead/#desk=${"Ab0-".repeat(30)}`;

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

/** jsdom can't read images. This stands for one with a code in it, whose parts are `size` pixels wide. */
function showImage(code: boolean[][], size: number) {
  const quiet = 4;
  const side = (code.length + 2 * quiet) * size;
  vi.stubGlobal("createImageBitmap", async () => ({ width: side, height: side, close() {} }));
  const getImageData = (_x: number, _y: number, width: number, height: number) => {
    const data = new Uint8ClampedArray(width * height * 4).fill(255);
    const at = (pixel: number) => Math.floor((pixel * side) / width / size) - quiet;
    for (let y = 0; y < height; y++)
      for (let x = 0; x < width; x++)
        if (code[at(y)]?.[at(x)]) data.fill(0, (y * width + x) * 4, (y * width + x) * 4 + 3);
    return { data, width, height };
  };
  vi.stubGlobal(
    "OffscreenCanvas",
    class {
      getContext = () => ({ drawImage() {}, getImageData });
    },
  );
}

test("the code in an image leads back to the link, also when its parts are tiny", async () => {
  const code = await codeOf(LINK);
  for (const size of [1, 2, 6]) {
    showImage(code!, size);
    expect(await read(new Blob())).toBe(LINK);
  }
});

test("a link that is too long for a picture has no code", async () => {
  expect(await codeOf(LINK + "A".repeat(400))).toBeNull();
});

test("an image without a code, and a file that is no image, have nothing to read", async () => {
  showImage([[false]], 100);
  expect(await read(new Blob())).toBeNull();
  vi.stubGlobal("createImageBitmap", () => Promise.reject(new Error("no image")));
  expect(await read(new Blob())).toBeNull();
});

/** A file that starts like this. */
const bytes = (text: string) => Uint8Array.from(text, (char) => char.charCodeAt(0));

/** Stands for what the browser does with a file: tells the size of its image, and reads it on another thread. */
function showReader(width: number, answer?: string) {
  const [started, ended] = [vi.fn<() => void>(), vi.fn<() => void>()];
  vi.stubGlobal(
    "Worker",
    class {
      constructor() {
        started();
      }
      onmessage = (_: object) => {};
      postMessage = () => answer && this.onmessage({ data: answer });
      terminate = ended;
    },
  );
  vi.stubGlobal(
    "Image",
    class {
      naturalWidth = width;
      naturalHeight = width;
      onload = () => {};
      set src(_: string) {
        queueMicrotask(() => this.onload());
      }
    },
  );
  Object.assign(URL, { createObjectURL: () => "blob:", revokeObjectURL() {} });
  return { started, ended };
}

const PNG = new Blob([bytes("\x89PNG\r\n\x1a\n")]);

test("an image is read on another thread, which ends with it", async () => {
  const { ended } = showReader(2400, LINK);
  expect(await readCode(PNG)).toBe(LINK);
  expect(ended).toHaveBeenCalledOnce();
});

test("an image that takes too long to read is given up", async () => {
  vi.useFakeTimers();
  const { ended } = showReader(2400);
  const reading = readCode(PNG);
  await vi.advanceTimersByTimeAsync(10_000);
  expect(await reading).toBeNull();
  expect(ended).toHaveBeenCalledOnce();
  vi.useRealTimers();
});

test("a small file with a huge image is not even unpacked", async () => {
  const { started } = showReader(30_000, LINK);
  expect(await readCode(PNG)).toBeNull();
  expect(started).not.toHaveBeenCalled();
});

test("only photos are opened, whatever a file says it is", async () => {
  const { started } = showReader(2400, LINK);
  const opened = vi.spyOn(URL, "createObjectURL");
  const drawing = `<svg xmlns="http://www.w3.org/2000/svg"/>`;
  for (const start of [drawing, `<?xml version="1.0"?>${drawing}`, "RIFF????WAVE", "\x89PN", ""])
    expect(await readCode(new Blob([bytes(start)], { type: "image/png" }))).toBeNull();
  expect(opened).not.toHaveBeenCalled();
  expect(started).not.toHaveBeenCalled();
  for (const [type, start] of [
    ["image/jpeg", "\xff\xd8\xff\xe0"],
    ["image/webp", "RIFF\x10\x00\x00\x00WEBPVP8 "],
    ["image/heic", "\x00\x00\x00\x18ftypheic"],
    ["image/tiff", "MM\x00*"],
  ] as const) {
    expect(await readCode(new Blob([bytes(start)], { type: "image/svg+xml" }))).toBe(LINK);
    expect(opened.mock.lastCall![0]).toMatchObject({ type });
  }
});

test("an image whose size takes too long to find is given up, and not read later", async () => {
  vi.useFakeTimers();
  const { started } = showReader(2400, LINK);
  let show = () => {};
  vi.stubGlobal(
    "Image",
    class {
      onload = () => {};
      set src(_: string) {
        show = () => this.onload();
      }
    },
  );
  const reading = readCode(PNG);
  await vi.advanceTimersByTimeAsync(10_000);
  expect(await reading).toBeNull();
  show();
  await vi.advanceTimersByTimeAsync(0);
  expect(started).not.toHaveBeenCalled();
  vi.useRealTimers();
});
