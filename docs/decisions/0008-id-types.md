# 8. Every kind of id has its own type

## Situation

A layout and a pin were both named by a `String`, a window by a `u32`, and a place in a list by a `usize`. `unpin(layout, pin)` took two strings, so swapping them compiled.

## Decision

`LayoutId`, `PinId` and `WindowId` in `crates/core/src/ids.rs` wrap these values. In the file and on the way to the screen they are the plain string or number they were.

## What follows

- Passing one for another no longer compiles.
- The saved file did not change, and the TypeScript types are generated as before.
- Display keys are still strings. They are read by people in the file and compared more than passed around, so they were left.
