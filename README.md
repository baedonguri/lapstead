# Lapstead

Saves where your windows belong, one workspace for each display configuration, and puts them back.

![Lapstead with sample data](docs/screenshot.png)

Plug a MacBook into a desk with two displays and macOS scatters the windows. Lapstead remembers a workspace for the desk, another for home, and restores the right one when you connect the displays, or with one click. You arrange windows on a small preview of your displays, with snapping to halves and thirds.

- **Restores by itself.** When the displays of a workspace are connected, its windows go back. Or a notification asks first, or you press the button.
- **Knows new displays.** Once you have arranged windows on displays it hasn't seen, it offers to save them as a workspace.
- **Opens apps, too.** Windows of an app you open later go to their places, and a workspace can start the apps that are missing.
- **Arranges displays.** A workspace includes how its displays stand next to each other, and restoring it changes that in macOS.
- **Takes everything back.** One undo returns the windows, the displays and what was saved.
- **Speaks your language:** English, German, Spanish, French, Italian, Japanese, Korean, and Chinese (simplified and traditional).

**Early development.** It works with windows on the desktop you see. Windows on other desktops (Spaces) are left alone, and so is a workspace whose displays are not all connected. There is no signed download: build it yourself.

## Privacy

- macOS only lets an app see and move other apps' windows with **Accessibility** permission, so Lapstead asks for it. It reads window titles, positions and sizes, not their contents.
- Titles of the windows in a workspace are saved, because they tell two windows of one app apart. They stay in `~/.config/lapstead/layouts.json`, which only you can read.
- The app makes no network requests.

## Build

Runs on macOS 14 Sonoma or later, on Apple silicon and Intel. CI starts the app on macOS 15, 26 and 27; macOS 14 is checked by hand. To build it you need Rust 1.92, Node.js 22 and the Xcode command line tools.

```sh
npm ci
scripts/build-app.sh
```

This builds **Lapstead Dev**, which keeps its own workspaces in `~/.config/lapstead-dev`. Turn it on in System Settings, Privacy & Security, Accessibility, then restart it. Without a certificate macOS asks again after every build; the script explains how to avoid that.

To work on the interface alone, on any system, run `npm run dev` and open http://localhost:5173. It uses sample data and never touches your windows. Add `?no-access`, `?store-error`, `?guess`, `?new-displays` or `?empty` to see those states.

## How it is made

Tauri 2, Rust and React. The rules live in a Rust crate that knows nothing about macOS, so they are tested on any system against a fake desktop. A thin layer talks to macOS, and the interface only shows what Rust answers.

```
ui/design ← ui/app → ui/bridge  ⇄  src-tauri → crates/mac, crates/store → crates/core
```

- [Architecture](docs/architecture.md): the layers, the decisions behind them, and the words used in the code
- [Screen rules](docs/screen-rules.md): what keeps the interface easy to understand
- [Performance](docs/performance.md): limits, measurements, and how to repeat them
- [Languages](docs/languages.md): how to correct or add one

## Contributing

Bug reports, translations and ideas are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says how to set up, what to run before a pull request and where things go.

## License

[MIT](LICENSE). The sample data shows logos from [Simple Icons](https://simpleicons.org); they are trademarks of their owners.
