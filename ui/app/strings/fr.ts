import type { Strings } from "./en";

/** French counts zero as one. */
const s = (n: number, one: string, many = `${one}s`) => `${n} ${n < 2 ? one : many}`;

export const fr: Strings = {
  systemName: "macOS",
  settings: "Réglages",
  settingsGroups: { general: "Général", restoring: "Restauration" },
  close: "Fermer",
  language: "Langue",
  appearance: "Apparence",
  system: "Auto",
  light: "Clair",
  dark: "Sombre",
  listForm: {
    label: "Liste des espaces de travail",
    hint: "Affiche une image de chaque bureau ou seulement les noms.",
    brief: "Noms",
    pictures: "Images",
  },
  snapping: "Aligner pendant le déplacement dans l’aperçu",
  snappingHint:
    "Aligne les fenêtres sur les bords des écrans et sur les autres fenêtres. Maintenez la touche Option pour désactiver temporairement.",
  showUnpinned: "Afficher toutes les fenêtres ouvertes dans l’aperçu",
  showUnpinnedHint: "Même celles dont la position n’est pas enregistrée. La liste de droite les contient toujours.",
  arrivals: "Quand les écrans changent",
  arrivalsOn: "Restaurer",
  arrivalsAsk: "Demander",
  arrivalsOff: "Désactivé",
  arrivalsHint: {
    on: "Restaure l’espace de travail des écrans connectés. Si le choix n’est pas clair ou s’il n’y en a aucun, une notification vous demande quoi faire. Après la veille, les fenêtres reprennent leur place d’avant.",
    ask: "Une notification demande avant de restaurer. Les notifications doivent être autorisées dans macOS.",
    off: "Connecter ou déconnecter un écran ne déplace aucune fenêtre.",
  },
  notices: "Notifications",
  noticesOff:
    "Les notifications sont désactivées. Lapstead ne peut donc pas demander s’il faut restaurer un espace de travail.",
  noticesNeeded:
    "La restauration fonctionne. Les notifications sont désactivées et ne servent que si Lapstead doit vous demander quelque chose.",
  settingsError:
    "Vos réglages n’ont pas pu être lus, rien n’est donc restauré automatiquement. Choisissez à nouveau ce qui se passe quand les écrans changent. Une copie de l’ancien fichier est conservée.",
  animate: "Montrer le déplacement des fenêtres",
  animateHint: "Quand vous connectez des écrans, les icônes des apps volent jusqu’à la place de leurs fenêtres.",
  placing: "Déplacer les fenêtres à l’ouverture d’une app",
  placingHint: "Les fenêtres des apps ouvertes plus tard vont aussi à leur position enregistrée.",
  magnet: "Aimanter les fenêtres déplacées",
  magnetHint:
    "Quand vous déplacez une fenêtre, sa position enregistrée s’illumine. Relâchez la fenêtre à proximité et elle s’y place.",
  throwing: "Lancer les fenêtres vers un autre écran",
  throwingHint:
    "Relâchez une fenêtre en la déplaçant vite vers un autre écran\u00a0: elle continue jusque-là toute seule.",
  shaking: "Secouer une fenêtre pour tout restaurer",
  shakingHint:
    "Tenez une fenêtre et secouez-la de gauche à droite\u00a0: toutes les fenêtres vont à leur position enregistrée.",
  shortcuts: {
    restore: {
      label: "Raccourci pour restaurer les fenêtres",
      hint: "Fonctionne dans toutes les apps. Restaure l’espace de travail des écrans connectés.",
    },
    unfold: {
      label: "Raccourci pour voir un écran sur le portable",
      hint: "Avec le portable seul, montre les fenêtres comme sur votre écran externe. Appuyez encore pour l’écran suivant ; à la fin, tout est comme avant.",
    },
    peek: {
      label: "Raccourci pour déplacer les fenêtres dans une vue réduite de tous les écrans",
      hint: "Affiche tous les écrans en petit tant que vous le maintenez. Faites-y glisser une fenêtre et la vraie se déplace.",
    },
    switch: {
      label: "Raccourci pour changer d’espace de travail",
      hint: "Affiche les espaces de travail pour les écrans connectés tant que vous le maintenez. Appuyez encore pour le suivant, relâchez pour changer.",
    },
  },
  peekText:
    "Faites glisser une fenêtre pour la déplacer. Les positions enregistrées ne changent pas. Relâchez les touches pour fermer.",
  switching: {
    how: "Appuyez encore pour le suivant, relâchez pour changer.",
    howOrCancel: "Appuyez encore pour le suivant, relâchez pour changer, Échap pour annuler.",
    alone: "Dès que vous aurez un autre espace de travail pour ces écrans, vous pourrez en changer ici.",
    inUse: "Utilisé",
    hide: "Masquer les autres apps en changeant d’espace de travail",
    hideHint:
      "Masque les apps sans fenêtre dans le nouvel espace, seulement avec ce raccourci. Elles restent ouvertes et réapparaissent à votre retour.",
  },
  shortcutHow: "Maintenez au moins deux des touches ⌃ ⌥ ⇧ ⌘ et appuyez sur une lettre ou un chiffre. Échap annule.",
  shortcutSet: "Définir un raccourci",
  shortcutWaiting: "Appuyez sur les touches…",
  shortcutRemove: "Supprimer",
  login: "Ouvrir avec la session",
  loginHint: "Démarre dans la barre des menus, sans ouvrir de fenêtre.",
  loginBlocked: "Désactivé dans Réglages Système. Autorisez-y Lapstead.",
  menu: {
    restore: "Restaurer un espace de travail",
    noLayouts: "Aucun espace de travail enregistré",
    open: "Ouvrir Lapstead",
    quit: "Quitter Lapstead",
  },
  arrival: {
    askTitle: "Restaurer l’espace de travail {name}\u00a0?",
    askText: "Ses écrans sont connectés.",
    askManyTitle: "Quel espace de travail restaurer\u00a0?",
    askManyText: "Plusieurs espaces de travail correspondent aux écrans connectés.",
    fitTitle: "Disposer les fenêtres comme dans {name} ?",
    fitText: "Ces écrans n’ont pas encore d’espace de travail. La taille des fenêtres s’adapte aux écrans.",
    fit: "Disposer",
    doneTitle: "Espace de travail {name} restauré",
    moved: "Fenêtres déplacées\u00a0: {n}.",
    sound: "Le son sort maintenant sur {name}.",
    noSound: "La sortie audio n’a pas pu être modifiée.",
    muted: "Son coupé.",
    unmuted: "Son rétabli.",
    noMute: "Le son de cette sortie audio ne peut pas être coupé.",
    noWallpaper: "Un fond d’écran n’a pas pu être modifié.",
    skipped: "Fenêtres non déplacées\u00a0: {n}. Ouvrez Lapstead pour les vérifier.",
    closed: "Apps non ouvertes\u00a0: {n}.",
    opening: "Apps en cours d’ouverture\u00a0: {n}.",
    open: "Ouvrir les apps ({n})",
    saveTitle: "Enregistrer la position de ces fenêtres\u00a0?",
    saveText: "Ces écrans n’ont pas encore d’espace de travail.",
    save: "Enregistrer",
    savedTitle: "Espace de travail {name} enregistré",
    savedText: "Positions de fenêtres enregistrées\u00a0: {n}. Vous pouvez changer le nom dans Lapstead.",
    backTitle: "Les fenêtres sont revenues à leur place d’avant la veille",
    askBackTitle: "Remettre les fenêtres à leur place d’avant la veille\u00a0?",
    askBackText: "Certaines ont bougé pendant que l’écran était éteint.",
    updateTitle: "Lapstead {version} est disponible",
    updateText: "Vous pouvez l’installer dans les réglages.",
    stoppedTitle: "Lapstead ne fonctionne plus",
    stoppedText: "Redémarrez l’app pour que les fenêtres soient de nouveau restaurées.",
    restore: "Restaurer",
    undo: "Annuler",
  },
  welcome: {
    back: "Retour",
    next: "Continuer",
    later: "Plus tard",
    start: "Commencer",
    hello: "Bienvenue dans Lapstead",
    helloText: "Connectez vos écrans et les fenêtres reviennent là où vous les avez enregistrées.",
    how: "Enregistrez une fois, les fenêtres reviennent",
    scenes: [
      "Enregistrez la position de vos fenêtres.",
      "Un écran déconnecté, et elles s’empilent sur le portable.",
      "Reconnectez-le : elles reprennent leur position.",
    ],
    access: "Autorisez Lapstead à déplacer les fenêtres",
    accessText: "Activez Lapstead dans la liste Accessibilité de Réglages Système.",
    privacy: "L’app lit le titre, la position et la taille des fenêtres, jamais leur contenu.",
    pane: "Accessibilité",
    stuck: "Activé, mais rien ne change ici ?",
    allowed: "Les fenêtres peuvent être déplacées",
    settings: "Que faire quand vous reconnectez ces écrans ?",
    settingsText: "Vous pourrez tout modifier plus tard dans les réglages.",
    loginWhy: "Lapstead doit être ouvert pour détecter la connexion d’un écran.",
    answers: {
      on: "Les fenêtres reprennent aussitôt leur position enregistrée.",
      ask: "Une notification demande avant tout déplacement.",
      off: "Les fenêtres ne bougent que si vous cliquez sur le bouton dans l’app.",
    },
    save: "Enregistrer les fenêtres telles quelles ?",
    saveText: "Vous pourrez faire glisser une fenêtre dans l’app pour changer sa position.",
    saved: "Les positions des fenêtres sont enregistrées",
    again: "Mode d’emploi",
    againHint: "Affiche de nouveau l’introduction du premier lancement.",
    show: "Afficher",
  },
  access: "Autorisation Accessibilité",
  accessOn: "Accordée. Lapstead peut détecter et déplacer les fenêtres.",
  accessOff: "Non accordée. Lapstead ne peut ni détecter ni déplacer les fenêtres.",
  update: {
    label: "Mises à jour",
    version: (now) => `Version ${now}`,
    latest: (now) => `La version ${now} est la plus récente.`,
    available: (next, now) => `La version ${next} est disponible. Vous avez la ${now}.`,
    look: "Rechercher",
    looking: "Recherche…",
    install: "Installer et redémarrer",
    installing: "Installation…",
    installingHint: "Lapstead redémarre dès que la nouvelle version est prête. Vos espaces de travail sont conservés.",
    page: "Ouvrir la page de téléchargement",
    auto: "Rechercher les mises à jour automatiquement",
    autoHint: "Demande à GitHub la dernière version une fois par jour. Lapstead n’utilise Internet pour rien d’autre.",
    news: "Nouvelle version",
  },
  layoutsPanel: "Panneau des espaces de travail",
  windowsPanel: "Panneau des fenêtres",
  layouts: "Espaces de travail",
  noLayouts: "Connectez un écran et il apparaîtra ici.",
  newLayout: "Nouvel espace de travail",
  connected: "Connecté",
  standard: "Par défaut",
  laptop: "Portable seul",
  laptopText: "Sans autre écran",
  notSaved: "Pas encore enregistré",
  rename: "Renommer",
  delete: "Supprimer",
  deleteLayout: (name) => `Supprimer ${name}`,
  deleteTitle: (name) => `Supprimer l’espace de travail ${name}\u00a0?`,
  deleteText: (n) =>
    n
      ? n === 1
        ? "La position de fenêtre enregistrée sera aussi supprimée."
        : `Ses ${n} positions de fenêtres enregistrées seront aussi supprimées.`
      : "Il ne contient aucune position de fenêtre.",
  cancel: "Annuler",
  deleted: (name) => `Espace de travail ${name} supprimé.`,

  layoutName: "Nom de l’espace de travail",
  nameTaken: "Nom déjà utilisé",
  save: "Enregistrer",
  dialog: {
    close: "Fermer",
    name: "Nom",
    namePlaceholder: "Maison, bureau, réunion…",
    room: "Couleur de fond",
    rooms: { wood: "Bois", white: "Blanc", red: "Rouge", green: "Vert" },
    icons: {
      monitor: "Écran",
      laptop: "Portable",
    },
    openApps: "Ouvrir les apps fermées",
    openAppsHint: "Restaurer cet espace de travail ouvre aussi ses apps qui ne sont pas ouvertes.",
  },
  edit: "Modifier…",
  editTitle: "Modifier l’espace de travail",
  moveUp: "Déplacer vers le haut",
  moveDown: "Déplacer vers le bas",
  displayCount: (n) => s(n, "écran"),
  moreWindows: (n) => `${n} de plus`,
  noDisplays: "Aucun écran",
  detected: (n) => `Connecté${n < 2 ? "" : "s"} maintenant\u00a0: ${s(n, "écran")}`,
  sameAs: (name, n) => `${s(n, "écran")} de ${name}`,
  changeDisplays: "Changer d’écrans…",
  changeTitle: (name) => `Changer les écrans de ${name}`,
  changeText:
    "Les positions enregistrées restent sur les écrans conservés. Les autres passent sur les nouveaux écrans. Les fenêtres ouvertes ne bougent pas avant la restauration.",
  noOtherDisplays: "Il n’y a pas d’autres écrans à utiliser. Connectez-les d’abord.",
  addDisplays: (n) => `Ajouter ${s(n, "écran")}`,
  otherDisplays: "Autres écrans…",
  displaysChanged: (n) =>
    n ? `${s(n, "position enregistrée déplacée", "positions enregistrées déplacées")} vers un autre écran.` : "",
  pinOpen: (n) => `Enregistrer ${s(n, "fenêtre")}`,
  fit: (name) => `Disposer comme ${name}`,
  startTitle: "Créez votre premier espace de travail",
  startText: "Un espace de travail enregistre vos écrans et la place de vos fenêtres.",

  restore: "Restaurer",
  restoreCount: (n) => `Restaurer ${s(n, "fenêtre")}`,
  nothingToRestore: "Rien à restaurer",
  preferred: "Restaurer sans demander",
  preferredHint: "Cet espace de travail est restauré à la connexion de ces écrans.",
  otherPreferred: (name) => `À la connexion de ces écrans, ${name} est restauré.`,
  canFit: (name) => `Les fenêtres peuvent être disposées comme dans ${name}, en s’adaptant à ces écrans.`,
  severalFit: "Plusieurs espaces de travail ont ces écrans. À la connexion, une notification demande lequel restaurer.",
  severalFitUnasked:
    "Plusieurs espaces de travail ont ces écrans et, sans notifications, Lapstead ne peut pas demander lequel restaurer. Activez « Restaurer sans demander » dans les réglages de l’un d’eux.",
  layoutText(p, missing, arrival, system) {
    if (!p.monitors.length)
      return "Ces écrans sont connectés maintenant. Ajoutez-les pour enregistrer la place de vos fenêtres.";
    if (!p.pins.length && p.isDefault && !p.connected)
      return "La place des fenêtres quand il ne reste que le portable. Faites-les glisser, ou enregistrez-les toutes telles quelles.";
    if (!p.pins.length) return "Cliquez sur une fenêtre pour enregistrer sa position, ou enregistrez-les toutes.";
    if (p.borrowedFrom)
      return `Ces positions viennent de ${p.borrowedFrom} et sont adaptées à ces écrans. Vos changements ici sont enregistrés à part.`;
    if (p.connected)
      return p.displaysMoved
        ? `Les écrans sont disposés autrement dans ${system}. La restauration changera cela aussi.`
        : "";
    const when = missing.length ? `Connectez ${missing.join(", ")}` : "Déconnectez les autres écrans";
    return {
      on: `${when} et cet espace de travail sera restauré automatiquement.`,
      ask: `${when} et une notification demandera s’il faut restaurer cet espace de travail.`,
      off: `${when} pour restaurer cet espace de travail.`,
    }[arrival];
  },
  restored(a) {
    if (a.interrupted)
      return "Les écrans ont changé et la restauration s’est arrêtée. Restaurez à nouveau l’espace de travail.";
    const out = [];
    if (a.displaysMoved) out.push("Disposition des écrans restaurée.");
    if (a.displaysFailed) out.push("La disposition des écrans n’a pas pu être modifiée.");
    if (a.sound) out.push(`Le son sort maintenant sur ${a.sound}.`);
    if (a.soundFailed) out.push("La sortie audio n’a pas pu être modifiée.");
    if (a.muted !== null) out.push(a.muted ? "Son coupé." : "Son rétabli.");
    if (a.muteFailed) out.push("Le son de cette sortie audio ne peut pas être coupé.");
    if (a.wallpaperFailed) out.push("Un fond d’écran n’a pas pu être modifié.");
    if (a.moved) out.push(`${s(a.moved, "fenêtre restaurée", "fenêtres restaurées")}.`);
    else if (!out.length && !a.wallpaperChanged && !a.failed && !a.notVisible && !a.notRunning && !a.opened)
      out.push("Toutes les fenêtres sont déjà à leur position enregistrée.");
    if (a.opened) out.push(`Ouverture de ${s(a.opened, "app")}.`);
    if (a.failed)
      out.push(
        `${s(a.failed, "fenêtre n’a", "fenêtres n’ont")} pas pu être ${a.failed < 2 ? "déplacée" : "déplacées"}.`,
      );
    if (a.notVisible) out.push(`${s(a.notVisible, "fenêtre ignorée", "fenêtres ignorées")} sur un autre bureau.`);
    if (a.notRunning) out.push(`${s(a.notRunning, "fenêtre ignorée", "fenêtres ignorées")}, app non ouverte.`);
    return out.join(" ");
  },

  status: {
    inPlace: "À la position enregistrée",
    moved: "Déplacée",
    notVisible: "Absente de ce bureau",
    notRunning: "App non ouverte",
    unknown: "Enregistrée",
  },
  movedGuess: "Déplacée (probablement)",
  savePosition: (app) => `Enregistrer la position de ${app}`,
  dontSave: (app) => `Ne pas enregistrer la position de ${app}`,
  putBack: "Restaurer",
  pinHere: (n) => (n === 1 ? "Garder la position actuelle" : "Garder les positions actuelles"),
  undo: "Annuler",
  redo: "Rétablir",
  undone: (name) => (name ? `Dernière modification de ${name} annulée.` : "Dernière modification annulée."),
  redone: (name) => (name ? `Modification de ${name} rétablie.` : "Modification rétablie."),
  unpinned: (app) => `La position de ${app} n’est plus enregistrée.`,
  savedPlace: (app) => `${app}, position enregistrée`,
  zoomIn: (name) => `Agrandir ${name}`,
  zoomOut: "Voir tous les écrans",
  windowList: "Fenêtres",
  savedWindows: "Position enregistrée",
  otherWindows: "Non enregistrée",
  workspaceSettings: "Espace",
  openWorkspaceSettings: "Réglages de l’espace de travail",
  noWindows: "Aucune fenêtre ouverte.",
  putOn: "Écran",
  position: "Position",
  size: "Taille",
  saveThis: "Enregistrer la position",
  saveThisHint: "Activez pour enregistrer sa position actuelle.",
  fullScreen: "Plein écran",
  fullScreenHint:
    "Masque aussi la barre des menus, contrairement à « Remplir ». La fenêtre revient en plein écran lors d’une restauration.",
  offPlace: "Cette fenêtre n’est pas à sa position enregistrée.",
  layoutSummary: (displays, windows) => `${s(displays, "écran")}, ${s(windows, "fenêtre")}`,
  sound: "Sortie audio",
  soundLabel: "Où sort le son",
  mute: "Couper le son",
  muteLayout: (name) => `Couper le son de ${name}`,
  unmuteLayout: (name) => `Rétablir le son de ${name}`,
  leaveAsIs: "Ne pas changer",
  notConnected: (name) => `${name} (non connecté)`,
  notConnectedHint: "Utilisée dès que l’appareil est connecté.",
  wallpaper: "Fond d’écran",
  wallpapersDiffer: "Différent sur chaque écran",
  choosePicture: "Choisir une image…",
  wallpaperEach: "Ouvrez un écran pour lui donner sa propre image.",
  wallpaperOneWay:
    "Annuler ne peut pas rétablir le fond d’écran actuel. Pour le réutiliser, choisissez-le dans Réglages Système.",
  detailsHint: "Cliquez sur une fenêtre ou un écran pour le régler séparément.",
  editLook: "Modifier",
  morePlaces: "Afficher plus",
  fewerPlaces: "Afficher moins",

  splitText: "Partager entre les fenêtres",
  splitNeedsTwo: "Enregistrez la position d’au moins deux fenêtres sur cet écran pour le partager entre elles.",
  splits: {
    columns: "Côte à côte",
    rows: "Superposées",
    grid: "Grille",
    mainLeft: "Grande à gauche",
    mainRight: "Grande à droite",
  },
  rotate: "Échanger les places",
  windowsRefused: (n) =>
    n ? `${s(n, "fenêtre n’a pas pu être déplacée", "fenêtres n’ont pas pu être déplacées")}.` : "",

  picture: {
    title: "Image à partager",
    create: "Créer une image à partager…",
    mood: "Ambiance",
    sunset: "Couchant",
    day: "Jour",
    night: "Nuit",
    shape: "Format",
    wide: "Large",
    square: "Carré",
    apps: "Apps dans l’image",
    appsHint: "Seules les icônes des apps sont visibles, jamais les titres ni les noms.",
    save: "Enregistrer le fichier",
    copy: "Copier l’image",
    copied: "Copiée",
    copyLink: "Copier le lien",
    code: "Code QR",
    codeHint:
      "Lapstead recrée le même espace de travail à partir de cette image. Le code ne contient ni titres ni noms.",
    codeTooLarge: "Cet espace de travail a trop de fenêtres pour un code QR dans l’image.",
  },
  received: {
    title: "Espace de travail partagé",
    text: "Voici ce que cela donne sur vos écrans. L’ajouter ne déplace aucune fenêtre.",
    leftOut: (n) => `${n === 1 ? "1 fenêtre manque" : `${n} fenêtres manquent`}, car vous avez moins d’écrans.`,
    apps: "Apps à ajouter",
    missing: (names) => `Non ajoutées, car elles ne sont pas installées : ${names}`,
    add: "Ajouter l’espace de travail",
    name: "Reçu",
    drop: "Déposez l’image pour voir son espace de travail.",
    fromImage: "Ouvrir une image partagée…",
  },
  place: "Placer les fenêtres",
  arrange: "Disposer les écrans",
  arrangeText: (connected, system) =>
    connected
      ? `Faites-les glisser comme sur votre bureau. ${system} suit aussitôt.`
      : `Faites-les glisser comme sur votre bureau. ${system} suivra à la restauration.`,
  displays: "Écrans",
  mainDisplay: "Écran principal",

  width: "Largeur",
  height: "Hauteur",
  ratio: "Format",
  ratioHint: (r) => `Redimensionner en ${r}`,
  tiles: {
    fill: "Remplir",
    center: "Centre",
    leftHalf: "Moitié gauche",
    rightHalf: "Moitié droite",
    topHalf: "Moitié haute",
    bottomHalf: "Moitié basse",
    leftThird: "Gauche 1/3",
    middleThird: "Centre 1/3",
    rightThird: "Droite 1/3",
    leftTwoThirds: "Gauche 2/3",
    rightTwoThirds: "Droite 2/3",
    topLeft: "Haut gauche",
    topRight: "Haut droite",
    bottomLeft: "Bas gauche",
    bottomRight: "Bas droite",
  },

  needAccess:
    "Lapstead a besoin de l’autorisation Accessibilité pour détecter et déplacer les fenêtres. Accordez-la dans Réglages Système, puis redémarrez Lapstead.",
  openSettings: "Ouvrir Réglages Système",
  restart: "Redémarrer",
  showFile: "Afficher le fichier",
  readAgain: "Réessayer",
  stillUnreadable: "Le fichier est toujours illisible. Réparez-le ou déplacez-le, puis réessayez.",
  storeError: (e) =>
    `${e.replace(/\.?$/, ".")} Les modifications ne pourront pas être enregistrées tant que ce n’est pas résolu.`,
  errors: {
    noAccess: "Lapstead a besoin de l’autorisation Accessibilité.",
    nameEmpty: "Saisissez un nom pour l’espace de travail.",
    nameTaken: (name) => `Un espace de travail nommé ${name} existe déjà.`,
    workspaceGone: "Cet espace de travail n’existe plus.",
    noDisplay: "Aucun écran trouvé.",
    noDisplaysInWorkspace: "Ajoutez d’abord des écrans à cet espace de travail.",
    notConnected: (name) => `Les écrans de ${name} ne sont pas connectés.`,
    windowGone: "Cette fenêtre n’est plus visible. Elle a été fermée ou se trouve sur un autre bureau.",
    windowClosed: "Cette fenêtre est fermée.",
    notSaved: "La position de cette fenêtre n’est plus enregistrée.",
    badSize: "Cette taille ou cette position n’est pas valide.",
    mustTouch: "Les écrans doivent se toucher, sans se chevaucher.",
    arrangeRefused: "macOS n’a pas accepté cette disposition des écrans.",
    moveRefused: "L’app n’a pas laissé la fenêtre se déplacer.",
    notInstalled: "Cette app n’est pas installée.",
    pictureFailed: "L’image n’a pas pu être copiée ou enregistrée. Réessayez.",
    notADesk: "Elle ne contient aucun espace de travail Lapstead. Utilisez si possible l’image d’origine.",
    deskTooNew: "Créé avec une version plus récente de Lapstead. Mettez l’app à jour pour l’ouvrir.",
    deskTooLarge: "Cet espace de travail a trop de fenêtres pour être partagé.",
    soundRefused: "macOS n’est pas passé à cette sortie audio.",
    muteRefused: "Le son de cette sortie audio ne peut pas être coupé.",
    wallpaperRefused: "Cette image ne peut pas servir de fond d’écran. Le fichier n’existe peut-être plus.",
    loginRefused: "macOS n’a pas modifié le réglage d’ouverture de session.",
    shortcutRefused:
      "Ce raccourci est inutilisable. Il lui faut au moins deux des touches ⌃ ⌥ ⇧ ⌘, et il ne doit pas être déjà utilisé.",
    updateUnreachable:
      "Impossible d’obtenir la mise à jour depuis GitHub. Vérifiez la connexion Internet et réessayez.",
    updateRefused:
      "La mise à jour téléchargée n’a pas pu être vérifiée\u00a0: rien n’a été modifié. Téléchargez vous-même la nouvelle version.",
    updateBlocked:
      "macOS n’a pas autorisé Lapstead à se remplacer. Téléchargez la nouvelle version et faites-la glisser dans Applications.",
    unreadable: "Le fichier enregistré (layouts.json) est illisible.",
    badVersion: (version) => `Le fichier enregistré (layouts.json) est d’une version non prise en charge (${version}).`,
    saveFailed: (why) => `Enregistrement impossible\u00a0: ${why}`,
    stopped: "Un problème est survenu. Réessayez, et redémarrez Lapstead s’il persiste.",
  },
};
