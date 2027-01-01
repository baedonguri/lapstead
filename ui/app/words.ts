import type { LayoutView, Restored } from "../bridge";
import { monitorOf } from "./geometry";
import type { Item } from "./items";
import { missing } from "./setups";
import { tileOf } from "./tiles";
import type { Basics, Shown } from "./useScreen";

/** In words where a window belongs. */
export function placeOf({ t, drawn }: Basics & Shown, w: Item) {
  const rect = w.home ?? w.rect;
  const on = monitorOf(rect, drawn);
  const tile = on && tileOf(rect, on);
  const part = w.savedFull ? t.fullScreen : tile && t.tiles[tile.name];
  return [part, on?.name].filter(Boolean).join(", ");
}

/** The line under a window in the list: where it belongs, or why it is not there. */
export function noteOf(screen: Basics & Shown, w: Item) {
  if (!w.pinned) return undefined;
  if (w.guessed && w.home) return screen.t.movedGuess;
  if (w.status === "inPlace" || w.status === "unknown") return placeOf(screen, w);
  return screen.t.status[w.status!];
}

/** Which of several layouts for the same displays is restored with them. Nothing when it is this one, or the only one. */
export function rivalOf({ t, layouts, settings }: Basics & Shown, l: LayoutView) {
  if (settings.arrivals !== "on" || !l.shared || l.shared.preferred === l.id) return undefined;
  const preferred = layouts.find((other) => other.id === l.shared!.preferred);
  if (preferred) return t.otherPreferred(preferred.name);
  return settings.isMute ? t.severalFitUnasked : t.severalFit;
}

/** Next to the switch that restores a layout without asking. It doesn't say to turn on what is right there. */
export function preferredHint(screen: Basics & Shown, l: LayoutView) {
  const { t, settings } = screen;
  return settings.isMute && !l.shared?.preferred ? t.noticesOff : (rivalOf(screen, l) ?? t.preferredHint);
}

/** What the screen can't show about a layout. */
export function textOf(screen: Basics & Shown, l: LayoutView) {
  const { t, settings, state } = screen;
  if (l.fitting) return t.canFit(l.fitting.name);
  // The banner says what to do first. Until then there is no window to click.
  if (!state.hasAccess && l.monitors.length && !l.pins.length) return "";
  const rival = rivalOf(screen, l);
  // Connecting the displays brings back another one, or a question.
  if (rival && !l.connected) return rival;
  // The sentence below would promise a question. The banner says why there is none.
  if (settings.isMute && settings.arrivals === "ask" && l.pins.length && !l.connected) return "";
  return t.layoutText(l, missing(l, state.monitors), settings.arrivals, t.systemName) || (rival ?? "");
}

/** Whether a restore left something as it was. */
export const fellShort = (a: Restored) =>
  a.interrupted ||
  a.displaysFailed ||
  a.soundFailed ||
  a.muteFailed ||
  a.wallpaperFailed ||
  a.failed + a.notVisible + a.notRunning > 0;
