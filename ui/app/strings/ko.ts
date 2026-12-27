import type { Strings } from "./en";
import { translateErrors } from "./errors";

const error = translateErrors({
  nameEmpty: "작업 공간 이름을 입력하세요.",
  nameTaken: "이름이 '$1'인 작업 공간이 이미 있습니다.",
  noDisplay: "연결된 디스플레이를 찾을 수 없습니다.",
  noDisplaysInWorkspace: "먼저 작업 공간에 디스플레이를 추가하세요.",
  windowGone: "창을 찾을 수 없습니다. 창이 닫혔거나 다른 데스크탑에 있습니다.",
  notSaved: "위치가 저장되어 있지 않은 창입니다.",
  badSize: "크기 또는 위치 값이 올바르지 않습니다.",
  workspaceGone: "이미 삭제된 작업 공간입니다.",
  noAccess: "손쉬운 사용 권한이 필요합니다.",
  notConnected: "'$1' 작업 공간의 디스플레이가 연결되어 있지 않습니다.",
  windowClosed: "이미 닫힌 창입니다.",
  mustTouch: "디스플레이는 서로 맞닿아야 하고 겹칠 수 없습니다.",
  arrangeRefused: "macOS에서 이 디스플레이 정렬을 적용하지 못했습니다.",
  notInstalled: "설치되지 않은 앱입니다.",
  loginRefused: "macOS에서 로그인 설정을 변경하지 못했습니다.",
  moveRefused: "앱에서 창 이동을 허용하지 않습니다.",
  stopped: "Lapstead가 응답하지 않습니다. 앱을 다시 시작하세요.",
  unreadable: "저장 파일(layouts.json)을 읽을 수 없습니다.",
  badVersion: "저장 파일(layouts.json)이 지원하지 않는 버전($1)입니다.",
  saveFailed: "작업 공간을 저장하지 못했습니다: $1",
});

export const ko: Strings = {
  settings: "설정",
  close: "닫기",
  language: "언어",
  appearance: "화면 모드",
  system: "자동",
  light: "라이트",
  dark: "다크",
  snapping: "드래그할 때 스냅",
  snappingHint: "창을 디스플레이 가장자리와 다른 창에 맞춰 정렬합니다. Option 키를 누르는 동안에는 꺼집니다.",
  showUnpinned: "열린 창을 미리보기에 모두 표시",
  showUnpinnedHint: "위치를 저장하지 않은 창도 표시합니다. 오른쪽 목록에는 항상 나옵니다.",
  arrivals: "디스플레이가 바뀔 때",
  arrivalsOn: "자동 복원",
  arrivalsAsk: "먼저 묻기",
  arrivalsOff: "끔",
  arrivalsHint: {
    on: "그때 연결된 디스플레이에 맞는 작업 공간을 복원합니다. 맞는 작업 공간이 여러 개이거나 아직 없으면 알림으로 묻습니다.",
    ask: "작업 공간을 복원하기 전에 알림으로 묻습니다. macOS 설정에서 알림을 허용해야 합니다.",
    off: "디스플레이를 연결하거나 분리해도 창을 이동하지 않습니다.",
  },
  placing: "앱을 열 때 창 이동",
  placingHint: "나중에 여는 앱의 창도 저장된 위치로 이동합니다.",
  login: "로그인 시 자동 실행",
  loginHint: "창을 열지 않고 메뉴 막대에서 실행됩니다.",
  loginBlocked: "시스템 설정에서 꺼져 있습니다. 시스템 설정에서 Lapstead를 허용하세요.",
  menu: {
    restore: "작업 공간 복원",
    noLayouts: "저장된 작업 공간 없음",
    open: "Lapstead 열기",
    quit: "Lapstead 종료",
  },
  arrival: {
    askTitle: "'{name}' 작업 공간을 복원할까요?",
    askText: "이 작업 공간의 디스플레이가 연결되었습니다.",
    askManyTitle: "어떤 작업 공간을 복원할까요?",
    askManyText: "연결된 디스플레이에 맞는 작업 공간이 여러 개입니다.",
    doneTitle: "'{name}' 작업 공간을 복원했습니다",
    moved: "창 {n}개를 이동했습니다.",
    skipped: "창 {n}개는 이동하지 않았습니다. Lapstead에서 확인하세요.",
    closed: "실행 중이 아닌 앱이 {n}개 있습니다.",
    opening: "앱 {n}개를 여는 중입니다.",
    open: "앱 {n}개 열기",
    saveTitle: "현재 창 위치를 작업 공간으로 저장할까요?",
    saveText: "이 디스플레이 구성에는 아직 작업 공간이 없습니다.",
    save: "저장",
    savedTitle: "'{name}' 작업 공간을 저장했습니다",
    savedText: "창 {n}개의 위치를 저장했습니다. 이름은 Lapstead에서 변경할 수 있습니다.",
    restore: "복원",
    undo: "실행 취소",
  },
  access: "손쉬운 사용 권한",
  accessOn: "허용됨. 창을 감지하고 이동할 수 있습니다.",
  accessOff: "허용되지 않음. 창을 감지하거나 이동할 수 없습니다.",
  layoutsPanel: "작업 공간 패널",
  windowsPanel: "창 패널",
  layouts: "작업 공간",
  noLayouts: "디스플레이를 연결하면 여기에 나타납니다.",
  newLayout: "새 작업 공간",
  connected: "연결됨",
  standard: "기본",
  laptop: "노트북 단독",
  laptopText: "외부 디스플레이 없을 때",
  notSaved: "아직 저장 안 함",
  rename: "이름 변경",
  delete: "삭제",
  deleteLayout: (name) => `${name} 삭제`,
  deleteTitle: (name) => `'${name}' 작업 공간을 삭제할까요?`,
  deleteText: (n) => (n ? `저장한 창 위치 ${n}개도 함께 삭제됩니다.` : "저장한 창 위치가 없습니다."),
  cancel: "취소",
  deleted: (name) => `'${name}' 작업 공간을 삭제했습니다.`,

  layoutName: "작업 공간 이름",
  nameTaken: "이미 사용 중인 이름",
  save: "저장",
  dialog: {
    close: "닫기",
    name: "이름",
    namePlaceholder: "예: 집, 사무실, 회의",
    icon: "아이콘",
    icons: {
      monitor: "디스플레이",
      laptop: "노트북",
      house: "집",
      buildings: "사무실",
      briefcase: "업무",
      code: "개발",
      brush: "디자인",
      video: "영상",
      present: "발표",
      book: "공부",
      coffee: "카페",
      game: "게임",
    },
    openApps: "꺼진 앱 열기",
    openAppsHint: "이 작업 공간을 복원할 때 실행 중이 아닌 앱도 엽니다.",
  },
  edit: "편집…",
  editTitle: "작업 공간 편집",
  moveUp: "위로 이동",
  moveDown: "아래로 이동",
  noDisplays: "디스플레이 없음",
  detected: (n) => `현재 연결된 디스플레이 ${n}대`,
  sameAs: (name, n) => `'${name}' 작업 공간의 디스플레이 ${n}대`,
  changeDisplays: "디스플레이 변경…",
  changeTitle: (name) => `'${name}' 디스플레이 변경`,
  changeText:
    "계속 사용하는 디스플레이에 저장된 위치는 그대로 유지되고, 나머지는 새 디스플레이로 옮겨집니다. 열린 창은 작업 공간을 복원할 때 이동합니다.",
  noOtherDisplays: "변경할 수 있는 다른 디스플레이가 없습니다. 사용할 디스플레이를 먼저 연결하세요.",
  addDisplays: (n) => `디스플레이 ${n}대 추가`,
  otherDisplays: "다른 디스플레이…",
  displaysChanged: (n) => (n ? `저장된 창 ${n}개의 디스플레이가 바뀌었습니다.` : ""),
  pinOpen: (n) => `창 ${n}개 위치 저장`,
  startTitle: "첫 작업 공간을 만드세요",
  startText: "작업 공간은 디스플레이 구성과 창 위치를 함께 저장합니다.",

  restore: "작업 공간 복원",
  restoreCount: (n) => `창 ${n}개 복원`,
  nothingToRestore: "복원할 창 없음",
  layoutText(p, missing, arrival) {
    if (!p.monitors.length) return "지금 연결된 디스플레이입니다. 추가하면 창 위치를 저장할 수 있습니다.";
    if (!p.pins.length && p.isDefault && !p.connected)
      return "노트북만 쓸 때의 창 위치입니다. 창을 끌어 놓거나, 이대로 모두 저장하세요.";
    if (!p.pins.length) return "위치를 저장할 창을 켜거나, 지금 그대로 모두 저장하세요.";
    if (p.connected)
      return p.displaysMoved ? "맥의 디스플레이 정렬이 저장된 것과 다릅니다. 복원하면 함께 바뀝니다." : "";
    const when = missing.length ? `${missing.join(", ")} 디스플레이를 연결하면` : "다른 디스플레이를 분리하면";
    return {
      on: `${when} 자동으로 복원됩니다.`,
      ask: `${when} 복원할지 알림으로 묻습니다.`,
      off: `${when} 복원할 수 있습니다.`,
    }[arrival];
  },
  restored(a) {
    if (a.interrupted) return "디스플레이 구성이 변경되어 복원을 중단했습니다. 작업 공간을 다시 복원하세요.";
    const out = [];
    if (a.displaysMoved) out.push("디스플레이 정렬을 복원했습니다.");
    if (a.displaysFailed) out.push("디스플레이 정렬을 변경하지 못했습니다.");
    if (a.moved) out.push(`창 ${a.moved}개를 복원했습니다.`);
    else if (!out.length && !a.failed && !a.notVisible && !a.notRunning && !a.opened)
      out.push("모든 창이 이미 저장된 위치에 있습니다.");
    if (a.opened) out.push(`앱 ${a.opened}개를 여는 중입니다.`);
    if (a.failed) out.push(`창 ${a.failed}개를 이동하지 못했습니다.`);
    if (a.notVisible) out.push(`현재 데스크탑에 없는 창 ${a.notVisible}개를 건너뛰었습니다.`);
    if (a.notRunning) out.push(`실행 중이 아닌 앱의 창 ${a.notRunning}개를 건너뛰었습니다.`);
    return out.join(" ");
  },

  status: {
    inPlace: "저장된 위치",
    moved: "위치 변경됨",
    notVisible: "현재 데스크탑에 없음",
    notRunning: "앱 실행 안 됨",
    unknown: "저장됨",
  },
  movedGuess: "위치 변경됨 (추정)",
  savePosition: (app) => `${app} 위치 저장`,
  dontSave: (app) => `${app} 위치 저장 안 함`,
  putBack: "복원",
  pinHere: "현재 위치 저장",
  undo: "실행 취소",
  savedPlace: (app) => `${app} 저장된 위치`,
  zoomIn: (name) => `${name} 확대`,
  zoomOut: "모든 디스플레이 보기",
  windowList: "창 목록",
  savedWindows: "위치를 저장한 창",
  otherWindows: "저장 안 한 창",
  details: "세부 설정",
  noWindows: "열린 창이 없습니다.",
  putOn: "디스플레이",
  position: "위치",
  size: "크기",
  saveThis: "위치 저장",
  saveThisHint: "켜면 지금 위치를 저장합니다.",
  offPlace: "저장된 위치에서 벗어나 있습니다.",
  layoutSummary: (displays, windows) => `디스플레이 ${displays}대, 창 ${windows}개`,
  detailsHint: "창이나 디스플레이를 누르면 여기에서 설정할 수 있습니다.",
  editLook: "편집",
  morePlaces: "더 보기",
  fewerPlaces: "간단히 보기",

  splitText: "창 나눠 놓기",
  splitNeedsTwo: "이 디스플레이에 창 위치를 2개 이상 저장하면 한 번에 나눠 놓을 수 있습니다.",
  splits: {
    columns: "나란히",
    rows: "위아래로",
    grid: "격자",
    mainLeft: "왼쪽 크게",
    mainRight: "오른쪽 크게",
  },
  rotate: "자리 바꾸기",
  windowsRefused: (n) => (n ? `창 ${n}개를 이동하지 못했습니다.` : ""),

  place: "창 배치",
  arrange: "디스플레이 정렬",
  arrangeText: (connected) =>
    connected
      ? "실제 책상처럼 끌어 놓으세요. 맥에 바로 적용됩니다."
      : "실제 책상처럼 끌어 놓으세요. 복원할 때 맥에 적용됩니다.",
  displays: "디스플레이",
  mainDisplay: "주 디스플레이",

  width: "너비",
  height: "높이",
  ratio: "비율",
  ratioHint: (r) => `${r} 비율로 크기 조절`,
  tiles: {
    fill: "가득 채우기",
    center: "가운데",
    leftHalf: "왼쪽 절반",
    rightHalf: "오른쪽 절반",
    topHalf: "위쪽 절반",
    bottomHalf: "아래쪽 절반",
    leftThird: "왼쪽 1/3",
    middleThird: "가운데 1/3",
    rightThird: "오른쪽 1/3",
    leftTwoThirds: "왼쪽 2/3",
    rightTwoThirds: "오른쪽 2/3",
    topLeft: "왼쪽 위",
    topRight: "오른쪽 위",
    bottomLeft: "왼쪽 아래",
    bottomRight: "오른쪽 아래",
  },

  needAccess:
    "창을 감지하고 이동하려면 손쉬운 사용 권한이 필요합니다. 시스템 설정에서 Lapstead를 허용한 다음 앱을 다시 시작하세요.",
  openSettings: "시스템 설정 열기",
  restart: "다시 시작",
  storeError: (e) => `${error(e)} 문제가 해결될 때까지 변경 사항이 저장되지 않습니다.`,
  error,
};
