# 15. The rules hold the shortcut

## Situation

A keyboard shortcut restores the windows from any app. The system can refuse it, because another app has it. [Decision 10](0010-a-system-is-one-trait.md) puts everything but windows and displays into `Platform`, which `src-tauri` calls and the rules never see. There the shortcut would be registered after the settings were saved, and a refusal would leave one saved that does nothing.

## Decision

`Desktop` has a method for it, `listen_for`, so `App` registers a shortcut before it saves it. If either fails, the one before stays, saved and registered. The press comes back as a `Signal` like everything else the system reports, and `Automation` decides what it does.

`crates/mac` registers it with the crate `global-hotkey` of the Tauri project, which calls the macOS function for this. That function reports nothing but these keys, so it needs no permission to watch the keyboard. Calling it ourselves would save a dependency, but add unsafe code and a table of key codes.

## What follows

- Saved and working are the same thing, and tests cover it with a desktop in memory.
- `Desktop` is more than windows and displays: it is what the rules themselves need from the system.
- Another app can take the shortcut while this one isn't running. `AppState::shortcut_refused` says so in the settings.
