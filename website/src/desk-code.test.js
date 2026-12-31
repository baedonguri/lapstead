import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { readDesk } from "./desk-code.js";

const core = (file) => readFileSync(new URL(`../../crates/core/${file}`, import.meta.url), "utf8");
const KNOWN = core("src/known_apps.txt");
const LINES = core("tests/desk_links.txt")
  .trim()
  .split("\n")
  .filter((line) => !line.startsWith("#"))
  .map((line) => line.split(" -> "));
const read = (hash) => readDesk(hash, KNOWN);
const hashOf = (bytes) => `#desk=${Buffer.from(bytes).toString("base64url")}`;

test("the website reads the same links as the app", () => {
  expect(LINES.length).toBeGreaterThan(1);
  for (const [link, expected] of LINES) {
    const { displays, windows } = read(new URL(link).hash);
    const said = [
      ...displays.map((d) => `${d.laptop ? "laptop" : "monitor"} ${d.x} ${d.y} ${d.w} ${d.h}`),
      ...windows.map(({ display, app, x, y, w, h }) => {
        const edges = [x, y, x + w, y + h].map((v) => Math.round(v * 240));
        return `${display} ${app.id} ${edges.join(" ")}`;
      }),
    ];
    expect(said.join(", ")).toBe(expected);
  }
});

test("an app has the name people know, or the end of its id", () => {
  const app = (...bytes) => read(hashOf([1, 1, 1, 0, 0, 0, 0, 5, 0, 4, 0, 1, ...bytes, 1, 0, 0, 0, 240, 240]));
  const named = (id) => app(0, id.length, ...Buffer.from(id)).windows[0].app.name;
  expect(app(1).windows[0].app.name).toBe("Finder");
  expect(named("com.example.Tool")).toBe("Tool");
  expect(named("com.example.")).toBe("example");
  expect(() => named("../a b")).toThrow(Error);
  expect(() => named("...")).toThrow(Error);
  expect(() => app(255)).toThrow(Error);
});

test("whatever the bytes are, reading them ends with a desk or an error", () => {
  const start = [...Buffer.from(new URL(LINES[1][0]).hash.slice(6), "base64url")];
  for (let end = 0; end < start.length; end++) expect(() => read(hashOf(start.slice(0, end)))).toThrow(Error);
  expect(() => read(hashOf([...start, 0]))).toThrow(Error);
  for (let at = 0; at < start.length; at++)
    for (const value of [0, 1, 2, 31, 33, 64, 65, 127, 128, 240, 241, 255]) {
      let desk;
      try {
        desk = read(hashOf(start.with(at, value)));
      } catch {
        continue;
      }
      expect(desk.displays.length).toBeGreaterThan(0);
      for (const w of desk.windows) {
        expect(w.app.name).toBeTruthy();
        expect(desk.displays[w.display]).toBeDefined();
        expect(w.x >= 0 && w.y >= 0 && w.w > 0 && w.h > 0 && w.x + w.w <= 1.0001 && w.y + w.h <= 1.0001).toBe(true);
      }
    }
});

test("what is written in another way is refused", () => {
  const [link] = LINES[0];
  const { hash } = new URL(link);
  for (const other of ["", "#desk=", "#home", `${hash}=`, `${hash} `, `${hash}é`, hash.replace("desk", "Desk")])
    expect(() => read(other)).toThrow(Error);
  expect(() => read(`#desk=${"A".repeat(5000)}`)).toThrow(Error);
});
