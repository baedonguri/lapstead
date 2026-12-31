import { useLayoutEffect, useState } from "react";
import type { AppState, System } from "../bridge";
import type { useSettings } from "./useSettings";

/** In this order, one thing each. */
const STEPS = ["hello", "how", "access", "save", "settings"] as const;
export type Step = (typeof STEPS)[number];
const DONE = "done";
/** Windows lets every app move windows. */
const stepsOn = (system: System): readonly Step[] =>
  system === "windows" ? STEPS.filter((s) => s !== "access") : STEPS;

/**
 * The first start. Where it stands is kept, because macOS may want a restart in the middle, after access was
 * granted. Whoever has saved something before doesn't need it, but can open it from the settings.
 */
export function useWelcome(system: System, state: AppState, { language, setLanguage }: ReturnType<typeof useSettings>) {
  const [kept, setKept] = useState(() => localStorage.getItem("welcome"));
  const keep = (value: string) => {
    localStorage.setItem("welcome", value);
    setKept(value);
  };
  /** Opened from the settings, by someone who has made the choices in it before. */
  const [isAgain, setAgain] = useState(() => localStorage.getItem("welcome-again") !== null);
  const isNew = !state.layouts.some((l) => l.saved);
  const connected = state.layouts.find((l) => l.connected);
  const hasWindows = !!connected && connected.open.length + connected.pins.length > 0;
  /** Without access or without windows there is nothing to save. */
  const canSave = state.hasAccess && state.storeError === null && hasWindows;
  const after = (s: Step): Step => (s === "save" && !canSave ? "settings" : s);
  const steps = stepsOn(system);
  const running = steps.find((s) => s === kept);
  const step = running ? after(running) : isNew && kept !== DONE ? STEPS[0] : null;
  const at = step ? steps.indexOf(step) : 0;
  const skipsSave = step === "settings" && !canSave;
  // The first start is in English until another language is picked. Later the settings can follow macOS.
  const isFirst = step === STEPS[0] && kept === null && language === "system";
  useLayoutEffect(() => {
    if (isFirst) setLanguage("en");
  });
  return {
    step,
    at,
    count: steps.length,
    isAgain,
    begin: () => {
      localStorage.setItem("welcome-again", "yes");
      setAgain(true);
      keep(STEPS[0]);
    },
    back: () => keep(steps[Math.max(0, at - (skipsSave ? 2 : 1))]!),
    next: () => keep(steps[at + 1] ?? DONE),
    end: () => keep(DONE),
  };
}
