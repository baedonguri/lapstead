import type { Strings } from "./en";

const s = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;

export const es: Strings = {
  settings: "Ajustes",
  settingsGroups: { general: "General", restoring: "Restauración" },
  close: "Cerrar",
  language: "Idioma",
  appearance: "Apariencia",
  system: "Automático",
  light: "Claro",
  dark: "Oscuro",
  snapping: "Alinear al arrastrar",
  snappingHint:
    "Alinea las ventanas con los bordes de las pantallas y con otras ventanas. Mantén pulsada la tecla Opción para desactivarlo un momento.",
  showUnpinned: "Mostrar todas las ventanas abiertas en la vista previa",
  showUnpinnedHint: "También las que no tienen la posición guardada. En la lista de la derecha están siempre.",
  arrivals: "Cuando cambien las pantallas",
  arrivalsOn: "Restaurar",
  arrivalsAsk: "Preguntar",
  arrivalsOff: "Nada",
  arrivalsHint: {
    on: "Restaura el espacio de trabajo de las pantallas conectadas. Si hay varios o todavía ninguno, una notificación te pregunta. Tras el reposo, las ventanas vuelven a donde estaban.",
    ask: "Una notificación pregunta antes de restaurar. Las notificaciones deben estar permitidas en macOS.",
    off: "Conectar o desconectar pantallas no mueve ninguna ventana.",
  },
  animate: "Mostrar el movimiento de las ventanas",
  animateHint: "Al conectar pantallas, los iconos de las apps vuelan hasta el lugar de sus ventanas.",
  placing: "Mover las ventanas al abrir una app",
  placingHint: "Las ventanas de las apps que abras después también van a su posición guardada.",
  shortcuts: {
    restore: {
      label: "Atajo para restaurar las ventanas",
      hint: "Funciona en cualquier app. Restaura el espacio de trabajo de las pantallas conectadas.",
    },
    unfold: {
      label: "Atajo para ver una pantalla en el portátil",
      hint: "Con solo el portátil, muestra las ventanas como en tu pantalla externa. Pulsa otra vez para la siguiente; al final todo vuelve a estar como antes.",
    },
    peek: {
      label: "Atajo para ver todas las pantallas",
      hint: "Muestra todas las pantallas en pequeño mientras lo mantienes pulsado. Si arrastras una ventana ahí, se mueve la real.",
    },
  },
  peekText: "Arrastra una ventana para moverla. Suelta las teclas para cerrar.",
  shortcutHow: "Mantén pulsadas dos o más de las teclas ⌃ ⌥ ⇧ ⌘ y pulsa una letra o un número. Esc cancela.",
  shortcutSet: "Definir atajo",
  shortcutWaiting: "Pulsa las teclas…",
  shortcutRemove: "Eliminar",
  login: "Abrir al iniciar sesión",
  loginHint: "Se inicia en la barra de menús sin abrir su ventana.",
  loginBlocked: "Desactivado en Ajustes del Sistema. Permite Lapstead allí.",
  menu: {
    restore: "Restaurar espacio de trabajo",
    noLayouts: "No hay espacios de trabajo guardados",
    open: "Abrir Lapstead",
    quit: "Salir de Lapstead",
  },
  arrival: {
    askTitle: "¿Restaurar el espacio de trabajo {name}?",
    askText: "Sus pantallas están conectadas.",
    askManyTitle: "¿Qué espacio de trabajo quieres restaurar?",
    askManyText: "Hay varios espacios de trabajo para las pantallas conectadas.",
    fitTitle: "¿Colocar las ventanas como en {name}?",
    fitText: "Estas pantallas aún no tienen un espacio de trabajo. El tamaño de las ventanas se adapta a ellas.",
    fit: "Colocar",
    doneTitle: "Espacio de trabajo {name} restaurado",
    moved: "Ventanas movidas: {n}.",
    sound: "El sonido sale ahora por {name}.",
    noSound: "No se ha podido cambiar la salida de sonido.",
    muted: "Sonido desactivado.",
    unmuted: "Sonido activado de nuevo.",
    noMute: "Esta salida de sonido no se puede silenciar.",
    noWallpaper: "No se ha podido cambiar un fondo de pantalla.",
    skipped: "Ventanas sin mover: {n}. Abre Lapstead para revisarlas.",
    closed: "Apps sin abrir: {n}.",
    opening: "Apps abriéndose: {n}.",
    open: "Abrir apps ({n})",
    saveTitle: "¿Guardar la posición de estas ventanas?",
    saveText: "Estas pantallas todavía no tienen un espacio de trabajo.",
    save: "Guardar",
    savedTitle: "Espacio de trabajo {name} guardado",
    savedText: "Posiciones de ventanas guardadas: {n}. Puedes cambiar el nombre en Lapstead.",
    backTitle: "Las ventanas están donde estaban antes del reposo",
    askBackTitle: "¿Devolver las ventanas a donde estaban antes del reposo?",
    askBackText: "Algunas se movieron mientras la pantalla estaba apagada.",
    updateTitle: "Lapstead {version} está disponible",
    updateText: "Puedes instalarla en los ajustes.",
    restore: "Restaurar",
    undo: "Deshacer",
  },
  welcome: {
    back: "Atrás",
    next: "Continuar",
    later: "Más tarde",
    start: "Empezar",
    hello: "Te damos la bienvenida a Lapstead",
    helloText: "Conecta tus pantallas y las ventanas vuelven a donde las guardaste.",
    how: "Guarda una vez y las ventanas vuelven",
    scenes: [
      "Guarda dónde están tus ventanas.",
      "Al desconectar una pantalla, se amontonan en el portátil.",
      "Al conectarla de nuevo, vuelven a su posición guardada.",
    ],
    access: "Permite que Lapstead mueva ventanas",
    accessText: "Activa Lapstead en la lista Accesibilidad de Ajustes del Sistema.",
    privacy: "Lee el título, la posición y el tamaño de las ventanas, nunca su contenido.",
    pane: "Accesibilidad",
    stuck: "¿Lo has activado y aquí no cambia nada?",
    allowed: "Ya se pueden mover las ventanas",
    settings: "¿Qué debe pasar al volver a conectar estas pantallas?",
    settingsText: "Puedes cambiarlo todo más tarde en los ajustes.",
    loginWhy: "Lapstead debe estar abierto para detectar que se conecta una pantalla.",
    answers: {
      on: { title: "Devolver las ventanas automáticamente", text: "Vuelven enseguida a su posición guardada." },
      ask: { title: "Preguntar antes", text: "Una notificación pregunta antes de mover nada." },
      off: { title: "No hacer nada", text: "Las ventanas solo se mueven al hacer clic en el botón de la app." },
    },
    save: "¿Guardar las ventanas como están ahora?",
    saveText: "Más tarde puedes arrastrar una ventana en la app para cambiar su posición.",
    saved: "Las posiciones de las ventanas están guardadas",
    again: "Cómo funciona",
    againHint: "Muestra de nuevo la introducción del primer inicio.",
    show: "Mostrar",
  },
  access: "Permiso de Accesibilidad",
  accessOn: "Permitido. Lapstead puede detectar y mover ventanas.",
  accessOff: "No permitido. Lapstead no puede detectar ni mover ventanas.",
  update: {
    label: "Actualizaciones",
    version: (now) => `Versión ${now}`,
    latest: (now) => `La versión ${now} es la más reciente.`,
    available: (next, now) => `La versión ${next} está disponible. Tienes la ${now}.`,
    look: "Buscar ahora",
    looking: "Buscando…",
    install: "Instalar y reiniciar",
    installing: "Instalando…",
    installingHint: "Lapstead se reinicia cuando la nueva versión está lista. Tus espacios de trabajo no cambian.",
    page: "Abrir página de descarga",
    auto: "Buscar actualizaciones automáticamente",
    autoHint: "Consulta en GitHub la versión más reciente una vez al día. Lapstead no usa internet para nada más.",
    news: "Nueva versión",
  },
  layoutsPanel: "Panel de espacios de trabajo",
  windowsPanel: "Panel de ventanas",
  layouts: "Espacios de trabajo",
  noLayouts: "Conecta una pantalla y aparecerá aquí.",
  newLayout: "Nuevo espacio de trabajo",
  connected: "Conectado",
  standard: "Predeterminado",
  laptop: "Solo portátil",
  laptopText: "Sin otra pantalla",
  notSaved: "Sin guardar todavía",
  rename: "Cambiar nombre",
  delete: "Eliminar",
  deleteLayout: (name) => `Eliminar ${name}`,
  deleteTitle: (name) => `¿Eliminar el espacio de trabajo ${name}?`,
  deleteText: (n) =>
    n
      ? n === 1
        ? "También se eliminará la posición de ventana guardada."
        : `También se eliminarán sus ${n} posiciones de ventanas guardadas.`
      : "No tiene posiciones de ventanas guardadas.",
  cancel: "Cancelar",
  deleted: (name) => `Espacio de trabajo ${name} eliminado.`,

  layoutName: "Nombre del espacio de trabajo",
  nameTaken: "Ese nombre ya se usa",
  save: "Guardar",
  dialog: {
    close: "Cerrar",
    name: "Nombre",
    namePlaceholder: "Casa, oficina, reunión…",
    icon: "Icono",
    icons: {
      monitor: "Pantalla",
      laptop: "Portátil",
      house: "Casa",
      buildings: "Oficina",
      briefcase: "Trabajo",
      code: "Programación",
      brush: "Diseño",
      video: "Vídeo",
      present: "Presentación",
      book: "Estudio",
      coffee: "Cafetería",
      game: "Juegos",
    },
    openApps: "Abrir apps cerradas",
    openAppsHint: "Al restaurar este espacio de trabajo también se abren sus apps cerradas.",
  },
  edit: "Editar…",
  editTitle: "Editar espacio de trabajo",
  moveUp: "Subir",
  moveDown: "Bajar",
  noDisplays: "Sin pantallas",
  detected: (n) => `Ahora ${n === 1 ? "conectada" : "conectadas"}: ${s(n, "pantalla")}`,
  sameAs: (name, n) => `${s(n, "pantalla")} de ${name}`,
  changeDisplays: "Cambiar pantallas…",
  changeTitle: (name) => `Cambiar las pantallas de ${name}`,
  changeText:
    "Las posiciones guardadas se quedan en las pantallas que conserves. Las demás pasan a las pantallas nuevas. Las ventanas abiertas no se mueven hasta que restaures el espacio de trabajo.",
  noOtherDisplays: "No hay otras pantallas que usar. Conéctalas primero.",
  addDisplays: (n) => `Añadir ${s(n, "pantalla")}`,
  otherDisplays: "Otras pantallas…",
  displaysChanged: (n) =>
    n ? `${s(n, "posición guardada ha pasado", "posiciones guardadas han pasado")} a otra pantalla.` : "",
  pinOpen: (n) => `Guardar ${s(n, "ventana")}`,
  fit: (name) => `Colocar como ${name}`,
  startTitle: "Crea tu primer espacio de trabajo",
  startText: "Un espacio de trabajo guarda tus pantallas y dónde va cada ventana.",

  restore: "Restaurar",
  restoreCount: (n) => `Restaurar ${s(n, "ventana")}`,
  nothingToRestore: "Nada que restaurar",
  severalFit: "Varios espacios de trabajo tienen estas pantallas, así que al conectarlas se pregunta cuál restaurar.",
  layoutText(p, missing, arrival) {
    if (!p.monitors.length)
      return "Estas pantallas están conectadas ahora. Añádelas para guardar dónde van tus ventanas.";
    if (!p.pins.length && p.isDefault && !p.connected)
      return "Dónde van las ventanas cuando solo queda el portátil. Arrástralas o guárdalas todas como están.";
    if (!p.pins.length) return "Activa las ventanas cuya posición quieras guardar, o guárdalas todas.";
    if (p.borrowedFrom)
      return `Estas posiciones vienen de ${p.borrowedFrom} y se adaptan a estas pantallas. Lo que cambies aquí se guarda por separado.`;
    if (p.connected)
      return p.displaysMoved
        ? "Las pantallas están colocadas de otra forma en macOS. Al restaurar también cambiará eso."
        : "";
    const when = missing.length ? `Conecta ${missing.join(", ")}` : "Desconecta las otras pantallas";
    return {
      on: `${when} y este espacio de trabajo se restaurará automáticamente.`,
      ask: `${when} y una notificación preguntará si quieres restaurar este espacio de trabajo.`,
      off: `${when} para restaurar este espacio de trabajo.`,
    }[arrival];
  },
  restored(a) {
    if (a.interrupted)
      return "Las pantallas han cambiado y la restauración se ha detenido. Restaura de nuevo el espacio de trabajo.";
    const out = [];
    if (a.displaysMoved) out.push("Disposición de las pantallas restaurada.");
    if (a.displaysFailed) out.push("No se ha podido cambiar la disposición de las pantallas.");
    if (a.sound) out.push(`El sonido sale ahora por ${a.sound}.`);
    if (a.soundFailed) out.push("No se ha podido cambiar la salida de sonido.");
    if (a.muted !== null) out.push(a.muted ? "Sonido desactivado." : "Sonido activado de nuevo.");
    if (a.muteFailed) out.push("Esta salida de sonido no se puede silenciar.");
    if (a.wallpaperFailed) out.push("No se ha podido cambiar un fondo de pantalla.");
    if (a.moved) out.push(`${s(a.moved, "ventana restaurada", "ventanas restauradas")}.`);
    else if (!out.length && !a.wallpaperChanged && !a.failed && !a.notVisible && !a.notRunning && !a.opened)
      out.push("Todas las ventanas están ya en su posición guardada.");
    if (a.opened) out.push(`Abriendo ${s(a.opened, "app")}.`);
    if (a.failed) out.push(`No se ha podido mover ${s(a.failed, "ventana")}.`);
    if (a.notVisible) out.push(`${s(a.notVisible, "ventana omitida", "ventanas omitidas")} en otro escritorio.`);
    if (a.notRunning) out.push(`${s(a.notRunning, "ventana omitida", "ventanas omitidas")} de apps cerradas.`);
    return out.join(" ");
  },

  status: {
    inPlace: "En su posición guardada",
    moved: "Movida",
    notVisible: "En otro escritorio",
    notRunning: "App sin abrir",
    unknown: "Guardada",
  },
  movedGuess: "Movida (probablemente)",
  savePosition: (app) => `Guardar la posición de ${app}`,
  dontSave: (app) => `No guardar la posición de ${app}`,
  putBack: "Restaurar",
  pinHere: "Guardar aquí",
  undo: "Deshacer",
  savedPlace: (app) => `${app}, posición guardada`,
  zoomIn: (name) => `Ampliar ${name}`,
  zoomOut: "Ver todas las pantallas",
  windowList: "Ventanas",
  savedWindows: "Posición guardada",
  otherWindows: "Sin guardar",
  workspaceSettings: "Espacio",
  noWindows: "No hay ventanas abiertas.",
  putOn: "Pantalla",
  position: "Posición",
  size: "Tamaño",
  saveThis: "Guardar posición",
  saveThisHint: "Actívalo para guardar dónde está ahora.",
  offPlace: "Esta ventana no está en su posición guardada.",
  layoutSummary: (displays, windows) => `${s(displays, "pantalla")}, ${s(windows, "ventana")}`,
  sound: "Salida de sonido",
  soundLabel: "Por dónde sale el sonido",
  mute: "Silenciar",
  muteLayout: (name) => `Silenciar ${name}`,
  unmuteLayout: (name) => `Dejar de silenciar ${name}`,
  leaveAsIs: "No cambiar",
  notConnected: (name) => `${name} (no conectado)`,
  notConnectedHint: "Se usará en cuanto se conecte.",
  wallpaper: "Fondo de pantalla",
  wallpapersDiffer: "Distinto en cada pantalla",
  choosePicture: "Elegir imagen…",
  wallpaperEach: "Abre una pantalla para darle su propia imagen.",
  wallpaperOneWay:
    "Deshacer no puede recuperar el fondo de pantalla actual. Para volver a usarlo, elígelo en Ajustes del Sistema.",
  detailsHint: "Haz clic en una ventana o una pantalla para ajustarla por separado.",
  editLook: "Editar",
  morePlaces: "Mostrar más",
  fewerPlaces: "Mostrar menos",

  splitText: "Repartir entre ventanas",
  splitNeedsTwo: "Guarda la posición de dos o más ventanas en esta pantalla para repartirla entre ellas.",
  splits: {
    columns: "Lado a lado",
    rows: "Una sobre otra",
    grid: "Cuadrícula",
    mainLeft: "Grande a la izq.",
    mainRight: "Grande a la der.",
  },
  rotate: "Intercambiar",
  windowsRefused: (n) => (n ? `No se ha podido mover ${s(n, "ventana")}.` : ""),

  picture: {
    title: "Imagen para compartir",
    create: "Crear imagen para compartir…",
    mood: "Ambiente",
    sunset: "Atardecer",
    day: "Día",
    night: "Noche",
    shape: "Formato",
    wide: "Horizontal",
    square: "Cuadrado",
    apps: "Apps en la imagen",
    appsHint: "Solo se ven los iconos de las apps, nunca títulos ni nombres.",
    save: "Guardar como archivo",
    copy: "Copiar imagen",
    copied: "Copiada",
  },
  place: "Colocar ventanas",
  arrange: "Ordenar pantallas",
  arrangeText: (connected) =>
    connected
      ? "Arrástralas para que estén como en tu mesa. macOS las sigue al momento."
      : "Arrástralas para que estén como en tu mesa. macOS las seguirá al restaurar.",
  displays: "Pantallas",
  mainDisplay: "Pantalla principal",

  width: "Ancho",
  height: "Alto",
  ratio: "Proporción",
  ratioHint: (r) => `Cambiar el tamaño a ${r}`,
  tiles: {
    fill: "Llenar",
    center: "Centro",
    leftHalf: "Mitad izq.",
    rightHalf: "Mitad der.",
    topHalf: "Mitad superior",
    bottomHalf: "Mitad inferior",
    leftThird: "Izquierda 1/3",
    middleThird: "Centro 1/3",
    rightThird: "Derecha 1/3",
    leftTwoThirds: "Izquierda 2/3",
    rightTwoThirds: "Derecha 2/3",
    topLeft: "Arriba izq.",
    topRight: "Arriba der.",
    bottomLeft: "Abajo izq.",
    bottomRight: "Abajo der.",
  },

  needAccess:
    "Lapstead necesita el permiso de Accesibilidad para detectar y mover ventanas. Permítelo en Ajustes del Sistema y reinicia Lapstead.",
  openSettings: "Abrir Ajustes del Sistema",
  restart: "Reiniciar",
  storeError: (e) => `${e.replace(/\.?$/, ".")} Los cambios no se podrán guardar hasta que esto se resuelva.`,
  errors: {
    noAccess: "Lapstead necesita el permiso de Accesibilidad.",
    nameEmpty: "Escribe un nombre para el espacio de trabajo.",
    nameTaken: (name) => `Ya existe un espacio de trabajo llamado ${name}.`,
    workspaceGone: "Ese espacio de trabajo ya no existe.",
    noDisplay: "No se ha encontrado ninguna pantalla.",
    noDisplaysInWorkspace: "Añade primero pantallas a ese espacio de trabajo.",
    notConnected: (name) => `Las pantallas de ${name} no están conectadas.`,
    windowGone: "Esa ventana ya no está a la vista. Se ha cerrado o está en otro escritorio.",
    windowClosed: "Esa ventana está cerrada.",
    notSaved: "La posición de esa ventana ya no está guardada.",
    badSize: "Ese tamaño o esa posición no son válidos.",
    mustTouch: "Las pantallas deben tocarse y no pueden superponerse.",
    arrangeRefused: "macOS no ha aceptado esa disposición de las pantallas.",
    moveRefused: "La app no ha permitido mover la ventana.",
    notInstalled: "Esa app no está instalada.",
    pictureFailed: "No se ha podido copiar o guardar la imagen. Inténtalo de nuevo.",
    soundRefused: "macOS no ha cambiado a esa salida de sonido.",
    muteRefused: "Esta salida de sonido no se puede silenciar.",
    wallpaperRefused: "Esa imagen no se puede usar como fondo de pantalla. Puede que el archivo ya no exista.",
    loginRefused: "macOS no ha cambiado el ajuste de inicio de sesión.",
    shortcutRefused: "Ese atajo no se puede usar. Necesita dos o más de las teclas ⌃ ⌥ ⇧ ⌘, y no debe estar ya en uso.",
    updateUnreachable:
      "No se pudo obtener la actualización de GitHub. Comprueba la conexión a internet e inténtalo de nuevo.",
    updateRefused:
      "No se pudo verificar la actualización descargada, así que no se cambió nada. Descarga tú la nueva versión.",
    updateBlocked:
      "macOS no permitió que Lapstead se reemplazara. Descarga la nueva versión y arrástrala a Aplicaciones.",
    unreadable: "No se puede leer el archivo guardado (layouts.json).",
    badVersion: (version) => `El archivo guardado (layouts.json) tiene una versión no compatible (${version}).`,
    saveFailed: (why) => `No se han podido guardar los espacios de trabajo: ${why}`,
    stopped: "Lapstead ha dejado de funcionar. Reinicia la app.",
  },
};
