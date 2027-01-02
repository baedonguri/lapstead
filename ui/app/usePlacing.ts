import type { KeyboardEvent } from "react";
import type { Rect } from "../bridge";
import { ARROWS, keepInside, MIN_HEIGHT, MIN_WIDTH, monitorOf } from "./geometry";
import { toReal, type Item } from "./items";
import { useStore, useStored } from "./store";
import { tileRect } from "./tiles";
import { useBurst } from "./useBurst";
import { useMapDrag } from "./useMapDrag";
import type { Basics, Pins, Placing, Shown } from "./useScreen";

/** How long a burst of arrow keys goes on after the last one, in milliseconds. */
const PAUSE = 400;

/** Where a window is on the screen, also while the answer to the arrow keys has yet to arrive. */
export const usePlace = ({ nudged }: Pick<Placing, "nudged">, w: Item): Rect =>
  useStored(nudged, (now) => (now?.key === w.key ? now.rect : w.rect));

/** Putting windows somewhere: by dragging, with the keyboard, or from the panel. */
export function usePlacing({ desk, run, t, settings }: Basics, view: Shown, { pin, remove }: Pins) {
  const { layout, drawn, shown, area, items, visible, map } = view;
  /** Where the arrow keys have put a window, until the answer to it arrives. */
  const nudged = useStore<{ key: string; rect: Rect } | null>(null);
  const burst = useBurst(PAUSE);

  /** Putting a window somewhere saves that place, also when it had none before. */
  const setRect = async (key: string, rect: Rect) => {
    const item = items.find((i) => i.key === key);
    if (!item || !layout) return;
    const to = toReal(rect, drawn);
    if (item.pinId) await run(desk.ask({ type: "setPinRects", layout: layout.id, rects: [[item.pinId, to]] }));
    else if (item.openId !== undefined)
      await run(desk.ask({ type: "pinAt", layout: layout.id, window: item.openId, rect: to }));
  };
  /** Gives the pinned windows of the zoomed display new places, in the order of `onFocus`. */
  const divide = (rects: Rect[]) => {
    if (!layout) return;
    const to = view.onFocus.map((w, i): [string, Rect] => [w.pinId!, toReal(rects[i]!, drawn)]);
    void run(desk.ask({ type: "setPinRects", layout: layout.id, rects: to }), {
      say: (refused) => t.windowsRefused(refused),
      fellShort: (refused) => refused > 0,
    });
  };
  /** The same part of another display. */
  const putOn = (w: Item, key: string) => {
    const [from, to] = [monitorOf(w.rect, drawn), drawn.find((m) => m.key === key)];
    if (!from || !to || from === to) return;
    const v = from.visible;
    const part = { x: (w.rect.x - v.x) / v.w, y: (w.rect.y - v.y) / v.h, w: w.rect.w / v.w, h: w.rect.h / v.h };
    void setRect(w.key, keepInside(tileRect({ part }, to), to.visible));
    view.follow(key);
  };
  const drag = useMapDrag({
    map,
    area,
    monitors: shown,
    snapping: settings.snapping,
    exists: (key) => items.some((i) => i.key === key),
    others: (key) => visible.filter((i) => i.key !== key).map((i) => i.rect),
    onClick: view.select,
    // Selecting changes the panel, which may resize the map, so it waits until the drag is over.
    commit: async (key, rect) => {
      const w = items.find((i) => i.key === key);
      // One that fills its display has no other place on it, so a drag there says at most that it should be saved.
      const stays = w?.fullScreen && monitorOf(rect, drawn)?.key === w.monitor;
      if (!stays) await setRect(key, rect);
      else if (!w.pinned) pin([w]);
      if (layout) view.mark(key);
    },
  });
  const onWindowKey = (e: KeyboardEvent | globalThis.KeyboardEvent, w: Item) => {
    const step = ARROWS[e.key];
    const waiting = nudged.get();
    const r = waiting?.key === w.key ? waiting.rect : w.rect;
    const on = monitorOf(r, drawn);
    if (step && on) {
      e.preventDefault();
      if (w.fullScreen) return;
      const [dx, dy] = step;
      const rect = e.shiftKey
        ? { ...r, w: Math.max(MIN_WIDTH, r.w + dx), h: Math.max(MIN_HEIGHT, r.h + dy) }
        : { ...r, x: r.x + dx, y: r.y + dy };
      const next = { key: w.key, rect: keepInside(rect, on.visible) };
      nudged.set(next);
      burst.soon(() => {
        void setRect(next.key, next.rect).finally(() => nudged.get() === next && nudged.set(null));
      });
    } else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      view.select(w.key);
    } else if (e.key === "Delete" || e.key === "Backspace") {
      e.preventDefault();
      remove(w);
    }
  };
  return { setRect, divide, putOn, drag, nudged, onWindowKey };
}
