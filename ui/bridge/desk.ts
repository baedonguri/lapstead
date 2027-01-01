import type { AppState } from "./types/AppState";
import type { LayoutId } from "./types/LayoutId";
import type { Notices } from "./types/Notices";
import type { ReceivedDesk } from "./types/ReceivedDesk";
import type { Request } from "./types/Request";
import type { Restored } from "./types/Restored";
import type { Touched } from "./types/Touched";

export type Reply<T = null> = { state: AppState; value: T };

/** What a request answers with besides the state, as `carry_out` in `crates/core/src/request.rs` decides. */
type Values = {
  createLayout: LayoutId;
  /** How many pinned windows changed display. */
  setMonitors: number;
  /** How many windows refused to move. */
  setPinRects: number;
  restore: Restored;
  /** A link. */
  shareDesk: string;
  readDesk: ReceivedDesk;
  addDesk: LayoutId;
  fit: Restored;
  /** Null when it was not a single workspace. */
  undo: Touched | null;
  redo: Touched | null;
};
/** Null for a request that is not named in `Values`. */
export type Value<R extends Request> = R["type"] extends keyof Values ? Values[R["type"]] : null;

/** The sentences for notifications, `{name}` and `{n}` to fill in. */
export type Arrivals = {
  /** The name of the default layout, here and in the menu. */
  laptop: string;
  askTitle: string;
  askText: string;
  askManyTitle: string;
  askManyText: string;
  /** `{name}` is the workspace that can be fitted to other displays. */
  fitTitle: string;
  fitText: string;
  fit: string;
  doneTitle: string;
  moved: string;
  /** `{name}` is the sound output here. */
  sound: string;
  noSound: string;
  muted: string;
  unmuted: string;
  noMute: string;
  noWallpaper: string;
  skipped: string;
  closed: string;
  opening: string;
  open: string;
  saveTitle: string;
  saveText: string;
  save: string;
  savedTitle: string;
  savedText: string;
  /** After sleeping. */
  backTitle: string;
  askBackTitle: string;
  askBackText: string;
  /** `{version}` to fill in. */
  updateTitle: string;
  updateText: string;
  /** The app can't go on by itself. */
  stoppedTitle: string;
  stoppedText: string;
  restore: string;
  undo: string;
};

/** The words of the menu in the menu bar, or next to the clock on Windows. */
export type MenuWords = {
  laptop: string;
  restore: string;
  /** With `{name}` in it, for a workspace whose displays are not there. */
  notConnected: string;
  noLayouts: string;
  open: string;
  quit: string;
};

/** What the app runs on. Only words, keys and what the system draws itself depend on it. */
export type System = "macos" | "windows";

/** Everything the screen may ask for. Failures reject with a `DeskError`. */
export interface Desk {
  readonly system: System;
  /** Everything about workspaces and windows. `Request` is generated from the Rust type of the same name. */
  ask<R extends Request>(request: R): Promise<Reply<Value<R>>>;
  /** Started at login, the app does nothing by itself before the first of these. */
  setArrivals(arrivals: Arrivals): Promise<void>;
  setMenuWords(words: MenuWords): Promise<void>;
  /** Null when it was turned off in the settings of the system, which is then the only place to allow it. */
  opensAtLogin(): Promise<boolean | null>;
  /** Answers like `opensAtLogin`. */
  setOpensAtLogin(on: boolean): Promise<boolean | null>;
  openLoginSettings(): Promise<void>;
  /** Whether the system shows the notifications of this app. */
  notices(): Promise<Notices>;
  /** Has the system ask for permission, which it does only once. Answers when the person has. */
  askForNotices(): Promise<Notices>;
  openNoticeSettings(): Promise<void>;
  /** Something an `img` can show, at least `size` pixels wide, or null when the app is not installed. */
  appIcon(bundleId: string, size: number): Promise<string | null>;
  /** Puts a PNG on the clipboard. */
  copyPicture(png: Blob): Promise<void>;
  copyText(text: string): Promise<void>;
  /** Asks where to save a PNG. Also answers when the person chose no place. */
  savePicture(png: Blob): Promise<void>;
  /** Opens the file dialog of the system. Null when the person chose nothing. */
  choosePicture(): Promise<string | null>;
  /** A wallpaper of a workspace as something an `img` can show, or null when the file is gone. */
  smallPicture(this: void, file: string): Promise<string | null>;
  openAccessSettings(): Promise<void>;
  /** Shows the file with the workspaces in its folder. */
  showLayoutsFile(): Promise<void>;
  /** Asks for the newest version. The state names it when it is newer than this one. */
  lookForUpdate(): Promise<Reply>;
  /** Installs the version named in the state and restarts, so an answer means that there is none. */
  installUpdate(): Promise<Reply>;
  openDownloadPage(): Promise<void>;
  restart(): Promise<void>;
  /** Called when the shortcut for the small displays is let go. Returns a function that stops it. */
  onLetGo(listener: () => void): () => void;
  /** Called when windows or monitors change on their own. Returns a function that stops it. */
  onState(listener: (state: AppState) => void): () => void;
  /** Called with every link the app is opened with, also the one that started it. Returns a function that stops it. */
  onLink(listener: (link: string) => void): () => void;
}
