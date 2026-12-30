export type Mood = "sunset" | "day" | "night";

/** A pair or more is a gradient, from the top down. */
export type Colors = {
  wall: [string, string];
  disc: [string, string];
  desk: [string, string];
  edge: string;
  screen: [string, string, string];
  pane: string;
  bar: string;
  ink: string;
  pot: string;
  leaf: [string, string];
  mug: string;
};
/** The colors of the picture of a desk. They are part of the picture, so the app being dark changes none of them. */
export const MOODS: Record<Mood, Colors> = {
  sunset: {
    wall: ["#ff8a3d", "#ffb27a"],
    disc: ["#ffe3b8", "#ffc487"],
    desk: ["#8a3a16", "#6a2709"],
    edge: "#b4552a",
    screen: ["#5b2350", "#c8445a", "#ffa15e"],
    pane: "#fffaf5",
    bar: "#f4e9e0",
    ink: "#fff3e8",
    pot: "#fff1e2",
    leaf: ["#2f5d4a", "#417a60"],
    mug: "#fff1e2",
  },
  day: {
    wall: ["#8fc9ef", "#cfe9f8"],
    disc: ["#fffdf2", "#fff0b8"],
    desk: ["#e3b27a", "#cd9558"],
    edge: "#f1cc9d",
    screen: ["#2f6fd6", "#5fa8ee", "#c6e6fb"],
    pane: "#ffffff",
    bar: "#eef1f5",
    ink: "#4a2c10",
    pot: "#ff7a2e",
    leaf: ["#2f7d4f", "#46a068"],
    mug: "#ffffff",
  },
  night: {
    wall: ["#14152e", "#2c2a56"],
    disc: ["#fff3d2", "#f1d9a2"],
    desk: ["#3b2740", "#26182c"],
    edge: "#5b3f61",
    screen: ["#1b2a63", "#4b3f9b", "#c9628a"],
    pane: "#2b2a35",
    bar: "#3a3946",
    ink: "#efe6f4",
    pot: "#ff7a2e",
    leaf: ["#2b5a55", "#3a7a70"],
    mug: "#d8cfe6",
  },
};
