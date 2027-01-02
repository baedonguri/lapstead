import type { ErrorWords } from "./errors";
import type { Restored, LayoutView, Status } from "../../bridge";

const s = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;

const errors: ErrorWords = {
  noAccess: "Lapstead needs Accessibility access first.",
  nameEmpty: "Enter a workspace name.",
  nameTaken: (name) => `A workspace named ${name} already exists.`,
  workspaceGone: "That workspace no longer exists.",
  noDisplay: "No display found.",
  noDisplaysInWorkspace: "Add displays to that workspace first.",
  notConnected: (name) => `The displays in ${name} aren't connected.`,
  windowGone: "That window is no longer on screen.",
  windowClosed: "That window is closed.",
  notSaved: "That window's position is no longer saved.",
  badSize: "That size or position isn't valid.",
  mustTouch: "Displays must touch each other without overlapping.",
  arrangeRefused: "macOS didn't accept that display arrangement.",
  moveRefused: "The app didn't let the window move.",
  notInstalled: "That app is not installed.",
  pictureFailed: "The image couldn't be copied or saved. Try again.",
  notADesk: "There is no Lapstead workspace in it. Use the original image if you can.",
  deskTooNew: "This was made with a newer version of Lapstead. Update the app to open it.",
  deskTooLarge: "This workspace has too many windows to share.",
  soundRefused: "macOS didn't switch to that sound output.",
  muteRefused: "This sound output can't be muted.",
  wallpaperRefused: "That picture can't be used as a wallpaper. The file may be gone.",
  loginRefused: "macOS didn't change the login setting.",
  shortcutRefused: "That shortcut can't be used. It needs two or more of ⌃ ⌥ ⇧ ⌘, and nothing else may be using it.",
  updateUnreachable: "Couldn't get the update from GitHub. Check your internet connection and try again.",
  updateRefused:
    "The downloaded update couldn't be verified, so nothing was changed. Download the new version yourself.",
  updateBlocked: "macOS didn't let Lapstead replace itself. Download the new version and drag it into Applications.",
  unreadable: "The file with your workspaces (layouts.json) can't be read.",
  badVersion: (version) => `layouts.json has version ${version}, which this version of Lapstead can't read.`,
  saveFailed: (why) => `Couldn't save: ${why}`,
  stopped: "Something went wrong. Try again, and restart Lapstead if it keeps happening.",
};

/** What the app does once the displays of a layout get connected. */
type Arrival = "on" | "ask" | "off";

/**
 * Every sentence the app shows. A missing translation is a type error.
 * Words are settled, see "Words" in docs/architecture.md. Labels are noun phrases, messages are full sentences.
 */
export const en = {
  /** What this computer runs, for the texts that take it. */
  systemName: "macOS",
  settings: "Settings",
  settingsGroups: { general: "General", restoring: "Restore windows" },
  close: "Close",
  language: "Language",
  appearance: "Appearance",
  system: "Auto",
  light: "Light",
  dark: "Dark",
  /** The two forms of the list on the left. */
  listForm: {
    label: "Workspace list",
    hint: "Shows a picture of every desk, or only the names.",
    brief: "Names",
    pictures: "Pictures",
  },
  snapping: "Snap while dragging in the preview",
  snappingHint: "Aligns windows to display edges and other windows. Hold Option to turn it off temporarily.",
  showUnpinned: "Show all open windows in the preview",
  showUnpinnedHint: "Also those whose position isn't saved. The list on the right always has them.",
  arrivals: "When displays change",
  arrivalsOn: "Restore",
  arrivalsAsk: "Ask",
  arrivalsOff: "Off",
  arrivalsHint: {
    on: "Restores the workspace for the displays connected then. A notification asks if it isn't clear which workspace to restore, or if there is none yet. After sleep, windows go back to where they were before.",
    ask: "A notification asks before restoring the workspace. Notifications must be allowed in macOS.",
    off: "Connecting or disconnecting displays doesn't move any windows.",
  },
  notices: "Notifications",
  /** While the system shows none of this app, in the settings and above the map. */
  noticesOff: "Notifications are off, so Lapstead can't ask whether to restore a workspace.",
  noticesNeeded: "Restoring works. Notifications are off, and Lapstead only needs them when it has to ask.",
  settingsError:
    "Your settings couldn't be read, so nothing is restored automatically. Choose again what happens when displays change. A copy of the old file is kept.",
  animate: "Animate windows",
  animateHint: "When you connect displays, app icons fly to where their windows go.",
  placing: "Move windows when an app opens",
  placingHint: "Windows of an app you open later go to their saved positions.",
  magnet: "Snap dragged windows into place",
  magnetHint:
    "When you drag a window, its saved position lights up. Drop the window close to it and it goes right there.",
  throwing: "Throw windows to another display",
  throwingHint: "Let go of a window while you move it fast toward another display, and it goes on there by itself.",
  shaking: "Shake a window to restore all",
  shakingHint: "Hold any window and shake it from side to side, and all windows go to their saved positions.",
  /** By what they do. */
  shortcuts: {
    restore: {
      label: "Shortcut to restore windows",
      hint: "Works in any app. Restores the workspace for the connected displays.",
    },
    unfold: {
      label: "Shortcut to see a display on the laptop",
      hint: "With only the laptop, shows the windows as they stand on your external display. Press again for the next display, and at the end everything is as before.",
    },
    peek: {
      label: "Shortcut for moving windows in a small view of all displays",
      hint: "Shows every display in small while you hold it. Drag a window there and the real one moves.",
    },
    switch: {
      label: "Shortcut to change the workspace",
      hint: "Hold it to see the workspaces for the displays you have connected. Press the key again for the next one, and let go to change to it.",
    },
  },
  /** The one line under the small displays. */
  peekText: "Drag a window to move it. Saved positions stay as they are. Let go of the keys to close this.",
  /** What shows while the shortcut for changing the workspace is held, and the setting that goes with it. */
  switching: {
    how: "Press the key again for the next one, and let go to change to it.",
    howOrCancel: "Press the key again for the next one, let go to change to it, Esc to cancel.",
    alone: "Once you have another workspace for these displays, you can change to it here.",
    inUse: "In use",
    hide: "Hide other apps when changing the workspace",
    hideHint:
      "Hides apps without a window in the new workspace, only when you change with this shortcut. They keep running, and show again when you go back.",
  },
  shortcutHow: "Hold two or more of ⌃ ⌥ ⇧ ⌘ and press a letter or number. Esc cancels.",
  shortcutSet: "Set shortcut",
  shortcutWaiting: "Press the keys…",
  shortcutRemove: "Remove",
  login: "Open at login",
  loginHint: "Starts in the menu bar without opening its window.",
  loginBlocked: "Turned off in System Settings. Allow Lapstead there.",
  menu: {
    restore: "Restore workspace",
    noLayouts: "No saved workspaces",
    open: "Open Lapstead",
    quit: "Quit Lapstead",
  },
  /** In a notification. Rust fills in {name}, {n} and {version}. */
  arrival: {
    askTitle: "Restore workspace {name}?",
    askText: "Its displays are connected.",
    askManyTitle: "Which workspace should be restored?",
    askManyText: "Several workspaces match the connected displays.",
    fitTitle: "Arrange windows like in {name}?",
    fitText: "These displays don't have a workspace yet. Window sizes adapt to them.",
    fit: "Arrange",
    doneTitle: "Workspace {name} restored",
    moved: "Windows moved: {n}.",
    sound: "Sound now comes out of {name}.",
    noSound: "The sound output couldn't be changed.",
    muted: "Sound muted.",
    unmuted: "Sound is on again.",
    noMute: "This sound output can't be muted.",
    noWallpaper: "A wallpaper couldn't be changed.",
    skipped: "Windows left alone: {n}. Open Lapstead to check them.",
    closed: "Apps not running: {n}.",
    opening: "Apps opening: {n}.",
    open: "Open apps ({n})",
    saveTitle: "Save these window positions?",
    saveText: "These displays don't have a workspace yet.",
    save: "Save",
    savedTitle: "Workspace {name} saved",
    savedText: "Window positions saved: {n}. You can rename it in Lapstead.",
    backTitle: "Windows are back where they were before sleep",
    askBackTitle: "Put windows back where they were before sleep?",
    askBackText: "Some of them moved while the display was off.",
    updateTitle: "Lapstead {version} is available",
    updateText: "You can install it in the settings.",
    stoppedTitle: "Lapstead stopped working",
    stoppedText: "Restart it so that windows are restored again.",
    restore: "Restore",
    undo: "Undo",
  },
  /** The first start. */
  welcome: {
    back: "Back",
    next: "Continue",
    later: "Later",
    start: "Get started",
    hello: "Welcome to Lapstead",
    helloText: "Connect your displays, and your windows go back where you saved them.",
    how: "Save once, and windows come back",
    scenes: [
      "Save where your windows are.",
      "Disconnect a display, and they pile up on the laptop.",
      "Connect it again, and they go back to their saved positions.",
    ],
    access: "Allow Lapstead to move windows",
    accessText: "Turn on Lapstead in the Accessibility list in System Settings.",
    privacy: "It reads the titles, positions and sizes of windows, never what is in them.",
    /** The name of the pane in System Settings, exactly as macOS has it. */
    pane: "Accessibility",
    stuck: "Turned it on, but nothing changes here?",
    allowed: "All set to move windows",
    settings: "What should happen when you connect these displays again?",
    settingsText: "You can change all of this later in the settings.",
    loginWhy: "Lapstead has to be running to notice that a display was connected.",
    /** Under the names of `arrivalsOn`, `arrivalsAsk` and `arrivalsOff`. */
    answers: {
      on: "Windows go to their saved positions right away.",
      ask: "A notification asks before anything moves.",
      off: "Windows only move when you click the button in the app.",
    },
    save: "Save your windows as they are now?",
    saveText: "You can drag a window in the app at any time to change its position.",
    saved: "Your window positions are saved",
    again: "How it works",
    againHint: "Shows the introduction from the first start again.",
    show: "Show",
  },
  access: "Accessibility permission",
  accessOn: "Allowed. Lapstead can detect and move windows.",
  accessOff: "Not allowed. Lapstead can't detect or move windows.",
  update: {
    label: "Updates",
    version: (now: string) => `Version ${now}`,
    latest: (now: string) => `Version ${now} is the latest version.`,
    available: (next: string, now: string) => `Version ${next} is available. You have ${now}.`,
    look: "Check now",
    looking: "Checking…",
    install: "Install and restart",
    installing: "Installing…",
    installingHint: "Lapstead restarts when the new version is ready. Your workspaces stay as they are.",
    page: "Open download page",
    auto: "Check for updates automatically",
    autoHint: "Asks GitHub for the latest version once a day. Lapstead doesn't use the internet for anything else.",
    /** Next to the button that opens the settings. */
    news: "Update available",
  },
  layoutsPanel: "Workspaces panel",
  windowsPanel: "Windows panel",
  layouts: "Workspaces",
  noLayouts: "Connect a display and it shows up here.",
  newLayout: "New workspace",
  connected: "Connected",
  /** The layout for the laptop on its own, apart from those for a set of displays. */
  standard: "Default",
  laptop: "Laptop only",
  laptopText: "With no other display",
  notSaved: "Not saved yet",
  rename: "Rename",
  delete: "Delete",
  deleteLayout: (name: string) => `Delete ${name}`,
  deleteTitle: (name: string) => `Delete workspace ${name}?`,
  deleteText: (n: number) =>
    n ? `Its ${s(n, "saved window position")} will be deleted too.` : "It has no saved window positions.",
  cancel: "Cancel",
  deleted: (name: string) => `Workspace ${name} deleted.`,

  layoutName: "Workspace name",
  nameTaken: "Name already in use",
  save: "Save",
  dialog: {
    close: "Close",
    name: "Name",
    namePlaceholder: "Home, office, meeting…",
    room: "Background color",
    rooms: { wood: "Wood", white: "White", red: "Red", green: "Green" },
    icons: {
      monitor: "Display",
      laptop: "Laptop",
    } as Record<string, string>,
    openApps: "Open closed apps",
    openAppsHint: "Restoring this workspace also opens its apps that aren't running.",
  },
  edit: "Edit…",
  editTitle: "Edit workspace",
  moveUp: "Move up",
  moveDown: "Move down",
  displayCount: (n: number) => s(n, "display"),
  moreWindows: (n: number) => `${n} more`,
  noDisplays: "No displays",
  detected: (n: number) => `Connected now: ${s(n, "display")}`,
  sameAs: (name: string, n: number) => `${s(n, "display")} from ${name}`,
  changeDisplays: "Change displays…",
  changeTitle: (name: string) => `Change displays of ${name}`,
  changeText:
    "Saved positions stay on displays you keep. The others move to the new displays. Open windows don't move until you restore the workspace.",
  noOtherDisplays: "There are no other displays to use. Connect them first.",
  addDisplays: (n: number) => `Add ${s(n, "display")}`,
  otherDisplays: "Other displays…",
  displaysChanged: (n: number) => (n ? `${s(n, "saved position")} moved to another display.` : ""),
  pinOpen: (n: number) => `Save ${s(n, "window")}`,
  /** Moves windows as another workspace has them, whose name this is. */
  fit: (name: string) => `Arrange like ${name}`,
  startTitle: "Create your first workspace",
  startText: "A workspace saves your displays and where your windows go on them.",

  restore: "Restore workspace",
  restoreCount: (n: number) => `Restore ${s(n, "window")}`,
  nothingToRestore: "Nothing to restore",
  /** One of several workspaces for the same displays. */
  preferred: "Restore without asking",
  preferredHint: "This workspace is restored when you connect these displays.",
  /** Said of another one, whose name this is. */
  otherPreferred: (name: string) => `${name} is restored when these displays are connected.`,
  /** Next to the button `fit`. */
  canFit: (name: string) => `The windows can be arranged like in ${name}, fitted to these displays.`,
  severalFit: "Several workspaces have these displays, so connecting them asks which one to restore.",
  severalFitUnasked:
    'Several workspaces have these displays, and Lapstead can\'t ask which one to restore while notifications are off. Turn on "Restore without asking" in the settings of one of them.',
  /** Only what the screen can't show. Most of the time that is nothing. */
  layoutText(p: LayoutView, missing: string[], arrival: Arrival, system: string): string {
    if (!p.monitors.length) return "These displays are connected now. Add them to save where your windows go.";
    if (!p.pins.length && p.isDefault && !p.connected)
      return "Where windows go when only the laptop is left. Drag them, or save all of them as they are.";
    if (!p.pins.length) return "Click a window to save its position, or save all of them.";
    if (p.borrowedFrom)
      return `These positions come from ${p.borrowedFrom}, fitted to these displays. What you change here is saved apart from it.`;
    if (p.connected)
      return p.displaysMoved ? `Displays are arranged differently in ${system}. Restoring changes that too.` : "";
    const when = missing.length ? `Connect ${missing.join(", ")}` : "Disconnect the other displays";
    return {
      on: `${when} and this workspace is restored automatically.`,
      ask: `${when} and a notification asks whether to restore this workspace.`,
      off: `${when} to restore this workspace.`,
    }[arrival];
  },
  restored: (a: Restored): string => {
    if (a.interrupted) return "The display configuration changed, so restoring stopped. Restore the workspace again.";
    const out = [];
    if (a.displaysMoved) out.push("Display arrangement restored.");
    if (a.displaysFailed) out.push("The display arrangement couldn't be changed.");
    if (a.sound) out.push(`Sound now comes out of ${a.sound}.`);
    if (a.soundFailed) out.push("The sound output couldn't be changed.");
    if (a.muted !== null) out.push(a.muted ? "Sound muted." : "Sound is on again.");
    if (a.muteFailed) out.push("This sound output can't be muted.");
    if (a.wallpaperFailed) out.push("A wallpaper couldn't be changed.");
    if (a.moved) out.push(`${s(a.moved, "window")} restored.`);
    else if (!out.length && !a.wallpaperChanged && !a.failed && !a.notVisible && !a.notRunning && !a.opened)
      out.push("All windows are already in their saved positions.");
    if (a.opened) out.push(`Opening ${s(a.opened, "app")}.`);
    if (a.failed) out.push(`${s(a.failed, "window")} couldn't be moved.`);
    if (a.notVisible) out.push(`${s(a.notVisible, "window")} not on this desktop, skipped.`);
    if (a.notRunning) out.push(`${s(a.notRunning, "window")} of apps that aren't running, skipped.`);
    return out.join(" ");
  },

  status: {
    inPlace: "In saved position",
    moved: "Moved",
    notVisible: "Not on this desktop",
    notRunning: "App not running",
    unknown: "Saved",
  } as Record<Status, string>,
  movedGuess: "Moved (best guess)",
  savePosition: (app: string) => `Save position of ${app}`,
  dontSave: (app: string) => `Don't save position of ${app}`,
  putBack: "Restore",
  pinHere: (n: number): string => (n === 1 ? "Save current position" : "Save current positions"),
  undo: "Undo",
  redo: "Redo",
  /** The change was not in the workspace on screen. */
  undone: (name?: string) => (name ? `Undid the last change to ${name}.` : "Undid the last change."),
  redone: (name?: string) => (name ? `Redid the last change to ${name}.` : "Redid the last change."),
  unpinned: (app: string) => `Position of ${app} is no longer saved.`,
  savedPlace: (app: string) => `${app}, saved position`,
  zoomIn: (name: string) => `Zoom in on ${name}`,
  zoomOut: "Show all displays",
  windowList: "Windows",
  savedWindows: "Position saved",
  otherWindows: "Not saved",
  workspaceSettings: "Workspace",
  openWorkspaceSettings: "Workspace settings",
  noWindows: "No open windows.",
  putOn: "Display",
  position: "Position",
  size: "Size",
  saveThis: "Save position",
  saveThisHint: "Turn on to save where it is now.",
  fullScreen: "Full screen",
  fullScreenHint:
    "Hides the menu bar too, so this is more than “Fill”. Restoring brings the window back in full screen.",
  offPlace: "This window isn't in its saved position.",
  layoutSummary: (displays: number, windows: number) => `${s(displays, "display")}, ${s(windows, "window")}`,
  sound: "Sound output",
  soundLabel: "Where sound comes out",
  mute: "Mute",
  muteLayout: (name: string) => `Mute ${name}`,
  unmuteLayout: (name: string) => `Unmute ${name}`,
  leaveAsIs: "Leave as is",
  /** For a sound output that is not connected. */
  notConnected: (name: string) => `${name} (not connected)`,
  notConnectedHint: "It is used as soon as it is connected.",
  wallpaper: "Wallpaper",
  wallpapersDiffer: "Different on each display",
  choosePicture: "Choose a picture…",
  wallpaperEach: "Open a display to give it a picture of its own.",
  wallpaperOneWay: "Undo can't bring back the wallpaper you have now. To use it again, choose it in System Settings.",
  detailsHint: "Click a window or a display to set it up on its own.",
  editLook: "Edit",
  morePlaces: "Show more",
  fewerPlaces: "Show less",

  splitText: "Divide between windows",
  splitNeedsTwo: "Save the position of two or more windows on this display to divide it between them.",
  splits: {
    columns: "Side by side",
    rows: "Stacked",
    grid: "Grid",
    mainLeft: "Large left",
    mainRight: "Large right",
  },
  rotate: "Swap places",
  windowsRefused: (n: number) => (n ? `${s(n, "window")} couldn't be moved.` : ""),

  picture: {
    title: "Image to share",
    create: "Create image to share…",
    mood: "Mood",
    sunset: "Sunset",
    day: "Day",
    night: "Night",
    shape: "Shape",
    wide: "Wide",
    square: "Square",
    apps: "Apps in the image",
    appsHint: "Only app icons are shown, never titles or names.",
    save: "Save as file",
    copy: "Copy image",
    copied: "Copied",
    copyLink: "Copy link",
    code: "QR code",
    codeHint: "Lapstead makes the same workspace from this image. The code has no titles or names in it.",
    codeTooLarge: "This workspace has too many windows for a QR code in the image.",
  },
  received: {
    title: "Shared workspace",
    text: "This is how it looks on your displays. Adding it moves no windows.",
    leftOut: (n: number) => `${s(n, "window")} left out, because you have fewer displays.`,
    apps: "Apps to add",
    missing: (names: string) => `Left out because they aren't installed: ${names}`,
    add: "Add workspace",
    name: "Received",
    drop: "Drop the image to see its workspace.",
    fromImage: "Open a shared image…",
  },
  place: "Position windows",
  arrange: "Arrange displays",
  arrangeText: (connected: boolean, system: string): string =>
    connected
      ? `Drag them to match your desk. ${system} follows right away.`
      : `Drag them to match your desk. ${system} follows when you restore.`,
  displays: "Displays",
  mainDisplay: "Main display",

  width: "Width",
  height: "Height",
  ratio: "Ratio",
  ratioHint: (r: string) => `Resize to ${r}`,
  tiles: {
    fill: "Fill",
    center: "Center",
    leftHalf: "Left half",
    rightHalf: "Right half",
    topHalf: "Top half",
    bottomHalf: "Bottom half",
    leftThird: "Left 1/3",
    middleThird: "Middle 1/3",
    rightThird: "Right 1/3",
    leftTwoThirds: "Left 2/3",
    rightTwoThirds: "Right 2/3",
    topLeft: "Top left",
    topRight: "Top right",
    bottomLeft: "Bottom left",
    bottomRight: "Bottom right",
  },

  needAccess:
    "Lapstead needs Accessibility permission to detect and move windows. Allow it in System Settings, then restart Lapstead.",
  openSettings: "Open System Settings",
  restart: "Restart",
  showFile: "Show File",
  readAgain: "Try Again",
  stillUnreadable: "The file still can't be read. Repair it or move it away, then try again.",
  storeError: (e: string) => `${e.replace(/\.?$/, ".")} Changes can't be saved until this is resolved.`,
  errors,
};
export type Strings = typeof en;
export type TileName = keyof Strings["tiles"];
export type SplitName = keyof Strings["splits"];
