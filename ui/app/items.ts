import type { OpenView, LayoutView, Rect, Status } from "../bridge";
import { monitorOf, shift, type Drawn } from "./geometry";

/** One window as the screen shows it, on the map and in the list. All rects are in map coordinates. */
export type Item = {
  key: string;
  /** Set while the window is on screen. */
  openId?: number;
  /** Set when it is pinned in the current layout. */
  pinId?: string;
  bundleId: string;
  app: string;
  title: string;
  rect: Rect;
  /** Where it belongs, when it is somewhere else now. */
  home?: Rect;
  /** Whether it has a whole display for itself, as it stands now. */
  fullScreen: boolean;
  /** Whether it is saved that way. */
  savedFull: boolean;
  pinned: boolean;
  /** Only the closest window of the same app: maybe not the pinned one. */
  guessed: boolean;
  away: boolean;
  status: Status | null;
  monitor?: string;
};

/** From real coordinates to the map. */
export function toMap(r: Rect, real: { frame: Rect; key: string }[], drawn: Drawn[]): Rect {
  const owner = monitorOf(
    r,
    real.map((m) => ({ ...m, name: "", visible: m.frame })),
  );
  const d = drawn.find((m) => m.key === owner?.key);
  return d ? shift(r, d.dx, d.dy) : r;
}

/** From the map back to real coordinates. */
export function toReal(r: Rect, drawn: Drawn[]): Rect {
  const d = monitorOf(r, drawn);
  return d ? shift(r, -d.dx, -d.dy) : r;
}

const openItem = (w: OpenView, map: (r: Rect) => Rect): Item => ({
  key: `w${w.id}`,
  openId: w.id,
  bundleId: w.bundleId,
  app: w.app,
  title: w.title,
  rect: map(w.rect),
  fullScreen: w.fullScreen,
  savedFull: false,
  pinned: false,
  guessed: false,
  away: false,
  status: null,
});

export function layoutItems(layout: LayoutView, drawn: Drawn[]): Item[] {
  const map = (r: Rect) => toMap(r, layout.monitors, drawn);
  const items = [
    ...layout.pins.map((pin): Item => {
      const home = map(pin.rect);
      return {
        key: pin.now ? `w${pin.now.id}` : `p${pin.id}`,
        openId: pin.now?.id,
        pinId: pin.id,
        bundleId: pin.bundleId,
        app: pin.app,
        title: pin.title,
        rect: pin.now ? map(pin.now.rect) : home,
        fullScreen: (pin.now ?? pin).fullScreen,
        savedFull: pin.fullScreen,
        home: pin.status === "moved" ? home : undefined,
        pinned: true,
        guessed: pin.guessed,
        away: pin.status === "notVisible" || pin.status === "notRunning",
        status: pin.status,
      };
    }),
    ...layout.open.map((w) => openItem(w, map)),
  ];
  return items.map((i) => ({ ...i, monitor: monitorOf(i.rect, drawn)?.key }));
}
