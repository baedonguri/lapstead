# 12. The app keeps what it acts on

## Situation

Two settings decide what the app does by itself: whether a workspace is restored when its displays get connected, and whether windows of apps that start later are put in place. Both were kept by the screen, in the storage of its web view, and sent to Rust each time the screen loaded. Rust knew nothing until then. Started at login it waited for the screen before it did anything, and no test could say what the app does with a saved choice.

## Decision

`Settings` is a type of the core, part of the state the screen gets, and changed by a request like everything else. The `Library` keeps it through the `SettingsStore` trait, and `crates/store` writes it to `settings.json` next to `layouts.json`. `Automation` reads the choices from the app when it needs them and holds no copy.

Settings that only change how the screen looks (language, light or dark, snapping) stay with the screen.

A screen that still finds choices in its own storage hands them over once with the request `AdoptSettings`, which does nothing when something was chosen since, and removes them. It sends the sentences for notifications only after that, so the app never acts on a default the person had changed.

## What follows

- The choices count from the first moment, and the rules about them are tested without a screen.
- The words of notifications still come from the screen, in its language. Started at login, the app therefore still waits for the screen before it acts. Ending that wait needs the sentences in Rust.
- No longer so, see [29](0029-unread-settings-move-nothing.md): a settings file that can't be read counts as nothing chosen, unlike `layouts.json`, where nothing is overwritten until it can be read again. Two choices are cheap to make again; saved positions are not.
- `AdoptSettings` has to stay for as long as there are people with a version that kept the choices in the screen.
