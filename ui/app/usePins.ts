import type { Rect } from "../bridge";
import type { Item } from "./items";
import type { Basics, Shown } from "./useScreen";

/** Saving the position of a window, and letting go of it again. */
export function usePins({ desk, run, t }: Basics, view: Shown) {
  const { layout } = view;
  const pin = (windows: Item[]) => {
    const ids = windows.flatMap((w) => (w.openId === undefined ? [] : [w.openId]));
    if (layout && ids.length) void run(desk.ask({ type: "pin", layout: layout.id, windows: ids }));
  };
  const toggle = (w: Item) => {
    if (!layout) return;
    if (w.pinId) void run(desk.ask({ type: "unpin", layout: layout.id, pin: w.pinId }));
    else pin([w]);
  };
  /** Saves the windows that were moved where they are, all in one step to undo. */
  const keep = (windows: Item[]) => {
    const rects = windows.flatMap(({ pinId }): [string, Rect][] => {
      const pin = layout?.pins.find((p) => p.id === pinId);
      return pin?.now ? [[pin.id, pin.now.rect]] : [];
    });
    if (layout && rects.length)
      void run(desk.ask({ type: "setPinRects", layout: layout.id, rects }), {
        say: (refused) => t.windowsRefused(refused),
        fellShort: (refused) => refused > 0,
      });
  };
  /** Takes a window off the map, for the x on it and the delete key. The list on the right still has it. */
  const remove = (w: Item) => {
    view.hide(w.key);
    if (w.key === view.selected) view.clear();
    if (layout && w.pinId)
      void run(desk.ask({ type: "unpin", layout: layout.id, pin: w.pinId }), { say: t.unpinned(w.app), undo: true });
  };
  const setFullScreen = (w: Item, on: boolean) => {
    if (layout && w.pinId) void run(desk.ask({ type: "setFullScreen", layout: layout.id, pin: w.pinId, on }));
  };
  return { pin, toggle, keep, remove, setFullScreen };
}
