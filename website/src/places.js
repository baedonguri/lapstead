/**
 * Three desks, one set of rules. Everything in a place is painted in its hue; only screens and windows are not.
 * 1 unit is 10 cm. `at` is [x, y, z] of a display and `turn` its angle. A window is [display, x, y, width, height]
 * in shares of that display. `above` is how far a display hangs above the one whose stand it shares. `mid` is the height the camera looks at, `plinth` the width, depth and corners of what
 * everything stands on, and `things` are the rest, by their name in desk.js.
 */
import GLYPHS from "./glyphs.json" with { type: "json" };

export const APPS = [
  { id: "chrome", name: "Chrome", color: "#4285F4", glyph: GLYPHS.chrome },
  { id: "zed", name: "Zed", color: "#084CCF", glyph: GLYPHS.zed },
  { id: "notion", name: "Notion", color: "#111111", glyph: GLYPHS.notion },
  { id: "iterm", name: "iTerm2", color: "#2b2b2b", glyph: GLYPHS.iterm },
  { id: "discord", name: "Discord", color: "#5865F2", glyph: GLYPHS.discord },
];
export const HUES = {
  home: { bg: "#ff7426", body: "#f06010", pale: "#ffa05a", deep: "#c93f00", ink: "#1a0d05" },
  office: { bg: "#2b55e6", body: "#2f5aee", pale: "#6e90ff", deep: "#1733a3", ink: "#ffffff", mug: "#ffd23c" },
  laptop: { bg: "#21ad7a", body: "#1fae79", pale: "#5fd3a8", deep: "#0a6f49", ink: "#04150e" },
};
export const LAPTOP = { w: 3.0, h: 1.95 };
export const PLACES = {
  home: {
    hue: HUES.home,
    mid: 2.05,
    plinth: [14.6, 6.6],
    things: [
      ["keyboard", 2.2, 0, 1.75, -0.04],
      ["mouse", 4.6, 0, 1.8, -0.1],
      ["mug", 6.1, 0, 1.5, 0.4],
    ],
    displays: { a: { size: [6.4, 3.62], at: [2.3, 3.1, -1.1], turn: -0.08 }, l: { at: [-3.9, 0, 0.9], turn: 0.3 } },
    windows: {
      chrome: ["a", 0, 0, 0.5, 1],
      zed: ["a", 0.5, 0, 0.5, 1],
      notion: ["l", 0, 0, 0.5, 1],
      iterm: ["l", 0.5, 0, 0.5, 0.5],
      discord: ["l", 0.5, 0.5, 0.5, 0.5],
    },
    pile: {
      chrome: ["l", 0.02, 0.0, 0.74, 0.74],
      zed: ["l", 0.22, 0.06, 0.72, 0.76],
      notion: ["l", 0.06, 0.2, 0.62, 0.74],
      iterm: ["l", 0.4, 0.34, 0.56, 0.54],
      discord: ["l", 0.24, 0.24, 0.52, 0.56],
    },
    mess: {
      chrome: ["a", 0.32, 0.04, 0.4, 0.5],
      zed: ["a", 0.03, 0.2, 0.42, 0.62],
      notion: ["a", 0.58, 0.34, 0.36, 0.56],
      iterm: ["l", 0.12, 0.1, 0.68, 0.6],
      discord: ["a", 0.24, 0.5, 0.36, 0.42],
    },
  },
  office: {
    hue: HUES.office,
    mid: 2.05,
    plinth: [17.6, 6.4],
    things: [
      ["keyboard", -0.7, 0, 1.75],
      ["mouse", 1.7, 0, 1.8, -0.1],
      ["mug", -3.4, 0, 1.75, 0.4],
    ],
    displays: {
      a: { size: [6.9, 3.9], at: [-0.7, 3.15, -1.1], turn: 0.02 },
      b: { size: [4.5, 5.06], at: [5.55, 3.72, -0.7], turn: -0.3 },
      l: { at: [-6.0, 0, 0.7], turn: 0.34 },
    },
    windows: {
      chrome: ["a", 0, 0, 0.5, 1],
      zed: ["a", 0.5, 0, 0.5, 1],
      notion: ["b", 0, 0, 1, 0.5],
      iterm: ["l", 0, 0, 1, 1],
      discord: ["b", 0, 0.5, 1, 0.5],
    },
  },
  laptop: {
    hue: HUES.laptop,
    mid: 1.35,
    plinth: [8.6, 8.6, 4.3],
    things: [["mug", 3.0, 0, 1.0, 0.5, 0.85]],
    displays: { l: { at: [0, 0, 0.1], turn: -0.12, scale: 1.45 } },
    windows: {
      chrome: ["l", 0, 0, 0.5, 1],
      zed: ["l", 0.5, 0, 0.5, 0.58],
      notion: ["l", 0.5, 0.58, 0.25, 0.42],
      iterm: ["l", 0.75, 0.58, 0.25, 0.21],
      discord: ["l", 0.75, 0.79, 0.25, 0.21],
    },
  },
};
export const ORDER = Object.keys(PLACES);
