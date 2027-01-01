import { useRef } from "react";
import type { AppState, Desk, LayoutView, Rect, Touched } from "../bridge";
import { useStore } from "./store";
import type { useDesk } from "./useDesk";
import { useGlide } from "./useGlide";
import { ON_MAP, useIcons } from "./useIcons";
import { useImages } from "./useImages";
import { usePins } from "./usePins";
import { usePlacing } from "./usePlacing";
import type { useSettings } from "./useSettings";
import { useView } from "./useView";
import { useWorkspaces } from "./useWorkspaces";

type Props = {
  desk: Desk;
  state: AppState;
  requests: ReturnType<typeof useDesk>;
  settings: ReturnType<typeof useSettings>;
};

/** What every part may need: the data, the words, and the way to ask for a change. */
export type Basics = ReturnType<typeof useBasics>;
/** What is on screen: which workspace is open, what is picked in it, and where the map is. */
export type Shown = ReturnType<typeof useShown>;
/** Saving the position of a window, and letting go of it again. */
export type Pins = ReturnType<typeof usePins>;
/** Putting windows somewhere: by dragging, with the keyboard, or from the panel. */
export type Placing = ReturnType<typeof usePlacing>;
/** Workspaces as a whole: which one is open, its displays and how they are arranged, and its dialogs. */
export type Workspaces = ReturnType<typeof useWorkspaces>;
/**
 * Everything the parts of the screen share. A part names the pieces it uses as the type of its
 * `screen`, such as `Basics & Shown`, and can then reach nothing else.
 */
export type Screen = Basics & Shown & Pins & Placing & Workspaces;

function useBasics({ desk, state, requests, settings }: Props, apps: string[], open?: LayoutView) {
  const { run, takeState, fail, busy, message } = requests;
  /** What an undo or a redo did, unless it can be seen in the open workspace. */
  const tell = (words: (name?: string) => string) => ({
    say: (touched: Touched | null) =>
      (touched ? touched.layout === open?.id : open?.connected) ? "" : words(touched?.name),
  });
  return {
    desk,
    state,
    settings,
    t: settings.t,
    run,
    takeState,
    fail,
    busy,
    message,
    icons: useIcons(desk, apps, ON_MAP),
    /** Every wallpaper of a layout, by its file. */
    pictures: useImages(
      desk.smallPicture,
      state.layouts.flatMap((l) => Object.values(l.wallpapers)),
    ),
    /** Nothing can be saved, so nothing new can be pinned either. */
    blocked: !state.hasAccess || state.storeError !== null,
    /** What was saved can't be read, so nothing about it can be changed. */
    locked: state.storeError !== null,
    undo: state.canUndo ? () => void run(desk.ask({ type: "undo" }), tell(settings.t.undone)) : undefined,
    redo: state.canRedo ? () => void run(desk.ask({ type: "redo" }), tell(settings.t.redone)) : undefined,
  };
}

function useShown({ state, settings }: Props) {
  const view = useView(state, settings.t, settings.unpinned);
  /** The window that is pointed at, on the map or in the list. */
  const hovered = useStore<string | null>(null);
  /** Where windows would go with what is pointed at in the panel. */
  const preview = useStore<Rect[]>([]);
  const map = useRef<HTMLDivElement>(null);
  return { ...view, map, hovered, preview };
}

/** Puts the pieces together, in the order they build on each other. `left` says whether the list of workspaces is open. */
export function useScreen(props: Props, left: boolean): Screen {
  const shown = useShown(props);
  const saved = props.state.layouts.flatMap((l) => l.pins);
  const basics = useBasics(
    props,
    [...shown.items, ...saved].map((w) => w.bundleId),
    shown.layout,
  );
  const pins = usePins(basics, shown);
  const placing = usePlacing(basics, shown, pins);
  const workspaces = useWorkspaces(basics, shown, props.requests.hush);
  const moment = shown.isEmpty ? "add" : workspaces.arranging.on ? "arrange" : `show ${shown.focus?.key ?? "all"}`;
  // The lists at the sides leave more or less room for the displays.
  const sides = `${left} ${props.settings.panel}`;
  useGlide(shown.map, shown.layout?.id ?? "", `${moment} ${sides}`);
  return { ...shown, ...basics, ...pins, ...placing, ...workspaces };
}
