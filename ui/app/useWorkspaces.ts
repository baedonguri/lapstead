import { useEffect, useRef, useState } from "react";
import type { LayoutView } from "../bridge";
import { CONNECTED, keys } from "./setups";
import { useArrange } from "./useArrange";
import { useLayoutDialog } from "./useLayoutDialog";
import { useRooms } from "./useRooms";
import type { Basics, Shown } from "./useScreen";

/** Workspaces as a whole: which one is open, its displays and how they are arranged, and its dialogs. */
export function useWorkspaces({ desk, state, run, t }: Basics, view: Shown, hush: () => void) {
  const { layout, real, own, map } = view;
  /** The layouts whose dialog is open: to change their displays, or to delete them. */
  const [changing, setChanging] = useState<string | null>(null);
  const [deleting, setDeleting] = useState<string | null>(null);

  const arranging = useArrange(map, real, async (monitors) => {
    if (!layout) return;
    const origins = Object.fromEntries(monitors.map((m) => [m.key, [m.frame.x, m.frame.y] as [number, number]]));
    await run(desk.ask({ type: "arrange", layout: layout.id, origins }));
  });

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
  const rooms = useRooms(view.layouts);
  const dialog = useLayoutDialog(desk, run, own, open, rooms);

  // Other displays: go to the layout that is in use now.
  const here = keys(state.monitors);
  const before = useRef(here);
  useEffect(() => {
    if (before.current !== here && view.layouts.some((l) => l.connected)) open(null);
    before.current = here;
  });

  return {
    arranging,
    roomOf: rooms.roomOf,
    dialog,
    toChange: own.find((l) => l.id === changing),
    setChanging,
    toDelete: own.find((l) => l.id === deleting),
    setDeleting,
    open,
    setDisplays,
    addDisplays: () => layout && void setDisplays(layout, CONNECTED),
  };
}
