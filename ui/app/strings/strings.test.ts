import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { languages, strings, systemLanguage, type Language } from ".";

const others = languages.filter((l) => l !== "en");

/** Every text, by its path. Those that are functions are left out. */
const texts = (words: object, path = ""): [string, string][] =>
  Object.entries(words).flatMap(([key, value]) =>
    typeof value === "string" ? [[path + key, value]] : typeof value === "object" ? texts(value, `${path}${key}.`) : [],
  );
const marks = (text: string) => [...text.matchAll(/\{\w+\}/g)].map((m) => m[0]).sort();

test("every error Rust can answer with is translated", () => {
  const files = [
    "crates/core/src/app.rs",
    "crates/mac/src/apps.rs",
    "crates/mac/src/lib.rs",
    "crates/mac/src/login.rs",
    "crates/store/src/lib.rs",
    "src-tauri/src/worker.rs",
  ];
  const error =
    /(?:Err\(|ok_or\(|ok_or_else\(\|\||map_err\(\|\w\||let unreadable = \|e\||(?:STOPPED|NO_ACCESS): &str =)\s*(?:format!\(\s*)?"([^"]+)"/g;
  const found = files.flatMap((f) =>
    [...readFileSync(f, "utf8").matchAll(error)].map((m) => m[1]!.replace(/\{\w*\}/g, "X")),
  );
  expect(found.length).toBeGreaterThan(15);
  for (const l of others) expect([l, found.filter((e) => strings[l].error(e) === e)]).toEqual([l, []]);
});

test("a name in an error is kept as it is", () => {
  expect(strings.fr.error("A workspace named $& $1 already exists.")).toContain("$& $1");
});

test("no text is empty, and {name} and {n} are where Rust fills them in", () => {
  const en = new Map(texts(strings.en));
  for (const l of others)
    for (const [path, text] of texts(strings[l])) {
      expect([l, path, text.trim()]).not.toEqual([l, path, ""]);
      expect([l, path, marks(text)]).toEqual([l, path, marks(en.get(path)!)]);
    }
});

test("follows the language of macOS", () => {
  const cases: [string[], Language][] = [
    [["ko-KR"], "ko"],
    [["de-AT"], "de"],
    [["zh-CN"], "zh-Hans"],
    [["zh-Hans-SG"], "zh-Hans"],
    [["zh-TW"], "zh-Hant"],
    [["zh-HK"], "zh-Hant"],
    [["pt-BR", "es-ES"], "es"],
    [["pt-BR"], "en"],
    [[], "en"],
  ];
  for (const [preferred, language] of cases)
    expect([preferred, systemLanguage(preferred)]).toEqual([preferred, language]);
});

test("macOS knows every language of the app", () => {
  const plist = readFileSync("src-tauri/Info.plist", "utf8");
  const listed = /<array>([\s\S]*)<\/array>/.exec(plist)![1]!.matchAll(/<string>(.*)<\/string>/g);
  expect([...listed].map((m) => m[1]!).sort()).toEqual([...languages].sort());
});
