import { useEffect, useMemo, useState } from "react";
import type { Action, Desk, Settings, SettingsChange, Shortcut, System } from "../bridge";
import { languages, stringsFor, systemLanguage } from "./strings";
import type { useDesk } from "./useDesk";
import { useNotices } from "./useNotices";

const OPTIONS = {
  language: ["system", ...languages],
  appearance: ["system", "light", "dark"],
  snapping: ["on", "off"],
  unpinned: ["off", "on"],
  workspaces: ["pictures", "brief"],
  panel: ["closed", "open"],
} as const;
type Name = keyof typeof OPTIONS;
type Value<N extends Name> = (typeof OPTIONS)[N][number];

function useSetting<N extends Name>(name: N): [Value<N>, (value: string) => void] {
  const valid = (v: string | null) => (OPTIONS[name] as readonly string[]).find((o) => o === v) as Value<N> | undefined;
  const [value, setValue] = useState(() => valid(localStorage.getItem(name)) ?? OPTIONS[name][0]);
  // Another window of the app may change it, too.
  useEffect(() => {
    const onChange = (e: StorageEvent) =>
      e.key === name && setValue(OPTIONS[name].find((o) => o === e.newValue) ?? OPTIONS[name][0]);
    addEventListener("storage", onChange);
    return () => removeEventListener("storage", onChange);
  }, [name]);
  const save = (next: string) => {
    const v = valid(next);
    if (!v) return;
    localStorage.setItem(name, v);
    setValue(v);
  };
  return [value as Value<N>, save];
}

/**
 * An older version kept the choices about restoring here, under these names. They are handed to
 * the app once and then removed.
 */
function oldChoices(): SettingsChange | null {
  const [auto, placing] = [localStorage.getItem("arrivals"), localStorage.getItem("placing")];
  if (auto === null && placing === null) return null;
  return { auto: auto === "ask" || auto === "off" ? auto : "on", place: placing !== "off" };
}

/** Language, light or dark, and how dragging feels, for every window of the app. Follows the system unless chosen in the app. */
export function useLook(system: System) {
  const [language, setLanguage] = useSetting("language");
  const [appearance, setAppearance] = useSetting("appearance");
  const [snapping, setSnapping] = useSetting("snapping");
  const [systemDark, setSystemDark] = useState(() => matchMedia("(prefers-color-scheme: dark)").matches);
  useEffect(() => {
    const query = matchMedia("(prefers-color-scheme: dark)");
    const update = () => setSystemDark(query.matches);
    query.addEventListener("change", update);
    return () => query.removeEventListener("change", update);
  }, []);
  const used = language === "system" ? systemLanguage(navigator.languages) : language;
  useEffect(() => void (document.documentElement.lang = used), [used]);
  return {
    t: useMemo(() => stringsFor(used, system), [used, system]),
    dark: appearance === "system" ? systemDark : appearance === "dark",
    language,
    /** What the app speaks, also while it follows macOS. */
    used,
    setLanguage,
    appearance,
    setAppearance,
    snapping: snapping === "on",
    setSnapping: (on: boolean) => setSnapping(on ? "on" : "off"),
  };
}

/**
 * Kept on this computer. How the screen looks is kept by the screen; what the app does by itself is kept
 * by the app, which needs it while no window is open.
 */
export function useSettings(desk: Desk, { state, run }: ReturnType<typeof useDesk>) {
  const look = useLook(desk.system);
  const [unpinned, setUnpinned] = useSetting("unpinned");
  const [workspaces, setWorkspaces] = useSetting("workspaces");
  const [panel, setPanel] = useSetting("panel");
  const [ready, setReady] = useState(false);
  useEffect(() => {
    const old = oldChoices();
    const adopted = old ? run(desk.ask({ type: "adoptSettings", choices: old })) : Promise.resolve(null);
    void adopted.then((done) => {
      // Undefined means it failed, and the next start tries again.
      if (done !== undefined) ["arrivals", "placing"].forEach((name) => localStorage.removeItem(name));
      setReady(true);
    });
  }, [desk, run]);
  // Nothing is shown before the first state, so nobody sees these. The defaults are up to the core.
  const chosen: Settings = state?.settings ?? {
    auto: "on",
    animate: true,
    place: true,
    magnet: true,
    shake: false,
    hide: true,
    throw: false,
    shortcuts: {},
    updates: false,
  };
  const notices = useNotices(desk);
  /** Only what is different: the state here may not know of the choice before yet. */
  const choose = (change: SettingsChange) => {
    const request = desk.ask({ type: "changeSettings", change });
    void run(request);
    return request;
  };
  return {
    ...look,
    unpinned: unpinned === "on",
    /** The form of the list of workspaces. */
    workspaces,
    setWorkspaces,
    /** The list of windows is open. */
    panel: panel === "open",
    setPanel: (open: boolean) => setPanel(open ? "open" : "closed"),
    /** The choices are with the app, and anything from an older version was handed over. */
    ready,
    arrivals: chosen.auto,
    /** What to show as picked: nothing while the choice can't be read, so that every answer counts as a new one. */
    pickedArrivals: state?.settingsError ? "" : chosen.auto,
    setArrivals: (auto: string) => {
      void choose({ auto: auto as Settings["auto"] });
      // While the person is here, and not when the first question comes up, which would then go unseen.
      if (auto === "ask") notices.ask();
    },
    /** The app would ask something and can't. */
    isMute: notices.areOff && chosen.auto !== "off",
    animate: chosen.animate,
    setAnimate: (animate: boolean) => void choose({ animate }),
    placing: chosen.place,
    setPlacing: (place: boolean) => void choose({ place }),
    magnet: chosen.magnet,
    setMagnet: (magnet: boolean) => void choose({ magnet }),
    hiding: chosen.hide,
    setHiding: (hide: boolean) => void choose({ hide }),
    throwing: chosen.throw,
    setThrowing: (on: boolean) => void choose({ throw: on }),
    shaking: chosen.shake,
    setShaking: (shake: boolean) => void choose({ shake }),
    shortcuts: chosen.shortcuts,
    /** Null removes it. Fails when the shortcut can't be used. */
    setShortcut: (action: Action, shortcut: Shortcut | null) => choose({ shortcuts: { [action]: shortcut } }),
    updates: chosen.updates,
    setUpdates: (updates: boolean) => void choose({ updates }),
    setUnpinned: (on: boolean) => setUnpinned(on ? "on" : "off"),
  };
}
