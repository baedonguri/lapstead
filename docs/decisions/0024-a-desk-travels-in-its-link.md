# 24. A desk travels in its link

## Situation

Someone who sees the picture of a desk may want the same one. For that the picture has to carry the positions. Social networks throw away what is written into the file beside the picture itself, and they make it smaller. Lapstead has no server that could keep a desk, and should not need one.

Whoever sends a desk may be a stranger, so nothing in it can be trusted.

## Decision

- A desk is a link to the website, with everything it says after the `#`, which browsers don't send anywhere. The picture carries this link as a QR code, so a phone can open it, too.
- The link says where the displays stand, which of them is a laptop, and which app has a window where. Titles, and the names of displays and workspaces, have no place in it. Neither has an app that goes by the path of its file, which can have a person's name in it.
- `Desk` in `crates/core/src/desk_code.rs` writes and reads it as a few bytes, because every byte makes the parts of the QR code smaller. Apps many people have are a number in `known_apps.txt` instead of their id. A window takes five bytes, its edges in 240ths of the display.
- Reading checks every number and every count, and refuses a link that has anything left over. The rest of the app only ever gets a `Desk` that passed.
- A desk from somebody else is shown before anything happens. Nothing is saved without the button, and adding it moves no window and starts no app.
- It is fitted to the connected displays like a saved workspace is to unknown ones, see [21](0021-a-fit-is-asked-for.md). When one side has only a laptop, the display with the most windows counts.
- The screen reads the QR code, with the image decoder of the web view, which runs in a sandbox, and a small package. macOS could do that as well, but then every system would need its own way.

## What follows

- Old links have to open for good. A new shape needs a new version number, and `crates/core/tests/desk_links.txt` keeps links of every version. A line in `known_apps.txt` never changes its place.
- An older app can't read a desk with an app that was added to that file later. It says that it needs an update.
- Positions are rounded, by 8 points at most on a display that is 3840 wide.
- A picture made smaller than about 800 pixels can't be read any more. Neither can one that was cropped. The original always can.
- A workspace with very many windows of unusual apps has a link, but no code in its picture.
