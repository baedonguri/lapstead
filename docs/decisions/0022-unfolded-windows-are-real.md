# 22. Unfolded windows are the real ones

## Situation

On the road there is only the laptop, and the windows of two displays lie in a pile on it. People know where things are on their display at work, and that knowledge is worth nothing there.

A small picture of the whole display would keep everything readable in its place, but a picture of other apps needs the permission to record the screen, and nobody can type into it. macOS has no way to scale the windows of other apps.

## Decision

- One shortcut moves the real windows of one external display to the same shares of the display of the laptop. Pressing it again goes on to the next display, and in the end back to how it was. So one key is enough, and nothing has to be shown about it.
- It is the workspace with external displays that was in use last since the app started, or else the first in the list with an open window. Only windows that are certain move.
- The windows come to the front, or they would lie behind others of the pile. In the end the window the person worked in is in front again. The order of the others is not remembered.
- All of it is one step for the undo, and the last press takes that step away again. When something was changed in between, the last press is a step of its own.
- It works only with the display of the laptop and no other. On any other display a workspace can be restored or fitted.

## What follows

- Text keeps its size, and windows only get narrower. Apps with a minimum size are pushed onto the display and may cover others there.
- Nothing saved changes, so connecting the display restores the workspace as always.
- `Desktop` can tell which window is in front and bring some there, which every system has to offer.
