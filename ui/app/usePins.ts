import type { Item } from "./items";
import type { Basics, Shown } from "./useScreen";

/** Saving the position of a window, and letting go of it again. */
export function usePins({ desk, run }: Basics, view: Shown) {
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
  /** Takes a window off the map, for the x on it and the delete key. The list on the right still has it. */
  const remove = (w: Item) => {
    view.hide(w.key);
    if (w.key === view.selected) view.clear();
    if (w.pinId) toggle(w);
  };
  return { pin, toggle, remove };
}
