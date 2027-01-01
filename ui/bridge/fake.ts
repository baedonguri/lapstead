import type { Desk, Reply } from "./desk";
import { fakeIcon } from "./fakeIcons";
import type { AppState } from "./types/AppState";
import type { DeskError } from "./types/DeskError";
import type { Look } from "./types/Look";
import type { Notices } from "./types/Notices";
import type { PinView } from "./types/PinView";
import type { MonitorView } from "./types/MonitorView";
import type { OpenView } from "./types/OpenView";
import type { LayoutView } from "./types/LayoutView";
import type { Rect } from "./types/Rect";
import type { Request } from "./types/Request";
import { fakePicture, PICTURES } from "./fakePictures";
import type { Restored } from "./types/Restored";
import type { Settings } from "./types/Settings";
import type { SoundOutput } from "./types/SoundOutput";
import type { Touched } from "./types/Touched";

type Pin = { id: string; window: string; rect: Rect; fullScreen?: boolean };
type Layout = Look & {
  id: string;
  monitors: MonitorView[];
  pins: Pin[];
  sound?: SoundOutput | null;
  muted?: boolean;
  wallpapers?: Record<string, string>;
  preferred?: boolean;
};
type Win = OpenView & { running: boolean };

const r = (x: number, y: number, w: number, h: number): Rect => ({ x, y, w, h });
const monitor = (key: string, name: string, f: Rect): MonitorView => ({
  key,
  name,
  frame: f,
  visible: r(f.x, f.y + 30, f.w, f.h - 30),
});
const HOME = [
  monitor("benq", "BenQ PD2705U", r(0, 0, 2560, 1440)),
  monitor("builtin", "Built-in", r(2560, 458, 1512, 982)),
];
const OFFICE = [
  monitor("builtin", "Built-in", r(0, 0, 1512, 982)),
  monitor("v", "V32UE", r(1512, -399, 3200, 1800)),
  monitor("lg", "LG SDQHD", r(4712, -967, 2560, 2880)),
];

const STUDIO = [
  monitor("el", "BenQ EL2870U", r(-1158, -2160, 3840, 2160)),
  monitor("builtin", "Built-in Retina Display", r(0, 0, 1512, 982)),
];

/** Displays no layout is for. */
const UNKNOWN = [monitor("s", "LS32A70", HOME[0]!.frame), HOME[1]!];

/** The displays at home, but another one of the same model, and the layout they borrow from. */
const ANOTHER_DESK = [{ ...HOME[0]!, key: "benq-2" }, HOME[1]!];
const LENDER = "Home";

const LAPTOP = monitor("builtin", "Built-in", r(0, 0, 1512, 982));

const APPS = [
  ["chrome", "Chrome", "Dashboard"],
  ["zed", "Zed", "lapstead"],
  ["notion", "Notion", "Roadmap"],
  ["iterm", "iTerm2", "zsh"],
  ["figma", "Figma", "Icons"],
  ["discord", "Discord", "general"],
] as const;
const RECTS = [
  r(0, 30, 1280, 1410),
  r(1500, 330, 900, 760),
  r(2560, 488, 756, 952),
  r(3316, 488, 756, 476),
  r(820, 860, 620, 420),
  r(3316, 964, 756, 476),
];
const windows = (): Win[] =>
  APPS.map(([bundleId, app, title], i) => ({
    id: i + 1,
    bundleId,
    app,
    title,
    rect: RECTS[i]!,
    fullScreen: false,
    running: bundleId !== "discord",
  }));
/** Enough more windows to feel what every one of them costs. */
const crowd = (): Win[] =>
  Array.from({ length: 24 }, (_, i) => ({
    id: 200 + i,
    bundleId: `crowd-${i}`,
    app: `App ${i + 1}`,
    title: `Window ${i + 1}`,
    rect: r(40 + (i % 8) * 290, 60 + Math.floor(i / 8) * 420, 270, 380),
    fullScreen: false,
    running: true,
  }));
const LAYOUTS = (): Layout[] => [
  {
    id: "home",
    name: "Home",
    icon: "house",
    openApps: false,
    monitors: HOME,
    pins: [
      ["chrome", RECTS[0]!],
      ["zed", r(1280, 30, 1280, 1410)],
      ["notion", RECTS[2]!],
      ["iterm", RECTS[3]!],
      ["discord", RECTS[5]!],
    ].map(([window, rect], i) => ({ id: `h${i}`, window: window as string, rect: rect as Rect })),
  },
  {
    id: "office",
    name: "Office",
    icon: "buildings",
    openApps: true,
    sound: HEADPHONES,
    muted: true,
    wallpapers: { builtin: PICTURES[0]!, v: PICTURES[0]!, lg: PICTURES[1]! },
    monitors: OFFICE,
    pins: [
      ["iterm", r(0, 30, 1512, 952)],
      ["chrome", r(1512, -369, 1600, 1770)],
      ["zed", r(3112, -369, 1600, 1770)],
      ["notion", r(4712, -937, 2560, 1425)],
      ["discord", r(4712, 488, 2560, 1425)],
    ].map(([window, rect], i) => ({ id: `o${i}`, window: window as string, rect: rect as Rect })),
  },
  {
    id: "studio",
    name: "Studio",
    icon: "video",
    openApps: false,
    monitors: STUDIO,
    pins: [
      ["chrome", r(-1158, -2130, 1920, 2130)],
      ["zed", r(762, -2130, 1920, 2130)],
      ["notion", r(0, 30, 756, 952)],
    ].map(([window, rect], i) => ({ id: `s${i}`, window: window as string, rect: rect as Rect })),
  },
];
/** More layouts for the displays at home, to change between. */
const MORE_AT_HOME = (): Layout[] =>
  [
    {
      id: "meeting",
      name: "Meeting",
      pins: [["chrome", r(0, 30, 2560, 1410)] as const, ["notion", RECTS[2]!] as const],
    },
    {
      id: "review",
      name: "Review",
      pins: [["figma", r(0, 30, 1700, 1410)] as const, ["zed", r(1700, 30, 860, 1410)] as const],
    },
  ].map(({ id, name, pins }) => ({
    id,
    name,
    icon: null,
    openApps: false,
    monitors: HOME,
    pins: pins.map(([window, rect], i) => ({ id: `${id}${i}`, window, rect })),
  }));
const OUTPUTS: SoundOutput[] = [
  { id: "mac", name: "MacBook Pro Speakers" },
  { id: "benq", name: "BenQ PD2705U" },
];
const HEADPHONES: SoundOutput = { id: "pods", name: "AirPods Pro" };
const DEFAULT = "laptop";
/** What `shareDesk` answers with, a link the website understands. */
const LINK =
  "https://baedonguri.github.io/lapstead/#desk=AQMB-hgBygXoA9YAAAAAAAoABaAACgD-cAWgCgAFJi8-NQATY29tLmV4YW1wbGUub3duLWFwcAYgAAB48CF4APDwQgAA8FBDAFDw8AQeKNLIAAAA7wE";
/** The desk of somebody else, as shares of the first display. The last app is not installed. */
const RECEIVED: [string, string, Rect][] = [
  ["zed", "Zed", r(0, 0, 0.6, 1)],
  ["chrome", "Chrome", r(0.6, 0, 0.4, 0.5)],
  ["figma", "Figma", r(0.6, 0.5, 0.4, 0.5)],
  ["com.example.Tool", "Tool", r(0, 0, 0.5, 0.5)],
];
const NOTHING_RESTORED: Restored = {
  moved: 0,
  notVisible: 0,
  notRunning: 0,
  opened: 0,
  failed: 0,
  unsure: 0,
  interrupted: false,
  displaysMoved: false,
  displaysFailed: false,
  sound: null,
  soundFailed: false,
  muted: null,
  muteFailed: false,
  wallpaperChanged: false,
  wallpaperFailed: false,
};
const DEFAULTS: Settings = {
  auto: "on",
  animate: true,
  place: true,
  magnet: true,
  shake: false,
  hide: true,
  throw: false,
  shortcuts: {},
  updates: false,
};
/** What the app does while it can't read what the person chose. */
const CAUTIOUS: Settings = { ...DEFAULTS, auto: "off", place: false, magnet: false };
const near = (a: Rect, b: Rect) => (["x", "y", "w", "h"] as const).every((k) => Math.abs(a[k] - b[k]) <= 3);

const inside = (a: Rect, b: Rect) => a.x >= b.x && a.x < b.x + b.w && a.y >= b.y && a.y < b.y + b.h;
/** By the middle: an edge may be a hair off after the way to the map and back. */
const displayOf = (a: Rect, monitors: MonitorView[]) =>
  monitors.find((m) => inside(r(a.x + a.w / 2, a.y + a.h / 2, 0, 0), m.frame)) ?? monitors[0]!;
const isInPlace = (w: Win, pin: Pin, monitors: MonitorView[]) =>
  w.fullScreen === !!pin.fullScreen &&
  (w.fullScreen ? displayOf(w.rect, monitors) === displayOf(pin.rect, monitors) : near(w.rect, pin.rect));
/** The same share of another area. */
const scaled = (a: Rect, from: Rect, to: Rect): Rect => {
  const [kx, ky] = [to.w / from.w, to.h / from.h];
  return r(to.x + (a.x - from.x) * kx, to.y + (a.y - from.y) * ky, a.w * kx, a.h * ky);
};

/** As long as a request that uses the network. */
const soon = () => new Promise((done) => setTimeout(done, 1500));

/** Sample data for working on the design in a browser. Not a copy of the real rules. */
export function fakeDesk(options = new URLSearchParams(location.search)): Desk & { unplug: () => void } {
  let hasAccess = !options.has("no-access");
  const isMac = !options.has("windows");
  const storeError: DeskError | null = options.has("store-error")
    ? { code: "unreadable", detail: "expected value at line 1" }
    : null;
  let layouts = options.has("empty") ? [] : LAYOUTS();
  if (options.has("more-at-home")) layouts.push(...MORE_AT_HOME());
  let wins = options.has("many") ? [...windows(), ...crowd()] : windows();
  let connectedNow = options.has("new-displays") ? UNKNOWN : options.has("another-desk") ? ANOTHER_DESK : HOME;
  let displaysMoved = options.has("displays-moved");
  let revision = 0;
  /** As if the shortcut for changing the layout was held all the time. */
  const isSwitching = options.has("switching");
  let picked: string | null = null;
  /** Null until something is chosen. */
  let settings: Settings | null = null;
  let settingsError: DeskError | null = options.has("settings-error")
    ? { code: "unreadable", detail: "expected value at line 1" }
    : null;
  let notices: Notices = options.has("no-notices") ? "denied" : "unasked";
  let login = false;
  let version = "0.2.0";
  let update: string | null = options.has("update") ? "0.3.0" : null;
  let next = 100;
  /** The picture files on the displays. Without one the wallpaper is a moving one. */
  const hung: Record<string, string> = {};
  let chosen = 0;
  let docked: MonitorView[] | null = null;
  let tell: (state: AppState) => void = () => {};
  type Moment = { layouts: Layout[]; wins: Win[]; connectedNow: MonitorView[]; isFitted: boolean };
  let past: Moment[] = [];
  let undone: Moment[] = [];
  const moment = (): Moment => ({ ...structuredClone({ layouts, wins }), connectedNow, isFitted });
  const keep = () => {
    past.push(moment());
    undone = [];
  };
  /** For undo and redo. Answers with the layout that changed. */
  const goTo = (to: Moment | undefined, from: Moment[]): Touched | null => {
    if (!to) return null;
    const before = layouts;
    from.push(moment());
    ({ layouts, wins, connectedNow, isFitted } = to);
    const all = [...layouts, ...before.filter((b) => !layouts.some((l) => l.id === b.id))];
    const changed = all.filter(
      (l) => JSON.stringify(layouts.find((a) => a.id === l.id)) !== JSON.stringify(before.find((b) => b.id === l.id)),
    );
    return changed.length === 1 ? { layout: changed[0]!.id, name: changed[0]!.name } : null;
  };

  const open = (w: Win): OpenView => ({
    id: w.id,
    bundleId: w.bundleId,
    app: w.app,
    title: w.title,
    rect: w.rect,
    fullScreen: w.fullScreen,
  });
  /** A window goes to the first display when a layout lacks its own. Rust chooses with more care. */
  const placed = (rect: Rect, monitors: MonitorView[]): Rect => {
    const from = connectedNow.find((m) => inside(rect, m.frame))!.visible;
    return scaled(rect, from, monitors[0]?.visible ?? from);
  };
  const onFirst = (share: Rect) => scaled(share, r(0, 0, 1, 1), connectedNow[0]!.visible);
  const keys = (list: MonitorView[]) =>
    list
      .map((m) => m.key)
      .sort()
      .join();
  const isConnected = (l: Layout) => keys(l.monitors) === keys(connectedNow);
  /** The layout to offer for displays without one. */
  const toFit = () => (connectedNow === UNKNOWN ? layouts.find((l) => l.name === LENDER) : undefined);
  /** Whether the person had it fitted. */
  let isFitted = false;
  /** The layouts that are there without being saved. */
  const drafts = (): Layout[] => {
    const draft = (id: string, name: string, monitors: MonitorView[]): Layout[] => [
      { id, name, icon: null, openApps: false, monitors, pins: [] },
    ];
    /** The one for the connected displays. */
    const here = (): Layout[] => {
      const external = connectedNow.find((m) => m.key !== "builtin");
      if (!external || layouts.some(isConnected)) return [];
      const id = keys(connectedNow);
      const lender = connectedNow === ANOTHER_DESK && layouts.find((l) => l.name === LENDER);
      if (!lender) {
        const pins = structuredClone((isFitted && toFit()?.pins) || []);
        return draft(id, external.name, connectedNow).map((l) => ({ ...l, pins }));
      }
      return [structuredClone({ ...lender, id, name: `${LENDER} 2`, monitors: connectedNow })];
    };
    return [...(layouts.some((l) => l.id === DEFAULT) ? [] : draft(DEFAULT, "", [LAPTOP])), ...here()];
  };
  /** Those with something to restore on these displays. Several are only restored without asking when one is preferred. */
  const alike = (monitors: MonitorView[]) =>
    [...layouts, ...drafts()].filter((l) => l.pins.length && keys(l.monitors) === keys(monitors));
  /** Without a word of the person, a new one takes nothing away from the one that was alone. */
  const keepFirst = (monitors: MonitorView[]) => {
    const [only, ...others] = alike(monitors);
    if (only && !others.length) at(only.id).preferred = true;
  };
  const view = (l: Layout): LayoutView => {
    const connected = isConnected(l);
    const offer = connected && !l.pins.length && !layouts.includes(l) && toFit();
    const pins = l.pins.map((pin): PinView => {
      const w = wins.find((w) => w.bundleId === pin.window)!;
      const seen = connected && hasAccess;
      const status = !seen
        ? "unknown"
        : !w.running
          ? "notRunning"
          : isInPlace(w, pin, l.monitors)
            ? "inPlace"
            : "moved";
      return {
        id: pin.id,
        bundleId: w.bundleId,
        app: w.app,
        title: w.title,
        rect: pin.fullScreen ? displayOf(pin.rect, l.monitors).frame : pin.rect,
        fullScreen: !!pin.fullScreen,
        now: seen && w.running ? open(w) : null,
        guessed: seen && w.running && options.has("guess"),
        status,
      };
    });
    const loose = wins.filter((w) => w.running && !l.pins.some((pin) => pin.window === w.bundleId));
    return {
      id: l.id,
      name: l.name,
      icon: l.icon,
      openApps: l.openApps,
      isDefault: l.id === DEFAULT,
      saved: layouts.includes(l),
      borrowedFrom: !layouts.includes(l) && l.pins.length ? LENDER : null,
      fitting: offer ? { layout: offer.id, name: offer.name } : null,
      connected,
      monitors: l.monitors,
      displaysMoved: connected && displaysMoved,
      sound: l.sound ?? null,
      muted: l.muted ?? false,
      silent: l.muted ?? false,
      wallpapers: l.wallpapers ?? {},
      oneWayWallpapers: connected ? l.monitors.map((m) => m.key).filter((key) => !hung[key]) : [],
      surroundingsDiffer: false,
      shared:
        l.pins.length && alike(l.monitors).length > 1
          ? { preferred: alike(l.monitors).find((one) => one.preferred)?.id ?? null }
          : null,
      pins,
      open: hasAccess ? loose.map((w) => ({ ...open(w), rect: connected ? w.rect : placed(w.rect, l.monitors) })) : [],
    };
  };
  const switching = (): AppState["switching"] => {
    const choices = alike(connectedNow).map((l) => l.id);
    const inUse = choices[0] ?? null;
    return { choices, inUse, picked: picked ?? choices[1] ?? inUse, canCancel: !options.has("no-esc") };
  };
  const chosenSettings = () => settings ?? (settingsError ? CAUTIOUS : DEFAULTS);
  const state = (): AppState => ({
    revision: ++revision,
    hasAccess,
    can: { scene: isMac, drags: isMac, peek: isMac, desks: isMac, fullScreen: isMac },
    storeError,
    monitors: connectedNow,
    layouts: [...layouts, ...drafts()].map(view),
    canUndo: past.length > 0,
    canRedo: undone.length > 0,
    soundOutputs: OUTPUTS,
    settings: chosenSettings(),
    settingsError,
    switching: isSwitching ? switching() : null,
    refusedShortcuts: [],
    version,
    update,
  });
  const reply = async <T>(value: T): Promise<Reply<T>> => ({ state: state(), value });
  const change = <T>(edit: () => T): Promise<Reply<T>> => {
    keep();
    return reply(edit());
  };
  /** A layout about to change, which saves it. */
  const at = (id: string) => {
    if (!layouts.some((l) => l.id === id)) layouts = [...drafts().filter((l) => l.id === id), ...layouts];
    return layouts.find((l) => l.id === id)!;
  };
  const move = (bundleId: string, rect: Rect, fullScreen = false) =>
    (wins = wins.map((w) => (w.bundleId === bundleId ? { ...w, rect, fullScreen } : w)));
  const pinned = (ids: number[], on: MonitorView[]): Pin[] =>
    wins
      .filter((w) => ids.includes(w.id))
      .map((w) => ({
        id: `f${next++}`,
        window: w.bundleId,
        rect: keys(on) === keys(connectedNow) ? w.rect : placed(w.rect, on),
        fullScreen: w.fullScreen,
      }));

  /** A window is on its way, so its next move is no change of its own. */
  let dragging = false;

  /** What each request does, by its type. */
  const on: { [T in Request["type"]]: (request: Extract<Request, { type: T }>) => Promise<Reply<unknown>> } = {
    getState: () => reply(null),
    createLayout: ({ look }) =>
      change(() => {
        const id = `p${next++}`;
        layouts = [...layouts, { ...look, id, monitors: [], pins: [] }];
        return id;
      }),
    editLayout: ({ layout: id, look }) => change(() => (Object.assign(at(id), look), null)),
    moveLayout: ({ layout: id, to }) =>
      change(() => {
        const moving = at(id);
        layouts = layouts.filter((l) => l !== moving);
        const next = layouts.filter((l) => l.id !== DEFAULT)[to];
        layouts.splice(next ? layouts.indexOf(next) : layouts.length, 0, moving);
        return null;
      }),
    setMonitors: ({ layout: id, from }) =>
      change(() => {
        const layout = at(id);
        const before = layout.monitors;
        const after = from ? at(from).monitors : connectedNow;
        if (keys(before) !== keys(after)) {
          keepFirst(after);
          layout.preferred = false;
        }
        layout.monitors = after;
        const gone = layout.pins.filter((pin) => {
          const on = before.find((m) => inside(pin.rect, m.frame))!;
          const to = layout.monitors.find((m) => m.key === on.key) ?? layout.monitors[0]!;
          pin.rect = scaled(pin.rect, on.visible, to.visible);
          return on.key !== to.key;
        });
        return gone.length;
      }),
    renameLayout: async ({ layout: id, name }) => {
      if (layouts.some((l) => l.id !== id && l.name.toLowerCase() === name.trim().toLowerCase()))
        throw { code: "nameTaken", detail: name.trim() } satisfies DeskError;
      return change(() => ((at(id).name = name.trim()), null));
    },
    deleteLayout: ({ layout: id }) => change(() => ((layouts = layouts.filter((l) => l.id !== id)), null)),
    pin: ({ layout, windows: ids }) => change(() => (at(layout).pins.push(...pinned(ids, at(layout).monitors)), null)),
    pinAt: ({ layout, window: id, rect }) =>
      change(() => {
        const l = at(layout);
        const [pin] = pinned([id], l.monitors);
        l.pins = [...l.pins.filter((p) => p.window !== pin!.window), { ...pin!, rect }];
        if (isConnected(l)) move(pin!.window, rect);
        return null;
      }),
    unpin: ({ layout, pin: id }) =>
      change(() => ((at(layout).pins = at(layout).pins.filter((l) => l.id !== id)), null)),
    moveOpen: ({ window: id, rect, goesOn }) => {
      const bundleId = wins.find((w) => w.id === id)!.bundleId;
      if (!dragging) keep();
      dragging = goesOn;
      move(bundleId, rect);
      return reply(null);
    },
    setPinRects: ({ layout, rects }) =>
      change(() => {
        for (const [id, rect] of rects) {
          const l = at(layout);
          const pin = l.pins.find((p) => p.id === id)!;
          const on = displayOf(rect, l.monitors);
          const isOver = displayOf(pin.rect, l.monitors) !== on;
          pin.fullScreen &&= isOver || near(rect, on.frame);
          pin.rect = rect;
          if (isConnected(l)) move(pin.window, pin.fullScreen ? on.frame : rect, pin.fullScreen);
        }
        return 0;
      }),
    setFullScreen: ({ layout, pin: id, on }) =>
      change(() => {
        const l = at(layout);
        const pin = l.pins.find((p) => p.id === id)!;
        pin.fullScreen = on;
        if (isConnected(l)) move(pin.window, on ? displayOf(pin.rect, l.monitors).frame : pin.rect, on);
        return null;
      }),
    arrange: ({ layout: id, origins }) =>
      change(() => {
        const before = at(id).monitors;
        const main = before.find((m) => !m.frame.x && !m.frame.y) ?? before[0]!;
        const [left, top] = origins[main.key]!;
        /** Everything on a display moves along with it. */
        const along = (rect: Rect): Rect => {
          const on = before.find((m) => inside(rect, m.frame));
          if (!on) return rect;
          const [x, y] = origins[on.key]!;
          return { ...rect, x: rect.x + x - left - on.frame.x, y: rect.y + y - top - on.frame.y };
        };
        const after = before
          .map((m) => ({ ...m, frame: along(m.frame), visible: along(m.visible) }))
          .sort((a, b) => a.frame.x - b.frame.x || a.frame.y - b.frame.y);
        for (const l of layouts.filter((l) => l.id === id || (isConnected(at(id)) && isConnected(l)))) {
          l.monitors = after;
          l.pins.forEach((pin) => (pin.rect = along(pin.rect)));
        }
        if (isConnected(at(id))) {
          connectedNow = after;
          displaysMoved = false;
          const pinned = new Map(at(id).pins.map((pin) => [pin.window, pin.rect]));
          wins = wins.map((w) => ({ ...w, rect: pinned.get(w.bundleId) ?? along(w.rect) }));
        }
        return null;
      }),
    setSound: ({ layout, sound }) => change(() => ((at(layout).sound = sound), null)),
    setMuted: ({ layout, muted }) => change(() => ((at(layout).muted = muted), null)),
    setWallpaper: ({ layout, monitors, file }) =>
      change(() => {
        const l = at(layout);
        const kept = Object.entries(l.wallpapers ?? {}).filter(([key]) => !monitors.includes(key));
        const chosen = file ? monitors.map((key) => [key, file] as const) : [];
        l.wallpapers = Object.fromEntries([...kept, ...chosen]);
        if (isConnected(l)) Object.assign(hung, l.wallpapers);
        return null;
      }),
    restore: ({ layout }) => {
      const away = view(at(layout)).pins.filter((p) => p.status === "notRunning").length;
      const out = view(at(layout)).pins.filter((p) => p.status === "moved");
      const opens = at(layout).openApps;
      const answer = {
        ...NOTHING_RESTORED,
        moved: out.length,
        notRunning: opens ? 0 : away,
        opened: opens ? away : 0,
        displaysMoved,
      };
      const opened = at(layout).openApps ? at(layout).pins.map((pin) => pin.window) : [];
      if (!out.length && !displaysMoved && !answer.opened) return reply(answer);
      return change(() => {
        displaysMoved = false;
        out.forEach((p) => move(p.bundleId, p.rect, p.fullScreen));
        wins = wins.map((w) => (opened.includes(w.bundleId) ? { ...w, running: true } : w));
        return answer;
      });
    },
    pickLayout: ({ layout }) => ((picked = layout), reply(null)),
    // The sample displays have the size of those at home, so nothing has to be worked out.
    fit: () =>
      change(() => {
        isFitted = true;
        const out = view(drafts().find(isConnected)!).pins.filter((p) => p.status === "moved");
        out.forEach((p) => move(p.bundleId, p.rect, p.fullScreen));
        return { ...NOTHING_RESTORED, moved: out.length };
      }),
    shareDesk: () => reply(LINK),
    readDesk: async ({ link }) => {
      if (!link.includes("#desk=")) throw { code: "notADesk" } satisfies DeskError;
      const windows = RECEIVED.map(([bundleId, app, rect]) => ({ bundleId, app, rect: onFirst(rect) }));
      return reply({ monitors: connectedNow, windows, leftOut: 1 });
    },
    addDesk: ({ name, apps }) =>
      change(() => {
        const id = `p${next++}`;
        const kept = RECEIVED.filter(([app]) => apps.includes(app));
        const pins = kept.map(([window, , rect]) => ({ id: `f${next++}`, window, rect: onFirst(rect) }));
        keepFirst(connectedNow);
        layouts = [...layouts, { id, name, icon: null, openApps: false, monitors: connectedNow, pins }];
        return id;
      }),
    undo: () => reply(goTo(past.pop(), undone)),
    redo: () => reply(goTo(undone.pop(), past)),
    setPreferred: ({ layout: id, preferred }) =>
      change(() => {
        for (const l of alike(at(id).monitors).filter((l) => l.preferred)) at(l.id).preferred = false;
        at(id).preferred = preferred;
        return null;
      }),
    changeSettings: ({ change: { shortcuts = {}, ...others } }) => {
      const isAnswer = settingsError && others.auto && others.auto !== "off";
      const before = { ...chosenSettings(), ...(isAnswer && { place: true, magnet: true }) };
      const kept = Object.entries({ ...before.shortcuts, ...shortcuts }).filter(([, shortcut]) => shortcut);
      settings = { ...before, ...others, shortcuts: Object.fromEntries(kept) };
      if (others.auto) settingsError = null;
      return reply(null);
    },
    adoptSettings: ({ choices }) => ((settings ??= { ...DEFAULTS, ...choices, shortcuts: {} }), reply(null)),
  };

  return {
    system: isMac ? "macos" : "windows",
    // Each entry of `on` takes the request of its own type, which the lookup can't show.
    ask: (request) => on[request.type](request as never) as never,
    // Without a shortcut the small displays stay open.
    onLetGo: () => () => {},
    // A browser can't see displays come and go.
    setArrivals: async () => {},
    setMenuWords: async () => {},
    opensAtLogin: async () => login,
    setOpensAtLogin: async (on) => (login = on),
    openLoginSettings: async () => {},
    notices: async () => notices,
    askForNotices: async () => (notices = notices === "unasked" ? "allowed" : notices),
    /** As if the person allowed them there a moment later, and came back. */
    openNoticeSettings: async () => {
      await soon();
      notices = "allowed";
      dispatchEvent(new Event("focus"));
    },
    appIcon: async (bundleId) => fakeIcon(bundleId),
    copyPicture: (png) => navigator.clipboard.write([new ClipboardItem({ "image/png": png })]),
    copyText: (text) => navigator.clipboard.writeText(text),
    savePicture: async (png) => {
      const link = document.createElement("a");
      link.href = URL.createObjectURL(png);
      link.download = "Lapstead.png";
      link.click();
    },
    /** As if the person took the next one each time. */
    choosePicture: async () => PICTURES[chosen++ % PICTURES.length]!,
    smallPicture: async (file) => fakePicture(file),
    /** As if Lapstead was turned on there a moment later. */
    openAccessSettings: async () => {
      setTimeout(() => {
        hasAccess = true;
        tell(state());
      }, 1500);
    },
    lookForUpdate: async () => {
      await soon();
      return reply(null);
    },
    installUpdate: async () => {
      await soon();
      [version, update] = [update ?? version, null];
      return reply(null);
    },
    showLayoutsFile: async () => {},
    openDownloadPage: async () => {},
    restart: async () => location.reload(),
    onState: (listener) => {
      tell = listener;
      return () => (tell = () => {});
    },
    onLink: () => () => {},
    /** Leaves the laptop on its own, or connects the displays again. A layout for them is restored, as the app does. */
    unplug: () => {
      const from = connectedNow;
      connectedNow = docked ?? [{ ...LAPTOP }];
      docked = docked ? null : from;
      const pins = layouts.find((l) => isConnected(l) && l.pins.length)?.pins ?? [];
      wins = wins.map((w) => {
        const on = from.find((m) => inside(w.rect, m.frame)) ?? from[0]!;
        const pile = scaled(w.rect, on.visible, connectedNow.at(-1)!.visible);
        return { ...w, rect: pins.find((p) => p.window === w.bundleId)?.rect ?? pile };
      });
      [past, undone] = [[], []];
      tell(state());
    },
  };
}
