# 32. Full screen is how a window stands

## Situation

Someone who keeps an app in full screen on one display loses that when the display goes, and a restore left such windows alone. On macOS nothing can move a window in full screen. It can only leave it, move, and go back, and macOS then takes the display the window is on. Each of these shows an animation.

## Decision

- A pin says whether its window is in full screen, next to its position. The position stays as it was, so the window has a place to go when it no longer is. In a file without the field no window is, so older files need no step.
- A look at the desktop finds windows in full screen too and marks them. The rules that only move windows, such as those after sleep or while dragging, pass over them as before.
- One step brings a window to full screen on a display: leave it if needed, move, enter (`Sight::enter_full_screen`). Restoring, undo and late windows all use it, and an undo knows how each window stood before.
- The system tells only that a window is on its way, and puts it back when it is moved too early. So the Mac part waits until its frame rests. One that never does, or an app that doesn't answer, counts as refused, and the window goes back to how it was.
- Such a window has a Space of its own, and macOS leaves it out of an app's windows while that Space doesn't show. A window seen before still answers, so the Mac part adds it to a look at the desktop, and it counts as in its place and can be undone.
- A window that goes to full screen comes to the front. So the first one that changes makes the app remember what the person works in, and that comes forward again after the last one. This is the window of Lapstead itself when they restore from there.
- macOS slides over to the Space of such a window and can end there although another app has come to the front on the way. So the Mac part looks whether the window that came forward stays in view, and asks again if not. It stops when the person goes to another app.
- A restore that nobody asked for never takes a window out of full screen: it may show a film or a talk. The window counts as out of reach, and goes to its place once it is out of it, like other [late windows](0017-late-windows-go-once-they-show.md). One that somebody asked for does.
- Changing the workspace hides no app that has a window in full screen, because hiding always takes the whole app.

## What follows

- A restore takes about a second longer for each window that goes to full screen, and once 0.7 to 3 seconds more until the window in front stays there. The others move first.
- Two windows that share a display in Split View each count as full screen. They are saved that way and come back one by one, not next to each other.
- On Windows there is none of this: every app there fills the display in its own way.
- After a start of Lapstead, a window in full screen counts as not visible until its Space has shown once.
- Two windows of one app in full screen on the same display look like tabs of one window. Only one of them can be reached, the one that shows if there is one.
