# 11. A request is a value

## Situation

Every request of the screen was written five times: a command in `commands.rs`, its name in the list in `main.rs`, a method in `desk.ts`, the call in `tauri.ts` and the sample in `fake.ts`. Only the two ends were checked against each other by a human. Whether a request looks at the desktop again afterwards was decided by which of two helper functions its command happened to call.

## Decision

`Request` in `crates/core` is an enum with one variant per request, and `App::handle` carries one out. The request itself says whether the desktop may look different afterwards (`moves_windows`), and `handle` looks again when it does. `src-tauri` has one command, `ask`, that passes a request to the thread that owns the data.

The TypeScript type of `Request` is generated like the other shared types. The screen calls `desk.ask({ type: "restore", layout })`, and the sample data in `fake.ts` is a table with one entry per type, so a request that is missing there does not compile.

Requests about the app itself and its system (the menu words, opening at login, app icons, restart) stay commands of their own. They do not touch the data, and one of them answers with bytes instead of JSON.

## What follows

- A new request is written once in Rust and once in the sample data, and the compilers find both places.
- Requests are plain data: they can be compared, logged, and sent from a test as the JSON the screen sends.
- What a request answers with is still named twice: `Answer` in Rust and `Values` in `desk.ts`. Nothing checks those against each other.
