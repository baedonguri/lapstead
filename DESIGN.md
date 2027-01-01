---
version: alpha
name: Lapstead
description: The displays on your desk, and the windows on them, to put in place by hand.
colors:
  side: "#F3F2F0"
  side-dark: "#131211"
  ink: "#1C1A18"
  ink-dark: "#F3F0EC"
  bezel: "#1D1D20"
  wood-wall: "#EED9C5"
  wood-table: "#B47A4B"
  wood-ink: "#2D1D12"
  white-wall: "#DBE4E6"
  white-table: "#E9E6DF"
  white-ink: "#16252B"
  red-wall: "#5A2F2B"
  red-table: "#2A1717"
  red-ink: "#F6EBE4"
  green-wall: "#E4E8D6"
  green-table: "#D9B98C"
  green-ink: "#1F2A1C"
rounded:
  window: 5px
  card: 9px
  panel: 14px
spacing:
  list: 216px
  header: 60px
  panel: 288px
---

# Design

What the app does on screen is in the [screen rules](docs/screen-rules.md). This page is about how it looks. The values stand at the top of `ui/design/design.css`. Change them there, and here when one of these changes.

## Overview

The picture is the place where things are done. People see their own desk and touch the windows and displays on it. A workspace is a place, not an entry in a list, so each one has its own wall and table.

## Colors

- There are four rooms: wood, white, red and green. A new workspace starts with the one the fewest others have, and the laptop on its own has the green one. People can pick another in the dialog of a workspace.
- Whatever can be pressed has the ink of its room. There is no accent color next to it.
- Green says "connected" and orange says "moved". Both stand next to words and mean nothing else.
- The list on the left has no color of its own, so the rooms in it stay apart. Its pictures keep their daylight in dark mode, for the same reason.
- A window without a saved position has a color between the wall and the card of its room. It is never see-through.
- Words on a wallpaper of the person bring their own dark ground, because the picture can be of any color.
- The red room is dark by day. Words on it are light, and the windows in it are as light as everywhere.

## Typography

The font of the system, and nothing else. The name of the workspace is the only large text.

## Layout

The workspaces are on the left and the open one fills the rest. All displays stand on one table line, however high they are in the system: necks and risers are as long as they have to be. The list of windows lies beside the displays and never over them.

## Elevation and depth

Only things that lie or stand somewhere have a shadow: displays, windows, and most of all the window in your hand. Cards and lists have none.

## Shapes

Windows have tight corners, displays a little more, panels the most. No dashed lines. A place where a window belongs is a clear sheet with a white edge.

## Motion

Things settle softly where they are put, and follow the pointer without a delay. Another workspace is another place, so its displays come up there and don't fly over from the last one. When a list opens or closes next to them, the displays and the table glide to their new size. Nothing moves for people who ask for less motion. What moves is an element and not a `::before`, which stays where it starts in the WebKit of macOS.

## Do's and don'ts

- Draw with the parts of the app. No decoration, no gradient on words.
- Icons are from Phosphor, or the real icons of apps.
- Look at a change in all four rooms, by day and by night, in the smallest window, and in German, which has the longest words.
