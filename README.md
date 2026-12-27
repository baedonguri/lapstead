# Lapstead

Saves where your windows belong, one workspace for each display configuration, and puts them back.

![Lapstead with sample data](docs/screenshot.png)

Plug a MacBook into a desk with two displays and macOS scatters the windows. Lapstead remembers a workspace for the desk, another for home, and restores the right one when you connect the displays, or with one click. You arrange windows on a small preview of your displays, with snapping to halves and thirds.

**Early development.** It saves workspaces and the positions of windows that are on screen, and restores them on the same displays. It waits in the menu bar, restores a workspace when its displays are connected, offers to save displays it doesn't know, and puts the windows of apps you open later in place. Windows on other desktops (Spaces) and other display configurations are not there yet. There is no signed download: build it yourself. The interface is in English, German, Spanish, French, Italian, Japanese, Korean and Chinese (simplified and traditional).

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

## Structure

```
ui/design ← ui/app → ui/bridge  ⇄  src-tauri → crates/mac, crates/store → crates/core
```

| Folder         | Job                                                             | May use                             |
| -------------- | --------------------------------------------------------------- | ----------------------------------- |
| `ui/design`    | Looks only: gets values, reports clicks                         | React, Radix Themes, Phosphor Icons |
| `ui/app`       | Screen state, dragging, all text in every language (`strings/`) | `design`, `bridge`                  |
| `ui/bridge`    | Talks to Rust, or to sample data in a browser                   | Tauri                               |
| `src-tauri`    | Starts the app, passes requests on                              | everything below                    |
| `crates/core`  | The rules: workspaces, pinning, restoring, undo                 | nothing else here                   |
| `crates/mac`   | Windows, displays, Accessibility                                | `core`                              |
| `crates/store` | Saves workspaces as one JSON file                               | `core`                              |

### Decisions behind it

- **`core` knows nothing about macOS, Tauri or files.** They come in through two traits, `Desktop` and `LayoutStore`, so every rule is tested on any system against a fake desktop.
- **One worker thread owns all data.** Asking a frozen app about its windows blocks for up to a second per question. That must not freeze the interface, and one owner needs no locks.
- **Rust answers with the whole state, numbered.** The interface never patches a copy of its own. Answers and background updates can cross, and the higher `revision` wins.
- **A pinned window is found again in three steps:** the window seen earlier in this run, then the exact title, then the closest window of the same app. The last one is a guess. It is shown as such, and nothing may move it without being asked. One exception: when an app has just started, its only window belongs in its only saved position.
- **Displays are given three seconds to settle.** They come up one by one, and macOS moves windows itself meanwhile. Only a different set of displays counts as an arrival, so waking up moves nothing. Closing the window keeps the app running, since it can't notice displays otherwise. Being opened at login counts as an arrival too.
- **Windows of an app that starts are looked for six times in 20 seconds,** because they appear late, and each is placed once, so nobody has to fight for a window. macOS says when an app starts; nothing is watched in between.
- **Unknown displays are offered as a workspace only after windows were moved and then left alone for half a minute.** Asking at once would save the mess macOS made. It looks every ten seconds, for 15 minutes at most, and asks once.
- **Two workspaces are there without being saved:** the default one, for the laptop on its own, and one for the connected displays while no other is for them. They open like every other workspace, and the first change to one saves it. So there is always something to look at, and nothing to set up first.
- **The file is written before memory changes,** to a temporary file that then replaces the old one. A file that can't be read is never overwritten.
- **A workspace includes how its displays are arranged.** Restoring changes the arrangement in macOS first, then moves the windows, and one undo takes back both. A display whose resolution changed since saving stays where it is.
- **Windows stay on their display when it moves.** macOS leaves some behind, cut off at the edge. After an arrangement Lapstead puts pinned windows in their saved positions and keeps the others where they were on their display, and looks again for two seconds because apps react late.
- **Positions are saved as shares of a display's usable area,** so they survive a change of resolution, menu bar or Dock.

### Words

The interface and the code use the same words, with the exceptions below. [docs/languages.md](docs/languages.md) has the words of the other languages, and how to add one.

| English        | Korean      | Meaning                                                | In code      |
| -------------- | ----------- | ------------------------------------------------------ | ------------ |
| Workspace      | 작업 공간   | Saved window positions for one display configuration   | `Layout`     |
| Default        | 기본        | The workspace for the laptop with no other display     | `is_default` |
| Save position  | 위치 저장   | Keep a window's place in the workspace                 | `pin`        |
| Restore        | 복원        | Move windows to their saved positions                  | `restore`    |
| Display        | 디스플레이  | A connected screen                                     | `monitor`    |
| Saved position | 저장된 위치 | Where such a window belongs                            | `home`       |
| Connected      | 연결됨      | All displays of the workspace are there, and no others | `connected`  |
| Arrange        | 정렬        | Say where displays stand next to each other            | `arrange`    |
| Preview        | 미리보기    | The drawing of the displays                            | `map`        |

A workspace added with the plus button starts without displays. The person adds the ones connected now, or a set saved in another workspace, and can change them later. Saved positions then stay on displays that remain, and the others move to the new ones.

A `Tile` in `ui/app/tiles.ts` is a preset part of a display, such as the left half.

### Screen rules

Someone who opens the app for the first time should be able to use it without learning words or places first.

1. **One next step, one place.** What comes next is the only solid button, at the end of the header: add displays, save windows, restore. Everything else is quieter. The two things a workspace is made of, windows and displays, are two tabs next to its name.
2. **Nothing floats and nothing is docked.** No toasts, no title bar, no bars at the bottom, no hint boxes. Panels and header start at the top edge, next to the window buttons of macOS. The header is a name, two tabs and a button, never a sentence. Below it there is only the map, which never jumps.
3. **What you see needs no message.** Results that the screen shows get none. Others take the line right under the map for a few seconds. That line otherwise tells how to use the map or what the screen can't show, and is empty most of the time. Undo always waits next to the window buttons.
4. **Changes are saved as you make them.** No Save and Cancel for something done on the map. The dialog for a workspace's name is the only form. Only deleting a workspace asks first.
5. **One list, one switch.** Saved windows are on top, display by display, each with where it goes in words. The others are below them. The switch moves a window from one group to the other in plain sight, and nothing else changes places.
6. **Details are a screen of their own.** The right panel has two tabs, like the header: the list, and the details of what was clicked: a window, a display, or the workspace when nothing is. It starts with the name of that thing, and everything below has a label.
7. **Displays are chosen on a picture of the displays,** not from tabs or names.
8. **No words of our own.** A label that needs explaining gets replaced, not explained.
9. **The list of workspaces always says what is connected now.** Green means that and nothing else.
10. **The default workspace is apart from the others.** The laptop on its own has a place of its own above the list. Displays without a workspace stand in the list like any other, as not saved yet.
11. **Every row opens something to look at.** Clicking one never starts a dialog, and never changes anything.

`ui/app/App.test.tsx` checks the first six and the last three.

What does the same looks the same. Tabs on the top line switch what is shown below them. Whatever sets something is a quiet gray field or button, 28 px high. Options stand side by side, and only a list as long as the languages opens as a menu. Small gray words name a group. Icons are 16 px next to words and 18 px in a square of their own.

## Test

```sh
npm test
cargo test -p lapstead-core -p lapstead-store   # also writes ui/bridge/types
npm run format && cargo fmt --all
```

Speed, memory and CPU use are measured with `scripts/measure.sh`, see [docs/performance.md](docs/performance.md).

## License

[MIT](LICENSE). The sample data shows logos from [Simple Icons](https://simpleicons.org); they are trademarks of their owners.
