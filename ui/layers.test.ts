import { globSync, readFileSync } from "node:fs";
import { basename } from "node:path";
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
  expect(found.filter((i) => !/-> (react$|react-dom$|@radix-ui\/themes|@phosphor-icons\/react|\.\/)/.test(i))).toEqual(
    [],
  );
});

test("only the bridge talks to Tauri", () => {
  expect(imports("ui/{app,design}/**/*.{ts,tsx}").filter((i) => i.includes("@tauri-apps"))).toEqual([]);
});

test("the app uses only the front doors of design and bridge", () => {
  const found = imports("ui/app/**/*.{ts,tsx}").filter((i) => !i.includes(".test."));
  const allowed = /-> (react$|\.\/|(\.\.\/)+(design|bridge)$)/;
  expect(found.filter((i) => !allowed.test(i) && !/^ui\/app\/qr(\.worker)?\.ts -> qr(\/decode\.js)?$/.test(i))).toEqual(
    [],
  );
});

test("only system.rs names the system the app runs on", () => {
  const files = globSync("src-tauri/src/*.rs");
  expect(files.length).toBeGreaterThan(0);
  const named = files.filter((file) =>
    /lapstead_(mac|windows)|objc2|target_os|cfg!?\((not\()?windows/.test(readFileSync(file, "utf8")),
  );
  expect(named.map((file) => basename(file))).toEqual(["system.rs"]);
});
