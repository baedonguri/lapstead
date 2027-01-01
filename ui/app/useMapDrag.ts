import { useEffect, useRef, type PointerEvent, type RefObject } from "react";
import type { Rect } from "../bridge";
import { drag, keepInside, monitorOf, round, type Edge, type Monitor } from "./geometry";
import { tileAt, tileOf, tileRect } from "./tiles";
import type { TileName } from "./strings";
import { snap, type Guide } from "./snap";
import { useStore } from "./store";

/** How close snapping starts, in pixels on screen. */
const ZONE = 14;
const LINE = 6;

export type Live = {
  key: string;
  rect: Rect;
  /** Where the window lands on release, when that is not `rect`. */
  zone?: Rect;
  guides: Guide[];
  target?: string;
  tile?: TileName;
  size?: string;
  /** On its way from the list: where the pointer is, in pixels, until it reaches a display. */
  outside?: { x: number; y: number };
};
type Options = {
  map: RefObject<HTMLDivElement | null>;
  area: Rect;
  monitors: Monitor[];
  snapping: boolean;
  /** Holding Option means nothing here, because it may belong to the shortcut that is held. */
  ignoresOption?: boolean;
  /** Whether a window is still on the map. */
  exists: (key: string) => boolean;
  others: (key: string) => Rect[];
  commit: (key: string, rect: Rect) => Promise<unknown>;
  /** Each step of a drag, while the window is on the map. */
  onMove?: (key: string, rect: Rect) => void;
  onClick?: (key: string) => void;
};
type From = { id: number; x: number; y: number; key: string; rect: Rect; edge?: Edge; fromList?: boolean; last?: Live };

/** All rects are in map coordinates. While dragging only the screen changes; the result is sent once, on release. */
export function useMapDrag({
  map,
  area,
  monitors,
  snapping,
  ignoresOption,
  exists,
  others,
  commit,
  onMove,
  onClick,
}: Options) {
  const live = useStore<Live | null>(null);
  const from = useRef<From | null>(null);

  const cancel = () => {
    from.current = null;
    live.set(null);
  };
  // A window that closes takes its `pointerup` with it. Without this the drag would stay on
  // and the next click could save a position nobody chose.
  useEffect(() => {
    if (from.current && !exists(from.current.key)) cancel();
  });

  const start = (e: PointerEvent<HTMLElement>, key: string, rect: Rect, edge?: Edge, fromList = false) => {
    if (e.button !== 0 || from.current) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    from.current = { id: e.pointerId, x: e.clientX, y: e.clientY, key, rect, edge, fromList };
  };

  const move = (e: PointerEvent) => {
    const f = from.current;
    const box = map.current?.getBoundingClientRect();
    if (!f || e.pointerId !== f.id || !box) return;
    if (e.buttons === 0) return cancel();
    const [dx, dy] = [e.clientX - f.x, e.clientY - f.y];
    if (!f.last && Math.hypot(dx, dy) < 3) return;
    const k = area.w / (box.width || 1);
    const [x, y] = [area.x + (e.clientX - box.left) * k, area.y + (e.clientY - box.top) * k];
    const under = monitors.find(({ frame: m }) => x >= m.x && x <= m.x + m.w && y >= m.y && y <= m.y + m.h);
    if (f.fromList && !under) {
      f.last = { key: f.key, rect: f.rect, guides: [], outside: { x: e.clientX, y: e.clientY } };
      return live.set(f.last);
    }
    // From the list a window hangs on the pointer by its middle.
    let rect = f.fromList
      ? { ...f.rect, x: x - f.rect.w / 2, y: y - f.rect.h / 2 }
      : drag(f.rect, dx * k, dy * k, f.edge);
    let zone: Rect | undefined;
    let guides: Guide[] = [];
    let name: TileName | undefined;
    // Holding Option puts the window anywhere.
    if (snapping && (ignoresOption || !e.altKey)) {
      const tile = !f.edge && under && tileAt(x, y, under, ZONE * k);
      if (tile) {
        zone = tileRect(tile, under);
        name = tile.name;
      } else {
        ({ rect, guides } = snap(rect, f.edge, monitors, others(f.key), LINE * k));
      }
    }
    rect = round(rect);
    const lands = zone ?? rect;
    const target = monitorOf(lands, monitors);
    name ??= target && tileOf(lands, target)?.name;
    f.last = { key: f.key, rect, zone, guides, target: target?.key, tile: name, size: `${lands.w} × ${lands.h}` };
    live.set(f.last);
    onMove?.(f.key, rect);
  };

  const land = async ({ key, last }: From) => {
    if (!last || last.outside) return;
    const on = monitors.find((m) => m.key === last.target);
    const rect = last.zone ?? (on ? keepInside(last.rect, on.visible) : last.rect);
    // Keep showing the dropped position until the answer arrives, so it does not jump back.
    live.set({ key, rect, guides: [] });
    await commit(key, rect);
  };

  const drop = async (e: PointerEvent) => {
    const f = from.current;
    if (!f || e.pointerId !== f.id) return;
    from.current = null;
    if (e.type === "pointerup" && !f.last && !f.fromList) onClick?.(f.key);
    if (e.type === "pointerup") await land(f);
    if (!from.current) live.set(null);
  };
  /** Ends a drag where it is, as if the mouse button was let go. */
  const letGo = async () => {
    const f = from.current;
    if (!f) return;
    from.current = null;
    await land(f);
    if (!from.current) live.set(null);
  };
  return { live, start, move, end: (e: PointerEvent) => void drop(e), letGo };
}
