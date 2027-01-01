// @vitest-environment jsdom
import { expect, test } from "vitest";
import { shortcutOf, signsOf } from "./shortcut";

/** `keyCode` as WebKit on macOS reports it: by the letter on the key, or by its place when it types no Latin letter. */
const press = (code: string, keyCode: number, key: string) =>
  shortcutOf(new KeyboardEvent("keydown", { code, keyCode, key, ctrlKey: true, altKey: true }));

test("a shortcut is called what is printed on the key, whatever the keyboard", () => {
  const cases: [string, number, string, string][] = [
    ["KeyR", 82, "®", "⌃⌥R"],
    ["KeyR", 82, "ㄱ", "⌃⌥R"],
    ["KeyY", 90, "Ω", "⌃⌥Z"], // German
    ["Semicolon", 77, "µ", "⌃⌥M"], // French
    ["Digit1", 49, "&", "⌃⌥1"], // French
    ["Digit5", 219, "[", "⌃⌥5"], // German
  ];
  for (const [code, keyCode, key, signs] of cases) {
    const shortcut = press(code, keyCode, key)!;
    expect([shortcut.key, signsOf(shortcut, "macos")]).toEqual([code, signs]);
  }
});

test("modifier keys alone and keys without a letter or number are not a shortcut yet", () => {
  expect(press("AltLeft", 18, "Alt")).toBeNull();
  expect(press("ArrowLeft", 37, "ArrowLeft")).toBeNull();
  expect(press("KeyM", 188, ",")).toBeNull();
  expect(press("Numpad1", 97, "1")).toBeNull();
});

test("the signs stand in the order of the system", () => {
  const shortcut = { key: "KeyR", label: "R", ctrl: true, alt: true, shift: true, meta: true };
  expect(signsOf(shortcut, "macos")).toBe("⌃⌥⇧⌘R");
  expect(signsOf(shortcut, "windows")).toBe("Win+Ctrl+Alt+Shift+R");
});
