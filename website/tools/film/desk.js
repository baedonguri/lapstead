/**
 * What happens on the displays when a monitor is connected, drawn from the front: the app can't be filmed doing it, since
 * it moves the windows of a real Mac. The times and ways are those of `crates/core/src/scene.rs`, so a change there
 * belongs here, too. The colors are those of the wooden room in `ui/design/design.css`.
 */
import { fakeIcon } from "/ui/bridge/fakeIcons.ts";

const NEXT = 0.095;
const APPEAR = 0.2;
const FLY = 0.56;
const OPEN = 0.26;
const FADE = 0.24;
const TRAIL = [
  [0.09, 0.12],
  [0.045, 0.28],
  [0, 1],
];

/** When things start, in seconds. The desk ends as it began. */
const PLUG = 1.6;
const SCENE = 3.2;
const UNPLUG = 7.8;
export const LENGTH = 9.4;
/** When the next words are said. */
export const WORDS = [0, PLUG, SCENE, SCENE + 1.55, UNPLUG];

/** All sizes are in points of the displays, and `FLOOR` is where they stand on the picture: the laptop alone, and both. */
const MONITOR = [2560, 1440];
const LAPTOP = [1512, 982];
const GAP = 130;
const FOOT = 250;
const FLOOR = [612, 566];
const NEAR = 0.52;
const FAR = 0.236;

/** [display, x, y, width, height] in shares of the display. */
const WINDOWS = {
  chrome: { pile: [0.04, 0.09, 0.64, 0.62], home: ["laptop", 0, 0, 0.5, 1] },
  zed: { pile: [0.15, 0.17, 0.64, 0.62], home: ["laptop", 0.5, 0, 0.5, 1] },
  notion: { pile: [0.26, 0.25, 0.62, 0.62], home: ["monitor", 0, 0, 0.5, 1] },
  iterm: { pile: [0.37, 0.34, 0.58, 0.58], home: ["monitor", 0.5, 0, 0.5, 1] },
};
const MENU_BAR = 32;
/** The app draws them at 128 points, which would be hard to see in a film this small. */
const ICON = 220;

const bars = (x, y, widths, color, step, h = 10) =>
  widths
    .map((w, i) => `<rect x="${x}" y="${y + i * step}" width="${w}" height="${h}" rx="${h / 2}" fill="${color}"/>`)
    .join("");
/** The color of each window and what is in it, in points. */
const LOOKS = {
  chrome: [
    "#fff",
    `<path d="M0 0h2000v44H0z" fill="#dfe3ea"/><rect x="92" y="10" width="200" height="34" rx="8" fill="#fff"/>
    <rect x="24" y="56" width="900" height="28" rx="14" fill="#eef0f4"/>
    <rect x="48" y="124" width="560" height="200" rx="14" fill="#4285f4"/><rect x="632" y="124" width="560" height="200" rx="14" fill="#a9c7fa"/>
    ${bars(48, 370, [900, 1040, 760, 980, 540], "#cfd3da", 44, 16)}<rect x="48" y="620" width="1144" height="360" rx="14" fill="#eef0f4"/>
    ${bars(48, 1030, [860, 1000, 700], "#cfd3da", 44, 16)}`,
  ],
  zed: [
    "#22252b",
    `<path d="M0 0h230v2000H0z" fill="#1b1d22"/>${bars(32, 80, [120, 150, 104, 160, 130, 96, 140, 110], "#565d6b", 40, 12)}
    ${bars(280, 80, [240, 400, 320], "#7aa2f7", 40, 12)}${bars(320, 200, [480, 350, 560, 250, 430, 320], "#9ece6a", 40, 12)}
    ${bars(280, 440, [160, 380, 510, 300, 460], "#c0a5e8", 40, 12)}${bars(320, 640, [520, 340, 420, 600, 280, 450, 380], "#e5c07b", 40, 12)}
    ${bars(280, 920, [220, 420, 360, 540, 300], "#7aa2f7", 40, 12)}`,
  ],
  notion: [
    "#fff",
    `<path d="M0 0h200v2000H0z" fill="#f4f2ef"/>${bars(30, 80, [110, 130, 96, 124, 108], "#c4c0ba", 40, 12)}
    <rect x="250" y="90" width="300" height="34" rx="8" fill="#37352f"/>${bars(250, 164, [820, 900, 760, 860, 480, 800, 880, 420, 840, 760, 900, 520], "#d0ccc6", 42, 13)}<rect x="250" y="700" width="900" height="300" rx="14" fill="#f4f2ef"/>${bars(250, 1050, [860, 780, 900, 400], "#d0ccc6", 42, 13)}`,
  ],
  iterm: [
    "#151618",
    bars(
      32,
      76,
      [280, 520, 420, 210, 560, 150, 470, 310, 380, 240, 610, 330, 480, 180, 540, 260, 430, 350, 590, 220, 300, 460],
      "#5fd38a",
      38,
      12,
    ),
  ],
};
const LIGHTS = ["#ff5f57", "#febc2e", "#28c840"].map(
  (c, i) => `<circle cx="${26 + i * 24}" cy="24" r="8" fill="${c}"/>`,
);

const STYLE = `
#wall, #table { position: absolute; inset: 0; }
#wall { background: radial-gradient(60% 70% at 22% 0%, #fff3d9, transparent 75%), linear-gradient(#eed9c5, #dfc0a3); }
#table { background: linear-gradient(#b47a4b, #a8693c); box-shadow: inset 0 2px 0 rgb(255 255 255 / 0.16); }
#words { color: #2d1005; }
.display { position: absolute; transform-origin: 0 0; }
.glass { position: absolute; inset: 0; border-radius: 22px; overflow: hidden; background: #08080a;
  box-shadow: 0 0 0 20px #1d1d20, 0 0 0 24px #4b4b51, 0 70px 110px -30px rgb(0 0 0 / 0.4); }
.glass i { position: absolute; inset: 0; background: linear-gradient(rgb(255 255 255 / 0.55) ${MENU_BAR}px, transparent 0),
  radial-gradient(90% 110% at 100% 100%, #ff8d50, transparent 70%), linear-gradient(#fde3cd, #f9c39b); }
.monitor::before { content: ""; position: absolute; left: 43%; width: 14%; top: 101%; height: 180px; background: linear-gradient(#a9a9b1, #d2d2d8); }
.monitor::after { content: ""; position: absolute; left: 34%; width: 32%; top: ${1440 + 190}px; height: 30px; border-radius: 15px;
  background: linear-gradient(#e4e4e8, #b0b0b8); }
.laptop::after { content: ""; position: absolute; left: -70px; right: -70px; top: ${982 + 22}px; height: 40px; border-radius: 4px 4px 40px 40px;
  background: linear-gradient(#e4e4e8, #a9a9b2); }
.window { position: absolute; overflow: hidden; border-radius: 16px; box-shadow: 0 0 0 1.5px rgb(0 0 0 / 0.25), 0 24px 60px -16px rgb(0 0 0 / 0.5); }
.window svg { position: absolute; width: 2000px; height: 2000px; }
.sheet { position: absolute; border-radius: 16px; background: #fff; box-shadow: 0 24px 60px -16px rgb(0 0 0 / 0.5); }
.icon { position: absolute; width: ${ICON}px; height: ${ICON}px; margin: ${-ICON / 2}px 0 0 ${-ICON / 2}px; }
#air, #below { position: absolute; left: 0; top: 0; transform-origin: 0 0; }`;

const clamp = (t) => Math.min(1, Math.max(0, t));
const soft = (t) => (t < 0.5 ? 4 * t ** 3 : 1 - (2 - 2 * t) ** 3 / 2);
const pop = (t) => (t < 0.7 ? (1.18 * t) / 0.7 : 1.18 - (0.18 * (t - 0.7)) / 0.3);
const mix = (a, b, t) => a + (b - a) * t;
const make = (into, name, html = "") => {
  const el = document.createElement("div");
  el.className = name;
  el.innerHTML = html;
  into.append(el);
  return el;
};

export function desk(body) {
  body.insertAdjacentHTML(
    "beforeend",
    `<style>${STYLE}</style><div id="wall"></div><div id="table"></div><div id="below"></div><div id="air"></div>`,
  );
  const [table, below, air] = body.querySelectorAll("#table, #below, #air");
  const monitor = make(below, "display monitor", '<div class="glass"><i></i></div>');
  const laptop = make(below, "display laptop", '<div class="glass"><i></i></div>');
  const ids = Object.keys(WINDOWS);
  const parts = ids.map((id) => {
    const [color, inside] = LOOKS[id];
    const el = make(below, "window", `<svg viewBox="0 0 2000 2000">${inside}${LIGHTS.join("")}</svg>`);
    el.style.background = color;
    return { id, el };
  });
  for (const part of parts) part.sheet = make(air, "sheet");
  for (const part of parts)
    part.icons = TRAIL.map(() => {
      const el = Object.assign(document.createElement("img"), { className: "icon", src: fakeIcon(part.id) });
      air.append(el);
      return el;
    });
  const put = (el, { x, y, w, h }) =>
    Object.assign(el.style, { left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` });

  const covers = (ids.length - 1) * NEXT + APPEAR + FLY + OPEN;

  return (time) => {
    // The laptop is alone and near, then it makes room for the monitor.
    const both = soft(clamp((time - PLUG) / 0.8)) - soft(clamp((time - UNPLUG - 0.15) / 0.8));
    const k = mix(NEAR, FAR, both);
    const wide = mix(LAPTOP[0], MONITOR[0] + GAP + LAPTOP[0], both);
    const at = { x: (1080 - wide * k) / 2, y: mix(...FLOOR, both) };
    // Its edge is at the back, a little above where the displays stand.
    table.style.top = `${at.y - 34}px`;
    for (const el of [below, air]) el.style.transform = `translate(${at.x}px, ${at.y}px) scale(${k})`;
    const on = {
      laptop: { x: wide - LAPTOP[0], y: -LAPTOP[1] - 60, w: LAPTOP[0], h: LAPTOP[1] },
      monitor: { x: wide - LAPTOP[0] - GAP - MONITOR[0], y: -MONITOR[1] - FOOT, w: MONITOR[0], h: MONITOR[1] },
    };
    put(laptop, on.laptop);
    put(monitor, on.monitor);
    monitor.style.opacity = clamp((time - PLUG - 0.45) / 0.3) * (1 - clamp((time - UNPLUG) / 0.35));
    monitor.querySelector("i").style.opacity = clamp((time - PLUG - 0.9) / 0.3);

    const rect = ([name, x, y, w, h]) => {
      const d = on[name];
      const high = d.h - MENU_BAR;
      return { x: d.x + x * d.w, y: d.y + MENU_BAR + y * high, w: w * d.w, h: h * high };
    };
    const own = time - SCENE;
    const isHome = own >= covers && time < UNPLUG + 0.35;
    // Without the monitor its windows are on the laptop again. They are away while that happens.
    const seen =
      time < UNPLUG
        ? 1
        : time < UNPLUG + 0.35
          ? 1 - clamp((time - UNPLUG) / 0.25)
          : clamp((time - UNPLUG - 0.75) / 0.3);
    // The scene fades as one.
    air.style.opacity = 1 - clamp((own - covers) / FADE);
    air.style.display = own < 0 || own > covers + FADE ? "none" : "";
    parts.forEach(({ id, el, sheet, icons }, i) => {
      const { pile, home } = WINDOWS[id];
      const from = rect(["laptop", ...pile]);
      const to = rect(home);
      put(el, isHome ? to : from);
      el.style.opacity = seen;

      const [a, b] = [from, to].map((r) => [r.x + r.w / 2, r.y + r.h / 2]);
      const rise = 0.1 * Math.hypot(b[0] - a[0], b[1] - a[1]);
      icons.forEach((icon, n) => {
        const [late, strong] = TRAIL[n];
        const mine = own - i * NEXT - late;
        const t = clamp((mine - APPEAR) / FLY);
        const way = soft(t);
        const size = mine < APPEAR ? pop(clamp(mine / APPEAR)) : 1 + 0.25 * Math.sin(Math.PI * t);
        icon.style.left = `${mix(a[0], b[0], way)}px`;
        icon.style.top = `${mix(a[1], b[1], way) - 4 * rise * way * (1 - way)}px`;
        icon.style.transform = `scale(${size})`;
        icon.style.opacity = strong;
      });

      const opened = clamp((own - i * NEXT - APPEAR - FLY) / OPEN);
      const done = 1 - (1 - opened) ** 3;
      const [w, h] = [to.w, to.h].map((full) => mix(Math.min(ICON * 0.9, full), full, done));
      put(sheet, { x: b[0] - w / 2, y: b[1] - h / 2, w, h });
      sheet.style.opacity = opened > 0 ? 1 : 0;
    });
  };
}
