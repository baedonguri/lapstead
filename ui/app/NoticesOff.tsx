import { Button, Setting } from "../design";
import type { Basics } from "./useScreen";

/** Below the choice that needs notifications, as long as the system shows none. */
export function NoticesOff({ screen: { t, desk, settings } }: { screen: Basics }) {
  return (
    settings.isMute && (
      <Setting label={t.notices} hint={settings.arrivals === "ask" ? t.noticesOff : t.noticesNeeded}>
        <Button onClick={() => void desk.openNoticeSettings()}>{t.openSettings}</Button>
      </Setting>
    )
  );
}
