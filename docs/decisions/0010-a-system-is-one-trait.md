# 10. A system is one trait

## Situation

Windows and displays came through the `Desktop` trait, but notifications, opening at login, app icons and the events of the system were free functions of `crates/mac`. `src-tauri/src/system.rs` listed their names, and a second system would have had to offer the same names with the same arguments. Nothing checked that list but a failed build somewhere in `src-tauri`.

## Decision

Everything the app asks of its system is a method of `Platform` in `crates/core`. It names its `Desktop` as an associated type and makes one on the thread that will use it. What the system reports by itself comes as one `Signal` value (displays changed, an app started, a notification was pressed) through one `listen` call.

`crates/mac` has `MacPlatform`, and `system.rs` only says which platform this build is for. `Notice` is plain data in the core, so the sentences of a notification are put together without naming a system.

## What follows

- A crate for another system has one list to fulfil, and the compiler reads it out.
- `Platform` can be replaced in a test, like `Desktop`.
- The trait knows what macOS offers today. A system without one of these, such as buttons on notifications, has to decide what its method does instead; the trait does not answer that yet.
