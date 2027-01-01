import { useState } from "react";
import { Button, Choice, ListForms, Picker, Setting, SettingsWindow, Toggle, type SettingsGroup } from "../design";
import { NoticesOff } from "./NoticesOff";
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
  const { t, desk, state } = screen;
  const login = useLogin(desk, open);
  const update = useUpdate(screen, open);
  const [group, setGroup] = useState<SettingsGroup>("general");
  const [wasOpen, setWasOpen] = useState(false);
  // Chosen on opening, not on closing: the dialog still shows its group while it fades away. The button that opens
  // the settings announces a newer version, so they start there. A choice that has to be made again comes first.
  if (open !== wasOpen) {
    setWasOpen(open);
    if (open) setGroup(state.settingsError ? "restoring" : state.update ? "updates" : "general");
  }
  return (
    <SettingsWindow
      open={open}
      title={t.settings}
      close={t.close}
      group={group}
      groups={[
        ["general", t.settingsGroups.general],
        ["restoring", t.settingsGroups.restoring],
        ["placing", t.place],
        ["updates", t.update.label],
      ]}
      news={state.update ? { group: "updates", text: t.update.news } : undefined}
      onPick={setGroup}
      onClose={onClose}
    >
      {group === "general" && <GeneralSettings screen={screen} login={login} onWelcome={onWelcome} />}
      {group === "restoring" && <RestoringSettings screen={screen} />}
      {group === "placing" && <PlacingSettings screen={screen} />}
      {group === "updates" && <UpdateSettings screen={screen} update={update} />}
    </SettingsWindow>
  );
}

type GeneralSettingsProps = { screen: Basics; login: ReturnType<typeof useLogin>; onWelcome: () => void };

/** The app itself. */
function GeneralSettings({ screen, login, onWelcome }: GeneralSettingsProps) {
  const { t, desk, state, settings } = screen;
  return (
    <>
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
      <Setting label={t.listForm.label} hint={t.listForm.hint}>
        <ListForms
          label={t.listForm.label}
          value={settings.workspaces}
          onPick={settings.setWorkspaces}
          options={[
            ["brief", t.listForm.brief],
            ["pictures", t.listForm.pictures],
          ]}
        />
      </Setting>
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
      {desk.system === "macos" && (
        <Setting label={t.access} hint={state.hasAccess ? t.accessOn : t.accessOff}>
          <Button onClick={() => void desk.openAccessSettings()}>{t.openSettings}</Button>
        </Setting>
      )}
      <Setting label={t.welcome.again} hint={t.welcome.againHint}>
        <Button onClick={onWelcome}>{t.welcome.show}</Button>
      </Setting>
    </>
  );
}

/** When windows go back to their places. */
function RestoringSettings({ screen }: { screen: Basics }) {
  const { t, state, settings } = screen;
  return (
    <>
      <Setting long label={t.arrivals} hint={state.settingsError ? t.settingsError : t.arrivalsHint[settings.arrivals]}>
        <Choice
          label={t.arrivals}
          value={settings.pickedArrivals}
          onPick={settings.setArrivals}
          options={[
            ["on", t.arrivalsOn],
            ["ask", t.arrivalsAsk],
            ["off", t.arrivalsOff],
          ]}
        />
      </Setting>
      <NoticesOff screen={screen} />
      {settings.arrivals === "on" && state.can.scene && (
        <Setting label={t.animate} hint={t.animateHint}>
          <Toggle label={t.animate} on={settings.animate} onChange={settings.setAnimate} />
        </Setting>
      )}
      <Setting label={t.placing} hint={t.placingHint}>
        <Toggle label={t.placing} on={settings.placing} onChange={settings.setPlacing} />
      </Setting>
      {state.can.drags && (
        <Setting label={t.shaking} hint={t.shakingHint}>
          <Toggle label={t.shaking} on={settings.shaking} onChange={settings.setShaking} />
        </Setting>
      )}
      <ShortcutSetting screen={screen} action="restore" />
      {state.can.peek && <ShortcutSetting screen={screen} action="switch" />}
      {settings.shortcuts.switch && (
        <Setting label={t.switching.hide} hint={t.switching.hideHint}>
          <Toggle label={t.switching.hide} on={settings.hiding} onChange={settings.setHiding} />
        </Setting>
      )}
      <ShortcutSetting screen={screen} action="unfold" />
    </>
  );
}

/** Moving windows by hand: on the desktop, on the map, and on the small displays. */
function PlacingSettings({ screen }: { screen: Basics }) {
  const { t, state, settings } = screen;
  const { can } = state;
  return (
    <>
      {can.drags && (
        <>
          <Setting label={t.magnet} hint={t.magnetHint}>
            <Toggle label={t.magnet} on={settings.magnet} onChange={settings.setMagnet} />
          </Setting>
          <Setting label={t.throwing} hint={t.throwingHint}>
            <Toggle label={t.throwing} on={settings.throwing} onChange={settings.setThrowing} />
          </Setting>
        </>
      )}
      <Setting label={t.snapping} hint={t.snappingHint}>
        <Toggle label={t.snapping} on={settings.snapping} onChange={settings.setSnapping} />
      </Setting>
      <Setting label={t.showUnpinned} hint={t.showUnpinnedHint}>
        <Toggle label={t.showUnpinned} on={settings.unpinned} onChange={settings.setUnpinned} />
      </Setting>
      {can.peek && <ShortcutSetting screen={screen} action="peek" />}
    </>
  );
}
