import type { Rect } from "./map";
import type { Colors } from "./moods";

/* What the picture of a desk is made of. `u` is one unit of the picture: a pixel in one that is 1080 high. */

export type Context = CanvasRenderingContext2D;
const box = (c: Context, x: number, y: number, w: number, h: number, r: number | number[]) => {
  c.beginPath();
  c.roundRect(x, y, w, h, r);
};
const fade = (c: Context, y0: number, y1: number, colors: string[]) => {
  const g = c.createLinearGradient(0, y0, 0, y1);
  colors.forEach((color, i) => g.addColorStop(i / (colors.length - 1), color));
  return g;
};
/** Draws with a shadow below, and leaves none behind. */
const lifted = (c: Context, blur: number, y: number, alpha: number, draw: () => void) => {
  c.save();
  c.shadowColor = `rgb(20 6 0 / ${alpha})`;
  c.shadowBlur = blur;
  c.shadowOffsetY = y;
  draw();
  c.restore();
};

export function drawRoom(
  c: Context,
  W: number,
  H: number,
  deskTop: number,
  colors: Colors,
  u: number,
  hasStars: boolean,
) {
  c.fillStyle = fade(c, 0, deskTop, colors.wall);
  c.fillRect(0, 0, W, deskTop);
  if (hasStars) {
    c.fillStyle = "#fff";
    for (let i = 0; i < 46; i++) {
      c.globalAlpha = 0.25 + ((i * 37) % 50) / 80;
      c.beginPath();
      c.arc((W * ((i * 83) % 199)) / 199, deskTop * 0.86 * (((i * 47) % 101) / 101), (1.2 + (i % 3) * 0.7) * u, 0, 7);
      c.fill();
    }
    c.globalAlpha = 1;
  }
  const radius = Math.min(W * 0.36, deskTop * 0.66);
  const y = deskTop - radius * 0.62;
  for (const [grow, alpha] of [
    [1.34, 0.14],
    [1.16, 0.2],
  ] as const) {
    c.globalAlpha = alpha;
    c.fillStyle = colors.disc[0];
    c.beginPath();
    c.arc(W / 2, y, radius * grow, 0, 7);
    c.fill();
  }
  c.globalAlpha = 1;
  c.fillStyle = fade(c, y - radius, y + radius, colors.disc);
  c.beginPath();
  c.arc(W / 2, y, radius, 0, 7);
  c.fill();
  c.fillStyle = fade(c, deskTop, H, colors.desk);
  c.fillRect(0, deskTop, W, H - deskTop);
  c.fillStyle = colors.edge;
  c.fillRect(0, deskTop, W, 5 * u);
}

export function drawDisplay(c: Context, r: Rect, laptop: boolean, floor: number, u: number, colors: Colors) {
  const f = 9 * u;
  const middle = r.x + r.w / 2;
  if (!laptop) {
    // One that stands over another display needs a foot that can be seen next to it.
    const isHigh = floor - r.y - r.h > 160 * u;
    const foot = isHigh ? r.w * 0.62 : Math.min(r.w * 0.34, 260 * u);
    const neck = Math.min(r.w * 0.1, 76 * u);
    c.fillStyle = fade(c, r.y + r.h, floor, ["#85858d", "#c9c9d0"]);
    c.fillRect(middle - neck / 2, r.y + r.h, neck, floor - r.y - r.h - 4 * u);
    lifted(c, 18 * u, 10 * u, 0.4, () => {
      c.fillStyle = fade(c, floor - 8 * u, floor + 4 * u, ["#f0f0f3", "#a9a9b2"]);
      box(c, middle - foot / 2, floor - 8 * u, foot, 12 * u, [6 * u, 6 * u, 3 * u, 3 * u]);
      c.fill();
    });
  }
  lifted(c, 44 * u, 22 * u, 0.38, () => {
    c.fillStyle = "#17171a";
    box(c, r.x - f, r.y - f, r.w + 2 * f, r.h + 2 * f, 15 * u);
    c.fill();
  });
  c.strokeStyle = "rgb(255 255 255 / 0.28)";
  c.lineWidth = 1.5 * u;
  c.stroke();
  const g = c.createLinearGradient(r.x, r.y, r.x + r.w * 0.5, r.y + r.h);
  colors.screen.forEach((color, i) => g.addColorStop(i / 2, color));
  c.fillStyle = g;
  box(c, r.x, r.y, r.w, r.h, 7 * u);
  c.fill();
  if (!laptop) return;
  const y = r.y + r.h + f;
  lifted(c, 20 * u, 12 * u, 0.45, () => {
    c.fillStyle = fade(c, y, y + 17 * u, ["#f2f2f5", "#9f9fa9"]);
    box(c, r.x - 34 * u, y, r.w + 68 * u, 17 * u, [3 * u, 3 * u, 14 * u, 14 * u]);
    c.fill();
  });
  c.fillStyle = "rgb(0 0 0 / 0.22)";
  box(c, middle - 48 * u, y, 96 * u, 6 * u, [0, 0, 6 * u, 6 * u]);
  c.fill();
}

export function drawWindow(
  c: Context,
  r: Rect,
  on: Rect,
  icon: CanvasImageSource | undefined,
  size: number,
  alpha: number,
  u: number,
  colors: Colors,
) {
  c.save();
  // A window may hang over the edge of its display, but not in a picture.
  box(c, on.x, on.y, on.w, on.h, 7 * u);
  c.clip();
  c.globalAlpha = alpha;
  c.translate(r.x + r.w / 2, r.y + r.h / 2);
  c.scale(size, size);
  const gap = 4 * u;
  const [w, h] = [r.w - gap * 2, r.h - gap * 2];
  const [x, y] = [-w / 2, -h / 2];
  const bar = Math.min(26 * u, h * 0.16);
  lifted(c, 22 * u, 9 * u, 0.34, () => {
    c.fillStyle = colors.pane;
    box(c, x, y, w, h, 9 * u);
    c.fill();
  });
  c.fillStyle = colors.bar;
  box(c, x, y, w, bar, [9 * u, 9 * u, 0, 0]);
  c.fill();
  ["#ff5f57", "#febc2e", "#28c840"].forEach((color, i) => {
    c.fillStyle = color;
    c.beginPath();
    c.arc(x + bar * (0.62 + i * 0.62), y + bar / 2, bar * 0.19, 0, 7);
    c.fill();
  });
  // Without its icon a window stays, empty: it is still part of how the desk is laid out.
  if (icon) {
    const side = Math.min(150 * u, Math.max(50 * u, Math.min(w, h - bar) * 0.46), (h - bar) * 0.86, w * 0.86);
    lifted(c, 14 * u, 6 * u, 0.24, () => c.drawImage(icon, -side / 2, bar / 2 - side / 2, side, side));
  }
  c.restore();
}

export function drawPlant(c: Context, x: number, y: number, u: number, colors: Colors) {
  const leaf = (angle: number, length: number, color: string) => {
    c.save();
    c.translate(x, y - 78 * u);
    c.rotate((angle * Math.PI) / 180);
    c.fillStyle = color;
    c.beginPath();
    c.moveTo(0, 0);
    c.bezierCurveTo(-46 * u, -length * 0.35 * u, -30 * u, -length * 0.85 * u, 0, -length * u);
    c.bezierCurveTo(30 * u, -length * 0.85 * u, 46 * u, -length * 0.35 * u, 0, 0);
    c.fill();
    c.strokeStyle = "rgb(255 255 255 / 0.18)";
    c.lineWidth = 2.5 * u;
    c.beginPath();
    c.moveTo(0, -8 * u);
    c.lineTo(0, -length * 0.86 * u);
    c.stroke();
    c.restore();
  };
  for (const [angle, length] of [
    [-52, 130],
    [50, 136],
    [-4, 210],
  ] as const)
    leaf(angle, length, colors.leaf[0]);
  for (const [angle, length] of [
    [-27, 178],
    [25, 186],
  ] as const)
    leaf(angle, length, colors.leaf[1]);
  lifted(c, 18 * u, 8 * u, 0.35, () => {
    c.fillStyle = colors.pot;
    c.beginPath();
    c.moveTo(x - 50 * u, y - 86 * u);
    c.lineTo(x + 50 * u, y - 86 * u);
    c.lineTo(x + 38 * u, y);
    c.lineTo(x - 38 * u, y);
    c.fill();
  });
  c.fillStyle = "rgb(0 0 0 / 0.1)";
  c.fillRect(x - 50 * u, y - 86 * u, 100 * u, 12 * u);
}

export function drawMug(c: Context, x: number, y: number, u: number, colors: Colors) {
  c.strokeStyle = colors.mug;
  c.lineWidth = 10 * u;
  c.beginPath();
  c.arc(x - 34 * u, y - 38 * u, 19 * u, 0, 7);
  c.stroke();
  lifted(c, 16 * u, 8 * u, 0.35, () => {
    c.fillStyle = colors.mug;
    box(c, x - 34 * u, y - 76 * u, 68 * u, 76 * u, [5 * u, 5 * u, 18 * u, 18 * u]);
    c.fill();
  });
  c.fillStyle = "rgb(0 0 0 / 0.12)";
  box(c, x - 34 * u, y - 76 * u, 68 * u, 8 * u, [5 * u, 5 * u, 0, 0]);
  c.fill();
}
