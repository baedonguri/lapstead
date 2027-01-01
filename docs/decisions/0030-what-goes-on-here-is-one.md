# 30. What goes on with the displays is one value

## Situation

While the app runs, it remembers much about the connected displays: the workspace in use, the one fitted to them, the display the laptop stands in for, windows that may still show up, and a sound output that was missing. Each was a field of its own, and every place where displays change cleared them by hand. A new feature had to find all those places, and an undo or a wake-up that missed one left something behind. Late windows, for example, were forgotten when a display took long to come back after sleep.

## Decision

- All of it is one value, `Here` in `crates/core/src/session.rs`. Other displays start with an empty one.
- Before sleep the whole value is kept with the places of the windows. When the displays from before are back, it goes on as a whole.
- An undo or a redo changes it in one place, `Here::leave`, which also covers the value kept for after sleep.

## What follows

- A new feature that depends on the connected displays adds a field to `Here`, and arrivals and sleep are taken care of. It only says in `Here::leave` what an undo means for it.
- What does not depend on them stays outside: the last workspace with external displays, the shortcuts, or which displays were already asked about.
