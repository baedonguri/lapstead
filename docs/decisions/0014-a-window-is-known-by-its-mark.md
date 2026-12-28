# 14. A window is known by its mark

## Situation

While Lapstead runs it follows a pinned window through every change of its title. After a restart only the title was left to go by. A browser window shows another page by then, so it became a guess, and a guess is never moved without being asked.

Titles can't close that gap. Two pages of one browser have nothing in common, the last title is out of date minutes after it was saved, and saving each one would keep a record of what someone reads. That only one window of an app is on screen proves nothing either: the others may be on another desktop.

## Decision

- `Desktop` gives each window a `WindowMark`, a name that stays the same for as long as the window exists and is never used again. On macOS it is made of the start time and process number of the app and the number the window server gave the window.
- Accessibility has no public way to ask for that number. `crates/mac` uses `_AXUIElementGetWindow`, which Rectangle and other window managers rely on too. The public list of windows has the numbers as well, but only a frame to find a window by, and maximized windows of one app all have the same.
- `Library` keeps the mark of the window each pin was last seen with. The store writes it to `windows.json`, only when it changed.

## What follows

- A window that stayed open is recognized for certain after Lapstead was updated or started again, whatever it shows.
- After a restart of the app or the Mac every window is a new one. Then the titles decide, as before.
- The file holds no titles. One that is missing or can't be read costs nothing but the recognition, so it has no version and its trouble is not reported. `layouts.json` keeps its shape.
- Apple may remove the function. It is looked up while the app runs, so windows would then have no mark, and titles decide.
