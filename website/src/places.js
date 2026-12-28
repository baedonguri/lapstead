/**
 * Three desks, one set of rules. Everything in a place is painted in its hue; only screens and windows are not.
 * 1 unit is 10 cm. `at` is [x, y, z] of a display and `turn` its angle. A window is [display, x, y, width, height]
 * in shares of that display. `part` is the share of a wide browser window that a place fills: [x, y, width, height].
 */
export const APPS = [
  { id: "chrome", name: "Chrome", color: "#4285F4" },
  { id: "zed", name: "Zed", color: "#084CCF" },
  { id: "notion", name: "Notion", color: "#111111" },
  { id: "iterm", name: "iTerm2", color: "#2b2b2b" },
  { id: "discord", name: "Discord", color: "#5865F2" },
];
export const HUES = {
  home: { bg: "#ff7426", body: "#f06010", pale: "#ffa05a", deep: "#c93f00", ink: "#1a0d05" },
  office: { bg: "#2b55e6", body: "#2f5aee", pale: "#6e90ff", deep: "#1733a3", ink: "#ffffff" },
  laptop: { bg: "#21ad7a", body: "#1fae79", pale: "#5fd3a8", deep: "#0a6f49", ink: "#04150e" },
};
export const ORDER = ["home", "office", "laptop"];
export const LAPTOP = { w: 3.0, h: 1.95 };
export const PLACES = {
  home: {
    span: [15, 7],
    part: [0.2, 0.165, 0.82, 0.82],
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
    span: [17.8, 8.2],
    part: [0.3, 0.1, 0.72, 0.88],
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
    span: [9, 5.4],
    part: [0.36, 0.08, 0.64, 0.9],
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
