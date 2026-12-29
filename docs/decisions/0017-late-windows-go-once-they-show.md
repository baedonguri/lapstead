# 17. Late windows go once they show up

## Situation

A restore looks at the windows once. macOS lists only those on the current desktop, so one on another desktop, minimized or hidden was skipped, and so was one of an app that did not answer or refused behind the lock screen. The person found them later in the wrong place and restored a second time.

macOS has no public way to reach a window on another desktop.

## Decision

- A restore remembers the pins it found no window for, only a guess for, or could not move. It looks for them again after 5, 10 and 20 seconds, and whenever the system says that another desktop or app came to the front or the screen was unlocked.
- Only a window that was not in view before is moved, only once, and only when it is certain which one it is. One in view stays where it is even when its title fits later: the person saw it there and may have put it there.
- A window that is known to exist when the restore runs may take as long as it likes. For a pin without one, the window may be on another desktop since before Lapstead started, or not be open at all. Those are waited for only for ten minutes, or a window opened in the afternoon would be pulled away from where the person put it. After that time, a window in view that refused to move is left alone too if it is no longer where it was.
- Late windows belong to the undo step of their restore, even when something was edited since: an undo takes back what the person did last. Nobody is told about them.
- The wait ends with other displays, another restore or the undo of this one. A display that is gone for a moment only pauses it.

## What follows

- Nothing is looked at while no window is missing, so changing desktops costs nothing then. While one is, every change of app or desktop costs a look.
- macOS does not report a window that is no longer minimized. It goes to its place with the next change of app or desktop, even when the person moved it by hand in between. That happens once, and an undo takes it back. Comparing positions would not tell the two apart, because macOS moves hidden windows too when displays change.
- The same goes for a window opened in the first ten minutes for a pin that had none.
- Windows still never go from one desktop to another.
- After a restart of an app its windows are new, see [14](0014-a-window-is-known-by-its-mark.md). When the titles changed too, they are guesses and stay where they are.
