import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import type { AppState, Desk, LayoutView, Rect } from "../bridge";
import { ARROWS, keepInside, MIN_HEIGHT, MIN_WIDTH, monitorOf } from "./geometry";
import { toReal, type Item } from "./items";
import { CONNECTED, keys } from "./setups";
import { tileRect } from "./tiles";
import { useArrange } from "./useArrange";
import type { useDesk } from "./useDesk";
import { useGlide } from "./useGlide";
import { useIcons } from "./useIcons";
import { useLayoutDialog } from "./useLayoutDialog";
import { useMapDrag } from "./useMapDrag";
import type { useSettings } from "./useSettings";
import { useView } from "./useView";

type Props = {
  desk: Desk;
  state: AppState;
  requests: ReturnType<typeof useDesk>;
  settings: ReturnType<typeof useSettings>;
};
export type Screen = ReturnType<typeof useScreen>;

/** Everything the parts of the screen share: what they show, and what a click or a drag in one of them does. */
export function useScreen({ desk, state, requests, settings }: Props) {
  const { run, busy, message, hush } = requests;
  const { t } = settings;
  const view = useView(state, t, settings.unpinned);
  const { layout, real, drawn, shown, focus, area, items, visible, own } = view;
  const [hovered, setHovered] = useState<string | null>(null);
  /** The layouts whose dialog is open: to change their displays, or to delete them. */
  const [changing, setChanging] = useState<string | null>(null);
  const [deleting, setDeleting] = useState<string | null>(null);
  const map = useRef<HTMLDivElement>(null);
  const icons = useIcons(
    desk,
    items.map((i) => i.bundleId),
  );

  const arranging = useArrange(map, real, async (monitors) => {
    if (!layout) return;
    const origins = Object.fromEntries(monitors.map((m) => [m.key, [m.frame.x, m.frame.y] as [number, number]]));
    await run(desk.ask({ type: "arrange", layout: layout.id, origins }));
  });
  useGlide(map, layout?.id ?? "", view.isEmpty ? "add" : arranging.on ? "arrange" : `show ${focus?.key ?? "all"}`);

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

  const pin = (windows: Item[]) => {
    const ids = windows.flatMap((w) => (w.openId === undefined ? [] : [w.openId]));
    if (layout && ids.length) void run(desk.ask({ type: "pin", layout: layout.id, windows: ids }));
  };
  const toggle = (w: Item) => {
    if (!layout) return;
    if (w.pinId) void run(desk.ask({ type: "unpin", layout: layout.id, pin: w.pinId }));
    else pin([w]);
  };
  /** Takes a window off the map, for the x on it and the delete key. The list on the right still has it. */
  const remove = (w: Item) => {
    view.hide(w.key);
    if (w.key === view.selected) view.clear();
    if (w.pinId) toggle(w);
  };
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

  const open = (id: string | null) => {
    if (id !== layout?.id) hush();
    arranging.stop();
    view.show(id);
  };
  const setDisplays = (l: LayoutView, key: string) => {
    setChanging(null);
    view.zoom(null);
    return run(desk.ask({ type: "setMonitors", layout: l.id, from: key === CONNECTED ? null : key }), {
      say: t.displaysChanged,
    });
  };
  const dialog = useLayoutDialog(desk, run, own, open);

  // Other displays: go to the layout that is in use now.
  const here = keys(state.monitors);
  const before = useRef(here);
  useEffect(() => {
    if (before.current !== here && view.layouts.some((l) => l.connected)) open(null);
    before.current = here;
  });

  return {
    ...view,
    desk,
    state,
    settings,
    t,
    run,
    busy,
    message,
    icons,
    map,
    drag,
    arranging,
    dialog,
    hovered,
    setHovered,
    /** Nothing can be saved, so nothing new can be pinned either. */
    blocked: !state.hasAccess || state.storeError !== null,
    /** What was saved can't be read, so nothing about it can be changed. */
    locked: state.storeError !== null,
    toChange: own.find((l) => l.id === changing),
    setChanging,
    toDelete: own.find((l) => l.id === deleting),
    setDeleting,
    open,
    setDisplays,
    addDisplays: () => layout && void setDisplays(layout, CONNECTED),
    setRect,
    divide,
    putOn,
    pin,
    toggle,
    remove,
    onWindowKey,
    undo: state.canUndo ? () => void run(desk.ask({ type: "undo" })) : undefined,
  };
}
