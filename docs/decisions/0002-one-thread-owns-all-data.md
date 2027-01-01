# 2. One thread owns all data

## Situation

Asking an app about its windows blocks until the app answers, and a frozen app takes up to a second per question. The interface must not freeze with it. Requests from the screen, the menu bar, notifications and the system all want to read and change the same data.

## Decision

One thread, started in `src-tauri/src/worker.rs`, owns the `App` and everything in it. Everyone else sends it a message and, if they need an answer, waits for the reply without blocking. Messages are handled one at a time, in the order they came.

## What follows

- No locks, and no change ever sees half of another one.
- Accessibility elements stay on the thread that made them, which macOS wants anyway.
- A slow request delays the ones behind it. That is accepted: they would have to wait for the same frozen app.
- An error in the program would end everything at once, so the thread starts over, see [28](0028-the-app-starts-over.md).
