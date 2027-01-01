import { useState } from "react";
import type { AppState } from "../bridge";
import { bounds, spreadToFit } from "./geometry";
import { layoutItems } from "./items";
import type { Strings } from "./strings";
import { useSize } from "./useSize";

/** Room for a monitor's name above it, in pixels. */
export const NAME_HEIGHT = 48;

/** What is on screen: which layout is open, what is picked in it, and everything that follows from that. */
export function useView(state: AppState, t: Strings, showLoose: boolean) {
  const [chosen, setChosen] = useState<string | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [zoomed, setZoomed] = useState<string | null>(null);
  /** The layout that had no pinned windows when it was opened. Its open windows stay in sight to pick from. */
  const [fresh, setFresh] = useState<string | null>(null);
  /** Windows taken off the map. Only those that are not saved can be off it, and only until another layout opens. */
  const [removed, setRemoved] = useState<string[]>([]);
  /** The right panel shows the details of what was clicked, or the list of windows. */
  const [detailed, setDetailed] = useState(false);
  const [fitRef, box] = useSize({ w: 620, h: 560 });

  const layouts = state.layouts.map((l) => (l.isDefault ? { ...l, name: t.laptop, icon: "laptop" } : l));
  const inUse = layouts.filter((l) => l.connected);
  const layout = layouts.find((l) => l.id === chosen) ?? inUse.find((l) => l.pins.length > 0) ?? inUse[0] ?? layouts[0];
  const real = layout?.monitors ?? [];
  const isEmpty = !!layout && !real.length;
  // Until it has displays, the ones connected now stand there as outlines.
  const drawn = spreadToFit(isEmpty ? state.monitors : real, box, NAME_HEIGHT);
  const focus = !isEmpty && drawn.length > 1 ? drawn.find((m) => m.key === zoomed) : undefined;
  const shown = focus ? [focus] : drawn;

  const items = layout && !isEmpty ? layoutItems(layout, drawn) : [];
  const pinned = items.filter((i) => i.pinned);
  const loose = items.filter((i) => !i.pinned && !removed.includes(i.key));
  if (layout && !isEmpty && !pinned.length && fresh !== layout.id) setFresh(layout.id);
  // Without its displays, a window that is not pinned is not really where the map shows it.
  const visible = items.filter(
    (i) =>
      shown.some((m) => m.key === i.monitor) &&
      (i.pinned ||
        i.key === selected ||
        (loose.includes(i) && (fresh === layout?.id || (showLoose && layout?.connected)))),
  );

  const select = (key: string) => {
    if (!items.some((i) => i.key === key)) return;
    setSelected(key);
    setDetailed(true);
  };
  /** Back to the list, once nothing is picked any more. */
  const clear = () => {
    if (!selected) return;
    setSelected(null);
    if (!focus) setDetailed(false);
  };
  /** Shows one display alone, or all of them again. */
  const zoom = (key: string | null) => {
    setSelected(null);
    setZoomed(key);
    setDetailed(key !== null);
  };
  const show = (id: string | null) => {
    setChosen(id);
    setFresh(null);
    setRemoved([]);
    zoom(null);
  };

  return {
    layouts,
    /** The layout for the laptop on its own. */
    standard: layouts.find((l) => l.isDefault),
    own: layouts.filter((l) => l.saved && !l.isDefault),
    /** The connected displays, as long as nobody saved a layout for them. */
    unsaved: layouts.find((l) => !l.saved && !l.isDefault),
    layout,
    /** The displays of the layout where they really are. `drawn` has space between them for their names. */
    real,
    drawn,
    isEmpty,
    /** The display that is shown alone, if any. */
    focus,
    shown,
    area: bounds(shown.map((m) => m.frame)),
    fitRef,
    items,
    pinned,
    loose,
    visible,
    onFocus: focus ? pinned.filter((i) => i.monitor === focus.key) : [],
    moved: items.filter((i) => i.home),
    selected,
    picked: items.find((i) => i.key === selected),
    detailed,
    setDetailed,
    select,
    /** Picks a window without opening its details. */
    mark: setSelected,
    clear,
    zoom,
    /** Shows another display without letting go of the window that is picked. */
    follow: (key: string | undefined) => focus && setZoomed(key ?? null),
    show,
    /** Takes a window off the map. */
    hide: (key: string) => setRemoved([...removed, key]),
  };
}
