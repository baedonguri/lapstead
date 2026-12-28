# 3. The screen gets the whole state, numbered

## Situation

The screen shows layouts, windows and where they are. Windows also move on their own, so updates arrive without being asked for, and such an update can cross the answer to a request on its way.

## Decision

Rust is the only place where the state is kept. Every answer and every update carries all of it as one `AppState` with a `revision` that goes up when something changed. The screen keeps the one with the highest number and never changes a copy of its own.

## What follows

- The screen cannot get out of step: there is nothing it could forget to update.
- The same value drives the real app and the sample data in a browser, so the interface is developed without a Mac.
- Sending everything costs more than sending a difference. Next to asking apps about their windows, which is over 99% of a look at the desktop ([performance](../performance.md)), it does not count.
