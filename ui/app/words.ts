import type { LayoutView } from "../bridge";
import { monitorOf } from "./geometry";
import type { Item } from "./items";
import { hasContent, keys, missing } from "./setups";
import { tileOf } from "./tiles";
import type { Basics, Shown } from "./useScreen";

/** In words where a window belongs. */
export function placeOf({ t, drawn }: Basics & Shown, w: Item) {
  const rect = w.home ?? w.rect;
  const on = monitorOf(rect, drawn);
  const tile = on && tileOf(rect, on);
  return [tile && t.tiles[tile.name], on?.name].filter(Boolean).join(", ");
}

/** The line under a window in the list: where it belongs, or why it is not there. */
export function noteOf(screen: Basics & Shown, w: Item) {
  if (!w.pinned) return undefined;
  if (w.guessed && w.home) return screen.t.movedGuess;
  if (w.status === "inPlace" || w.status === "unknown") return placeOf(screen, w);
  return screen.t.status[w.status!];
}

/** What the screen can't show about a layout. */
export function textOf({ t, layouts, settings, state }: Basics & Shown, l: LayoutView) {
  // Several layouts for the same displays are never restored without asking.
  const isOnly = !layouts.some((o) => o !== l && hasContent(o) && keys(o.monitors) === keys(l.monitors));
  const arrival = settings.arrivals === "on" && !isOnly ? "ask" : settings.arrivals;
  const text = t.layoutText(l, missing(l, state.monitors), arrival, t.systemName);
  return text || (settings.arrivals === "on" && !isOnly ? t.severalFit : "");
}
