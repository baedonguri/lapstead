import { useEffect, useState } from "react";
import type { Desk, Settings, Shortcut } from "../bridge";
import { languages, strings, systemLanguage } from "./strings";
import type { useDesk } from "./useDesk";

const OPTIONS = {
  language: ["system", ...languages],
  appearance: ["system", "light", "dark"],
  snapping: ["on", "off"],
  unpinned: ["off", "on"],
} as const;
type Name = keyof typeof OPTIONS;
type Value<N extends Name> = (typeof OPTIONS)[N][number];

function useSetting<N extends Name>(name: N): [Value<N>, (value: string) => void] {
  const valid = (v: string | null) => (OPTIONS[name] as readonly string[]).find((o) => o === v) as Value<N> | undefined;
  const [value, setValue] = useState(() => valid(localStorage.getItem(name)) ?? OPTIONS[name][0]);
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
function oldChoices(): Settings | null {
  const [auto, placing] = [localStorage.getItem("arrivals"), localStorage.getItem("placing")];
  if (auto === null && placing === null) return null;
  return {
    auto: auto === "ask" || auto === "off" ? auto : "on",
    animate: true,
    place: placing !== "off",
    magnet: true,
    shortcut: null,
    updates: false,
  };
}

/**
 * Kept on this Mac. How the screen looks is kept by the screen; what the app does by itself is kept
 * by the app, which needs it while no window is open. Language and light or dark follow macOS unless
 * chosen in the app.
 */
export function useSettings(desk: Desk, { state, run }: ReturnType<typeof useDesk>) {
  const [language, setLanguage] = useSetting("language");
  const [appearance, setAppearance] = useSetting("appearance");
  const [snapping, setSnapping] = useSetting("snapping");
  const [unpinned, setUnpinned] = useSetting("unpinned");
  const [ready, setReady] = useState(false);
  useEffect(() => {
    const old = oldChoices();
    const adopted = old ? run(desk.ask({ type: "adoptSettings", settings: old })) : Promise.resolve(null);
    void adopted.then((done) => {
      // Undefined means it failed, and the next start tries again.
      if (done !== undefined) ["arrivals", "placing"].forEach((name) => localStorage.removeItem(name));
      setReady(true);
    });
  }, [desk, run]);
  // Nothing is shown before the first state, so this default is never seen.
  const chosen: Settings = state?.settings ?? {
    auto: "on",
    animate: true,
    place: true,
    magnet: true,
    shortcut: null,
    updates: false,
  };
  const choose = (next: Partial<Settings>) => {
    const request = desk.ask({ type: "setSettings", settings: { ...chosen, ...next } });
    void run(request);
    return request;
  };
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
    t: strings[used],
    dark: appearance === "system" ? systemDark : appearance === "dark",
    language,
    /** What the app speaks, also while it follows macOS. */
    used,
    setLanguage,
    appearance,
    setAppearance,
    snapping: snapping === "on",
    setSnapping: (on: boolean) => setSnapping(on ? "on" : "off"),
    unpinned: unpinned === "on",
    /** The choices are with the app, and anything from an older version was handed over. */
    ready,
    arrivals: chosen.auto,
    setArrivals: (auto: string) => void choose({ auto: auto as Settings["auto"] }),
    animate: chosen.animate,
    setAnimate: (animate: boolean) => void choose({ animate }),
    placing: chosen.place,
    setPlacing: (place: boolean) => void choose({ place }),
    magnet: chosen.magnet,
    setMagnet: (magnet: boolean) => void choose({ magnet }),
    shortcut: chosen.shortcut,
    /** Fails when the shortcut can't be used. */
    setShortcut: (shortcut: Shortcut | null) => choose({ shortcut }),
    updates: chosen.updates,
    setUpdates: (updates: boolean) => void choose({ updates }),
    setUnpinned: (on: boolean) => setUnpinned(on ? "on" : "off"),
  };
}
