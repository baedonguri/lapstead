# 28. The app starts over after an error

## Situation

One thread owns all data ([2](0002-one-thread-owns-all-data.md)). An error in the program ended it. The window and the icon in the menu bar stayed, so everything looked fine, but nothing was restored any more until someone restarted the app.

## Decision

- The thread catches the error, throws away the `App` with everything in it, and makes a new one from the saved files, as at a start.
- Only what the new one can't find out by itself is kept: the messages that wait, the words for notifications, whether changes are watched, and the number of the last state.
- After more than three errors within a minute it stops for good, and a notification says so. An error at the start would otherwise repeat forever.

## What follows

- The request that met the error fails, and so does undo of anything before it. Those after it work.
- What was noticed while running is forgotten, such as a layout fitted to unknown displays that was not saved yet.
- It needs a build that unwinds, which is the default of Rust. `panic = "abort"` would end the whole app instead.
