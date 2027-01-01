# 27. A new workspace takes nothing over

## Situation

With two workspaces for the same displays, the app asked which one to restore. That was fine while a second one was made on purpose. Since a desk can be added from an image or a link, looking at the desk of a friend was enough to turn restoring by itself into a question, each time the displays were connected.

## Decision

- A layout has a mark, `preferred`: it is restored without asking although others are for the same displays. At most one of them has it.
- When a layout joins one that was alone with its displays, the one that was there gets the mark. The person was used to it, and never said that this should end.
- A switch in the details of a workspace sets or removes the mark. It is there only while there is something to choose.
- `automatic` in `crates/core/src/preferred.rs` is the one place that says which layout that is. Arrivals, the shortcut, the magnet and borrowed positions all ask it.

## What follows

- People who had several workspaces before this keep being asked, until they pick one.
- The mark is left out of `layouts.json` while it is not set, and an older version ignores it, so the file keeps its version. Going back to an older version and changing a workspace there loses the mark, and the app asks again.
- "Ask" in the settings still asks each time.
