# 26. The small displays are a panel

## Situation

While a shortcut is held, all displays should show in small, in the middle of the one with the mouse, and a window dragged there should move for real. That is of use only from within another app. So the keyboard has to stay with that app, the small displays have to show above it, also when it is in full screen, and they have to be there at once.

On macOS a click on a normal window brings its app to the front, and the windows of an app with a Dock icon stay behind another one in full screen. Only a panel that activates nothing is different, and Tauri makes no panels.

## Decision

- They are a second window with the same interface, `index.html?peek`, which draws the displays with the parts of the main screen. Its content is moved into an `NSPanel` (`crates/mac/src/above.rs`). `Platform` only has `show_above` and `hide_above`, so another system may do it with a flag on the window.
- That window is loaded once the shortcut is set, not on the first press, and stays loaded. Showing it is then only a matter of putting it in front.
- The system reports when the keys are let go. The rules pass that on, and nothing watches the keyboard, which would need another permission.
- Clicks are plain ones while the panel shows. macOS brings an app to the front when its window is clicked with exactly Control and Option held, even such a panel, and these two are a likely choice for the shortcut. So the held keys are taken off the clicks before macOS looks at them (`crates/mac/src/clicks.rs`), which the Accessibility access allows.
- The real window follows the mouse. The screen sends one position, waits for the answer, and sends the newest one next, so an app that is slow to move its window gets fewer steps, not a queue of them.
- Moving a window there saves nothing, unlike on the map of the app. There, someone sets up a workspace. Here, someone wants a window out of the way for now. All moves of one drag are one step for undo.
- Letting go of the keys during a drag drops the window where it is.

## What follows

- Whoever sets this shortcut pays for a second web view in memory, about 25 MB, also when they remove the shortcut, until the app starts again. Everyone else pays nothing.
- The panel has no title bar and never gets the keyboard, so nothing in it can be typed or reached with keys.
- The content is moved out of a window that Tauri still owns. An update of Tauri may change what that window expects, so this is to be tried after one.
- Since the keys are held during the drag, Option can't turn off snapping there as it does on the map.
