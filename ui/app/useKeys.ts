import { useEffect } from "react";
import { ARROWS } from "./geometry";
import { isCommand } from "./shortcut";
import type { Basics, Placing, Shown, Workspaces } from "./useScreen";

/** The keys that work anywhere in the window. */
export function useKeys(screen: Basics & Shown & Placing & Workspaces, inDialog: boolean, openSettings: () => void) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const isHeld = isCommand(e, screen.desk.system);
      if (isHeld && (e.key === "," || e.key === "n")) {
        e.preventDefault();
        if (inDialog) return;
        if (e.key === ",") openSettings();
        else screen.dialog.startNew();
        return;
      }
      if (inDialog || e.target instanceof HTMLInputElement) return;
      if (e.key === "Escape") {
        if (screen.arranging.on) screen.arranging.stop();
        else if (screen.selected) screen.clear();
        else screen.zoom(null);
        return;
      }
      // With Shift the key is a capital letter. Windows has a second way to do it again.
      const key = e.key.toLowerCase();
      if (isHeld && (key === "z" || (key === "y" && screen.desk.system === "windows"))) {
        e.preventDefault();
        if (key === "y" || e.shiftKey) screen.redo?.();
        else screen.undo?.();
        return;
      }
      // A click on a window doesn't give it the keyboard on macOS, so its keys are also heard here.
      const isDelete = e.key === "Delete" || e.key === "Backspace";
      const isArrow = e.target === document.body && ARROWS[e.key];
      if (screen.picked && !screen.drag.live.get() && !e.defaultPrevented && (isDelete || isArrow))
        screen.onWindowKey(e, screen.picked);
    };
    addEventListener("keydown", onKey);
    return () => removeEventListener("keydown", onKey);
  });
}
