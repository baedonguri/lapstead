# Lapstead

Puts your Mac's windows back where they belong when you connect your displays.

![Connecting the displays brings every window back. Dragging one on the preview saves its new place, and undo returns it.](docs/demo.gif)

Plug a MacBook into your desk and macOS scatters the windows. Lapstead keeps a workspace for each set of displays, one for the desk, one for home, and restores the right one.

- **Restores by itself** when the displays are connected, or asks first, or waits for a click.
- **Shows your desk as a picture.** Drag windows around on it, with snapping to halves and thirds.
- **Opens and places apps.** Windows of an app you open later go to their places, too.
- **Arranges displays** the way they stood when you saved them.
- **Undoes everything:** windows, displays and what was saved.

It is in early development. Windows on other desktops (Spaces) are left alone for now.

## Quick start

Runs on macOS 14 or later, on Apple silicon and Intel. There is no download yet, so build it. You need [Rust](https://rustup.rs) 1.92, [Node.js](https://nodejs.org) 22 and the Xcode command line tools.

```sh
npm ci
scripts/build-app.sh
```

1. Open the app from the path that the script prints.
2. Allow it in System Settings, Privacy & Security, Accessibility, and restart it.
3. Put your windows where you want them and click **Save windows**. Next time you connect these displays, they go back.

## Privacy

Lapstead needs the **Accessibility** permission, the only way macOS lets an app move the windows of others. It reads their titles, positions and sizes, never their contents. What you save stays in `~/.config/lapstead` on your Mac, and the app makes no network requests.

## More

- [Contributing](CONTRIBUTING.md): bug reports, translations and ideas are welcome
- [Architecture](docs/architecture.md): Rust, Tauri 2 and React, and why it is built this way
- [Screen rules](docs/screen-rules.md): what keeps the interface easy to understand
- [Languages](docs/languages.md): it speaks nine; how to correct or add one
- [Performance](docs/performance.md): limits and measurements

[MIT license](LICENSE). The sample data shows logos from [Simple Icons](https://simpleicons.org); they are trademarks of their owners.
