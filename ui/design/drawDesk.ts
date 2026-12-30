import { drawDisplay, drawMug, drawPlant, drawRoom, drawWindow, type Context } from "./deskParts";
import type { Rect } from "./map";
import { MOODS, type Colors, type Mood } from "./moods";

/** Displays on a desk whose top is at y = 0, with windows on them. In points, like everything on displays. */
export type Scene = {
  area: Rect;
  displays: { rect: Rect; laptop: boolean }[];
  /** `on` is the display it is on. */
  windows: { app: string; rect: Rect; on: Rect }[];
};
export type Shape = "wide" | "square";

/** `units` is how high the picture is in units, and `deskTop` the share of that above the edge of the desk. */
export const SHAPES: Record<Shape, { width: number; height: number; units: number; deskTop: number }> = {
  wide: { width: 2400, height: 1350, units: 1080, deskTop: 0.755 },
  square: { width: 2000, height: 2000, units: 1300, deskTop: 0.725 },
};

export type Look = {
  mood: Mood;
  shape: Shape;
  /** App icons by the `app` of a window. */
  icons: Record<string, CanvasImageSource>;
  logo?: CanvasImageSource;
  name: string;
  link: string;
};

/**
 * Prepares the picture and returns what draws it on the canvas, with the windows as far in as `progress` says,
 * from 0 to 1. Everything behind the windows is drawn only once, because its large shadows take time.
 */
export function prepareDesk(canvas: HTMLCanvasElement, scene: Scene, look: Look): (progress: number) => void {
  const { width: W, height: H, units, deskTop } = SHAPES[look.shape];
  const colors = MOODS[look.mood];
  const u = H / units;
  const edge = H * deskTop;
  /** Where things stand, a little in front of the edge at the wall. */
  const floor = edge + 62 * u;
  const { area } = scene;
  // A laptop alone would fill the picture without the last limit.
  const scale = Math.min((W * 0.72) / area.w, (floor - 84 * u) / area.h, (560 * u) / 982);
  const left = (W - area.w * scale) / 2;
  const right = W - left;
  const place = (r: Rect): Rect => ({
    x: left + (r.x - area.x) * scale,
    y: floor + r.y * scale,
    w: r.w * scale,
    h: r.h * scale,
  });

  const behind = document.createElement("canvas");
  [behind.width, behind.height] = [W, H];
  const b = behind.getContext("2d")!;
  drawRoom(b, W, H, edge, colors, u, look.mood === "night");
  drawPlant(b, right + left * 0.44, floor - 8 * u, u * Math.min(1.05, left / (280 * u)), colors);
  drawMug(b, left * 0.56, floor + 34 * u, u, colors);
  const displays = scene.displays.map((d) => ({ ...d, rect: place(d.rect) }));
  // Laptops stand in front, and a display above another one stands behind it.
  displays.sort((one, other) => Number(one.laptop) - Number(other.laptop) || one.rect.y - other.rect.y);
  for (const d of displays) drawDisplay(b, d.rect, d.laptop, floor, u, colors);
  drawSignature(b, W, H, u, look, colors);

  // Smaller windows go on top, like on the map.
  const windows = scene.windows.map((w) => ({ rect: place(w.rect), on: place(w.on), icon: look.icons[w.app] }));
  windows.sort((one, other) => other.rect.w * other.rect.h - one.rect.w * one.rect.h);
  const c = canvas.getContext("2d")!;
  return (progress) => {
    c.drawImage(behind, 0, 0);
    windows.forEach((w, i) => {
      const own = Math.min(1, (progress - (i / windows.length) * LAST_START) / (1 - LAST_START));
      if (own > 0) drawWindow(c, w.rect, w.on, w.icon, settle(own), Math.min(1, own * 3), u, colors);
    });
  };
}

/** The windows start one after the other until here, and each takes the rest of the time. */
const LAST_START = 0.55;

/** Goes a little too far and comes back, like `--settle` in design.css. */
const settle = (progress: number) => 1 + 2.2 * (progress - 1) ** 3 + 1.2 * (progress - 1) ** 2;

/** Where the picture comes from, for whoever sees it. */
function drawSignature(c: Context, W: number, H: number, u: number, { logo, name, link }: Look, colors: Colors) {
  const y = H - 66 * u;
  const font = (weight: number, size: number) =>
    `${weight} ${size * u}px system-ui, -apple-system, "Helvetica Neue", Inter, sans-serif`;
  c.textBaseline = "middle";
  c.fillStyle = colors.ink;
  if (logo) c.drawImage(logo, 52 * u, y - 31 * u, 62 * u, 62 * u);
  c.font = font(700, 34);
  c.textAlign = "left";
  c.fillText(name, 126 * u, y);
  c.font = font(500, 27);
  c.textAlign = "right";
  c.globalAlpha = 0.86;
  c.fillText(link, W - 60 * u, y);
  c.globalAlpha = 1;
}
