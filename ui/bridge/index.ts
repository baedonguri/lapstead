import type { Desk } from "./desk";

export type { Arrivals, Desk, Reply, System } from "./desk";
export type { Request } from "./types/Request";
export type { Notices } from "./types/Notices";
export type { Settings } from "./types/Settings";
export type { SettingsChange } from "./types/SettingsChange";
export type { Action } from "./types/Action";
export type { Shortcut } from "./types/Shortcut";
export type { SoundOutput } from "./types/SoundOutput";
export type { AppState } from "./types/AppState";
export type { DeskError } from "./types/DeskError";
export type { Look } from "./types/Look";
export type { Restored } from "./types/Restored";
export type { ReceivedDesk } from "./types/ReceivedDesk";
export type { PinView } from "./types/PinView";
export type { MonitorView } from "./types/MonitorView";
export type { OpenView } from "./types/OpenView";
export type { LayoutView } from "./types/LayoutView";
export type { Rect } from "./types/Rect";
export type { Version } from "./types/Version";
export type { Switching } from "./types/Switching";
export type { Touched } from "./types/Touched";
export type { Status } from "./types/Status";

/** The real desk inside the app, sample data in a plain browser. */
export async function connect(): Promise<Desk> {
  return "__TAURI_INTERNALS__" in window ? (await import("./tauri")).tauriDesk : (await import("./fake")).fakeDesk();
}
