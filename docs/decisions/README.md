# Decisions

Why the code is built the way it is, one decision per file. Each says what the situation was, what was decided, and what follows from it, the price included.

A decision is never rewritten. When one no longer holds, a new record says so and the old one gets a line that points to it.

| No. | Decision                                                                           |
| --- | ---------------------------------------------------------------------------------- |
| 1   | [The rules know nothing about the system](0001-rules-know-nothing-about-system.md) |
| 2   | [One thread owns all data](0002-one-thread-owns-all-data.md)                       |
| 3   | [The screen gets the whole state, numbered](0003-whole-state-numbered.md)          |
| 4   | [An error is a code](0004-an-error-is-a-code.md)                                   |
| 5   | [Positions are shares of a display](0005-positions-are-shares.md)                  |
| 6   | [The file is written first, and converted in steps](0006-file-first-and-steps.md)  |
| 7   | [Time is a value for the rules about waiting](0007-time-is-a-value.md)             |
| 8   | [Every kind of id has its own type](0008-id-types.md)                              |
| 9   | [The app is four parts behind one door](0009-four-parts-one-door.md)               |
| 10  | [A system is one trait](0010-a-system-is-one-trait.md)                             |
| 11  | [A request is a value](0011-a-request-is-a-value.md)                               |
| 12  | [The app keeps what it acts on](0012-the-app-keeps-what-it-acts-on.md)             |
| 13  | [A part of the screen names what it uses](0013-a-part-names-what-it-uses.md)       |
| 14  | [A window is known by its mark](0014-a-window-is-known-by-its-mark.md)             |
| 15  | [The rules hold the shortcut](0015-the-rules-hold-the-shortcut.md)                 |
| 16  | [An update is the same app to macOS](0016-an-update-is-the-same-app.md)            |
| 17  | [Late windows go once they show up](0017-late-windows-go-once-they-show.md)        |
| 18  | [A wallpaper is a path](0018-a-wallpaper-is-a-path.md)                             |
| 19  | [A scene covers the move](0019-a-scene-covers-the-move.md)                         |
| 20  | [Windows in the words of the rules](0020-windows-in-the-words-of-the-rules.md)     |
| 21  | [A fit is asked for](0021-a-fit-is-asked-for.md)                                   |
| 22  | [Unfolded windows are the real ones](0022-unfolded-windows-are-real.md)            |
| 23  | [The window server tells of a drag](0023-the-window-server-tells-of-a-drag.md)     |
| 24  | [A desk travels in its link](0024-a-desk-travels-in-its-link.md)                   |
| 25  | [A link only shows a desk](0025-a-link-only-shows-a-desk.md)                       |
| 26  | [The small displays are a panel](0026-the-small-displays-are-a-panel.md)           |
| 27  | [A new workspace takes nothing over](0027-a-new-workspace-takes-nothing-over.md)   |
| 28  | [The app starts over after an error](0028-the-app-starts-over.md)                  |
| 29  | [Settings that can't be read move nothing](0029-unread-settings-move-nothing.md)   |
| 30  | [What goes on with the displays is one value](0030-what-goes-on-here-is-one.md)    |
| 31  | [Changing the workspace is a restore](0031-switching-is-a-restore.md)              |
| 32  | [Full screen is how a window stands](0032-full-screen-is-how-a-window-stands.md)   |

To add one, copy the three headings of any record and take the next number.
