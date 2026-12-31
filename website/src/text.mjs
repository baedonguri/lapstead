/**
 * Everything the site says. A new language is one more entry here: its page, links and sitemap line follow.
 * The first title says what happens, the others are noun phrases. Words match the app: workspace, display, restore, position. A "monitor" is the external one you connect.
 * Speak of laptops, and name macOS where it matters: next to the download, in the installation and for search engines.
 */
export const text = {
  en: {
    name: "English",
    path: "",
    ogLocale: "en_US",
    title: "Lapstead: automatic window layouts for laptops (macOS)",
    description:
      "Free, open-source app that saves window positions for each display setup and restores them when you connect a monitor. For Mac laptops, with a Windows version planned.",
    skip: "Skip to content",
    language: "Language",
    nav: { features: "Features", install: "Installation", faq: "FAQ" },
    h1: "Plug in. Your windows fall into place.",
    lead: "Automatic window layouts for laptops. Restores saved positions and sizes. Free and open source.",
    download: "Download for macOS",
    github: "GitHub",
    needs: "macOS 14 or later, Apple silicon and Intel",
    next: "Windows version planned",
    scene: {
      label: "3D desk with a laptop, a monitor and five app windows",
      off: ["Monitor disconnected", "5 windows overlap on the laptop."],
      mess: ["Monitor connected", "Restoring 5 windows…"],
      home: ["Monitor connected", "5 windows restored. Drag one to move it."],
      moved: (n) => (n === 1 ? "1 window is out of place." : `${n} windows are out of place.`),
      screen: "Not connected",
      plug: "Connect monitor",
      unplug: "Disconnect",
      restore: (n) => (n === 1 ? "Restore 1 window" : `Restore ${n} windows`),
    },
    places: {
      office: {
        h: "A workspace for each display setup",
        p: "Each display setup, such as home or office, has its own window layout. Lapstead selects the workspace that matches the connected displays.",
      },
      laptop: {
        h: "Laptop-only layout",
        p: "When you disconnect the monitor, Lapstead restores the layout saved for the built-in display.",
      },
    },
    why: {
      h: "Why Lapstead",
      p: "Window positions and sizes can change when a monitor is connected or disconnected. Lapstead restores the layout you saved.",
      items: [
        ["No manual rearranging", "You don't have to move windows one by one each time you connect a monitor."],
        ["All windows at once", "Windows from several apps return to their saved positions together."],
        ["Local data only", "All data stays on your laptop and is never sent anywhere. No account is needed."],
      ],
    },
    features: {
      h: "Features",
      play: "Play",
      pause: "Pause",
      alt: (name, steps) => `Lapstead, ${name}: ${steps.join(". ")}.`,
      items: [
        ["place", "Saved window positions", "Drag windows in the preview or choose a preset such as the left half."],
        [
          "auto",
          "Automatic restore",
          "Connect a monitor and the windows return. You can also have Lapstead ask first or turn it off.",
        ],
        [
          "displays",
          "Display arrangement",
          "Save how your displays are arranged and restore it together with the windows.",
        ],
      ],
    },
    // What happens in the films, under them and for whoever can't see them.
    films: {
      place: [
        "Drag a window to a new place",
        "Let go, and the position is saved",
        "Or choose a preset, like Right half",
      ],
      auto: [
        "On the laptop, 5 windows overlap",
        "Connect the monitor",
        "App icons fly to the saved positions",
        "All 5 windows are back in place",
        "Disconnect the monitor",
      ],
      displays: [
        "Drag a display to where it stands",
        "Let go, and macOS uses it right away",
        "Saved for each workspace",
      ],
    },
    compare: {
      h: "Comparison with similar apps",
      yes: "Yes",
      unknown: "Not mentioned",
      rows: [
        ["Price", "Free", "$5.99", "Free", "$15"],
        ["Window layout for each display setup", true, true, true, true],
        ["Automatic restore when a monitor is connected", true, true, true, true],
        ["Display arrangement restored too", true, null, null, null],
        ["Open source", "MIT license", null, null, null],
        ["App languages", "9 languages", "English", "English", null],
        ["Oldest supported macOS", "14", "10.13", "14.6", "10.13"],
      ],
      note: "From the official pages of each app, December 2026. “Not mentioned” means that those pages do not say.",
    },
    install: {
      h: "Installation on macOS",
      p: "Lapstead is not notarized by Apple, so macOS blocks it until you allow it once.",
      steps: [
        ["App install", "Open Lapstead.dmg and drag Lapstead to the Applications folder."],
        ["First warning", "Open Lapstead. macOS says that Apple cannot check the app. Click Done."],
        [
          "First launch approval",
          "In System Settings > Privacy & Security, scroll down and click Open Anyway. Confirm once more when macOS asks.",
        ],
        ["Accessibility permission", "Follow the steps in the app to turn on Lapstead under Accessibility."],
      ],
      drawn: {
        folder: "Applications",
        done: "Done",
        trash: "Move to Trash",
        privacy: "Privacy & Security",
        open: "Open Anyway",
        access: "Accessibility",
      },
      note: "You need to allow each version you download yourself. Updates installed from the app's settings don't need it.",
    },
    faq: {
      h: "FAQ",
      items: [
        [
          "Comparison with Rectangle and Magnet",
          "With Rectangle and Magnet you place windows by shortcut, for example on the left half. Lapstead saves and restores the whole layout for each display setup. You can use them together.",
        ],
        [
          "Use of the Accessibility permission",
          "macOS requires this permission to move windows of other apps. Lapstead reads window titles, positions and sizes, never what is inside them.",
        ],
        [
          "Supported systems",
          "Macs with macOS 14 or later, Apple silicon and Intel. A version for Microsoft Windows is planned, with no date yet.",
        ],
        ["Current limitations", "Windows on other desktops (Spaces) are not moved."],
        ["Price and license", "Free, with no paid version. The source code is available under the MIT license."],
      ],
    },
    star: { ask: "If Lapstead helps you, please star it on GitHub.", button: "Star on GitHub" },
    foot: "App logos are trademarks of their owners. Not affiliated with Apple.",
  },
  ko: {
    name: "한국어",
    path: "ko/",
    ogLocale: "ko_KR",
    title: "Lapstead: 노트북 창 배치 자동 복원 앱 (macOS)",
    description:
      "노트북에 모니터를 연결하면 디스플레이 구성별로 저장한 창 위치와 크기를 자동으로 복원하는 무료 오픈소스 앱입니다. 맥(macOS)을 지원하며, Windows도 지원할 예정입니다.",
    skip: "본문으로 건너뛰기",
    language: "언어",
    nav: { features: "주요 기능", install: "설치 방법", faq: "자주 묻는 질문" },
    h1: "모니터를 연결하면,\n창이 제자리로",
    lead: "노트북 창 배치 자동 복원 앱입니다. 저장한 위치와 크기로 창을 되돌리며, 무료 오픈소스입니다.",
    download: "macOS용 다운로드",
    github: "GitHub",
    needs: "macOS 14 이상, Apple silicon 및 Intel",
    next: "Windows 지원 예정",
    scene: {
      label: "노트북, 모니터, 앱 창 다섯 개가 있는 3D 책상",
      off: ["모니터 연결 안 됨", "창 5개가 노트북 화면에 겹쳐 있습니다."],
      mess: ["모니터 연결됨", "창 5개 복원 중…"],
      home: ["모니터 연결됨", "창 5개 복원 완료. 드래그해서 옮길 수 있습니다."],
      moved: (n) => `창 ${n}개가 저장한 위치에서 벗어났습니다.`,
      screen: "연결 안 됨",
      plug: "모니터 연결",
      unplug: "연결 해제",
      restore: (n) => `창 ${n}개 복원`,
    },
    places: {
      office: {
        h: "디스플레이 구성별 작업 공간",
        p: "집, 사무실 등 디스플레이 구성마다 창 배치를 따로 저장합니다. 연결된 디스플레이에 맞는 작업 공간이 자동으로 선택됩니다.",
      },
      laptop: { h: "노트북 단독 배치", p: "모니터 연결을 해제하면 내장 디스플레이용으로 저장한 배치를 복원합니다." },
    },
    why: {
      h: "Lapstead가 필요한 이유",
      p: "모니터를 연결하거나 해제하면 창의 위치와 크기가 바뀔 수 있습니다. Lapstead는 저장한 배치로 복원합니다.",
      items: [
        ["반복적인 창 정리 불필요", "모니터를 연결할 때마다 창을 하나씩 옮기지 않아도 됩니다."],
        ["전체 창 일괄 복원", "여러 앱의 창을 저장한 위치로 한 번에 복원합니다."],
        ["로컬 데이터 저장", "모든 데이터는 노트북에만 저장되며 외부로 전송되지 않습니다. 계정도 필요 없습니다."],
      ],
    },
    features: {
      h: "주요 기능",
      play: "재생",
      pause: "일시 정지",
      alt: (name, steps) => `Lapstead ${name} 화면: ${steps.join(", ")}`,
      items: [
        ["place", "창 위치 저장", "미리보기에서 창을 드래그하거나 왼쪽 절반 같은 위치를 선택합니다."],
        ["auto", "자동 복원", "모니터를 연결하면 창을 자동으로 복원합니다. 알림으로 먼저 확인하거나 끌 수도 있습니다."],
        ["displays", "디스플레이 정렬", "디스플레이 배열을 저장하고 창과 함께 복원합니다."],
      ],
    },
    films: {
      place: ["창을 드래그해 위치 변경", "놓으면 바로 저장", "'오른쪽 절반' 같은 위치 선택도 가능"],
      auto: [
        "노트북 화면에 겹쳐 있는 창 5개",
        "모니터 연결",
        "앱 아이콘이 저장한 위치로 이동",
        "창 5개 복원 완료",
        "모니터 연결 해제",
      ],
      displays: ["디스플레이를 실제 위치대로 드래그", "놓으면 macOS에 바로 적용", "작업 공간마다 따로 저장"],
    },
    compare: {
      h: "비슷한 앱과 비교",
      yes: "지원",
      unknown: "안내 없음",
      rows: [
        ["가격", "무료", "$5.99", "무료", "$15"],
        ["디스플레이 구성별 창 배치", true, true, true, true],
        ["모니터 연결 시 자동 복원", true, true, true, true],
        ["디스플레이 정렬 복원", true, null, null, null],
        ["소스 코드 공개", "MIT 라이선스", null, null, null],
        ["앱 언어", "한국어 등 9개", "영어", "영어", null],
        ["지원하는 가장 오래된 macOS", "14", "10.13", "14.6", "10.13"],
      ],
      note: "2026년 12월 각 앱의 공식 페이지 기준입니다. '안내 없음'은 공식 페이지에 관련 내용이 없다는 뜻입니다.",
    },
    install: {
      h: "macOS 설치 방법",
      p: "Apple 공증을 받지 않은 앱이므로 처음 실행할 때 macOS에서 허용해야 합니다.",
      steps: [
        ["앱 설치", "Lapstead.dmg를 열고 Lapstead를 응용 프로그램 폴더로 드래그합니다."],
        ["경고 창 닫기", "Lapstead를 열면 Apple에서 확인할 수 없는 앱이라는 경고가 나옵니다. '완료'를 누릅니다."],
        [
          "첫 실행 허용",
          "시스템 설정 > 개인정보 보호 및 보안에서 아래로 내려 '그래도 열기'를 누릅니다. 확인 창이 나오면 한 번 더 허용합니다.",
        ],
        ["손쉬운 사용 권한 설정", "앱 안내에 따라 손쉬운 사용에서 Lapstead를 켭니다."],
      ],
      drawn: {
        folder: "응용 프로그램",
        done: "완료",
        trash: "휴지통으로 이동",
        privacy: "개인정보 보호 및 보안",
        open: "그래도 열기",
        access: "손쉬운 사용",
      },
      note: "직접 다운로드한 버전은 매번 실행을 허용해야 합니다. 앱 설정에서 설치한 업데이트에는 필요하지 않습니다.",
    },
    faq: {
      h: "자주 묻는 질문",
      items: [
        [
          "Rectangle, Magnet과의 차이",
          "두 앱은 단축키로 창을 왼쪽 절반 같은 위치에 놓는 앱입니다. Lapstead는 디스플레이 구성별 전체 배치를 저장하고 복원합니다. 함께 사용할 수 있습니다.",
        ],
        [
          "손쉬운 사용 권한이 필요한 이유",
          "macOS에서 다른 앱의 창을 옮기려면 이 권한이 필요합니다. 창의 제목, 위치, 크기만 읽고 창 안의 내용은 읽지 않습니다.",
        ],
        [
          "지원 운영체제",
          "macOS 14 이상의 맥(Apple silicon, Intel)을 지원합니다. Windows도 지원할 예정이며, 일정은 아직 정해지지 않았습니다.",
        ],
        ["현재 제한 사항", "다른 데스크탑(Spaces)에 있는 창은 옮기지 않습니다."],
        ["가격 및 라이선스", "무료이며 유료 버전은 없습니다. 소스 코드는 MIT 라이선스로 제공됩니다."],
      ],
    },
    star: { ask: "Lapstead가 도움이 되었다면 GitHub에서 Star를 눌러 주세요.", button: "GitHub Star" },
    foot: "앱 로고는 각 소유자의 상표이며, Lapstead는 Apple과 관련이 없습니다.",
  },
};
