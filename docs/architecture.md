# Architecture

How the code is divided, why it is built this way, and what its words mean.

## Layers

```
ui/design ← ui/app → ui/bridge  ⇄  src-tauri → crates/mac or crates/windows, crates/store → crates/core
```

| Folder           | Job                                                                   | May use                                 |
| ---------------- | --------------------------------------------------------------------- | --------------------------------------- |
| `ui/design`      | Looks only: gets values, reports clicks                               | React, Radix Themes, Phosphor Icons     |
| `ui/app`         | Screen state, dragging, all text in every language (`strings/`)       | `design`, `bridge`, and `qr` in `qr.ts` |
| `ui/bridge`      | Talks to Rust, or to sample data in a browser                         | Tauri                                   |
| `src-tauri`      | Starts the app, passes requests on                                    | everything below                        |
| `crates/core`    | The rules: workspaces, pinning, restoring, undo, what it does unasked | nothing else here                       |
| `crates/mac`     | macOS: windows, displays, sound, wallpapers, notifications, updates   | `core`                                  |
| `crates/windows` | The same for Windows, where updates are only looked for               | `core`                                  |
| `crates/store`   | Saves workspaces, settings, window marks and muted outputs as JSON    | `core`                                  |

An arrow points to what a layer uses; nothing else is allowed. `ui/layers.test.ts` checks that for the interface, and `Cargo.toml` of each crate decides it for Rust. In `src-tauri` only `system.rs` names the system it runs on, and everything asked of that system is a method of the `Platform` trait in `crates/core`.

Inside `crates/core`, `App` is the one thing the outside calls. It owns four parts: `Sight` (the last look at the desktop, and the only way to move something on it), `Library` (the saved layouts and settings), `History` (what can be taken back) and `Session` (what was noticed while running, with everything about the connected displays [in one value](decisions/0030-what-goes-on-here-is-one.md)). `Request` lists everything the screen can ask of it, and `App::handle` carries one out. `Automation` decides what the app does without being asked. It gets events and the time, and answers with what to tell the person, so it needs neither a thread nor a clock.

Inside `ui/app`, `App.tsx` puts the parts of the window together. `useScreen.ts` puts what they share together from five pieces: `Basics` (the data, the words, the way to ask for a change), `Shown` (what is open and picked, from `useView.ts`), `Pins` (saving a position), `Placing` (dragging and the keyboard) and `Workspaces` (opening one, its displays, its dialogs). Every part (`LayoutList`, `Header`, `DeskMap`, `WindowPanel`, the dialogs) gets them as one `screen` and names the pieces it uses as the type of it. Files without `use` in their name, such as `tiles.ts` or `arrange.ts`, only calculate.

## Decisions

Why the code is divided this way is written down one decision at a time in [docs/decisions](decisions/README.md): the rules know nothing about the system, one thread owns all data, the screen gets the whole state, an error is a code, positions are shares of a display, the file is written first, time is a value for the rules about waiting, every id has its type, the app is four parts behind one door, a system is one trait, a request is a value, the app keeps what it acts on, a part of the screen names what it uses, a window is known by its mark, the rules hold the shortcut, an update is the same app to macOS, a wallpaper is a path, a scene covers the move, a fit is asked for, unfolded windows are the real ones, the window server tells of a drag, a desk travels in its link, the small displays are a panel, Windows is told in the words of the rules, and a new workspace takes nothing over.

## Behavior

What the app does in the cases that are easy to get wrong, and why.

- **A pinned window is found again in four steps:** the window seen last, also before a restart of Lapstead ([why](decisions/0014-a-window-is-known-by-its-mark.md)), then the exact title, then the same title with another count of unread messages in front, as in "(3) Inbox", then the closest window of the same app. The third one counts only when it fits a single window and a single saved position. The last one is a guess. It is shown as such, and nothing may move it without being asked. One exception: when an app has just started, its only window belongs in its only saved position.
- **Displays are given three seconds to settle.** They come up one by one, and macOS moves windows itself meanwhile. Only a different set of displays counts as an arrival. Closing the window keeps the app running, since it can't notice displays otherwise. Being opened at login counts as an arrival too.
- **Connecting displays shows where the windows go** ([why](decisions/0019-a-scene-covers-the-move.md)). One after the other, the icons of their apps fly to the saved positions and open there, and the windows move there unseen. An app that hangs can't hide them for long: one wait for it is enough, however many windows it has, and after three seconds the places are uncovered in any case. This happens only when the app restores by itself, and a setting turns it off.
- **A window dragged close to its saved position goes there when it is dropped** ([why](decisions/0023-the-window-server-tells-of-a-drag.md)). The position lights up as soon as the drag begins, and stronger while a drop would count. Close means within 80 points, measured at the corner, or at the middle when the window is at least as large as its place. A drag whose end is not reported, as behind the lock screen, moves nothing. A window that was in its place counts only after it was away, so it can still be moved a little. A window that is only a guess has no light, and neither has any while only the person knows which of several workspaces is in use. Undo puts the window back where it was dropped.
- **A window thrown toward another display goes on there.** A setting turns this on. It counts as thrown when the mouse is still faster than 1500 points per second as it lets go, measured over the last 60 milliseconds. A hand that puts a window somewhere slows down before that. The window lands in its saved position when that is on the display, and otherwise takes the same share of it as of its own. It moves in one go, and a light shows the way, because moving it in small steps would stutter ([why](decisions/0019-a-scene-covers-the-move.md)). From a display it was dragged to, it can be thrown back to the one it came from. A saved position that already shines strong catches the window first. With the three-finger drag of macOS nothing can be thrown, because it lets go only a moment after the fingers.
- **Shaking a window restores all of them,** once someone turned that on. A shake is four turns from side to side within 0.9 seconds, each at least 80 points wide, and it counts once in a drag. The other windows move right away. The one in the hand follows when it is dropped, because the mouse would take it back before that. One undo takes back all of it. It tells the same as the shortcut does, and a window that was shaken is never thrown.
- **After sleep, windows go back to where they were before it,** not to their saved positions, so a window moved by hand stays where it was put. macOS mixes them up while displays are dark, also those without a saved position. The places are remembered when the first display goes to sleep, but only of windows on the desktop in view, because the app doesn't see the others. Once all displays from before are back, each window is put back once. Apps that don't answer yet get 35 more seconds, and more time after the screen is unlocked. If the displays aren't back two minutes after waking up or unlocking, connecting them later is an arrival. A restore the person asks for, or any other change to windows in the app, ends all this.
- **Windows of an app that starts are looked for six times in 20 seconds,** because they appear late, and each is placed once, so nobody has to fight for a window. macOS says when an app starts; nothing is watched in between.
- **A window that a restore could not reach goes to its place once it shows up** ([why](decisions/0017-late-windows-go-once-they-show.md)). It may be on another desktop, minimized, hidden, or of an app that did not answer. Lapstead looks again after 5, 10 and 20 seconds, and when another desktop or app comes to the front or the screen is unlocked. A window that was in view all along is not touched, and neither is one that may have been opened more than ten minutes after the restore. Other displays, another restore or the undo of this one end the wait.
- **Unknown displays that no saved workspace can be fitted to are offered as a workspace only after windows were moved and then left alone for half a minute.** Asking at once would save the mess macOS made. It looks every ten seconds, for 15 minutes at most, and asks once.
- **Of several workspaces for the same displays, one is restored without asking** ([why](decisions/0027-a-new-workspace-takes-nothing-over.md)). It is the one that was alone before the others came, or the one the person picked in the details of a workspace. Nobody has to pick one: without it a notification asks each time.
- **Where the app has to ask, notifications have to be allowed.** Choosing to be asked brings up the question of the system right away, while the person is there. While notifications are off, the window and the settings say so, with a way to the place where they can be allowed.
- **Settings that can't be read move nothing.** Automatic restoring, the magnet and placing windows of new apps are off until the file can be read again or the person chooses anew what happens when displays change. The window says so, and the old file is kept as `settings.unread.json`.
- **Two workspaces are there without being saved:** the default one, for the laptop on its own, and one for the connected displays while no other is for them. They open like every other workspace, and the first change to one saves it. So there is always something to look at, and nothing to set up first.
- **Displays of the same models borrow the positions of a saved workspace.** That is another desk at the office with the same monitors, or the same desk with the lid closed or opened. It is restored like a saved one, stands in the list as not saved yet, and becomes a workspace of its own with the first change. Windows whose display is missing are left alone. The very same displays win over the same models, then a workspace with the lid in the same position wins. When several workspaces are for the displays it would borrow from, it borrows from the one that is restored without asking, and from none when there is no such one.
- **Any other displays can take the positions of a saved workspace, but only after a yes** ([why](decisions/0021-a-fit-is-asked-for.md)). In a hotel or a meeting room a notification asks whether to arrange the windows like in the workspace that comes closest, and the same button stands in the window. The positions are shares, so they follow the size of the display. They hold for windows of apps that start later and for the shortcut, too, also after sleep, until the displays change, and become a workspace of their own with the first change. The offer takes the place of the one to save the windows, and comes only once for the same displays unless the answer was yes.
- **The shortcut restores what the displays call for.** That is the workspace restored last, or else the one that is restored without asking. When several fit and there is neither, a notification asks. For displays without a workspace it offers to fit a saved one, or to save the windows when there is none. Like the menu, it leaves windows alone that are only a guess.
- **Another shortcut shows a display that is not there on the laptop** ([why](decisions/0022-unfolded-windows-are-real.md)). With only the laptop, the windows of the first external display of the workspace used last take the same shares of its display and come to the front. The next press shows the next display, and the last one brings every window back to where it was before the first. Displays without an open window are left out, and so are windows that are only a guess. Saved positions don't change. Connecting a display, a restore or an undo ends it.
- **There is no shortcut until someone sets one,** because it is taken away from every other app. It needs two modifier keys, so it never replaces typing or something like copy and paste. A key is remembered by its place on the keyboard, and shown with the letter printed on it. Each thing a shortcut can do is an `Action` with a shortcut of its own, and no two have the same keys.
- **Holding a shortcut shows all displays in small,** in the middle of the display with the mouse, until the keys are let go ([why](decisions/0026-the-small-displays-are-a-panel.md)). A window dragged there moves for real, and the app in front stays in front. Nothing is saved: the next restore puts the window back in its saved position, and one undo takes back one drag. Letting go of the keys while dragging leaves the window where it is.
- **The picture of a desk shows app icons and nothing else about the windows.** Titles, and the names of displays and workspaces, can tell more than someone wants to share, so the drawing code never gets them. Single apps can be left out. Displays stand on the desk in their order from left to right, and one above another stays there, but heights are not to scale: macOS only knows where displays touch, not what they stand on. The app sends the picture nowhere, it only copies or saves it.
- **The picture of a desk is a workspace for whoever gets it** ([why](decisions/0024-a-desk-travels-in-its-link.md)). Its QR code says which app has a window where, only for the apps in the picture, and can be left out. An image that is dropped on the window, pasted or chosen for a new workspace is shown first, on the displays connected now. Apps that aren't installed are left out, and so are windows of displays that have no counterpart. Only the button adds it, as a workspace like any other. Its positions then belong to the open windows of these apps, the closest first.
- **A link shows a desk and does nothing else** ([why](decisions/0025-a-link-only-shows-a-desk.md)). It can be copied from the same dialog as the picture. The website shows its desk and opens the app with a `lapstead://` address. Any website can do that, so the app only shows what is in it, like a pasted link or an image.
- **A workspace includes how its displays are arranged.** Restoring changes the arrangement in macOS first, then moves the windows, and one undo takes back both. A display whose resolution changed since saving stays where it is.
- **A workspace changes the sound output and the wallpaper only where the person chose one.** That happens after the displays are arranged and before the windows move, and one undo takes back all of it. Choosing one for a connected workspace applies it at once.
- **A sound output that is missing is used once it appears.** Headphones often connect after the displays. It happens once per restore, so an output picked by hand afterwards stays. An output is known by its id, or by its name when only one has it, because the same monitor at another desk has another id. After a match by name alone, or when macOS refused, it still waits for the very same one, until another output is in use.
- **A muted workspace is silent only while it is in use.** The next workspace turns on every output that a workspace turned off, and so do displays with nothing to restore, as long as restoring is automatic. What the person muted on the Mac stays muted. The outputs are kept in `muted.json`, so this also works after a restart. The speaker in the list shows what the Mac does now for the workspace in use, and pressing it changes both. For any other it shows and changes only the choice, also when it has the same displays. The speakers of many monitors can't be muted by the Mac, which the app says when it is tried.
- **The look of a desk belongs to the screen, not to the workspace.** The interface keeps it next to its own settings, so it is neither in `layouts.json` nor in a shared image. Without one, every workspace gets a look that the others don't have yet.
- **Undo can't bring back every wallpaper** ([why](decisions/0018-a-wallpaper-is-a-path.md)). A moving one has no file to go back to. The details of the workspace say so before the first change.
- **Windows stay on their display when it moves.** macOS leaves some behind, cut off at the edge. After an arrangement Lapstead puts pinned windows in their saved positions and keeps the others where they were on their display, and looks again for two seconds because apps react late.
- **An update is only installed when macOS takes it for the same app** ([why](decisions/0016-an-update-is-the-same-app.md)). The app looks for one when asked, or once a day after the person turned that on, and tells about each version once.

## Windows

There is a first version for Windows 10 (1809 or later) and 11, which is not released yet. `crates/windows` does there what `crates/mac` does on a Mac, and [decision 20](decisions/0020-windows-in-the-words-of-the-rules.md) says how it fits Windows to the rules. A few things are different by design:

- **No access is asked for.** Windows lets every app move the windows of others, so the first start and the settings leave that out.
- **What the system reports comes to a window nobody sees,** on a thread of its own (`listener.rs`): displays, sleep, the lock screen, windows that open or come to the front, and a second start of the app, which only shows the first one. Only sound outputs report on their own.
- **The window has the title bar of Windows.** The corner where macOS has its window buttons is free then.
- **A shortcut goes by the letter it types,** not by the place of the key, because that is how Windows names keys.
- **The sound output is chosen in a way that is not official** (`sound.rs`), because Windows has no other for all apps. If a later version drops it, the app says that the output couldn't be changed. Calls keep their own device. Every output can be muted, also the speakers of a monitor.
- **How a wallpaper covers a display counts for all displays,** so choosing one lets the others fill theirs, too. Undo brings back both.
- **Some things don't work there yet.** `Desktop::abilities` says which, and the screen leaves them out. The next four points say why.
- **There is no scene yet when displays are connected.** Windows go to their places at once, and the settings leave that choice out.
- **Windows on the desktop are only moved by the app itself.** Nothing hears yet which one the mouse drags, so the settings leave out the magnet, throwing and shaking.
- **There are no small displays while a shortcut is held.** Windows tells when the keys of a shortcut go down, but not when they are up again. The settings leave that shortcut out.
- **A picture has no QR code, and there are no links to a desk.** An app from an installer has no ID there, only the path of its program, which can have the name of a person in it and means nothing on another computer. Desks of others can't be added for the same reason, and the installer registers no `lapstead://` addresses.
- **Layouts and settings are in `%LOCALAPPDATA%`,** in a folder with the identifier of the app.

## Another system

1. A crate next to `crates/mac` and `crates/windows` that implements `Desktop` for windows, displays, the sound output, wallpapers, the shortcuts and windows that the mouse drags, and `Platform` for everything else the app asks of its system. The compiler lists what is missing. What a system can't do, it says in `Desktop::abilities`.
2. Its part of `src-tauri/src/system.rs`: its name, the place for its files, and the icon next to the clock.
3. Its own settings, as in `src-tauri/tauri.windows.conf.json`.
4. Its name in `System` in `ui/bridge/desk.ts`, its keys in `ui/app/shortcut.ts`, and a file like `ui/app/strings/windows.ts` with the texts that name macOS.

## Words

The interface and the code use the same words, with the exceptions below. [docs/languages.md](languages.md) has the words of the other languages, and how to add one.

| English        | Korean        | Meaning                                                | In code      |
| -------------- | ------------- | ------------------------------------------------------ | ------------ |
| Workspace      | 작업 공간     | Saved window positions for one display configuration   | `Layout`     |
| Default        | 기본          | The workspace for the laptop with no other display     | `is_default` |
| Save position  | 위치 저장     | Keep a window's place in the workspace                 | `pin`        |
| Restore        | 복원          | Move windows to their saved positions                  | `restore`    |
| Display        | 디스플레이    | A connected screen                                     | `monitor`    |
| Saved position | 저장된 위치   | Where such a window belongs                            | `home`       |
| Connected      | 연결됨        | All displays of the workspace are there, and no others | `connected`  |
| Sound output   | 소리 출력     | Where the computer plays sound in a workspace          | `sound`      |
| Mute           | 음소거        | No sound comes out in a workspace                      | `muted`      |
| Wall and desk  | 책상 모습     | The wall and the table a workspace is shown with       | `Room`       |
| Wallpaper      | 배경화면      | The picture on the desktop of a display                | `wallpapers` |
| Arrange        | 정렬          | Say where displays stand next to each other            | `arrange`    |
| Image to share | 공유용 이미지 | A picture of a workspace that others can add as theirs | `Desk`       |
| Preview        | 미리보기      | The drawing of the displays                            | `map`        |

A workspace added with the plus button starts without displays. The person adds the ones connected now, or a set saved in another workspace, and can change them later. Saved positions then stay on displays that remain, and the others move to the new ones.

A `Tile` in `ui/app/tiles.ts` is a preset part of a display, such as the left half.
