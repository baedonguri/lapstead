import type { Action } from "../bridge";
import { Button, Keys, Setting } from "../design";
import { signsOf } from "./shortcut";
import { errorText } from "./strings/errors";
import { useRecorder } from "./useRecorder";
import type { Basics } from "./useScreen";

/** A shortcut that works in any app. It is removed before another one is set. */
export function ShortcutSetting({ screen, action }: { screen: Basics; action: Action }) {
  const { t, desk, state, settings } = screen;
  const { label, hint } = t.shortcuts[action];
  const shortcut = settings.shortcuts[action];
  const recorder = useRecorder((keys) => settings.setShortcut(action, keys));
  const failed = recorder.failed ?? (state.refusedShortcuts.includes(action) ? { code: "shortcutRefused" } : null);
  const help = recorder.on ? t.shortcutHow : hint;
  return (
    <Setting label={label} hint={failed ? errorText(t.errors, failed) : help}>
      {shortcut ? (
        <Keys signs={signsOf(shortcut, desk.system)}>
          <Button onClick={() => void settings.setShortcut(action, null)}>{t.shortcutRemove}</Button>
        </Keys>
      ) : (
        <Button onClick={recorder.toggle}>{recorder.on ? t.shortcutWaiting : t.shortcutSet}</Button>
      )}
    </Setting>
  );
}
