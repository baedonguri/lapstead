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

/** How files of photos and screenshots begin, by their type. A `?` stands for any byte. */
const PHOTOS: [type: string, start: string][] = [
  ["image/jpeg", "\xff\xd8\xff"],
  ["image/png", "\x89PNG\r\n\x1a\n"],
  ["image/gif", "GIF8"],
  ["image/webp", "RIFF????WEBP"],
  ["image/tiff", "II*\0"],
  ["image/tiff", "MM\0*"],
  ["image/avif", "????ftypavif"],
  ["image/heic", "????ftyphei"],
  ["image/heic", "????ftypmif1"],
];

/** The same file with the type its first bytes show, whatever it says about itself. Null when it is no photo. */
async function photoOf(file: Blob): Promise<Blob | null> {
  const first = new Uint8Array(await file.slice(0, 12).arrayBuffer());
  const isStart = (start: string) =>
    Array.from(start).every((char, i) => i < first.length && (char === "?" || first[i] === char.charCodeAt(0)));
  const type = PHOTOS.find(([, start]) => isStart(start))?.[0];
  return type ? new Blob([file], { type }) : null;
}

/** The text of the code in an image. Null when there is none, or the file is no photo. */
export async function readCode(file: Blob): Promise<string | null> {
  const photo = file.size <= LARGEST_FILE && (await photoOf(file));
  if (!photo) return null;
  let reader: Worker | undefined;
  let isOver = false;
  const reading = async () => {
    if ((await pixelsOf(photo)) > LARGEST_IMAGE || isOver) return null;
    // Strangers make these images, so they are read where they can't hold up the app, and can be stopped.
    const worker = (reader = new Worker(new URL("./qr.worker.ts", import.meta.url), { type: "module" }));
    return new Promise<string | null>((resolve) => {
      worker.onmessage = (e: MessageEvent<string | null>) => resolve(e.data);
      worker.onerror = () => resolve(null);
      worker.postMessage(photo);
    });
  };
  const giveUp = new Promise<null>((resolve) => setTimeout(() => resolve(null), PATIENCE));
  try {
    return await Promise.race([reading(), giveUp]);
  } finally {
    isOver = true;
    reader?.terminate();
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
