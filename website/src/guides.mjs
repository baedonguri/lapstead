/**
 * Pages that answer one search each. `words` is what people type, seen in Google's suggestions in January 2027.
 * An answer comes first and is true without Lapstead; say plainly what the app does not do.
 */
export const guides = [
  {
    lang: "ko",
    path: "ko/window-position/",
    words: "맥 창 위치 고정",
    hue: "home",
    title: "맥 창 위치 고정: 저장한 위치로 되돌리는 방법",
    description:
      "맥에서 창 위치를 고정하는 방법을 목적별로 정리했습니다. 모니터를 연결할 때 저장한 위치로 되돌리기, 화면 절반에 맞추기, 항상 위에 두기.",
    h1: "맥 창 위치 고정 방법",
    answer:
      "macOS 기본 기능으로는 창을 화면 절반이나 모서리에 맞출 수 있습니다. 모니터를 연결할 때마다 저장한 위치로 되돌리려면 별도 앱이 필요합니다.",
    ways: {
      h: "목적별 방법",
      items: [
        [
          "저장한 위치로 되돌리기",
          "Lapstead가 모니터 구성별로 창 위치와 크기를 저장하고, 다시 연결하면 복원합니다.",
          [],
        ],
        [
          "화면 절반에 맞추기",
          "macOS 15 이상의 기본 단축키입니다. 창을 화면 가장자리로 드래그해도 됩니다.",
          ["fn", "control", "← →"],
        ],
        ["항상 다른 창 위에 두기", "Lapstead에는 없는 기능입니다. 무료 오픈소스 앱 Topit 등을 사용하세요.", []],
      ],
    },
    steps: {
      h: "Lapstead로 창 위치 저장",
      film: "setup",
      items: [
        ["창 배치", "창을 원하는 위치와 크기로 놓습니다."],
        ["위치 저장", "Lapstead 위쪽의 저장 버튼을 누릅니다."],
        ["자동 복원", "같은 모니터를 다시 연결하면 창이 저장한 위치로 돌아갑니다."],
      ],
    },
    faq: [
      [
        "창을 움직이지 못하게 잠글 수 있나요?",
        "아니요. 저장한 뒤에도 창을 자유롭게 옮길 수 있습니다. 모니터를 연결하거나 복원 버튼을 누르면 저장한 위치로 돌아갑니다.",
      ],
      ["잠자기에서 깨어난 뒤에도 복원되나요?", "네. 화면이 꺼졌다 켜지면 창을 꺼지기 전 위치로 되돌립니다."],
      [
        "모든 창이 복원되나요?",
        "현재 데스크탑에 있는 창만 옮깁니다. 다른 데스크탑(Spaces)에 있는 창은 옮기지 않습니다.",
      ],
    ],
  },
  {
    lang: "ko",
    path: "ko/move-window-shortcut/",
    words: "맥북 듀얼 모니터 창 이동 단축키",
    hue: "office",
    title: "맥북 듀얼 모니터 창 이동 단축키 설정 방법",
    description:
      "맥에는 창을 다른 모니터로 옮기는 기본 단축키가 없습니다. 시스템 설정에서 직접 만드는 방법과 기본 창 배치 단축키를 정리했습니다.",
    h1: "맥북 듀얼 모니터 창 이동 단축키",
    answer:
      "macOS에는 창을 다른 모니터로 보내는 기본 단축키가 없습니다. 시스템 설정에서 앱 설치 없이 직접 만들 수 있습니다.",
    steps: {
      h: "모니터 간 이동 단축키 만들기",
      items: [
        ["메뉴 이름 확인", "앱의 윈도우 메뉴에서 모니터 이름이 들어간 이동 항목을 찾습니다."],
        ["앱 단축키 추가", "시스템 설정 > 키보드 > 키보드 단축키 > 앱 단축키에서 + 버튼을 누릅니다."],
        ["키 지정", "메뉴 이름을 똑같이 입력하고 원하는 키를 누릅니다. 모니터마다 하나씩 만듭니다."],
      ],
    },
    ways: {
      h: "한 화면 안에서 쓰는 기본 단축키",
      note: "macOS 15 이상에서 사용할 수 있습니다.",
      items: [
        ["왼쪽, 오른쪽 절반", "창을 화면의 왼쪽이나 오른쪽 절반에 맞춥니다.", ["fn", "control", "← →"]],
        ["위, 아래 절반", "창을 화면의 위나 아래 절반에 맞춥니다.", ["fn", "control", "↑ ↓"]],
        ["화면 채우기", "메뉴 막대와 Dock을 남기고 화면을 채웁니다.", ["fn", "control", "F"]],
        ["가운데", "창을 화면 가운데로 옮깁니다.", ["fn", "control", "C"]],
        ["이전 크기", "정렬하기 전 크기로 되돌립니다.", ["fn", "control", "R"]],
      ],
    },
    more: {
      h: "여러 창을 한 번에 옮기는 방법",
      p: "모니터를 연결할 때마다 창을 하나씩 옮긴다면 배치를 저장해 두는 편이 빠릅니다. Lapstead는 모니터를 연결하면 모든 창을 저장한 위치로 옮깁니다. 단축키를 정해 직접 복원할 수도 있습니다.",
      film: "auto",
    },
    faq: [],
  },
  {
    lang: "en",
    path: "remember-window-positions/",
    words: "mac remember window position multi monitor",
    hue: "laptop",
    title: "Make a Mac remember window positions on multiple monitors",
    description:
      "macOS has no setting that saves a window layout for each monitor setup. How to save window positions and sizes and get them back when you reconnect a monitor.",
    h1: "Make your Mac remember window positions",
    answer:
      "macOS can tile windows, but it has no setting that saves a layout for each monitor setup. An app can save the positions and restore them when you reconnect.",
    steps: {
      h: "Save a window layout with Lapstead",
      film: "setup",
      items: [
        ["Arrange", "Put your windows where you want them, on every display."],
        ["Save", "Click the Save button at the top of Lapstead."],
        ["Reconnect", "Connect the same monitors again, and the windows return to their positions and sizes."],
      ],
    },
    compare: true,
    faq: [
      [
        "Does it work with several monitor setups?",
        "Yes. Home, office and the laptop alone each have their own layout, and Lapstead picks the one that matches the connected displays.",
      ],
      [
        "Are windows restored after sleep?",
        "Yes. When the displays turn on again, windows return to where they were before.",
      ],
      [
        "What does it not do?",
        "It does not move windows on other desktops (Spaces), and it does not keep a window on top of others.",
      ],
    ],
  },
];

/** What every one of these pages says, in its language. */
export const common = {
  en: {
    more: "Tips for windows on a Mac",
    faq: "FAQ",
    get: "Get Lapstead",
    first: "Lapstead is not notarized by Apple, so macOS asks you to allow it once.",
    how: "Installation steps",
  },
  ko: {
    more: "맥 창 관리 팁",
    faq: "자주 묻는 질문",
    get: "Lapstead 다운로드",
    first: "Apple 공증을 받지 않은 앱이라 처음 실행할 때 macOS에서 허용해야 합니다.",
    how: "설치 방법 보기",
  },
};
