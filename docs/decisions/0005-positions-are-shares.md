# 5. Positions are shares of a display

## Situation

A saved position should still be right when the resolution of the display changed, the Dock moved, or the menu bar is hidden. In points it would not be.

## Decision

A `Pin` names its display by a key and holds its rectangle as shares of that display's usable area, each between 0 and 1. Points exist only for the moment a window is looked at or moved.

## What follows

- "The left half" stays the left half on any resolution.
- A layout can be shown and edited while its displays are not connected.
- Apps may refuse a size, so what is saved is where a window really ended up, turned back into shares.
