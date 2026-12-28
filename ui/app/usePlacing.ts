import type { KeyboardEvent } from "react";
import type { Rect } from "../bridge";
import { ARROWS, keepInside, MIN_HEIGHT, MIN_WIDTH, monitorOf } from "./geometry";
import { toReal, type Item } from "./items";
import { tileRect } from "./tiles";
import { useMapDrag } from "./useMapDrag";
import type { Basics, Pins, Shown } from "./useScreen";

/** Putting windows somewhere: by dragging, with the keyboard, or from the panel. */
export function usePlacing({ desk, run, t, settings }: Basics, view: Shown, { remove }: Pins) {
  const { layout, drawn, shown, area, items, visible, map } = view;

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
      await setRect(key, rect);
      if (layout) view.mark(key);
    },
  });
  const onWindowKey = (e: KeyboardEvent | globalThis.KeyboardEvent, w: Item) => {
    const step = ARROWS[e.key];
    const on = monitorOf(w.rect, drawn);
    if (step && on) {
      e.preventDefault();
      const [dx, dy] = step;
      const r = w.rect;
      const next = e.shiftKey
        ? { ...r, w: Math.max(MIN_WIDTH, r.w + dx), h: Math.max(MIN_HEIGHT, r.h + dy) }
        : { ...r, x: r.x + dx, y: r.y + dy };
      void setRect(w.key, keepInside(next, on.visible));
    } else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      view.select(w.key);
    } else if (e.key === "Delete" || e.key === "Backspace") {
      e.preventDefault();
      remove(w);
    }
  };
  return { setRect, divide, putOn, drag, onWindowKey };
}
