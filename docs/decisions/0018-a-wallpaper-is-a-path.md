# 18. A wallpaper is a path

## Situation

A workspace can have a picture for each display. The public way to change a wallpaper on macOS, `NSWorkspace`, takes the path of a file, one display at a time, and only for the desktop in view. macOS keeps showing the file at that path, so the file has to stay.

The same interface tells which file is in use, but only for plain pictures. On macOS 27 a moving wallpaper is reported as `DefaultDesktop.heic`, a file it has nothing to do with. Putting that "back" would replace the wallpaper with another one.

## Decision

- `layouts.json` holds the path the person chose, not a copy of the picture. A copy in `~/.config/lapstead` would double large files, and the desktop would lose its picture when the person deletes that folder to uninstall the app.
- `Desktop::wallpaper` answers with nothing when the system names no file that brings the wallpaper back. Otherwise it adds how the picture covers the display, in words of its own that the rules only hand back. Without an answer the rules can't offer to undo that change, and the interface says so before it is made.
- The app offers only pictures some workspace already uses, and the file dialog for others. It doesn't list the pictures that come with macOS: on version 27 most are no picture files any more.

## What follows

- A picture that was moved or deleted can't be shown. A restore changes everything else and says that a wallpaper stayed as it was.
- Other desktops keep their wallpaper until the workspace is restored there.
- The paths of a person's pictures are in `layouts.json`, on their Mac only.
- After a moving wallpaper was replaced, only System Settings brings it back.
