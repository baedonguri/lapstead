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
    title: "Lapstead: automatic window layouts for laptops (macOS, Windows)",
    description:
      "Free, open-source app that saves window positions for each display setup and restores them when you connect a monitor. For macOS, and as a beta for Windows.",
    skip: "Skip to content",
    language: "Language",
    nav: { features: "Features", install: "Installation", faq: "FAQ" },
    h1: "Plug in. Your windows fall into place.",
    lead: "Automatic window layouts for laptops. Restores saved positions and sizes. Free and open source.",
    download: "Download for macOS",
    windows: "Windows (beta)",
    github: "GitHub",
    needs: "macOS 14 or later, Apple silicon and Intel",
    next: "Windows 10 (1809 or later) and 11, beta",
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
    // For whoever opens the link to a desk. The script fills in the numbers.
    desk: {
      h: "Shared workspace",
      displays: "# displays",
      displays1: "1 display",
      windows: "# windows",
      windows1: "1 window",
      what: "Layout with {displays} and {windows}. Lapstead shows it on your own displays before you add it.",
      open: "Open in Lapstead",
      send: "Send link to your Mac",
      copied: "Link copied",
      needs:
        "Opens on a Mac with the latest version of Lapstead. The layout is part of the link and is not sent to a server.",
      label: "3D desk with the shared window layout",
      broken: "Unreadable link",
      why: "The link is incomplete or was made with a newer version. Ask for it to be sent again.",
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
        [
          "setup",
          "Workspace setup",
          "Place the displays as they are on your desk, then drag each window to its position. Everything is saved right away.",
        ],
        [
          "auto",
          "Automatic restore",
          "Connect a monitor, and the display arrangement and the windows return. You can also have Lapstead ask first or turn it off.",
        ],
      ],
    },
    // What happens in the films, for whoever can't see them.
    films: {
      setup: [
        "1. Place the displays as on your desk",
        "2. Go on to the windows",
        "3. Drag Notion to the left of the monitor",
        "4. Drag iTerm2 to the right",
        "Saved. Next time, everything returns here",
      ],
      auto: [
        "On the laptop, 4 windows overlap",
        "Connect the monitor",
        "App icons fly to the saved positions",
        "All 4 windows are back in place",
        "Disconnect the monitor",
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
      windows: {
        h: "Installation on Windows (beta)",
        p: "Open Lapstead-setup.exe. The installer is not signed, so SmartScreen may block it: click More info, then Run anyway. No permission is needed after that.",
        note: "The Windows version has only been checked by automatic tests on a server with one display, not yet on a laptop with a monitor. Some features are still missing there.",
        missing: "Missing features",
      },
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
          "Macs with macOS 14 or later, Apple silicon and Intel. Windows 10 (1809 or later) and 11 as a beta, which lacks some features.",
        ],
        ["Current limitations", "Windows on other desktops (Spaces) are not moved."],
        ["Price and license", "Free, with no paid version. The source code is available under the MIT license."],
      ],
    },
    star: { ask: "If Lapstead helps you, please star it on GitHub.", button: "Star on GitHub" },
    help: {
      p: "Please send bug reports, ideas and questions as GitHub issues. Code and translations are welcome too.",
      issues: "Report or suggest",
      contribute: "How to contribute",
    },
    foot: "App logos are trademarks of their owners. Not affiliated with Apple or Microsoft.",
  },
  ko: {
    name: "한국어",
    path: "ko/",
    ogLocale: "ko_KR",
    title: "Lapstead: 노트북 창 배치 자동 복원 앱 (macOS, Windows)",
    description:
      "노트북에 모니터를 연결하면 디스플레이 구성별로 저장한 창 위치와 크기를 자동으로 복원하는 무료 오픈소스 앱입니다. 맥(macOS)을 지원하며, Windows 버전은 베타입니다.",
    skip: "본문으로 건너뛰기",
    language: "언어",
    nav: { features: "주요 기능", install: "설치 방법", faq: "자주 묻는 질문" },
    h1: "모니터를 연결하면,\n창이 제자리로",
    lead: "노트북 창 배치 자동 복원 앱입니다. 저장한 위치와 크기로 창을 되돌리며, 무료 오픈소스입니다.",
    download: "macOS용 다운로드",
    windows: "Windows (베타)",
    github: "GitHub",
    needs: "macOS 14 이상, Apple silicon 및 Intel",
    next: "Windows 10(1809 이상) 및 11, 베타",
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
    desk: {
      h: "공유받은 작업 공간",
      displays: "디스플레이 #개",
      windows: "창 #개",
      what: "{displays}, {windows}의 배치입니다. Lapstead에서 열면 내 디스플레이에 맞춘 모습을 먼저 확인하고 추가할 수 있습니다.",
      open: "Lapstead로 열기",
      send: "Mac으로 링크 보내기",
      copied: "링크 복사됨",
      needs: "최신 버전의 Lapstead가 설치된 Mac에서 열립니다. 배치 정보는 링크 안에만 있으며 서버로 전송되지 않습니다.",
      label: "공유받은 창 배치를 보여 주는 3D 책상",
      broken: "읽을 수 없는 링크",
      why: "링크가 잘렸거나 더 새로운 버전에서 만든 링크입니다. 링크를 다시 받아 주세요.",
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
        [
          "setup",
          "작업 공간 설정",
          "디스플레이를 책상 위 위치대로 배치하고 창을 원하는 자리로 드래그합니다. 변경 사항은 바로 저장됩니다.",
        ],
        [
          "auto",
          "자동 복원",
          "모니터를 연결하면 디스플레이 배열과 창을 자동으로 복원합니다. 알림으로 먼저 확인하거나 끌 수도 있습니다.",
        ],
      ],
    },
    films: {
      setup: [
        "1. 디스플레이를 책상 위 위치대로 배치",
        "2. 창 배치로 이동",
        "3. Notion을 모니터 왼쪽으로 드래그",
        "4. iTerm2를 모니터 오른쪽으로 드래그",
        "저장 완료. 다음에 연결하면 그대로 복원",
      ],
      auto: [
        "노트북 화면에 겹쳐 있는 창 4개",
        "모니터 연결",
        "앱 아이콘이 저장한 위치로 이동",
        "창 4개 복원 완료",
        "모니터 연결 해제",
      ],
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
      windows: {
        h: "Windows 설치 방법 (베타)",
        p: "Lapstead-setup.exe를 엽니다. 서명하지 않은 설치 파일이라 SmartScreen이 막을 수 있습니다. '추가 정보'를 누른 다음 '실행'을 누릅니다. 따로 허용할 권한은 없습니다.",
        note: "Windows 버전은 디스플레이가 하나인 서버에서 자동 시험만 했고, 모니터를 연결한 노트북에서는 아직 써 보지 않았습니다. 일부 기능은 아직 없습니다.",
        missing: "아직 없는 기능",
      },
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
          "macOS 14 이상의 맥(Apple silicon, Intel)을 지원합니다. Windows 10(1809 이상)과 11은 베타로 지원하며, 일부 기능은 아직 없습니다.",
        ],
        ["현재 제한 사항", "다른 데스크탑(Spaces)에 있는 창은 옮기지 않습니다."],
        ["가격 및 라이선스", "무료이며 유료 버전은 없습니다. 소스 코드는 MIT 라이선스로 제공됩니다."],
      ],
    },
    star: { ask: "Lapstead가 도움이 되었다면 GitHub에서 Star를 눌러 주세요.", button: "GitHub Star" },
    help: {
      p: "버그 제보, 기능 제안, 문의는 GitHub 이슈로 받습니다. 코드와 번역 기여도 환영합니다.",
      issues: "제보 및 제안",
      contribute: "기여 방법",
    },
    foot: "앱 로고는 각 소유자의 상표이며, Lapstead는 Apple, Microsoft와 관련이 없습니다.",
  },
};
