import type { Strings } from "./en";

const s = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

export const de: Strings = {
  systemName: "macOS",
  settings: "Einstellungen",
  settingsGroups: { general: "Allgemein", restoring: "Wiederherstellen" },
  close: "Schließen",
  language: "Sprache",
  appearance: "Erscheinungsbild",
  system: "Automatisch",
  light: "Hell",
  dark: "Dunkel",
  listForm: {
    label: "Liste der Arbeitsbereiche",
    hint: "Zeigt ein Bild jedes Schreibtischs oder nur die Namen.",
    brief: "Namen",
    pictures: "Bilder",
  },
  snapping: "In der Vorschau beim Ziehen einrasten",
  snappingHint:
    "Richtet Fenster an den Rändern der Displays und an anderen Fenstern aus. Zum kurzen Ausschalten die Wahltaste gedrückt halten.",
  showUnpinned: "Alle offenen Fenster in der Vorschau zeigen",
  showUnpinnedHint: "Auch die ohne gesicherte Position. In der Liste rechts stehen sie immer.",
  arrivals: "Wenn sich die Displays ändern",
  arrivalsOn: "Automatisch",
  arrivalsAsk: "Fragen",
  arrivalsOff: "Aus",
  arrivalsHint: {
    on: "Stellt den Arbeitsbereich für die verbundenen Displays wieder her. Ist nicht klar, welcher, oder gibt es noch keinen, fragt eine Mitteilung. Nach dem Ruhezustand kommen Fenster dorthin zurück, wo sie vorher waren.",
    ask: "Eine Mitteilung fragt vor dem Wiederherstellen. Mitteilungen müssen in macOS erlaubt sein.",
    off: "Beim Verbinden oder Trennen von Displays werden keine Fenster bewegt.",
  },
  notices: "Mitteilungen",
  noticesOff:
    "Mitteilungen sind ausgeschaltet. Lapstead kann deshalb nicht fragen, ob ein Arbeitsbereich wiederhergestellt werden soll.",
  noticesNeeded:
    "Das Wiederherstellen funktioniert. Mitteilungen sind ausgeschaltet und nur nötig, wenn Lapstead fragen muss.",
  settingsError:
    "Deine Einstellungen konnten nicht gelesen werden, deshalb wird nichts automatisch wiederhergestellt. Wähle neu, was passieren soll, wenn sich Displays ändern. Eine Kopie der alten Datei bleibt erhalten.",
  animate: "Fensterbewegung zeigen",
  animateHint: "Wenn du Displays anschließt, fliegen die App-Symbole dorthin, wo ihre Fenster hinkommen.",
  placing: "Fenster beim Öffnen einer App bewegen",
  placingHint: "Auch Fenster von Apps, die du später öffnest, kommen an ihre gesicherte Position.",
  magnet: "Gezogene Fenster einrasten lassen",
  magnetHint:
    "Wenn du ein Fenster ziehst, leuchtet seine gesicherte Position. Lässt du es in der Nähe los, rastet es dort ein.",
  throwing: "Fenster auf ein anderes Display werfen",
  throwingHint:
    "Lass ein Fenster los, während du es schnell zu einem anderen Display ziehst, und es landet dort von selbst.",
  shaking: "Fenster schütteln, um alle wiederherzustellen",
  shakingHint:
    "Halte ein beliebiges Fenster fest und schüttle es hin und her: Alle Fenster kommen an ihre gesicherten Positionen.",
  shortcuts: {
    restore: {
      label: "Kurzbefehl zum Wiederherstellen",
      hint: "Funktioniert in jeder App. Stellt den Arbeitsbereich für die verbundenen Displays wieder her.",
    },
    unfold: {
      label: "Kurzbefehl, um ein Display auf dem Laptop zu sehen",
      hint: "Zeigt die Fenster, wenn nur der Laptop da ist, so wie auf deinem externen Display. Nochmal drücken wechselt zum nächsten, am Ende ist alles wie vorher.",
    },
    peek: {
      label: "Kurzbefehl zum Bewegen von Fenstern in einer kleinen Ansicht aller Displays",
      hint: "Zeigt alle Displays verkleinert, solange du ihn gedrückt hältst. Ziehst du dort ein Fenster, bewegt sich das echte.",
    },
    switch: {
      label: "Kurzbefehl zum Wechseln des Arbeitsbereichs",
      hint: "Zeigt die Arbeitsbereiche für die verbundenen Displays, solange du ihn gedrückt hältst. Nochmal drücken wechselt zum nächsten, Loslassen übernimmt ihn.",
    },
  },
  peekText:
    "Zieh ein Fenster, um es zu bewegen. Gesicherte Positionen bleiben, wie sie sind. Lass die Tasten los, um dies zu schließen.",
  switching: {
    how: "Nochmal drücken für den nächsten, loslassen zum Wechseln.",
    howOrCancel: "Nochmal drücken für den nächsten, loslassen zum Wechseln, Esc bricht ab.",
    alone: "Sobald es einen weiteren Arbeitsbereich für diese Displays gibt, kannst du hier wechseln.",
    inUse: "Aktiv",
    hide: "Andere Apps beim Wechseln des Arbeitsbereichs ausblenden",
    hideHint:
      "Blendet Apps ohne Fenster im neuen Arbeitsbereich aus, nur beim Wechseln mit diesem Kurzbefehl. Sie laufen weiter und erscheinen wieder, wenn du zurückwechselst.",
  },
  shortcutHow: "Halte mindestens zwei der Tasten ⌃ ⌥ ⇧ ⌘ und drücke einen Buchstaben oder eine Zahl. Esc bricht ab.",
  shortcutSet: "Kurzbefehl festlegen",
  shortcutWaiting: "Tasten drücken …",
  shortcutRemove: "Entfernen",
  login: "Bei der Anmeldung öffnen",
  loginHint: "Startet in der Menüleiste, ohne ein Fenster zu öffnen.",
  loginBlocked: "In den Systemeinstellungen ausgeschaltet. Erlaube Lapstead dort.",
  menu: {
    restore: "Arbeitsbereich wiederherstellen",
    noLayouts: "Keine gesicherten Arbeitsbereiche",
    open: "Lapstead öffnen",
    quit: "Lapstead beenden",
  },
  arrival: {
    askTitle: "Arbeitsbereich „{name}“ wiederherstellen?",
    askText: "Seine Displays sind verbunden.",
    askManyTitle: "Welchen Arbeitsbereich wiederherstellen?",
    askManyText: "Zu den verbundenen Displays passen mehrere Arbeitsbereiche.",
    fitTitle: "Fenster wie in „{name}“ anordnen?",
    fitText: "Für diese Displays gibt es noch keinen Arbeitsbereich. Die Fenstergrößen werden angepasst.",
    fit: "Anordnen",
    doneTitle: "Arbeitsbereich „{name}“ wiederhergestellt",
    moved: "Bewegte Fenster: {n}.",
    sound: "Ton kommt jetzt aus: {name}.",
    noSound: "Die Tonausgabe konnte nicht geändert werden.",
    muted: "Ton ausgeschaltet.",
    unmuted: "Ton wieder eingeschaltet.",
    noMute: "Diese Tonausgabe lässt sich nicht stummschalten.",
    noWallpaper: "Ein Hintergrundbild konnte nicht geändert werden.",
    skipped: "Nicht bewegte Fenster: {n}. Öffne Lapstead, um sie zu prüfen.",
    closed: "Nicht geöffnete Apps: {n}.",
    opening: "Apps, die gerade öffnen: {n}.",
    open: "Apps öffnen ({n})",
    saveTitle: "Diese Fensterpositionen sichern?",
    saveText: "Für diese Displays gibt es noch keinen Arbeitsbereich.",
    save: "Sichern",
    savedTitle: "Arbeitsbereich „{name}“ gesichert",
    savedText: "Gesicherte Fensterpositionen: {n}. Den Namen kannst du in Lapstead ändern.",
    backTitle: "Fenster sind wieder dort, wo sie vor dem Ruhezustand waren",
    askBackTitle: "Fenster dorthin zurückbewegen, wo sie vor dem Ruhezustand waren?",
    askBackText: "Einige haben sich bewegt, während das Display aus war.",
    updateTitle: "Lapstead {version} ist verfügbar",
    updateText: "Du kannst es in den Einstellungen installieren.",
    stoppedTitle: "Lapstead funktioniert nicht mehr",
    stoppedText: "Starte die App neu, damit Fenster wiederhergestellt werden.",
    restore: "Wiederherstellen",
    undo: "Widerrufen",
  },
  welcome: {
    back: "Zurück",
    next: "Weiter",
    later: "Später",
    start: "Los geht’s",
    hello: "Willkommen bei Lapstead",
    helloText: "Schließe deine Displays an, und die Fenster kehren an ihre gesicherte Position zurück.",
    how: "Einmal sichern, und die Fenster kommen zurück",
    scenes: [
      "Sichere, wo deine Fenster sind.",
      "Trennst du ein Display, landen sie auf dem Laptop.",
      "Schließt du es wieder an, kehren sie zurück.",
    ],
    access: "Lapstead erlauben, Fenster zu bewegen",
    accessText: "Aktiviere Lapstead in den Systemeinstellungen in der Liste „Bedienungshilfen“.",
    privacy: "Gelesen werden Titel, Position und Größe der Fenster, nie ihr Inhalt.",
    pane: "Bedienungshilfen",
    stuck: "Aktiviert, aber hier ändert sich nichts?",
    allowed: "Fenster können jetzt bewegt werden",
    settings: "Was soll passieren, wenn du die Displays wieder anschließt?",
    settingsText: "Du kannst alles später in den Einstellungen ändern.",
    loginWhy: "Lapstead muss laufen, um ein neues Display zu bemerken.",
    answers: {
      on: "Fenster kehren sofort an ihre gesicherte Position zurück.",
      ask: "Eine Mitteilung fragt, bevor sich etwas bewegt.",
      off: "Fenster bewegen sich nur, wenn du in der App auf die Taste klickst.",
    },
    save: "Fenster so sichern, wie sie jetzt sind?",
    saveText: "Du kannst ein Fenster später in der App ziehen, um seine Position zu ändern.",
    saved: "Die Fensterpositionen sind gesichert",
    again: "So funktioniert’s",
    againHint: "Zeigt die Einführung vom ersten Start noch einmal.",
    show: "Zeigen",
  },
  access: "Erlaubnis für Bedienungshilfen",
  accessOn: "Erlaubt. Lapstead kann Fenster erkennen und bewegen.",
  accessOff: "Nicht erlaubt. Lapstead kann Fenster weder erkennen noch bewegen.",
  update: {
    label: "Updates",
    version: (now) => `Version ${now}`,
    latest: (now) => `Version ${now} ist die neueste Version.`,
    available: (next, now) => `Version ${next} ist verfügbar. Du hast ${now}.`,
    look: "Jetzt suchen",
    looking: "Suche läuft…",
    install: "Installieren und neu starten",
    installing: "Wird installiert…",
    installingHint: "Lapstead startet neu, sobald die neue Version bereit ist. Deine Arbeitsbereiche bleiben erhalten.",
    page: "Downloadseite öffnen",
    auto: "Automatisch nach Updates suchen",
    autoHint: "Fragt GitHub einmal am Tag nach der neuesten Version. Sonst nutzt Lapstead das Internet nicht.",
    news: "Neue Version",
  },
  layoutsPanel: "Bereich mit Arbeitsbereichen",
  windowsPanel: "Bereich mit Fenstern",
  layouts: "Arbeitsbereiche",
  noLayouts: "Verbinde ein Display, dann erscheint es hier.",
  newLayout: "Neuer Arbeitsbereich",
  connected: "Verbunden",
  standard: "Standard",
  laptop: "Nur Laptop",
  laptopText: "Ohne weiteres Display",
  notSaved: "Noch nicht gesichert",
  rename: "Umbenennen",
  delete: "Löschen",
  deleteLayout: (name) => `${name} löschen`,
  deleteTitle: (name) => `Arbeitsbereich „${name}“ löschen?`,
  deleteText: (n) =>
    n
      ? `${s(n, "gesicherte Fensterposition wird", "gesicherte Fensterpositionen werden")} mit gelöscht.`
      : "Er enthält keine gesicherten Fensterpositionen.",
  cancel: "Abbrechen",
  deleted: (name) => `Arbeitsbereich „${name}“ gelöscht.`,

  layoutName: "Name des Arbeitsbereichs",
  nameTaken: "Name wird schon verwendet",
  save: "Sichern",
  dialog: {
    close: "Schließen",
    name: "Name",
    namePlaceholder: "Zuhause, Büro, Besprechung …",
    room: "Hintergrundfarbe",
    rooms: { wood: "Holz", white: "Weiß", red: "Rot", green: "Grün" },
    icons: {
      monitor: "Display",
      laptop: "Laptop",
    },
    openApps: "Geschlossene Apps öffnen",
    openAppsHint: "Beim Wiederherstellen werden auch die Apps geöffnet, die gerade nicht laufen.",
  },
  edit: "Bearbeiten …",
  editTitle: "Arbeitsbereich bearbeiten",
  moveUp: "Nach oben",
  moveDown: "Nach unten",
  displayCount: (n) => s(n, "Display", "Displays"),
  moreWindows: (n) => `${n} weitere`,
  noDisplays: "Keine Displays",
  detected: (n) => `Jetzt verbunden: ${s(n, "Display", "Displays")}`,
  sameAs: (name, n) => `${s(n, "Display", "Displays")} von „${name}“`,
  changeDisplays: "Displays ändern …",
  changeTitle: (name) => `Displays von „${name}“ ändern`,
  changeText:
    "Auf Displays, die du behältst, bleiben die gesicherten Positionen. Die übrigen wechseln auf die neuen Displays. Offene Fenster bewegen sich erst beim Wiederherstellen.",
  noOtherDisplays: "Es gibt keine anderen Displays zur Auswahl. Verbinde sie zuerst.",
  addDisplays: (n) => `${s(n, "Display", "Displays")} hinzufügen`,
  otherDisplays: "Andere Displays …",
  displaysChanged: (n) =>
    n ? `${s(n, "gesicherte Position", "gesicherte Positionen")} auf ein anderes Display verschoben.` : "",
  pinOpen: (n) => `${n} Fenster sichern`,
  fit: (name) => `Wie „${name}“ anordnen`,
  startTitle: "Erstelle deinen ersten Arbeitsbereich",
  startText: "Ein Arbeitsbereich merkt sich deine Displays und wo deine Fenster darauf liegen.",

  restore: "Wiederherstellen",
  restoreCount: (n) => `${n} Fenster wiederherstellen`,
  nothingToRestore: "Nichts wiederherzustellen",
  preferred: "Ohne Nachfrage wiederherstellen",
  preferredHint: "Beim Verbinden dieser Displays wird dieser Arbeitsbereich wiederhergestellt.",
  otherPreferred: (name) => `Beim Verbinden dieser Displays wird ${name} wiederhergestellt.`,
  canFit: (name) => `Die Fenster können wie in „${name}“ angeordnet werden, angepasst an diese Displays.`,
  severalFit:
    "Mehrere Arbeitsbereiche haben diese Displays. Beim Verbinden wird gefragt, welcher wiederhergestellt werden soll.",
  severalFitUnasked:
    "Mehrere Arbeitsbereiche haben diese Displays, und ohne Mitteilungen kann Lapstead nicht fragen. Schalte bei einem davon „Ohne Nachfrage wiederherstellen“ ein.",
  layoutText(p, missing, arrival, system) {
    if (!p.monitors.length)
      return "Diese Displays sind gerade verbunden. Füge sie hinzu, um Fensterpositionen zu sichern.";
    if (!p.pins.length && p.isDefault && !p.connected)
      return "So liegen die Fenster, wenn nur der Laptop da ist. Ziehe sie an ihren Platz oder sichere alle, wie sie sind.";
    if (!p.pins.length) return "Klicke auf ein Fenster, um seine Position zu sichern, oder sichere alle.";
    if (p.borrowedFrom)
      return `Diese Positionen stammen aus „${p.borrowedFrom}“ und sind an diese Displays angepasst. Änderungen hier werden getrennt gesichert.`;
    if (p.connected)
      return p.displaysMoved
        ? `Die Displays sind in ${system} anders angeordnet. Beim Wiederherstellen ändert sich auch das.`
        : "";
    const when = missing.length ? `Verbinde ${missing.join(", ")}` : "Trenne die anderen Displays";
    return {
      on: `${when}, dann wird dieser Arbeitsbereich automatisch wiederhergestellt.`,
      ask: `${when}, dann fragt eine Mitteilung, ob dieser Arbeitsbereich wiederhergestellt werden soll.`,
      off: `${when}, um diesen Arbeitsbereich wiederherzustellen.`,
    }[arrival];
  },
  restored(a) {
    if (a.interrupted)
      return "Die Displays haben sich geändert, deshalb wurde abgebrochen. Stelle den Arbeitsbereich noch einmal wieder her.";
    const out = [];
    if (a.displaysMoved) out.push("Anordnung der Displays wiederhergestellt.");
    if (a.displaysFailed) out.push("Die Anordnung der Displays konnte nicht geändert werden.");
    if (a.sound) out.push(`Ton kommt jetzt aus: ${a.sound}.`);
    if (a.soundFailed) out.push("Die Tonausgabe konnte nicht geändert werden.");
    if (a.muted !== null) out.push(a.muted ? "Ton ausgeschaltet." : "Ton wieder eingeschaltet.");
    if (a.muteFailed) out.push("Diese Tonausgabe lässt sich nicht stummschalten.");
    if (a.wallpaperFailed) out.push("Ein Hintergrundbild konnte nicht geändert werden.");
    if (a.moved) out.push(`${a.moved} Fenster wiederhergestellt.`);
    else if (!out.length && !a.wallpaperChanged && !a.failed && !a.notVisible && !a.notRunning && !a.opened)
      out.push("Alle Fenster sind schon an ihrer gesicherten Position.");
    if (a.opened) out.push(`${s(a.opened, "App wird", "Apps werden")} geöffnet.`);
    if (a.failed) out.push(`${s(a.failed, "Fenster konnte", "Fenster konnten")} nicht bewegt werden.`);
    if (a.notVisible) out.push(`${a.notVisible} Fenster auf einem anderen Schreibtisch übersprungen.`);
    if (a.notRunning) out.push(`${a.notRunning} Fenster von nicht geöffneten Apps übersprungen.`);
    return out.join(" ");
  },

  status: {
    inPlace: "An gesicherter Position",
    moved: "Bewegt",
    notVisible: "Nicht auf diesem Schreibtisch",
    notRunning: "App nicht geöffnet",
    unknown: "Gesichert",
  },
  movedGuess: "Bewegt (vermutlich)",
  savePosition: (app) => `Position von ${app} sichern`,
  dontSave: (app) => `Position von ${app} nicht sichern`,
  putBack: "Zurücksetzen",
  pinHere: (n) => (n === 1 ? "Aktuelle Position sichern" : "Aktuelle Positionen sichern"),
  undo: "Widerrufen",
  redo: "Wiederholen",
  undone: (name) => (name ? `Letzte Änderung an „${name}“ widerrufen.` : "Letzte Änderung widerrufen."),
  redone: (name) => (name ? `Änderung an „${name}“ wiederholt.` : "Änderung wiederholt."),
  unpinned: (app) => `Die Position von ${app} ist nicht mehr gesichert.`,
  savedPlace: (app) => `${app}, gesicherte Position`,
  zoomIn: (name) => `${name} vergrößern`,
  zoomOut: "Alle Displays zeigen",
  windowList: "Fenster",
  savedWindows: "Position gesichert",
  otherWindows: "Nicht gesichert",
  workspaceSettings: "Arbeitsbereich",
  openWorkspaceSettings: "Einstellungen des Arbeitsbereichs",
  noWindows: "Keine offenen Fenster.",
  putOn: "Display",
  position: "Position",
  size: "Größe",
  saveThis: "Position sichern",
  saveThisHint: "Einschalten, um die jetzige Position zu sichern.",
  fullScreen: "Vollbild",
  fullScreenHint:
    "Verdeckt anders als „Ausfüllen“ auch die Menüleiste. Beim Zurücksetzen kommt das Fenster wieder ins Vollbild.",
  offPlace: "Dieses Fenster ist nicht an seiner gesicherten Position.",
  layoutSummary: (displays, windows) => `${s(displays, "Display", "Displays")}, ${windows} Fenster`,
  sound: "Tonausgabe",
  soundLabel: "Wo der Ton herauskommt",
  mute: "Stummschalten",
  muteLayout: (name) => `${name} stummschalten`,
  unmuteLayout: (name) => `Stummschaltung von ${name} aufheben`,
  leaveAsIs: "Nicht ändern",
  notConnected: (name) => `${name} (nicht verbunden)`,
  notConnectedHint: "Wird verwendet, sobald das Gerät verbunden ist.",
  wallpaper: "Hintergrundbild",
  wallpapersDiffer: "Je nach Display anders",
  choosePicture: "Bild auswählen …",
  wallpaperEach: "Öffne ein Display, um ihm ein eigenes Bild zu geben.",
  wallpaperOneWay:
    "Das jetzige Hintergrundbild lässt sich nicht durch Widerrufen zurückholen. Wähle es dafür in den Systemeinstellungen aus.",
  detailsHint: "Klicke auf ein Fenster oder ein Display, um es einzeln einzustellen.",
  editLook: "Bearbeiten",
  morePlaces: "Mehr zeigen",
  fewerPlaces: "Weniger zeigen",

  splitText: "Auf Fenster aufteilen",
  splitNeedsTwo:
    "Sichere auf diesem Display die Position von mindestens zwei Fenstern, um es zwischen ihnen aufzuteilen.",
  splits: {
    columns: "Nebeneinander",
    rows: "Übereinander",
    grid: "Raster",
    mainLeft: "Links groß",
    mainRight: "Rechts groß",
  },
  rotate: "Plätze tauschen",
  windowsRefused: (n) => (n ? `${s(n, "Fenster konnte", "Fenster konnten")} nicht bewegt werden.` : ""),

  picture: {
    title: "Bild zum Teilen",
    create: "Bild zum Teilen erstellen …",
    mood: "Stimmung",
    sunset: "Abendrot",
    day: "Tag",
    night: "Nacht",
    shape: "Format",
    wide: "Breit",
    square: "Quadrat",
    apps: "Apps im Bild",
    appsHint: "Nur App-Symbole sind zu sehen, keine Titel oder Namen.",
    save: "Als Datei sichern",
    copy: "Bild kopieren",
    copied: "Kopiert",
    copyLink: "Link kopieren",
    code: "QR-Code",
    codeHint: "Lapstead macht aus diesem Bild denselben Arbeitsbereich. Der Code enthält keine Titel oder Namen.",
    codeTooLarge: "Dieser Arbeitsbereich hat zu viele Fenster für einen QR-Code im Bild.",
  },
  received: {
    title: "Geteilter Arbeitsbereich",
    text: "So sieht er auf deinen Displays aus. Beim Hinzufügen wird kein Fenster bewegt.",
    leftOut: (n) => `${n === 1 ? "1 Fenster fehlt" : `${n} Fenster fehlen`}, weil du weniger Displays hast.`,
    apps: "Apps zum Hinzufügen",
    missing: (names) => `Nicht installiert und daher nicht dabei: ${names}`,
    add: "Arbeitsbereich hinzufügen",
    name: "Erhalten",
    drop: "Lege das Bild ab, um den Arbeitsbereich zu sehen.",
    fromImage: "Geteiltes Bild öffnen …",
  },
  place: "Fenster platzieren",
  arrange: "Displays anordnen",
  arrangeText: (connected, system) =>
    connected
      ? `Ziehe sie so, wie sie auf deinem Tisch stehen. ${system} übernimmt das sofort.`
      : `Ziehe sie so, wie sie auf deinem Tisch stehen. ${system} übernimmt das beim Wiederherstellen.`,
  displays: "Displays",
  mainDisplay: "Hauptdisplay",

  width: "Breite",
  height: "Höhe",
  ratio: "Format",
  ratioHint: (r) => `Größe auf ${r} ändern`,
  tiles: {
    fill: "Ausfüllen",
    center: "Mitte",
    leftHalf: "Linke Hälfte",
    rightHalf: "Rechte Hälfte",
    topHalf: "Obere Hälfte",
    bottomHalf: "Untere Hälfte",
    leftThird: "Links 1/3",
    middleThird: "Mitte 1/3",
    rightThird: "Rechts 1/3",
    leftTwoThirds: "Links 2/3",
    rightTwoThirds: "Rechts 2/3",
    topLeft: "Oben links",
    topRight: "Oben rechts",
    bottomLeft: "Unten links",
    bottomRight: "Unten rechts",
  },

  needAccess:
    "Lapstead braucht die Erlaubnis für Bedienungshilfen, um Fenster zu erkennen und zu bewegen. Erlaube es in den Systemeinstellungen und starte Lapstead dann neu.",
  openSettings: "Systemeinstellungen öffnen",
  restart: "Neu starten",
  showFile: "Datei zeigen",
  readAgain: "Erneut versuchen",
  stillUnreadable:
    "Die Datei kann noch immer nicht gelesen werden. Repariere oder verschiebe sie und versuche es dann erneut.",
  storeError: (e) => `${e.replace(/\.?$/, ".")} Änderungen können erst wieder gesichert werden, wenn das behoben ist.`,
  errors: {
    noAccess: "Lapstead braucht die Erlaubnis für Bedienungshilfen.",
    nameEmpty: "Gib einen Namen für den Arbeitsbereich ein.",
    nameTaken: (name) => `Es gibt schon einen Arbeitsbereich mit dem Namen „${name}“.`,
    workspaceGone: "Diesen Arbeitsbereich gibt es nicht mehr.",
    noDisplay: "Kein Display gefunden.",
    noDisplaysInWorkspace: "Füge dem Arbeitsbereich zuerst Displays hinzu.",
    notConnected: (name) => `Die Displays von „${name}“ sind nicht verbunden.`,
    windowGone: "Das Fenster ist nicht mehr zu sehen. Es wurde geschlossen oder liegt auf einem anderen Schreibtisch.",
    windowClosed: "Dieses Fenster ist geschlossen.",
    notSaved: "Die Position dieses Fensters ist nicht mehr gesichert.",
    badSize: "Diese Größe oder Position ist nicht gültig.",
    mustTouch: "Displays müssen sich berühren und dürfen sich nicht überlappen.",
    arrangeRefused: "macOS hat diese Anordnung der Displays nicht übernommen.",
    moveRefused: "Die App lässt nicht zu, dass das Fenster bewegt wird.",
    notInstalled: "Diese App ist nicht installiert.",
    pictureFailed: "Das Bild konnte nicht kopiert oder gesichert werden. Versuche es erneut.",
    notADesk: "Darin ist kein Arbeitsbereich von Lapstead. Nimm nach Möglichkeit das Originalbild.",
    deskTooNew: "Das wurde mit einer neueren Version von Lapstead erstellt. Aktualisiere die App, um es zu öffnen.",
    deskTooLarge: "Dieser Arbeitsbereich hat zu viele Fenster zum Teilen.",
    soundRefused: "macOS hat nicht zu dieser Tonausgabe gewechselt.",
    muteRefused: "Diese Tonausgabe lässt sich nicht stummschalten.",
    wallpaperRefused: "Dieses Bild kann nicht als Hintergrundbild verwendet werden. Vielleicht fehlt die Datei.",
    loginRefused: "macOS hat die Einstellung für die Anmeldung nicht geändert.",
    shortcutRefused:
      "Dieser Kurzbefehl ist nicht möglich. Er braucht mindestens zwei der Tasten ⌃ ⌥ ⇧ ⌘, und er darf noch nicht vergeben sein.",
    updateUnreachable:
      "Das Update konnte nicht von GitHub geladen werden. Prüfe die Internetverbindung und versuche es erneut.",
    updateRefused:
      "Das geladene Update konnte nicht überprüft werden, daher wurde nichts geändert. Lade die neue Version selbst.",
    updateBlocked:
      "macOS hat nicht zugelassen, dass Lapstead sich ersetzt. Lade die neue Version und bewege sie in den Ordner „Programme“.",
    unreadable: "Die gesicherten Daten (layouts.json) können nicht gelesen werden.",
    badVersion: (version) =>
      `Die gesicherten Daten (layouts.json) haben eine Version, die nicht unterstützt wird (${version}).`,
    saveFailed: (why) => `Sichern nicht möglich: ${why}`,
    stopped: "Etwas ist schiefgelaufen. Versuche es noch einmal und starte Lapstead neu, wenn es wieder passiert.",
  },
};
