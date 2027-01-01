<div align="center">
  <img src="src-tauri/icons/icon.png" width="96" alt="">
  <h1>Lapstead</h1>
  <p>Saved window positions for every display setup of your laptop.</p>
  <p><b>English</b> · <a href="README.ko.md">한국어</a> · <a href="https://baedonguri.github.io/lapstead/">Website</a></p>
  <p>
    <a href="https://github.com/baedonguri/lapstead/releases/latest/download/Lapstead.dmg"><img src="https://img.shields.io/badge/download-latest-brightgreen?style=flat-square" alt="Download the latest version"></a>
    <a href="#installation"><img src="https://img.shields.io/badge/macOS-14%2B-blue?style=flat-square" alt="macOS 14 or later"></a>
    <a href="#windows-beta"><img src="https://img.shields.io/badge/Windows-10%2F11%20beta-blue?style=flat-square" alt="Windows 10 and 11, beta"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-lightgrey?style=flat-square" alt="MIT license"></a>
  </p>
  <p><img src="docs/demo.gif" width="720" alt="In the app, the displays are placed as on the desk, and Notion and iTerm2 are dragged to the left and right half of the monitor, which saves their positions. When the monitor is connected again, the app icons fly there and all windows are back in place."></p>
</div>

Windows scatter when you connect or disconnect a display. Lapstead keeps a workspace for each set of displays, such as home and office, and moves every window back to its place. It is in early development, and the version for Windows is a beta.

## Features

- **Automatic restore:** when the displays are connected, after a notification, or only on a click
- **See where windows go:** app icons fly to their places when you connect a display
- **Snap into place:** drag a window, and its saved position lights up and catches it
- **Throw a window:** let go of it in a fast move toward another display, and it lands there (once turned on in the settings)
- **Shake to restore:** shake any window from side to side, and all windows go back, once you turn it on
- **Similar displays:** another desk with the same monitors, or a closed lid, uses the positions you already saved
- **Any other display:** in a hotel or a meeting room, one click arranges the windows like at your own desk, fitted to the display there
- **After sleep:** windows return to where they were before the displays went dark
- **Visual editor:** a preview of your displays, with dragging and snapping to halves and thirds
- **App launch:** can open the apps of a workspace, and places their windows
- **Display arrangement:** saved and restored together with the windows
- **Sound and wallpaper:** a workspace can have its own sound output and wallpapers, or be muted, and leaves all that alone until you choose
- **Keyboard shortcut:** restores the windows from any app, once you set one
- **All displays in small:** hold a shortcut to see them in the middle of your screen, and drag a window there to move the real one
- **Change workspaces:** with several for the same displays, hold a shortcut to see them as pictures, and let go on the one you want. The windows move, and apps it doesn’t use are hidden
- **Full screen:** a window saved in full screen goes back to full screen on its display
- **Your displays on the laptop:** on the road, another shortcut shows the windows of each external display on the laptop, one display after the other
- **Image to share:** right-click a workspace for an image of its displays with nothing but app icons on them. Whoever drops it on their Lapstead gets the same workspace, fitted to their displays
- **Link to share:** the same desk as a link. It opens in 3D in the browser, and in Lapstead with one more click
- **Undo and redo:** for windows, displays and saved positions
- **Updates:** installed from the settings with one click
- **Nine languages:** English, Deutsch, Español, Français, Italiano, 日本語, 한국어, 简体中文, 繁體中文

## Installation

**Requirements:** macOS 14 or later, Apple silicon or Intel. It has not been tested on macOS 14 itself yet.

1. Download [Lapstead.dmg](https://github.com/baedonguri/lapstead/releases/latest/download/Lapstead.dmg) and drag Lapstead into Applications.
2. Open it. When macOS blocks it, click **Done**, then **Open Anyway** in System Settings > Privacy & Security.
3. Follow the introduction, which asks for the Accessibility permission.

> [!NOTE]
> Lapstead is not notarized by Apple, so step 2 is needed after every download, but not for updates installed from the settings. [Why?](docs/release.md#why-macos-blocks-the-first-start)

### Windows (beta)

**Requirements:** Windows 10 (1809 or later) or 11.

1. Download [Lapstead-setup.exe](https://github.com/baedonguri/lapstead/releases/latest/download/Lapstead-setup.exe) and open it.
2. The installer is not signed. When SmartScreen blocks it, click **More info**, then **Run anyway**.
3. Follow the introduction. Lapstead needs no permission there and waits next to the clock in the taskbar.

> [!NOTE]
> This version has been checked only by automatic tests on a server with one display, never on a laptop with a monitor. Please [report](https://github.com/baedonguri/lapstead/issues) what goes wrong.

Not there yet on Windows: the flying icons, snapping, throwing and shaking windows, displays in small, changing workspaces with a shortcut, full screen, sharing with a QR code or a link, and updates with one click. The settings tell when there is a new version, and you install it over the old one.

## Usage

1. Put your windows where you want them.
2. Click the **Save** button at the top.
3. Connect the same displays again, and the windows return.

The icon in the menu bar or the taskbar restores a workspace without opening the app. So does a shortcut you can set in the settings.

## FAQ

**Why does it need the Accessibility permission?**\
It is the only way macOS lets an app move the windows of others. Lapstead reads their titles, positions and sizes, never their contents.

**Where is my data?**\
In `~/.config/lapstead` on a Mac and in `%LOCALAPPDATA%\io.github.baedonguri.Lapstead` on Windows, and it never leaves your computer. The app uses the network only for updates: it asks GitHub for the latest version when you click **Check now**, or once a day if you turn that on.

**Does it work with several desktops (Spaces)?**\
Not yet. Only windows on the current desktop are moved, and only its wallpaper is changed.

**Can I check where the installer was made?**\
Yes. For versions after 0.3.1, GitHub keeps a signed record that the installer was built in this repository, and from which commit. [Here is how to check it](docs/release.md#where-a-file-was-made).

**How do I uninstall it?**\
On a Mac, quit it from the menu bar, then delete the app and `~/.config/lapstead`. On Windows, remove it in Settings > Apps, where you can also have its data deleted.

## Support

If Lapstead helps you, please [star it on GitHub](https://github.com/baedonguri/lapstead).

## Contributing

Bug reports, translations and ideas are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md), which also explains how to build the app.

| Document                              | Content                                          |
| ------------------------------------- | ------------------------------------------------ |
| [Architecture](docs/architecture.md)  | Layers of the app: Rust, Tauri 2 and React       |
| [Decisions](docs/decisions/README.md) | Reasons behind the structure, one record each    |
| [Screen rules](docs/screen-rules.md)  | Rules that keep the interface easy to understand |
| [Languages](docs/languages.md)        | How to correct or add a translation              |
| [Performance](docs/performance.md)    | Limits and measurements                          |
| [Releasing](docs/release.md)          | How a new version is built and published         |

## License

[MIT](LICENSE). The app includes the licenses of the software it uses. The logos in the sample data come from [Simple Icons](https://simpleicons.org) and are trademarks of their owners.
