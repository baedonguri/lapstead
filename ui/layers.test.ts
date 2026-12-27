import { globSync, readFileSync } from "node:fs";
import { expect, test } from "vitest";

const imports = (glob: string) =>
  globSync(glob).flatMap((file) =>
    [...readFileSync(file, "utf8").matchAll(/(?:from|import)\s*\(?\s*["']([^"']+)["']/g)].map(
      (m) => `${file} -> ${m[1]}`,
    ),
  );

test("design knows nothing about the app or Rust", () => {
  const found = imports("ui/design/**/*.{ts,tsx}");
  expect(found.length).toBeGreaterThan(0);
  expect(found.filter((i) => !/-> (react$|@radix-ui\/themes|@phosphor-icons\/react|\.\/)/.test(i))).toEqual([]);
});

test("only the bridge talks to Tauri", () => {
  expect(imports("ui/{app,design}/**/*.{ts,tsx}").filter((i) => i.includes("@tauri-apps"))).toEqual([]);
});
