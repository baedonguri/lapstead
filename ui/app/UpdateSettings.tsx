import type { DeskError } from "../bridge";
import { Button, Setting, Toggle } from "../design";
import { errorText } from "./strings/errors";
import type { Basics } from "./useScreen";
import type { useUpdate } from "./useUpdate";

type UpdateSettingsProps = { screen: Basics; update: ReturnType<typeof useUpdate> };

/** The version, a newer one if there is one, and whether the app looks for one by itself. */
export function UpdateSettings({ screen, update }: UpdateSettingsProps) {
  const { t, settings } = screen;
  return (
    <>
      <Setting label={t.update.label} hint={hintOf(screen, update)}>
        <Action screen={screen} update={update} />
      </Setting>
      <Setting label={t.update.auto} hint={t.update.autoHint}>
        <Toggle label={t.update.auto} on={settings.updates} onChange={settings.setUpdates} />
      </Setting>
    </>
  );
}

function hintOf({ t, state }: Basics, { step, failed }: UpdateSettingsProps["update"]) {
  if (failed) return errorText(t.errors, failed);
  if (step === "installing") return t.update.installingHint;
  if (state.update) return t.update.available(state.update, state.version);
  return step === "latest" ? t.update.latest(state.version) : t.update.version(state.version);
}

/** The one thing to do next. Only macOS can tell that a download comes from the maker of the app. */
function Action({ screen, update }: UpdateSettingsProps) {
  const { t, desk, state } = screen;
  const { step, failed, look, install } = update;
  if (step === "looking") return <Button disabled>{t.update.looking}</Button>;
  if (step === "installing") return <Button disabled>{t.update.installing}</Button>;
  if (needsDownload(failed) || (state.update && desk.system === "windows"))
    return <Button onClick={() => void desk.openDownloadPage()}>{t.update.page}</Button>;
  if (state.update) return <Button onClick={install}>{t.update.install}</Button>;
  return <Button onClick={look}>{t.update.look}</Button>;
}

/** Trying again would fail the same way. */
function needsDownload(failed: unknown) {
  const { code } = Object(failed) as Partial<DeskError>;
  return code === "updateBlocked" || code === "updateRefused";
}
