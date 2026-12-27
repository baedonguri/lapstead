# Architecture

How the code is divided, why it is built this way, and what its words mean.

## Layers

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

An arrow points to what a layer uses; nothing else is allowed. `ui/layers.test.ts` checks that for the interface, and `Cargo.toml` of each crate decides it for Rust. In `src-tauri` only `system.rs` names the system it runs on.

Inside `ui/app`, `App.tsx` puts the parts of the window together. `useView.ts` holds what is open and picked, `useScreen.ts` what a click or a drag does, and every part (`LayoutList`, `Header`, `DeskMap`, `WindowPanel`, the dialogs) gets both as one `screen`. Files without `use` in their name, such as `tiles.ts` or `arrange.ts`, only calculate.

## Decisions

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
- **An error is a code, not a sentence.** Rust says what went wrong with `Error` in `crates/core`, and the interface has the words in every language. What the system itself said, such as "disk full", is passed on as it is.
- **Positions are saved as shares of a display's usable area,** so they survive a change of resolution, menu bar or Dock.

## Another system

Lapstead runs on macOS only. This is what a version for Windows would need:

1. A crate next to `crates/mac` that implements `Desktop`.
2. The same names from it in `src-tauri/src/system.rs`. That list is everything else the app asks of its system: notifications, opening at login, app icons, permissions.
3. In `src-tauri/src/main.rs`, a place for `layouts.json` that is usual there, and another way to react to a second start than the macOS event `Reopen`.
4. Its own settings in `src-tauri`: an icon, and a window without the macOS title bar options.
5. Words in `ui/app/strings` that don't mention macOS or System Settings, and other keys than ⌘ in `useKeys.ts`.

The rules and the storage are ready: CI runs their tests on Windows, too.

## Words

The interface and the code use the same words, with the exceptions below. [docs/languages.md](languages.md) has the words of the other languages, and how to add one.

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
