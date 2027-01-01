/** Finds the QR code in an image. Runs on its own thread, see `readCode`. */

import { decodeQR } from "qr/decode.js";

/** The longest side the reader takes, in pixels. */
const LONGEST = 4096;
/** Larger ones than this are read in smaller, which is faster and no less certain. */
const ENOUGH = 2400;

export async function read(file: Blob): Promise<string | null> {
  const image = await createImageBitmap(file).catch(() => null);
  if (!image) return null;
  const side = Math.max(image.width, image.height);
  // Every size helps with other flaws. In small images the parts of the code only get large enough when doubled.
  for (const scale of [Math.min(1, ENOUGH / side), Math.min(2, LONGEST / side)]) {
    const width = Math.max(1, Math.floor(image.width * scale));
    const height = Math.max(1, Math.floor(image.height * scale));
    const context = new OffscreenCanvas(width, height).getContext("2d", { willReadFrequently: true })!;
    context.drawImage(image, 0, 0, width, height);
    try {
      return decodeQR(context.getImageData(0, 0, width, height));
    } catch {
      // It throws when it finds nothing.
    }
  }
  return null;
}

self.onmessage = async (e: MessageEvent<Blob>) => self.postMessage(await read(e.data));
