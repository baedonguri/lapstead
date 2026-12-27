import type { Strings } from "./en";

export const ja: Strings = {
  settings: "設定",
  close: "閉じる",
  language: "言語",
  appearance: "外観モード",
  system: "自動",
  light: "ライト",
  dark: "ダーク",
  snapping: "ドラッグ中に位置をそろえる",
  snappingHint:
    "ウインドウをディスプレイの端やほかのウインドウにそろえます。Optionキーを押している間はオフになります。",
  showUnpinned: "開いているウインドウをすべてプレビューに表示",
  showUnpinnedHint: "位置を保存していないウインドウも表示します。右のリストには常に表示されます。",
  arrivals: "ディスプレイが変わったとき",
  arrivalsOn: "自動で復元",
  arrivalsAsk: "確認する",
  arrivalsOff: "オフ",
  arrivalsHint: {
    on: "接続中のディスプレイに合うワークスペースを復元します。複数ある場合や、まだない場合は通知で確認します。",
    ask: "復元する前に通知で確認します。macOSで通知を許可しておく必要があります。",
    off: "ディスプレイを接続したり外したりしても、ウインドウは移動しません。",
  },
  placing: "アプリを開いたときにウインドウを移動",
  placingHint: "あとから開いたアプリのウインドウも、保存した位置に移動します。",
  login: "ログイン時に開く",
  loginHint: "ウインドウを開かず、メニューバーで起動します。",
  loginBlocked: "システム設定でオフになっています。システム設定でLapsteadを許可してください。",
  menu: {
    restore: "ワークスペースを復元",
    noLayouts: "保存したワークスペースなし",
    open: "Lapsteadを開く",
    quit: "Lapsteadを終了",
  },
  arrival: {
    askTitle: "ワークスペース「{name}」を復元しますか？",
    askText: "このワークスペースのディスプレイが接続されました。",
    askManyTitle: "どのワークスペースを復元しますか？",
    askManyText: "接続中のディスプレイに合うワークスペースが複数あります。",
    doneTitle: "ワークスペース「{name}」を復元しました",
    moved: "{n}個のウインドウを移動しました。",
    skipped: "{n}個のウインドウは移動していません。Lapsteadで確認してください。",
    closed: "開いていないアプリが{n}個あります。",
    opening: "{n}個のアプリを開いています。",
    open: "アプリを開く（{n}）",
    saveTitle: "今のウインドウの位置を保存しますか？",
    saveText: "このディスプレイの組み合わせには、まだワークスペースがありません。",
    save: "保存",
    savedTitle: "ワークスペース「{name}」を保存しました",
    savedText: "{n}個のウインドウの位置を保存しました。名前はLapsteadで変更できます。",
    restore: "復元",
    undo: "取り消す",
  },
  access: "アクセシビリティの許可",
  accessOn: "許可されています。ウインドウの検出と移動ができます。",
  accessOff: "許可されていません。ウインドウの検出と移動ができません。",
  layoutsPanel: "ワークスペースのパネル",
  windowsPanel: "ウインドウのパネル",
  layouts: "ワークスペース",
  noLayouts: "ディスプレイを接続すると、ここに表示されます。",
  newLayout: "新規ワークスペース",
  connected: "接続中",
  standard: "基本",
  laptop: "ノートのみ",
  laptopText: "外部ディスプレイなし",
  notSaved: "まだ保存していません",
  rename: "名前を変更",
  delete: "削除",
  deleteLayout: (name) => `${name}を削除`,
  deleteTitle: (name) => `ワークスペース「${name}」を削除しますか？`,
  deleteText: (n) =>
    n ? `保存した${n}個のウインドウの位置も削除されます。` : "保存したウインドウの位置はありません。",
  cancel: "キャンセル",
  deleted: (name) => `ワークスペース「${name}」を削除しました。`,

  layoutName: "ワークスペースの名前",
  nameTaken: "この名前はすでに使われています",
  save: "保存",
  dialog: {
    close: "閉じる",
    name: "名前",
    namePlaceholder: "例：自宅、オフィス、会議",
    icon: "アイコン",
    icons: {
      monitor: "ディスプレイ",
      laptop: "ノートパソコン",
      house: "自宅",
      buildings: "オフィス",
      briefcase: "仕事",
      code: "開発",
      brush: "デザイン",
      video: "動画",
      present: "発表",
      book: "勉強",
      coffee: "カフェ",
      game: "ゲーム",
    },
    openApps: "閉じているアプリを開く",
    openAppsHint: "このワークスペースを復元するとき、開いていないアプリも開きます。",
  },
  edit: "編集…",
  editTitle: "ワークスペースを編集",
  moveUp: "上へ移動",
  moveDown: "下へ移動",
  noDisplays: "ディスプレイなし",
  detected: (n) => `現在接続中のディスプレイ${n}台`,
  sameAs: (name, n) => `「${name}」のディスプレイ${n}台`,
  changeDisplays: "ディスプレイを変更…",
  changeTitle: (name) => `「${name}」のディスプレイを変更`,
  changeText:
    "引き続き使うディスプレイの位置はそのまま残り、それ以外は新しいディスプレイに移ります。開いているウインドウは、ワークスペースを復元したときに移動します。",
  noOtherDisplays: "変更できるほかのディスプレイがありません。先に使いたいディスプレイを接続してください。",
  addDisplays: (n) => `ディスプレイ${n}台を追加`,
  otherDisplays: "ほかのディスプレイ…",
  displaysChanged: (n) => (n ? `保存した${n}個の位置が別のディスプレイに移りました。` : ""),
  pinOpen: (n) => `${n}個のウインドウを保存`,
  startTitle: "最初のワークスペースを作成しましょう",
  startText: "ワークスペースは、ディスプレイの構成とウインドウの位置をまとめて保存します。",

  restore: "ワークスペースを復元",
  restoreCount: (n) => `${n}個のウインドウを復元`,
  nothingToRestore: "復元するものなし",
  layoutText(p, missing, arrival) {
    if (!p.monitors.length) return "今接続中のディスプレイです。追加すると、ウインドウの位置を保存できます。";
    if (!p.pins.length && p.isDefault && !p.connected)
      return "ノートだけで使うときのウインドウの位置です。ドラッグして置くか、今のまますべて保存してください。";
    if (!p.pins.length) return "位置を保存したいウインドウをオンにするか、すべて保存してください。";
    if (p.connected)
      return p.displaysMoved ? "macOSのディスプレイの配置が保存したものと違います。復元すると一緒に変わります。" : "";
    const when = missing.length ? `${missing.join("、")}を接続すると、` : "ほかのディスプレイを外すと、";
    return {
      on: `${when}このワークスペースが自動で復元されます。`,
      ask: `${when}このワークスペースを復元するか通知で確認します。`,
      off: `${when}このワークスペースを復元できます。`,
    }[arrival];
  },
  restored(a) {
    if (a.interrupted)
      return "ディスプレイの構成が変わったため、復元を中止しました。もう一度ワークスペースを復元してください。";
    const out = [];
    if (a.displaysMoved) out.push("ディスプレイの配置を復元しました。");
    if (a.displaysFailed) out.push("ディスプレイの配置を変更できませんでした。");
    if (a.moved) out.push(`${a.moved}個のウインドウを復元しました。`);
    else if (!out.length && !a.failed && !a.notVisible && !a.notRunning && !a.opened)
      out.push("すべてのウインドウは、すでに保存した位置にあります。");
    if (a.opened) out.push(`${a.opened}個のアプリを開いています。`);
    if (a.failed) out.push(`${a.failed}個のウインドウを移動できませんでした。`);
    if (a.notVisible) out.push(`別のデスクトップにある${a.notVisible}個のウインドウは移動していません。`);
    if (a.notRunning) out.push(`開いていないアプリの${a.notRunning}個のウインドウは移動していません。`);
    return out.join("");
  },

  status: {
    inPlace: "保存した位置",
    moved: "移動済み",
    notVisible: "別のデスクトップ",
    notRunning: "アプリ未起動",
    unknown: "保存済み",
  },
  movedGuess: "移動済み（推定）",
  savePosition: (app) => `${app}の位置を保存`,
  dontSave: (app) => `${app}の位置を保存しない`,
  putBack: "元に戻す",
  pinHere: "ここで保存",
  undo: "取り消す",
  savedPlace: (app) => `${app}の保存した位置`,
  zoomIn: (name) => `${name}を拡大`,
  zoomOut: "すべてのディスプレイを表示",
  windowList: "ウインドウ",
  savedWindows: "位置を保存済み",
  otherWindows: "保存していないウインドウ",
  details: "詳細",
  noWindows: "開いているウインドウはありません。",
  putOn: "ディスプレイ",
  position: "位置",
  size: "サイズ",
  saveThis: "位置を保存",
  saveThisHint: "オンにすると今の位置を保存します。",
  offPlace: "保存した位置から離れています。",
  layoutSummary: (displays, windows) => `ディスプレイ${displays}・ウインドウ${windows}`,
  detailsHint: "ウインドウやディスプレイをクリックすると、ここで設定できます。",
  editLook: "編集",
  morePlaces: "もっと見る",
  fewerPlaces: "表示を減らす",

  splitText: "ウインドウで分割",
  splitNeedsTwo: "このディスプレイで2つ以上のウインドウの位置を保存すると、まとめて分割できます。",
  splits: {
    columns: "左右に並べる",
    rows: "上下に並べる",
    grid: "格子状",
    mainLeft: "左を大きく",
    mainRight: "右を大きく",
  },
  rotate: "場所を入れ替え",
  windowsRefused: (n) => (n ? `${n}個のウインドウを移動できませんでした。` : ""),

  place: "ウインドウ配置",
  arrange: "ディスプレイ配置",
  arrangeText: (connected) =>
    connected
      ? "実際の机と同じ並びになるようにドラッグしてください。macOSにすぐ反映されます。"
      : "実際の机と同じ並びになるようにドラッグしてください。復元するとmacOSに反映されます。",
  displays: "ディスプレイ",
  mainDisplay: "主ディスプレイ",

  width: "幅",
  height: "高さ",
  ratio: "比率",
  ratioHint: (r) => `サイズを${r}に変更`,
  tiles: {
    fill: "画面全体",
    center: "中央",
    leftHalf: "左半分",
    rightHalf: "右半分",
    topHalf: "上半分",
    bottomHalf: "下半分",
    leftThird: "左 1/3",
    middleThird: "中央 1/3",
    rightThird: "右 1/3",
    leftTwoThirds: "左 2/3",
    rightTwoThirds: "右 2/3",
    topLeft: "左上",
    topRight: "右上",
    bottomLeft: "左下",
    bottomRight: "右下",
  },

  needAccess:
    "ウインドウの検出と移動には、アクセシビリティの許可が必要です。システム設定でLapsteadを許可してから、アプリを再起動してください。",
  openSettings: "システム設定を開く",
  restart: "再起動",
  storeError: (e) => `${e.replace(/[.。]?$/, "。")}解決するまで変更は保存されません。`,
  errors: {
    noAccess: "アクセシビリティの許可が必要です。",
    nameEmpty: "ワークスペースの名前を入力してください。",
    nameTaken: (name) => `「${name}」という名前のワークスペースはすでにあります。`,
    workspaceGone: "このワークスペースはすでに削除されています。",
    noDisplay: "接続されているディスプレイが見つかりません。",
    noDisplaysInWorkspace: "先にワークスペースへディスプレイを追加してください。",
    notConnected: (name) => `「${name}」のディスプレイが接続されていません。`,
    windowGone: "ウインドウが見つかりません。閉じられたか、別のデスクトップにあります。",
    windowClosed: "このウインドウはすでに閉じています。",
    notSaved: "このウインドウの位置は保存されていません。",
    badSize: "サイズまたは位置の値が正しくありません。",
    mustTouch: "ディスプレイは隣り合わせに置いてください。重ねることはできません。",
    arrangeRefused: "このディスプレイ配置はmacOSに適用できませんでした。",
    moveRefused: "アプリがウインドウの移動を許可していません。",
    notInstalled: "このアプリはインストールされていません。",
    loginRefused: "macOSのログイン設定を変更できませんでした。",
    unreadable: "保存ファイル（layouts.json）を読み込めません。",
    badVersion: (version) => `保存ファイル（layouts.json）のバージョン（${version}）には対応していません。`,
    saveFailed: (why) => `ワークスペースを保存できませんでした：${why}`,
    stopped: "Lapsteadが応答していません。アプリを再起動してください。",
  },
};
