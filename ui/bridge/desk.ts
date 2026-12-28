import type { LayoutId } from "./types/LayoutId";
import type { Look } from "./types/Look";
import type { PinId } from "./types/PinId";
import type { AppState } from "./types/AppState";
import type { Restored } from "./types/Restored";
import type { Rect } from "./types/Rect";
import type { WindowId } from "./types/WindowId";

export type Reply<T = null> = { state: AppState; value: T };

/** What to do when displays get connected, with the sentences for notifications, `{name}` and `{n}` to fill in. */
export type Arrivals = {
  auto: "on" | "ask" | "off";
  /** Also put the windows of apps that start later in place. */
  place: boolean;
  /** The name of the default layout, here and in the menu. */
  laptop: string;
  askTitle: string;
  askText: string;
  askManyTitle: string;
  askManyText: string;
  doneTitle: string;
  moved: string;
  skipped: string;
  closed: string;
  opening: string;
  open: string;
  saveTitle: string;
  saveText: string;
  save: string;
  savedTitle: string;
  savedText: string;
  restore: string;
  undo: string;
};

/** The words of the menu in the menu bar. */
export type MenuWords = { laptop: string; restore: string; noLayouts: string; open: string; quit: string };

/** Everything the screen may ask for. Failures reject with a `DeskError`. */
export interface Desk {
  getState(): Promise<Reply>;
  createLayout(look: Look): Promise<Reply<LayoutId>>;
  editLayout(layout: LayoutId, look: Look): Promise<Reply>;
  moveLayout(layout: LayoutId, to: number): Promise<Reply>;
  /** The displays connected now, or those of another layout. Answers with how many pinned windows changed display. */
  setMonitors(layout: LayoutId, from: LayoutId | null): Promise<Reply<number>>;
  renameLayout(layout: LayoutId, name: string): Promise<Reply>;
  deleteLayout(layout: LayoutId): Promise<Reply>;
  pin(layout: LayoutId, windows: WindowId[]): Promise<Reply>;
  /** Pins a window and moves it there, in one undo step. */
  pinAt(layout: LayoutId, window: WindowId, rect: Rect): Promise<Reply>;
  unpin(layout: LayoutId, pin: PinId): Promise<Reply>;
  /** Several at once are one undo step. Answers with how many windows refused to move. */
  setPinRects(layout: LayoutId, rects: [pin: PinId, rect: Rect][]): Promise<Reply<number>>;
  /** The top left corner of each display, by key. Changes macOS too while they are connected. */
  arrange(layout: LayoutId, origins: Record<string, [number, number]>): Promise<Reply>;
  restore(layout: LayoutId): Promise<Reply<Restored>>;
  undo(): Promise<Reply>;
  setArrivals(arrivals: Arrivals): Promise<void>;
  setMenuWords(words: MenuWords): Promise<void>;
  /** Null when it was turned off in System Settings, which is then the only place to allow it. */
  opensAtLogin(): Promise<boolean | null>;
  /** Answers like `opensAtLogin`. */
  setOpensAtLogin(on: boolean): Promise<boolean | null>;
  openLoginSettings(): Promise<void>;
  /** Something an `img` can show, or null when the app is not installed. */
  appIcon(bundleId: string): Promise<string | null>;
  openAccessSettings(): Promise<void>;
  restart(): Promise<void>;
  /** Called when windows or monitors change on their own. Returns a function that stops it. */
  onState(listener: (state: AppState) => void): () => void;
}
