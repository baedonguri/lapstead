# 23. The window server tells of a drag

## Situation

A window that is dragged close to its saved position should go there. For that the app has to know which window of which app the mouse is moving, and when it lets go.

macOS has no message for it. Accessibility can report every move of a window, but each app has to be asked for that one by one, as it starts, and one that hangs holds up the others. The reports also come for windows that apps move by themselves.

## Decision

- macOS tells the app what the mouse does, without any permission. When a drag begins, the window under the mouse is remembered. While the button is down, the window server is asked where that window is, which needs no answer from its app. It is being dragged once it moves without changing its size.
- A mouse with its button down often drags something else, such as a selection of text. Once it went 100 points in at least 0.3 seconds and the window is still where it was, nothing is asked until the next press.
- macOS does not report the drop behind the lock screen. A drag ends without moving anything when the screen is locked, the displays sleep, the setting is turned off, or the button goes down again.
- The system reports only that, as `Signal::Dragged` and `Signal::Dropped` with the mark of the window ([14](0014-a-window-is-known-by-its-mark.md)) and its frame. Which place lights up, what counts as close and what happens after the drop is decided in `crates/core/src/drag.rs`, with a test for every rule.
- The window moves only after the drop and in one go. Pulling at it during the drag would fight with macOS, which puts it under the mouse again.
- The place lights up when the drag begins, and stronger while a drop would put the window there. So nothing happens that wasn't visible before.
- A window that starts in its place has to leave it before it is put there again. Otherwise it could never be moved a little.

## What follows

- Nothing runs while no button is down, and nothing at all while the setting is off.
- The windows are looked at once when a drag begins, because the last look may be hours old. An app that hangs can delay the light by a second, but never the drag.
- A tab that is pulled out of a browser becomes a window during the drag. It is not noticed until the next drag.
- Windows of Lapstead itself are not reported.
