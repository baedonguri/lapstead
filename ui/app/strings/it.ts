import type { Strings } from "./en";

const s = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;
const windows = (n: number) => s(n, "finestra", "finestre");

export const it: Strings = {
  systemName: "macOS",
  settings: "Impostazioni",
  settingsGroups: { general: "Generali", restoring: "Ripristino" },
  close: "Chiudi",
  language: "Lingua",
  appearance: "Aspetto",
  system: "Automatico",
  light: "Chiaro",
  dark: "Scuro",
  listForm: {
    label: "Elenco delle aree di lavoro",
    hint: "Mostra un’immagine di ogni scrivania o solo i nomi.",
    brief: "Nomi",
    pictures: "Immagini",
  },
  snapping: "Allinea durante il trascinamento nell’anteprima",
  snappingHint:
    "Allinea le finestre ai bordi dei monitor e alle altre finestre. Tieni premuto Opzione per disattivarlo temporaneamente.",
  showUnpinned: "Mostra tutte le finestre aperte nell’anteprima",
  showUnpinnedHint: "Anche quelle senza posizione salvata. Nell’elenco a destra ci sono sempre.",
  arrivals: "Quando cambiano i monitor",
  arrivalsOn: "Ripristina",
  arrivalsAsk: "Chiedi",
  arrivalsOff: "Niente",
  arrivalsHint: {
    on: "Ripristina l’area di lavoro dei monitor collegati. Se non è chiaro quale o non ce n’è ancora nessuna, una notifica ti chiede cosa fare. Dopo lo stop, le finestre tornano dov’erano prima.",
    ask: "Una notifica chiede prima di ripristinare. Le notifiche devono essere consentite in macOS.",
    off: "Collegare o scollegare i monitor non sposta nessuna finestra.",
  },
  notices: "Notifiche",
  noticesOff: "Le notifiche sono disattivate, quindi Lapstead non può chiedere se ripristinare un’area di lavoro.",
  noticesNeeded:
    "Il ripristino funziona. Le notifiche sono disattivate e servono solo quando Lapstead deve chiedere qualcosa.",
  settingsError:
    "Non è stato possibile leggere le impostazioni, quindi nulla viene ripristinato automaticamente. Scegli di nuovo cosa succede quando cambiano i monitor. Una copia del vecchio file viene conservata.",
  animate: "Mostra il movimento delle finestre",
  animateHint: "Quando colleghi dei monitor, le icone delle app volano dove andranno le loro finestre.",
  placing: "Sposta le finestre quando si apre un’app",
  placingHint: "Anche le finestre delle app che apri in seguito vanno nella posizione salvata.",
  magnet: "Aggancia le finestre trascinate",
  magnetHint:
    "Quando trascini una finestra, la sua posizione salvata si illumina. Rilasciala lì vicino e andrà al suo posto.",
  throwing: "Lancia le finestre su un altro monitor",
  throwingHint: "Rilascia una finestra mentre la sposti velocemente verso un altro monitor e ci arriverà da sola.",
  shaking: "Scuoti una finestra per ripristinarle tutte",
  shakingHint:
    "Tieni una finestra e scuotila da un lato all’altro: tutte le finestre vanno nella loro posizione salvata.",
  shortcuts: {
    restore: {
      label: "Abbreviazione per ripristinare le finestre",
      hint: "Funziona in qualsiasi app. Ripristina l’area di lavoro dei monitor collegati.",
    },
    unfold: {
      label: "Abbreviazione per vedere un monitor sul portatile",
      hint: "Con il solo portatile, mostra le finestre come sul tuo monitor esterno. Premi di nuovo per il monitor successivo; alla fine torna tutto come prima.",
    },
    peek: {
      label: "Abbreviazione per spostare le finestre in una vista ridotta di tutti i monitor",
      hint: "Mostra tutti i monitor in piccolo finché la tieni premuta. Trascina lì una finestra e si sposta quella vera.",
    },
    switch: {
      label: "Abbreviazione per cambiare area di lavoro",
      hint: "Mostra le aree di lavoro per i monitor collegati finché la tieni premuta. Premi ancora per la successiva e rilascia per cambiare.",
    },
  },
  peekText: "Trascina una finestra per spostarla. Le posizioni salvate non cambiano. Rilascia i tasti per chiudere.",
  switching: {
    how: "Premi ancora per la successiva, rilascia per cambiare.",
    howOrCancel: "Premi ancora per la successiva, rilascia per cambiare, Esc per annullare.",
    alone: "Quando avrai un’altra area di lavoro per questi monitor, potrai cambiare qui.",
    inUse: "In uso",
    hide: "Nascondi le altre app quando cambi area di lavoro",
    hideHint:
      "Nasconde le app senza finestre nella nuova area, solo quando cambi con questa abbreviazione. Restano aperte e riappaiono quando torni.",
  },
  shortcutHow: "Tieni premuti almeno due tasti tra ⌃ ⌥ ⇧ ⌘ e premi una lettera o un numero. Esc annulla.",
  shortcutSet: "Imposta abbreviazione",
  shortcutWaiting: "Premi i tasti…",
  shortcutRemove: "Rimuovi",
  login: "Apri al login",
  loginHint: "Si avvia nella barra dei menu senza aprire la finestra.",
  loginBlocked: "Disattivato in Impostazioni di Sistema. Consenti lì Lapstead.",
  menu: {
    restore: "Ripristina area di lavoro",
    noLayouts: "Nessuna area di lavoro salvata",
    open: "Apri Lapstead",
    quit: "Esci da Lapstead",
  },
  arrival: {
    askTitle: "Ripristinare l’area di lavoro {name}?",
    askText: "I suoi monitor sono collegati.",
    askManyTitle: "Quale area di lavoro vuoi ripristinare?",
    askManyText: "Più aree di lavoro corrispondono ai monitor collegati.",
    fitTitle: "Disporre le finestre come in {name}?",
    fitText: "Questi monitor non hanno ancora un’area di lavoro. Le finestre si adattano alle loro dimensioni.",
    fit: "Disponi",
    doneTitle: "Area di lavoro {name} ripristinata",
    moved: "Finestre spostate: {n}.",
    sound: "L’audio ora esce da {name}.",
    noSound: "Impossibile modificare l’uscita audio.",
    muted: "Audio disattivato.",
    unmuted: "Audio riattivato.",
    noMute: "Non è possibile disattivare l’audio di questa uscita.",
    noWallpaper: "Impossibile modificare uno sfondo.",
    skipped: "Finestre non spostate: {n}. Apri Lapstead per controllarle.",
    closed: "App non aperte: {n}.",
    opening: "App in apertura: {n}.",
    open: "Apri le app ({n})",
    saveTitle: "Salvare la posizione di queste finestre?",
    saveText: "Questi monitor non hanno ancora un’area di lavoro.",
    save: "Salva",
    savedTitle: "Area di lavoro {name} salvata",
    savedText: "Posizioni di finestre salvate: {n}. Puoi cambiare il nome in Lapstead.",
    backTitle: "Le finestre sono di nuovo dov’erano prima dello stop",
    askBackTitle: "Rimettere le finestre dov’erano prima dello stop?",
    askBackText: "Alcune si sono spostate mentre il monitor era spento.",
    updateTitle: "Lapstead {version} è disponibile",
    updateText: "Puoi installarlo nelle impostazioni.",
    stoppedTitle: "Lapstead ha smesso di funzionare",
    stoppedText: "Riavvia l’app perché le finestre vengano di nuovo ripristinate.",
    restore: "Ripristina",
    undo: "Annulla",
  },
  welcome: {
    back: "Indietro",
    next: "Continua",
    later: "Più tardi",
    start: "Inizia",
    hello: "Benvenuto in Lapstead",
    helloText: "Collega i monitor e le finestre tornano dove le hai salvate.",
    how: "Salva una volta e le finestre tornano",
    scenes: [
      "Salva dove si trovano le finestre.",
      "Se scolleghi un monitor, si ammucchiano sul portatile.",
      "Se lo ricolleghi, tornano alla posizione salvata.",
    ],
    access: "Consenti a Lapstead di spostare le finestre",
    accessText: "Attiva Lapstead nell’elenco Accessibilità di Impostazioni di Sistema.",
    privacy: "Legge titolo, posizione e dimensioni delle finestre, mai il contenuto.",
    pane: "Accessibilità",
    stuck: "L’hai attivato, ma qui non cambia nulla?",
    allowed: "Ora le finestre si possono spostare",
    settings: "Cosa deve succedere quando ricolleghi questi monitor?",
    settingsText: "Puoi cambiare tutto in seguito nelle impostazioni.",
    loginWhy: "Lapstead deve essere aperto per accorgersi che colleghi un monitor.",
    answers: {
      on: "Le finestre tornano subito alla posizione salvata.",
      ask: "Una notifica chiede prima di spostare qualcosa.",
      off: "Le finestre si spostano solo se fai clic sul pulsante nell’app.",
    },
    save: "Salvare le finestre come sono ora?",
    saveText: "In seguito puoi trascinare una finestra nell’app per cambiarne la posizione.",
    saved: "Le posizioni delle finestre sono salvate",
    again: "Come funziona",
    againHint: "Mostra di nuovo l’introduzione del primo avvio.",
    show: "Mostra",
  },
  access: "Permesso Accessibilità",
  accessOn: "Consentito. Lapstead può rilevare e spostare le finestre.",
  accessOff: "Non consentito. Lapstead non può rilevare né spostare le finestre.",
  update: {
    label: "Aggiornamenti",
    version: (now) => `Versione ${now}`,
    latest: (now) => `La versione ${now} è la più recente.`,
    available: (next, now) => `È disponibile la versione ${next}. Hai la ${now}.`,
    look: "Cerca ora",
    looking: "Ricerca…",
    install: "Installa e riavvia",
    installing: "Installazione…",
    installingHint: "Lapstead si riavvia quando la nuova versione è pronta. Le tue aree di lavoro restano come sono.",
    page: "Apri pagina di download",
    auto: "Cerca aggiornamenti automaticamente",
    autoHint: "Chiede a GitHub la versione più recente una volta al giorno. Lapstead non usa internet per nient’altro.",
    news: "Nuova versione",
  },
  layoutsPanel: "Pannello delle aree di lavoro",
  windowsPanel: "Pannello delle finestre",
  layouts: "Aree di lavoro",
  noLayouts: "Collega un monitor e comparirà qui.",
  newLayout: "Nuova area di lavoro",
  connected: "Collegata",
  standard: "Predefinita",
  laptop: "Solo portatile",
  laptopText: "Senza altri monitor",
  notSaved: "Non ancora salvata",
  rename: "Rinomina",
  delete: "Elimina",
  deleteLayout: (name) => `Elimina ${name}`,
  deleteTitle: (name) => `Eliminare l’area di lavoro ${name}?`,
  deleteText: (n) =>
    n
      ? n === 1
        ? "Verrà eliminata anche la posizione di finestra salvata."
        : `Verranno eliminate anche le ${n} posizioni di finestre salvate.`
      : "Non contiene posizioni di finestre salvate.",
  cancel: "Annulla",
  deleted: (name) => `Area di lavoro ${name} eliminata.`,

  layoutName: "Nome dell’area di lavoro",
  nameTaken: "Nome già in uso",
  save: "Salva",
  dialog: {
    close: "Chiudi",
    name: "Nome",
    namePlaceholder: "Casa, ufficio, riunione…",
    room: "Colore di sfondo",
    rooms: { wood: "Legno", white: "Bianco", red: "Rosso", green: "Verde" },
    icons: {
      monitor: "Monitor",
      laptop: "Portatile",
    },
    openApps: "Apri le app chiuse",
    openAppsHint: "Il ripristino di quest’area di lavoro apre anche le sue app chiuse.",
  },
  edit: "Modifica…",
  editTitle: "Modifica area di lavoro",
  moveUp: "Sposta su",
  moveDown: "Sposta giù",
  displayCount: (n) => `${n} monitor`,
  moreWindows: (n) => `Altre ${n}`,
  noDisplays: "Nessun monitor",
  detected: (n) => `Ora ${n === 1 ? "collegato" : "collegati"}: ${n} monitor`,
  sameAs: (name, n) => `${n} monitor di ${name}`,
  changeDisplays: "Cambia monitor…",
  changeTitle: (name) => `Cambia i monitor di ${name}`,
  changeText:
    "Le posizioni salvate restano sui monitor che mantieni. Le altre passano ai nuovi monitor. Le finestre aperte non si spostano finché non ripristini l’area di lavoro.",
  noOtherDisplays: "Non ci sono altri monitor da usare. Collegali prima.",
  addDisplays: (n) => `Aggiungi ${n} monitor`,
  otherDisplays: "Altri monitor…",
  displaysChanged: (n) =>
    n ? `${s(n, "posizione salvata spostata", "posizioni salvate spostate")} su un altro monitor.` : "",
  pinOpen: (n) => `Salva ${windows(n)}`,
  fit: (name) => `Disponi come ${name}`,
  startTitle: "Crea la tua prima area di lavoro",
  startText: "Un’area di lavoro salva i tuoi monitor e la posizione delle finestre.",

  restore: "Ripristina",
  restoreCount: (n) => `Ripristina ${windows(n)}`,
  nothingToRestore: "Niente da ripristinare",
  preferred: "Ripristina senza chiedere",
  preferredHint: "Quest’area di lavoro viene ripristinata quando colleghi questi monitor.",
  otherPreferred: (name) => `Quando colleghi questi monitor viene ripristinata ${name}.`,
  canFit: (name) => `Le finestre possono essere disposte come in ${name}, adattate a questi monitor.`,
  severalFit: "Più aree di lavoro hanno questi monitor, quindi al collegamento viene chiesto quale ripristinare.",
  severalFitUnasked:
    "Più aree di lavoro hanno questi monitor e, con le notifiche disattivate, Lapstead non può chiedere quale ripristinare. Attiva “Ripristina senza chiedere” nelle impostazioni di una di esse.",
  layoutText(p, missing, arrival, system) {
    if (!p.monitors.length)
      return "Questi monitor sono collegati ora. Aggiungili per salvare la posizione delle finestre.";
    if (!p.pins.length && p.isDefault && !p.connected)
      return "Dove vanno le finestre quando resta solo il portatile. Trascinale, oppure salvale tutte così come sono.";
    if (!p.pins.length) return "Fai clic su una finestra per salvarne la posizione, oppure salvale tutte.";
    if (p.borrowedFrom)
      return `Queste posizioni vengono da ${p.borrowedFrom} e sono adattate a questi monitor. Le modifiche fatte qui vengono salvate a parte.`;
    if (p.connected)
      return p.displaysMoved
        ? `In ${system} i monitor sono disposti diversamente. Il ripristino cambia anche questo.`
        : "";
    const when = missing.length ? `Collega ${missing.join(", ")}` : "Scollega gli altri monitor";
    return {
      on: `${when} e quest’area di lavoro verrà ripristinata automaticamente.`,
      ask: `${when} e una notifica chiederà se ripristinare quest’area di lavoro.`,
      off: `${when} per ripristinare quest’area di lavoro.`,
    }[arrival];
  },
  restored(a) {
    if (a.interrupted)
      return "I monitor sono cambiati e il ripristino si è fermato. Ripristina di nuovo l’area di lavoro.";
    const out = [];
    if (a.displaysMoved) out.push("Disposizione dei monitor ripristinata.");
    if (a.displaysFailed) out.push("Impossibile modificare la disposizione dei monitor.");
    if (a.sound) out.push(`L’audio ora esce da ${a.sound}.`);
    if (a.soundFailed) out.push("Impossibile modificare l’uscita audio.");
    if (a.muted !== null) out.push(a.muted ? "Audio disattivato." : "Audio riattivato.");
    if (a.muteFailed) out.push("Non è possibile disattivare l’audio di questa uscita.");
    if (a.wallpaperFailed) out.push("Impossibile modificare uno sfondo.");
    if (a.moved) out.push(`${s(a.moved, "finestra ripristinata", "finestre ripristinate")}.`);
    else if (!out.length && !a.wallpaperChanged && !a.failed && !a.notVisible && !a.notRunning && !a.opened)
      out.push("Tutte le finestre sono già nella posizione salvata.");
    if (a.opened) out.push(`Apertura di ${a.opened} app.`);
    if (a.failed) out.push(`Impossibile spostare ${windows(a.failed)}.`);
    if (a.notVisible) out.push(`${s(a.notVisible, "finestra ignorata", "finestre ignorate")} su un’altra scrivania.`);
    if (a.notRunning) out.push(`${s(a.notRunning, "finestra ignorata", "finestre ignorate")} di app non aperte.`);
    return out.join(" ");
  },

  status: {
    inPlace: "Nella posizione salvata",
    moved: "Spostata",
    notVisible: "Su un’altra scrivania",
    notRunning: "App non aperta",
    unknown: "Salvata",
  },
  movedGuess: "Spostata (probabilmente)",
  savePosition: (app) => `Salva la posizione di ${app}`,
  dontSave: (app) => `Non salvare la posizione di ${app}`,
  putBack: "Ripristina",
  pinHere: (n) => (n === 1 ? "Salva posizione attuale" : "Salva posizioni attuali"),
  undo: "Annulla",
  redo: "Ripeti",
  undone: (name) => (name ? `Ultima modifica a ${name} annullata.` : "Ultima modifica annullata."),
  redone: (name) => (name ? `Modifica a ${name} ripetuta.` : "Modifica ripetuta."),
  unpinned: (app) => `La posizione di ${app} non è più salvata.`,
  savedPlace: (app) => `${app}, posizione salvata`,
  zoomIn: (name) => `Ingrandisci ${name}`,
  zoomOut: "Mostra tutti i monitor",
  windowList: "Finestre",
  savedWindows: "Posizione salvata",
  otherWindows: "Non salvata",
  workspaceSettings: "Area di lavoro",
  openWorkspaceSettings: "Impostazioni dell’area di lavoro",
  noWindows: "Nessuna finestra aperta.",
  putOn: "Monitor",
  position: "Posizione",
  size: "Dimensioni",
  saveThis: "Salva posizione",
  saveThisHint: "Attiva per salvare la posizione attuale.",
  fullScreen: "A tutto schermo",
  fullScreenHint:
    "Nasconde anche la barra dei menu, a differenza di “Riempi”. Quando ripristini, la finestra torna a tutto schermo.",
  offPlace: "Questa finestra non è nella posizione salvata.",
  layoutSummary: (displays, n) => `${displays} monitor, ${windows(n)}`,
  sound: "Uscita audio",
  soundLabel: "Da dove esce l’audio",
  mute: "Disattiva audio",
  muteLayout: (name) => `Disattiva l’audio di ${name}`,
  unmuteLayout: (name) => `Riattiva l’audio di ${name}`,
  leaveAsIs: "Non modificare",
  notConnected: (name) => `${name} (non collegato)`,
  notConnectedHint: "Verrà usata appena il dispositivo è collegato.",
  wallpaper: "Sfondo",
  wallpapersDiffer: "Diverso su ogni monitor",
  choosePicture: "Scegli un’immagine…",
  wallpaperEach: "Apri un monitor per dargli un’immagine tutta sua.",
  wallpaperOneWay:
    "Annulla non può ripristinare lo sfondo attuale. Per usarlo di nuovo, sceglilo in Impostazioni di Sistema.",
  detailsHint: "Fai clic su una finestra o un monitor per regolarlo separatamente.",
  editLook: "Modifica",
  morePlaces: "Mostra altro",
  fewerPlaces: "Mostra meno",

  splitText: "Dividi tra le finestre",
  splitNeedsTwo: "Salva la posizione di almeno due finestre su questo monitor per dividerlo tra loro.",
  splits: {
    columns: "Affiancate",
    rows: "Una sopra l’altra",
    grid: "Griglia",
    mainLeft: "Grande a sinistra",
    mainRight: "Grande a destra",
  },
  rotate: "Scambia i posti",
  windowsRefused: (n) => (n ? `Impossibile spostare ${windows(n)}.` : ""),

  picture: {
    title: "Immagine da condividere",
    create: "Crea immagine da condividere…",
    mood: "Atmosfera",
    sunset: "Tramonto",
    day: "Giorno",
    night: "Notte",
    shape: "Formato",
    wide: "Largo",
    square: "Quadrato",
    apps: "App nell’immagine",
    appsHint: "Si vedono solo le icone delle app, mai titoli o nomi.",
    save: "Salva come file",
    copy: "Copia immagine",
    copied: "Copiata",
    copyLink: "Copia link",
    code: "Codice QR",
    codeHint: "Lapstead crea la stessa area di lavoro da questa immagine. Il codice non contiene titoli né nomi.",
    codeTooLarge: "Quest’area di lavoro ha troppe finestre per un codice QR nell’immagine.",
  },
  received: {
    title: "Area di lavoro condivisa",
    text: "Ecco come appare sui tuoi monitor. Aggiungerla non sposta alcuna finestra.",
    leftOut: (n) => `${n === 1 ? "Manca 1 finestra" : `Mancano ${n} finestre`} perché hai meno monitor.`,
    apps: "App da aggiungere",
    missing: (names) => `Escluse perché non installate: ${names}`,
    add: "Aggiungi area di lavoro",
    name: "Ricevuta",
    drop: "Rilascia l’immagine per vedere la sua area di lavoro.",
    fromImage: "Apri un’immagine condivisa…",
  },
  place: "Posiziona finestre",
  arrange: "Disponi monitor",
  arrangeText: (connected, system) =>
    connected
      ? `Trascinali come sono sulla tua scrivania. ${system} si adegua subito.`
      : `Trascinali come sono sulla tua scrivania. ${system} si adegua al ripristino.`,
  displays: "Monitor",
  mainDisplay: "Monitor principale",

  width: "Larghezza",
  height: "Altezza",
  ratio: "Formato",
  ratioHint: (r) => `Ridimensiona a ${r}`,
  tiles: {
    fill: "Riempi",
    center: "Centro",
    leftHalf: "Metà sinistra",
    rightHalf: "Metà destra",
    topHalf: "Metà alta",
    bottomHalf: "Metà bassa",
    leftThird: "Sinistra 1/3",
    middleThird: "Centro 1/3",
    rightThird: "Destra 1/3",
    leftTwoThirds: "Sinistra 2/3",
    rightTwoThirds: "Destra 2/3",
    topLeft: "Alto sinistra",
    topRight: "Alto destra",
    bottomLeft: "Basso sinistra",
    bottomRight: "Basso destra",
  },

  needAccess:
    "Lapstead ha bisogno del permesso Accessibilità per rilevare e spostare le finestre. Consentilo in Impostazioni di Sistema, poi riavvia Lapstead.",
  openSettings: "Apri Impostazioni di Sistema",
  restart: "Riavvia",
  showFile: "Mostra file",
  readAgain: "Riprova",
  stillUnreadable: "Il file è ancora illeggibile. Riparalo o spostalo, poi riprova.",
  storeError: (e) => `${e.replace(/\.?$/, ".")} Le modifiche non si possono salvare finché il problema non è risolto.`,
  errors: {
    noAccess: "Lapstead ha bisogno del permesso Accessibilità.",
    nameEmpty: "Inserisci un nome per l’area di lavoro.",
    nameTaken: (name) => `Esiste già un’area di lavoro di nome ${name}.`,
    workspaceGone: "Quest’area di lavoro non esiste più.",
    noDisplay: "Nessun monitor trovato.",
    noDisplaysInWorkspace: "Aggiungi prima dei monitor a quest’area di lavoro.",
    notConnected: (name) => `I monitor di ${name} non sono collegati.`,
    windowGone: "La finestra non è più visibile. È stata chiusa o si trova su un’altra scrivania.",
    windowClosed: "Questa finestra è chiusa.",
    notSaved: "La posizione di questa finestra non è più salvata.",
    badSize: "Questa dimensione o posizione non è valida.",
    mustTouch: "I monitor devono toccarsi, senza sovrapporsi.",
    arrangeRefused: "macOS non ha accettato questa disposizione dei monitor.",
    moveRefused: "L’app non ha permesso di spostare la finestra.",
    notInstalled: "Questa app non è installata.",
    pictureFailed: "Impossibile copiare o salvare l’immagine. Riprova.",
    notADesk: "Non contiene un’area di lavoro di Lapstead. Se puoi, usa l’immagine originale.",
    deskTooNew: "È stata creata con una versione più recente di Lapstead. Aggiorna l’app per aprirla.",
    deskTooLarge: "Quest’area di lavoro ha troppe finestre per essere condivisa.",
    soundRefused: "macOS non è passato a questa uscita audio.",
    muteRefused: "Non è possibile disattivare l’audio di questa uscita.",
    wallpaperRefused: "Questa immagine non può essere usata come sfondo. Forse il file non esiste più.",
    loginRefused: "macOS non ha modificato l’impostazione di login.",
    shortcutRefused:
      "Questa abbreviazione non si può usare. Servono almeno due tasti tra ⌃ ⌥ ⇧ ⌘ e non deve essere già in uso.",
    updateUnreachable: "Impossibile ottenere l’aggiornamento da GitHub. Controlla la connessione a internet e riprova.",
    updateRefused:
      "Impossibile verificare l’aggiornamento scaricato, quindi non è cambiato nulla. Scarica tu la nuova versione.",
    updateBlocked:
      "macOS non ha permesso a Lapstead di sostituirsi. Scarica la nuova versione e trascinala in Applicazioni.",
    unreadable: "Impossibile leggere il file salvato (layouts.json).",
    badVersion: (version) => `Il file salvato (layouts.json) ha una versione non supportata (${version}).`,
    saveFailed: (why) => `Impossibile salvare: ${why}`,
    stopped: "Qualcosa è andato storto. Riprova e riavvia Lapstead se continua a succedere.",
  },
};
