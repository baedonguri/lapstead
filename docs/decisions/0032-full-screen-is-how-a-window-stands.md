# 32. Full screen is how a window stands

## Situation

Someone who keeps an app in full screen on one display loses that when the display goes, and a restore left such windows alone. On macOS nothing can move a window in full screen. It can only leave it, move, and go back, and macOS then takes the display the window is on. Each of these shows an animation.

## Decision

- A pin says whether its window is in full screen, next to its position. The position stays as it was, so the window has a place to go when it no longer is. In a file without the field no window is, so older files need no step.
- A look at the desktop finds windows in full screen too and marks them. The rules that only move windows, such as those after sleep or while dragging, pass over them as before.
- One step brings a window to full screen on a display: leave it if needed, move, enter (`Sight::enter_full_screen`). Restoring, undo and late windows all use it, and an undo knows how each window stood before.
- The system tells only that a window is on its way, and puts it back when it is moved too early. So the Mac part waits until its frame rests.
- A window that goes to full screen comes to the front. Afterwards the one the person works in comes forward again.
- A restore that nobody asked for never takes a window out of full screen: it may show a film or a talk. The window counts as out of reach, and goes to its place once it is out of it, like other [late windows](0017-late-windows-go-once-they-show.md). One that somebody asked for does.

## What follows

- A restore takes about a second longer for each window that goes to full screen. The others move first.
- Two windows that share a display in Split View each count as full screen. They are saved that way and come back one by one, not next to each other.
- On Windows there is none of this: every app there fills the display in its own way.
