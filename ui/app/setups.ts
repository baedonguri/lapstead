import type { AppState, LayoutView, MonitorView } from "../bridge";
import { bounds, monitorOf } from "./geometry";
import type { Strings } from "./strings";

/** The key of the displays connected now, where others have the id of the layout they come from. */
export const CONNECTED = "connected";

/** The same for the same displays, however they are arranged. */
export const keys = (monitors: MonitorView[]) =>
  monitors
    .map((m) => m.key)
    .sort()
    .join();

export const isExternal = (m: { key: string }) => m.key !== "builtin";

/** Gives the display of the laptop a name where the system has none for it, as on Windows. */
export function nameLaptop(state: AppState, name: string): AppState {
  const named = (monitors: MonitorView[]) => monitors.map((m) => (isExternal(m) || m.name ? m : { ...m, name }));
  const layouts = state.layouts.map((l) => ({ ...l, monitors: named(l.monitors) }));
  return { ...state, monitors: named(state.monitors), layouts };
}

/** What tells one set of displays from another. The laptop's own is almost always there, so it only counts alone. */
const namesOf = (monitors: MonitorView[]) =>
  (monitors.some(isExternal) ? monitors.filter(isExternal) : monitors).map((m) => m.name).join(", ");

/** The displays of a layout by name, for whoever points at it. */
export const displayNames = ({ monitors }: LayoutView) => namesOf(monitors);

/** In the order to draw them: one in full screen covers the others on its display. */
export const inOrder = <P extends { fullScreen: boolean }>(pins: P[]) =>
  [...pins].sort((one, other) => Number(one.fullScreen) - Number(other.fullScreen));

/** A layout as its picture in the list shows it: its displays where they stand, with the saved windows on them. */
export const sceneOf = ({ monitors, pins }: LayoutView, icons: Record<string, string | undefined>) =>
  monitors.map((m) => ({
    key: m.key,
    laptop: !isExternal(m),
    rect: m.frame,
    windows: inOrder(pins)
      .filter((p) => monitorOf(p.rect, monitors)?.key === m.key)
      .map((p) => ({ key: p.id, rect: p.rect, icon: icons[p.bundleId] })),
  }));

/** The apps with a saved window in a layout, each once, by bundle ID. */
export const appsOf = ({ pins }: LayoutView) =>
  [...new Map(pins.map((p) => [p.bundleId, p.app]))].map(([id, name]) => ({ id, name }));

/** Whether restoring a layout can change anything. */
export const hasContent = (l: LayoutView) =>
  l.pins.length > 0 || !!l.sound || l.muted || Object.keys(l.wallpapers).length > 0;

/** The displays of a layout that are not connected now. */
export const missing = (layout: LayoutView, connected: MonitorView[]) =>
  layout.monitors.filter((m) => !connected.some((c) => c.key === m.key)).map((m) => m.name);

/** The sets of displays a layout can get: the ones connected now, and every other set in use. Never its own. */
export function setups(t: Strings, own: MonitorView[], connected: MonitorView[], layouts: LayoutView[]) {
  const seen = new Set(["", keys(own)]);
  return [
    { key: CONNECTED, title: t.detected(connected.length), monitors: connected },
    ...layouts.map((l) => ({ key: l.id, title: t.sameAs(l.name, l.monitors.length), monitors: l.monitors })),
  ]
    .filter((s) => !seen.has(keys(s.monitors)) && seen.add(keys(s.monitors)))
    .map(({ key, title, monitors }) => ({
      key,
      title,
      live: key === CONNECTED,
      detail: monitors.map((m) => m.name).join(", "),
      monitors: monitors.map((m) => m.frame),
      area: bounds(monitors.map((m) => m.frame)),
    }));
}

/** Whether a layout other than `except` has this name, which Rust would refuse. */
export const isTaken = (layouts: LayoutView[], name: string, except?: string) =>
  layouts.some((l) => l.id !== except && l.name.toLowerCase() === name.toLowerCase());
