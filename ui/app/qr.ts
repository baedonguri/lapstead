/** The QR code in the picture of a desk. The package for it is only loaded once someone needs it. */

/** On a picture a social network made half as wide, the parts of a larger code would be too small to read. */
const MOST_PARTS = 77;
/** The longest side the reader takes, in pixels. */
const LONGEST = 4096;
/** Larger ones than this are read in smaller, which is faster and no less certain. */
const ENOUGH = 2400;
const LARGEST_FILE = 50_000_000;

/** The dark parts of the code by row, or null for a text that is too long for a picture. */
export async function codeOf(text: string): Promise<boolean[][] | null> {
  const { encodeQR } = await import("qr");
  // Pictures get smaller on their way but not dirty, so large parts help more than spare ones.
  const framed = encodeQR(text, "raw", { ecc: "low", border: 1 });
  const rows = framed.slice(1, -1).map((row) => row.slice(1, -1));
  return rows.length <= MOST_PARTS ? rows : null;
}

/** The text of the code in an image. Null when there is none, or the file is no image. */
export async function readCode(file: Blob): Promise<string | null> {
  if (file.size > LARGEST_FILE) return null;
  const [{ decodeQR }, image] = await Promise.all([import("qr/decode.js"), createImageBitmap(file).catch(() => null)]);
  if (!image) return null;
  const side = Math.max(image.width, image.height);
  try {
    // Every size helps with other flaws. In small images the parts of the code only get large enough when doubled.
    for (const scale of [Math.min(1, ENOUGH / side), Math.min(2, LONGEST / side)]) {
      const [width, height] = [image.width, image.height].map((v) => Math.max(1, Math.floor(v * scale))) as [
        number,
        number,
      ];
      const canvas = document.createElement("canvas");
      Object.assign(canvas, { width, height });
      const context = canvas.getContext("2d", { willReadFrequently: true })!;
      context.drawImage(image, 0, 0, width, height);
      try {
        return decodeQR(context.getImageData(0, 0, width, height));
      } catch {
        // It throws when it finds nothing.
      }
    }
    return null;
  } finally {
    image.close();
  }
}
