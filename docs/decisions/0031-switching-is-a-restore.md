# 31. Changing the workspace is a restore

## Situation

Someone with several workspaces for the same displays, such as one for writing and one for meetings, wants to change between them many times a day. Opening the app or its menu for that takes too long, and the windows of the other workspace are in the way afterwards.

## Decision

- It works like ⌘Tab: hold the modifier keys, press the other key for the next one, let go to take it. Nobody has to learn a key for each workspace, and nothing has to be confirmed.
- The rules hold what there is to pick from and what is picked (`crates/core/src/switching.rs`), and the state names both. The pictures come from the same window as the small displays ([why that is a panel](0026-the-small-displays-are-a-panel.md)), so a second shortcut costs no more memory.
- macOS reports when the other key is up, but not the modifier keys, unless the app may watch the whole keyboard. It does answer which ones are down, without any permission. So while the pictures show, and only then, the app asks fifty times a second.
- Esc ends it without a change, as with ⌘Tab. It belongs to this app only while the modifier keys are held, so no other app loses it. With ⌥ and ⌘ in the shortcut there is no Esc, because macOS keeps those keys with Esc for quitting apps. Then the way out is to go on to the workspace in use, and the line under the pictures doesn't name Esc.
- Letting go is a restore like any other, with one undo step. There is no scene and no notification, because the person is looking.
- The apps that are not part of the new workspace are hidden, as with ⌘H. Closing them would lose work, and putting their windows aside would mix up places that belong to another workspace.
- An app without a saved window anywhere is hidden on the way out as well. The app remembers with which workspace it was in view, and shows it there again. Otherwise it would seem to have quit. When no workspace was in use yet, such an app stays in view.
- Hidden apps that are part of it are shown. Their windows come back a moment later and go to their places the way [late windows](0017-late-windows-go-once-they-show.md) do, so nothing waits for them. Only here those come to the front as well, because macOS shows a hidden app behind the others.
- Nothing else hides apps. A restore that nobody asked for must not make windows disappear.

## What follows

- Hiding is for a whole app. One with a window in both workspaces keeps all its windows in view.
- The app remembers which apps it has hidden only while it runs. After that they come back with a click in the Dock, or with the shortcut.
- On Windows there is none of this, as long as the app can't tell when keys are up.
