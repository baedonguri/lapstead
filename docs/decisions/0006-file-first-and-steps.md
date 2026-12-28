# 6. The file is written first, and converted in steps

## Situation

Layouts are someone's work. A crash, a full disk or a newer version of the app must not lose them, and a file from an older version must stay readable after the format changed.

## Decision

- `Library` in the core writes through the store first and changes memory only if that worked.
- The store writes to a temporary file, syncs it and renames it over the old one.
- A file that could not be read is never written over. Until it can be read again, every change is refused.
- The file carries a `version`. `STEPS` in `crates/store` lists one conversion per older version, and loading applies the ones a file needs, in order. Before a converted file is saved for the first time, the old one is copied next to it.

## What follows

- After a failure the screen, memory and the file still say the same.
- Changing the format means adding one step and one test file. Steps that were released stay as they are.
- A newer file than the app knows is an error with its version, not a guess.
