import type { Shortcut, System } from "../bridge";

/** What a key types without modifier keys, as long as that is a letter or a number. */
function labelOf(e: KeyboardEvent): string | undefined {
  // Numbers need Shift on a French keyboard, so they go by the place of the key.
  const digit = /^Digit(\d)$/.exec(e.code)?.[1];
  if (digit) return digit;
  // `key` is another character while Option is held, and ㄱ on a Korean keyboard. Only this stays the
  // Latin letter printed on the key, on every keyboard.
  const letter = String.fromCharCode(e.keyCode);
  return /^[A-Z]$/.test(letter) ? letter : undefined;
}

/** The shortcut someone just pressed, or null while it has no letter or number yet. */
export function shortcutOf(e: KeyboardEvent): Shortcut | null {
  const label = labelOf(e);
  if (!label) return null;
  return { key: e.code, label, ctrl: e.ctrlKey, alt: e.altKey, shift: e.shiftKey, meta: e.metaKey };
}

/** The signs, or on Windows the names, and the order that the menus of the system use. */
export const signsOf = ({ ctrl, alt, shift, meta, label }: Shortcut, system: System) =>
  system === "windows"
    ? [meta && "Win", ctrl && "Ctrl", alt && "Alt", shift && "Shift", label].filter(Boolean).join("+")
    : [ctrl && "⌃", alt && "⌥", shift && "⇧", meta && "⌘", label].filter(Boolean).join("");

/** Whether the key is held that makes a command out of a letter. */
export const isCommand = (e: KeyboardEvent, system: System) => (system === "windows" ? e.ctrlKey : e.metaKey);

/** What does the last change again after an undo. */
export const redoSigns = (system: System) => (system === "windows" ? "Ctrl+Y" : "⇧⌘Z");

/** The command that `isCommand` and a letter make. */
export const commandSigns = (letter: string, system: System) => (system === "windows" ? "Ctrl+" : "⌘") + letter;
