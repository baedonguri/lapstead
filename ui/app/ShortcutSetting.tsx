import { Button, Keys, Setting } from "../design";
import { signsOf } from "./shortcut";
import { errorText } from "./strings/errors";
import { useRecorder } from "./useRecorder";
import type { Basics } from "./useScreen";

/** The shortcut that restores the windows from any app. It is removed before another one is set. */
export function ShortcutSetting({ screen }: { screen: Basics }) {
  const { t, desk, state, settings } = screen;
  const { shortcut, setShortcut } = settings;
  const recorder = useRecorder(setShortcut);
  const failed = recorder.failed ?? (state.shortcutRefused ? { code: "shortcutRefused" } : null);
  const hint = recorder.on ? t.shortcutHow : t.shortcutHint;
  return (
    <Setting label={t.shortcut} hint={failed ? errorText(t.errors, failed) : hint}>
      {shortcut ? (
        <Keys signs={signsOf(shortcut, desk.system)}>
          <Button onClick={() => void setShortcut(null)}>{t.shortcutRemove}</Button>
        </Keys>
      ) : (
        <Button onClick={recorder.toggle}>{recorder.on ? t.shortcutWaiting : t.shortcutSet}</Button>
      )}
    </Setting>
  );
}
