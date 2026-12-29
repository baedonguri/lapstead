import { useEffect, useState } from "react";
import type { Shortcut } from "../bridge";
import { shortcutOf } from "./shortcut";

/** Waits for the keys of a shortcut and saves them. After a refusal it keeps waiting for others. */
export function useRecorder(save: (shortcut: Shortcut) => Promise<unknown>) {
  const [on, setOn] = useState(false);
  const [failed, setFailed] = useState<unknown>(null);
  useEffect(() => {
    if (!on) return;
    const stop = () => setOn(false);
    const onKey = (e: KeyboardEvent) => {
      // Heard before anything else: the dialog would close on Escape.
      e.preventDefault();
      e.stopPropagation();
      if (e.key === "Escape") return stop();
      const shortcut = !e.repeat && shortcutOf(e);
      if (shortcut) save(shortcut).then(stop, setFailed);
    };
    addEventListener("keydown", onKey, { capture: true });
    addEventListener("blur", stop);
    return () => {
      removeEventListener("keydown", onKey, { capture: true });
      removeEventListener("blur", stop);
    };
  }, [on, save]);
  const toggle = () => {
    setFailed(null);
    setOn(!on);
  };
  return { on, failed: on ? failed : null, toggle };
}
