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
      alt: (name) => `Lapstead: ${name}`,
      items: [
        ["place", "Saved window positions", "Drag windows in the preview or choose a preset such as the left half."],
        ["auto", "Automatic restore", "Restore automatically, ask first with a notification, or turn it off."],
        [
          "displays",
          "Display arrangement",
          "Save how your displays are arranged and restore it together with the windows.",
        ],
      ],
    },
    install: {
      h: "Installation on macOS",
      p: "Lapstead is not notarized by Apple, so macOS blocks it until you allow it once.",
      steps: [
        ["App install", "Open Lapstead.dmg and drag Lapstead to the Applications folder."],
        [
          "First launch approval",
          "Open Lapstead and click Done in the warning. Then go to System Settings > Privacy & Security and click Open Anyway.",
        ],
        ["Accessibility permission", "Follow the steps in the app to turn on Lapstead under Accessibility."],
      ],
      note: "You need to allow each new version you download.",
    },
    faq: {
      h: "FAQ",
      items: [
        [
          "Comparison with Rectangle and Magnet",
          "Rectangle and Magnet place one window at a time with a shortcut. Lapstead saves and restores the whole layout for each display setup. You can use them together.",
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
      alt: (name) => `Lapstead ${name} 화면`,
      items: [
        ["place", "창 위치 저장", "미리보기에서 창을 드래그하거나 왼쪽 절반 같은 위치를 선택합니다."],
        ["auto", "자동 복원", "자동 복원, 알림으로 먼저 확인, 사용 안 함 중에서 선택합니다."],
        ["displays", "디스플레이 정렬", "디스플레이 배열을 저장하고 창과 함께 복원합니다."],
      ],
    },
    install: {
      h: "macOS 설치 방법",
      p: "Apple 공증을 받지 않은 앱이므로 처음 실행할 때 macOS에서 허용해야 합니다.",
      steps: [
        ["앱 설치", "Lapstead.dmg를 열고 Lapstead를 응용 프로그램 폴더로 드래그합니다."],
        [
          "첫 실행 허용",
          "Lapstead를 열고 경고 창에서 완료를 누릅니다. 시스템 설정 > 개인정보 보호 및 보안에서 '그래도 열기'를 누릅니다.",
        ],
        ["손쉬운 사용 권한 설정", "앱 안내에 따라 손쉬운 사용에서 Lapstead를 켭니다."],
      ],
      note: "새 버전을 다운로드하면 실행을 다시 허용해야 합니다.",
    },
    faq: {
      h: "자주 묻는 질문",
      items: [
        [
          "Rectangle, Magnet과의 차이",
          "두 앱은 단축키로 창을 하나씩 배치합니다. Lapstead는 디스플레이 구성별 전체 배치를 저장하고 복원합니다. 함께 사용할 수 있습니다.",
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
