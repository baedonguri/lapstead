<div align="center">
  <img src="src-tauri/icons/icon.png" width="96" alt="">
  <h1>Lapstead</h1>
  <p>노트북에 연결한 디스플레이 구성마다 창 위치를 저장하고 복원합니다.</p>
  <p><a href="README.md">English</a> · <b>한국어</b> · <a href="https://baedonguri.github.io/lapstead/ko/">웹사이트</a></p>
  <p>
    <a href="https://github.com/baedonguri/lapstead/releases/latest/download/Lapstead.dmg"><img src="https://img.shields.io/badge/download-latest-brightgreen?style=flat-square" alt="최신 버전 다운로드"></a>
    <a href="#설치"><img src="https://img.shields.io/badge/macOS-14%2B-blue?style=flat-square" alt="macOS 14 이상"></a>
    <a href="#windows-베타"><img src="https://img.shields.io/badge/Windows-10%2F11%20beta-blue?style=flat-square" alt="Windows 10, 11 베타"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-lightgrey?style=flat-square" alt="MIT 라이선스"></a>
  </p>
  <p><img src="docs/demo.ko.gif" width="720" alt="앱에서 디스플레이를 책상 위 위치대로 배치하고 Notion과 iTerm2를 모니터 왼쪽과 오른쪽 절반으로 드래그하면 위치가 저장됩니다. 모니터를 다시 연결하면 앱 아이콘이 저장한 위치로 날아가고 모든 창이 제자리로 돌아갑니다."></p>
</div>

노트북에 디스플레이를 연결하거나 분리하면 창이 흩어집니다. Lapstead는 집, 사무실 같은 디스플레이 구성마다 작업 공간을 저장해 두고, 모든 창을 제자리로 되돌립니다. 아직 초기 개발 단계이며, Windows 버전은 베타입니다.

## 주요 기능

- **자동 복원:** 디스플레이를 연결하면 바로 복원합니다. 알림으로 먼저 묻거나, 버튼을 누를 때만 복원하도록 바꿀 수 있습니다.
- **창이 움직이는 모습:** 디스플레이를 연결하면 앱 아이콘이 창이 놓일 자리로 날아갑니다.
- **제자리에 맞추기:** 창을 드래그하면 저장된 위치가 빛나고, 가까이에서 놓으면 그 자리에 꼭 맞게 들어갑니다.
- **창 던지기:** 다른 디스플레이 쪽으로 창을 빠르게 끌다가 놓으면 그 디스플레이에 자리를 잡습니다(설정에서 켜야 합니다).
- **흔들어서 복원:** 설정에서 켜 두면 아무 창이나 잡고 좌우로 흔들어 모든 창을 복원합니다.
- **비슷한 디스플레이:** 같은 모델을 쓰는 다른 자리에서나 노트북 덮개를 닫았을 때도 이미 저장한 위치를 사용합니다.
- **처음 보는 디스플레이:** 호텔이나 회의실에서도 한 번만 누르면 내 책상의 창 배치를 그곳 디스플레이 크기에 맞춰 놓습니다.
- **잠자기 뒤 복원:** 디스플레이가 꺼졌다 켜지면 창을 꺼지기 전 위치로 되돌립니다.
- **미리보기 편집:** 디스플레이 그림에서 창을 드래그해 배치합니다. 절반, 3분의 1 위치에 맞춰 붙습니다.
- **앱 실행:** 작업 공간에 있는 앱을 열고 창을 배치할 수 있습니다.
- **디스플레이 정렬:** 디스플레이 배열을 창과 함께 저장하고 복원합니다.
- **소리와 배경화면:** 작업 공간마다 소리 출력, 음소거, 배경화면을 정할 수 있습니다. 정하지 않으면 바꾸지 않습니다.
- **복원 단축키:** 단축키를 정해 두면 어느 앱에서든 창을 복원합니다.
- **모든 디스플레이 작게 보기:** 단축키를 누르고 있으면 화면 가운데에 모든 디스플레이가 나타나고, 거기서 창을 끌면 실제 창이 움직입니다.
- **작업 공간 바꾸기:** 같은 디스플레이에 작업 공간이 여러 개면, 단축키를 누르고 있는 동안 그림으로 보고 고릅니다. 손을 떼면 창이 모두 바뀌고, 거기서 쓰지 않는 앱은 숨겨집니다.
- **전체 화면:** 전체 화면으로 저장한 창은 그 디스플레이에서 다시 전체 화면이 됩니다.
- **노트북에서 외부 디스플레이 배치 보기:** 노트북만 있을 때 다른 단축키를 누르면 외부 디스플레이의 창 배치가 한 대씩 노트북 화면에 나옵니다.
- **공유용 이미지:** 작업 공간을 우클릭하면 디스플레이와 앱 아이콘만 담은 이미지를 만듭니다. 받은 사람이 Lapstead에 끌어다 놓으면 자기 디스플레이에 맞춘 같은 작업 공간이 생깁니다.
- **공유용 링크:** 같은 배치를 링크로도 보낼 수 있습니다. 브라우저에서 3D로 보이고, 버튼을 누르면 Lapstead에서 열립니다.
- **실행 취소:** 창, 디스플레이, 저장한 위치를 되돌립니다.
- **업데이트:** 설정에서 버튼 하나로 새 버전을 설치합니다.
- **9개 언어:** English, Deutsch, Español, Français, Italiano, 日本語, 한국어, 简体中文, 繁體中文

## 설치

**지원 환경:** macOS 14 이상, Apple silicon 및 Intel. macOS 14에서는 아직 직접 실행해 보지 않았습니다.

1. [Lapstead.dmg](https://github.com/baedonguri/lapstead/releases/latest/download/Lapstead.dmg)를 다운로드해 Lapstead를 응용 프로그램 폴더로 드래그합니다.
2. Lapstead를 엽니다. macOS가 실행을 막으면 **완료**를 누른 다음, 시스템 설정 > 개인정보 보호 및 보안에서 **그래도 열기**를 누릅니다.
3. 앱 안내에 따라 손쉬운 사용 권한을 허용합니다.

> [!NOTE]
> Lapstead는 Apple 공증을 받지 않았으므로 새로 다운로드할 때마다 2번 과정이 필요합니다. 설정에서 설치하는 업데이트에는 필요하지 않습니다. [이유 보기(영어)](docs/release.md#why-macos-blocks-the-first-start)

### Windows (베타)

**지원 환경:** Windows 10(1809 이상) 및 11

1. [Lapstead-setup.exe](https://github.com/baedonguri/lapstead/releases/latest/download/Lapstead-setup.exe)를 다운로드해 엽니다.
2. 서명하지 않은 설치 파일이라 SmartScreen이 실행을 막을 수 있습니다. **추가 정보**를 누른 다음 **실행**을 누릅니다.
3. 앱 안내를 따릅니다. 따로 허용할 권한은 없으며, Lapstead는 작업 표시줄의 시계 옆에서 실행됩니다.

> [!NOTE]
> 디스플레이가 하나인 서버에서 자동 시험만 했고, 모니터를 연결한 노트북에서는 아직 써 보지 않았습니다. 문제가 있으면 [알려 주세요](https://github.com/baedonguri/lapstead/issues).

Windows에서 아직 안 되는 것: 앱 아이콘이 날아가는 모습, 창 맞추기·던지기·흔들기, 모든 디스플레이 작게 보기, 단축키로 작업 공간 바꾸기, 전체 화면 복원, QR 코드와 링크 공유, 버튼 하나로 하는 업데이트. 새 버전이 나오면 설정에서 알려 주며, 새 설치 파일을 받아 그대로 설치하면 됩니다.

## 사용 방법

1. 창을 원하는 위치에 놓습니다.
2. 앱 위쪽의 **창 N개 위치 저장** 버튼을 누릅니다.
3. 같은 디스플레이를 다시 연결하면 창이 저장한 위치로 돌아갑니다.

메뉴 막대나 작업 표시줄의 아이콘을 누르면 앱을 열지 않고도 작업 공간을 복원할 수 있습니다. 설정에서 정한 단축키로도 복원할 수 있습니다.

## 자주 묻는 질문

**손쉬운 사용 권한이 왜 필요한가요?**\
macOS에서 다른 앱의 창을 옮기려면 이 권한이 필요합니다. 창의 제목, 위치, 크기만 읽고 창 안의 내용은 읽지 않습니다.

**데이터는 어디에 저장되나요?**\
맥에서는 `~/.config/lapstead`, Windows에서는 `%LOCALAPPDATA%\io.github.baedonguri.Lapstead`에 저장되며 외부로 전송되지 않습니다. 앱은 업데이트할 때만 네트워크에 접속합니다. 설정에서 **지금 확인**을 누르거나 자동 확인을 켜면(하루에 한 번) GitHub에서 최신 버전을 확인합니다.

**여러 데스크탑(Spaces)에서도 동작하나요?**\
아직 지원하지 않습니다. 현재 데스크탑에 있는 창만 옮기고, 배경화면도 현재 데스크탑만 바꿉니다.

**어떻게 삭제하나요?**\
맥에서는 메뉴 막대에서 Lapstead를 종료한 다음, 앱과 `~/.config/lapstead` 폴더를 삭제합니다. Windows에서는 설정 > 앱에서 제거하며, 이때 저장한 데이터도 함께 지울 수 있습니다.

## 응원하기

Lapstead가 도움이 되었다면 [GitHub에서 Star를 눌러 주세요](https://github.com/baedonguri/lapstead).

## 기여하기

버그 제보, 번역, 아이디어를 환영합니다. 앱을 빌드하는 방법은 [CONTRIBUTING.md](CONTRIBUTING.md)에 있습니다. 아래 문서는 모두 영어입니다.

| 문서                                  | 내용                               |
| ------------------------------------- | ---------------------------------- |
| [구조](docs/architecture.md)          | 앱의 계층: Rust, Tauri 2, React    |
| [결정 기록](docs/decisions/README.md) | 이 구조를 선택한 이유              |
| [화면 규칙](docs/screen-rules.md)     | 이해하기 쉬운 화면을 유지하는 규칙 |
| [언어](docs/languages.md)             | 번역을 고치거나 추가하는 방법      |
| [성능](docs/performance.md)           | 성능 기준과 측정 결과              |
| [릴리즈](docs/release.md)             | 새 버전을 빌드하고 공개하는 방법   |

## 라이선스

[MIT](LICENSE). 앱에 사용한 소프트웨어의 라이선스는 앱 안에 들어 있습니다. 예시 데이터의 로고는 [Simple Icons](https://simpleicons.org)에서 가져왔으며 각 소유자의 상표입니다.
