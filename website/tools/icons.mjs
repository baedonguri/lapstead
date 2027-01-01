/** Writes src/icons.json again: color and path of every app in known_apps.txt that Simple Icons has. */
import { readFileSync, writeFileSync } from "node:fs";
import * as simple from "simple-icons";

/** Where they go by another name. */
const OTHER = {
  Messages: "iMessage",
  Music: "Apple Music",
  Podcasts: "Apple Podcasts",
  News: "Apple News",
  TV: "Apple TV",
  Chrome: "Google Chrome",
  Zed: "Zed Industries",
  "GitHub Desktop": "GitHub",
  VLC: "VLC media player",
};
const byTitle = new Map(Object.values(simple).map((icon) => [icon.title, icon]));
const known = readFileSync(`${import.meta.dirname}/../../crates/core/src/known_apps.txt`, "utf8");
const icons = {};
for (const line of known.trim().split("\n")) {
  const [id, name] = [line.slice(0, line.indexOf(" ")), line.slice(line.indexOf(" ") + 1)];
  const icon = byTitle.get(OTHER[name] ?? name);
  if (icon) icons[id] = [`#${icon.hex}`, icon.path];
}
writeFileSync(`${import.meta.dirname}/../src/icons.json`, `${JSON.stringify(icons, null, 2)}\n`);
