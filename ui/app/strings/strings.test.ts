import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { errorText } from "./errors";
import { languages, strings, stringsFor, systemLanguage, type Language } from ".";

const others = languages.filter((l) => l !== "en");

/** Every text, by its path. Those that are functions are left out. */
const texts = (words: object, path = ""): [string, string][] =>
  Object.entries(words).flatMap(([key, value]) =>
    typeof value === "string" ? [[path + key, value]] : typeof value === "object" ? texts(value, `${path}${key}.`) : [],
  );
const marks = (text: string) => [...text.matchAll(/\{\w+\}/g)].map((m) => m[0]).sort();

/** Those that Rust fills in, by the path of their text. */
const marksOf = (words: object) => texts(words).flatMap(([path, text]) => marks(text).map((mark) => `${path} ${mark}`));

test("a failure is told in the language of the app, with names as they are", () => {
  expect(errorText(strings.ko.errors, { code: "windowClosed" })).toBe("이미 닫힌 창입니다.");
  expect(errorText(strings.fr.errors, { code: "nameTaken", detail: "$& $1" })).toContain("$& $1");
  expect(errorText(strings.de.errors, "invalid args")).toBe("invalid args");
  expect(errorText(strings.de.errors, new Error("no answer"))).toBe("Error: no answer");
});

test("no text is empty, and {name} and {n} are where Rust fills them in", () => {
  const en = new Map(texts(strings.en));
  for (const l of others)
    for (const [path, text] of texts(strings[l])) {
      expect([l, path, text.trim()]).not.toEqual([l, path, ""]);
      expect([l, path, marks(text)]).toEqual([l, path, marks(en.get(path) ?? "")]);
    }
});

/** macOS, its keys, and its settings in every language. */
const ofMac =
  /macOS|맥|[⌃⌥⇧⌘]|Option|Opción|Opzione|Wahltaste|System Settings|시스템 설정|Systemeinstellungen|Ajustes del Sistema|Réglages Système|Impostazioni di Sistema|システム設定|系统设置|系統設定/;

test("on Windows no text names macOS, its keys or its places", () => {
  /** Only shown while access is missing, which Windows never asks for. */
  const isAboutAccess = (path: string) =>
    /^(access|needAccess|errors\.noAccess|welcome\.(access|accessText|pane)$)/.test(path);
  for (const l of languages) {
    const words = stringsFor(l, "windows");
    const shown = texts(words).filter(([path]) => !isAboutAccess(path));
    expect(shown.filter(([, text]) => ofMac.test(text))).toEqual([]);
    for (const connected of [true, false]) expect(words.arrangeText(connected, words.systemName)).toContain("Windows");
    expect(marksOf(words)).toEqual(marksOf(strings.en));
  }
});

test("follows the language of the system", () => {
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
  const listed = /<key>CFBundleLocalizations<\/key>\s*<array>([\s\S]*?)<\/array>/
    .exec(plist)![1]!
    .matchAll(/<string>(.*)<\/string>/g);
  expect([...listed].map((m) => m[1]!).sort()).toEqual([...languages].sort());
});
