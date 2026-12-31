// @vitest-environment jsdom
import { afterEach, expect, test, vi } from "vitest";
import { codeOf, readCode } from "./qr";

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
  const context = { drawImage() {}, getImageData };
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(context as never);
}

test("the code in an image leads back to the link, also when its parts are tiny", async () => {
  const code = await codeOf(LINK);
  for (const size of [1, 2, 6]) {
    showImage(code!, size);
    expect(await readCode(new Blob())).toBe(LINK);
  }
});

test("a link that is too long for a picture has no code", async () => {
  expect(await codeOf(LINK + "A".repeat(400))).toBeNull();
});

test("an image without a code, and a file that is no image, have nothing to read", async () => {
  showImage([[false]], 100);
  expect(await readCode(new Blob())).toBeNull();
  vi.stubGlobal("createImageBitmap", () => Promise.reject(new Error("no image")));
  expect(await readCode(new Blob())).toBeNull();
});
