import { Button, Choice, Modal, Picker, Setting, Toggle } from "../design";
import { ShortcutSetting } from "./ShortcutSetting";
import { languageNames, languages } from "./strings";
import { errorText } from "./strings/errors";
import { UpdateSettings } from "./UpdateSettings";
import { useLogin } from "./useLogin";
import type { Basics } from "./useScreen";
import { useUpdate } from "./useUpdate";

type SettingsDialogProps = {
  screen: Basics;
  open: boolean;
  onClose: () => void;
  /** Shows the first start again. */
  onWelcome: () => void;
};

export function SettingsDialog({ screen, open, onClose, onWelcome }: SettingsDialogProps) {
  const { t, desk, state, settings } = screen;
  const login = useLogin(desk, open);
  const update = useUpdate(screen, open);
  return (
    <Modal open={open} title={t.settings} close={t.close} onClose={onClose}>
      <Setting label={t.language}>
        <Picker
          label={t.language}
          value={settings.language}
          onPick={settings.setLanguage}
          options={[["system", t.system], ...languages.map((l): [string, string] => [l, languageNames[l]])]}
        />
      </Setting>
      <Setting label={t.appearance}>
        <Choice
          label={t.appearance}
          value={settings.appearance}
          onPick={settings.setAppearance}
          options={[
            ["system", t.system],
            ["light", t.light],
            ["dark", t.dark],
          ]}
        />
      </Setting>
      <UpdateSettings screen={screen} update={update} />
      <Setting label={t.arrivals} hint={t.arrivalsHint[settings.arrivals]}>
        <Choice
          label={t.arrivals}
          value={settings.arrivals}
          onPick={settings.setArrivals}
          options={[
            ["on", t.arrivalsOn],
            ["ask", t.arrivalsAsk],
            ["off", t.arrivalsOff],
          ]}
        />
      </Setting>
      {settings.arrivals === "on" && (
        <Setting label={t.animate} hint={t.animateHint}>
          <Toggle label={t.animate} on={settings.animate} onChange={settings.setAnimate} />
        </Setting>
      )}
      <Setting label={t.placing} hint={t.placingHint}>
        <Toggle label={t.placing} on={settings.placing} onChange={settings.setPlacing} />
      </Setting>
      <Setting label={t.magnet} hint={t.magnetHint}>
        <Toggle label={t.magnet} on={settings.magnet} onChange={settings.setMagnet} />
      </Setting>
      <ShortcutSetting screen={screen} />
      <Setting
        label={t.login}
        hint={login.failed ? errorText(t.errors, login.failed) : login.on === null ? t.loginBlocked : t.loginHint}
      >
        {login.on === null ? (
          <Button onClick={() => void desk.openLoginSettings()}>{t.openSettings}</Button>
        ) : (
          <Toggle label={t.login} on={login.on} onChange={(on) => void login.change(on)} />
        )}
      </Setting>
      <Setting label={t.snapping} hint={t.snappingHint}>
        <Toggle label={t.snapping} on={settings.snapping} onChange={settings.setSnapping} />
      </Setting>
      <Setting label={t.showUnpinned} hint={t.showUnpinnedHint}>
        <Toggle label={t.showUnpinned} on={settings.unpinned} onChange={settings.setUnpinned} />
      </Setting>
      <Setting label={t.access} hint={state.hasAccess ? t.accessOn : t.accessOff}>
        <Button onClick={() => void desk.openAccessSettings()}>{t.openSettings}</Button>
      </Setting>
      <Setting label={t.welcome.again} hint={t.welcome.againHint}>
        <Button onClick={onWelcome}>{t.welcome.show}</Button>
      </Setting>
    </Modal>
  );
}
