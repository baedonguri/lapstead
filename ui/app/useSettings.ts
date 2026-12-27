import { useEffect, useState } from "react";
import { languages, strings, systemLanguage } from "./strings";

const OPTIONS = {
  language: ["system", ...languages],
  appearance: ["system", "light", "dark"],
  snapping: ["on", "off"],
  unpinned: ["off", "on"],
  arrivals: ["on", "ask", "off"],
  placing: ["on", "off"],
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

/** Kept on this Mac. Language and light or dark follow macOS unless chosen in the app. */
export function useSettings() {
  const [language, setLanguage] = useSetting("language");
  const [appearance, setAppearance] = useSetting("appearance");
  const [snapping, setSnapping] = useSetting("snapping");
  const [unpinned, setUnpinned] = useSetting("unpinned");
  const [arrivals, setArrivals] = useSetting("arrivals");
  const [placing, setPlacing] = useSetting("placing");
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
    arrivals,
    setArrivals,
    placing: placing === "on",
    setPlacing: (on: boolean) => setPlacing(on ? "on" : "off"),
    setUnpinned: (on: boolean) => setUnpinned(on ? "on" : "off"),
  };
}
