/** The QR code in the picture of a desk. What makes and reads it is only loaded once someone needs it. */

/** On a picture a social network made half as wide, the parts of a larger code would be too small to read. */
const MOST_PARTS = 77;
const LARGEST_FILE = 50_000_000;
/** In pixels. A small file can hold an image that would fill the memory. */
const LARGEST_IMAGE = 100_000_000;
/** An image can be made so that reading it takes minutes. Real ones take well under a second. In milliseconds. */
const PATIENCE = 5000;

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
  if (file.size > LARGEST_FILE || (await pixelsOf(file)) > LARGEST_IMAGE) return null;
  // Strangers make these images, so they are read where they can't hold up the app, and can be stopped.
  const reader = new Worker(new URL("./qr.worker.ts", import.meta.url), { type: "module" });
  try {
    return await new Promise((resolve) => {
      reader.onmessage = (e: MessageEvent<string | null>) => resolve(e.data);
      reader.onerror = () => resolve(null);
      setTimeout(() => resolve(null), PATIENCE);
      reader.postMessage(file);
    });
  } finally {
    reader.terminate();
  }
}

/** Browsers know the size of an image before they unpack it. None for a file that is no image. */
async function pixelsOf(file: Blob): Promise<number> {
  const url = URL.createObjectURL(file);
  try {
    return await new Promise((resolve) => {
      const image = new Image();
      image.onload = () => resolve(image.naturalWidth * image.naturalHeight);
      image.onerror = () => resolve(0);
      image.src = url;
    });
  } finally {
    URL.revokeObjectURL(url);
  }
}
