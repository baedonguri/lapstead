# 9. The app is four parts behind one door

## Situation

`App` had grown to one struct with twenty fields: what is saved, what is on screen, what can be undone, and what was noticed since the start. Every method could touch all of them, so no rule about one of them could be relied on without reading everything.

## Decision

`App` stays the only thing the outside calls, with the methods it had. Inside it owns four parts, each with one job and its fields private:

| Part      | Job                                                              | Its rule                                                 |
| --------- | ---------------------------------------------------------------- | -------------------------------------------------------- |
| `Sight`   | The last look at the desktop, and the only way to move something | Knows which window a pin stands for                      |
| `Library` | The saved layouts                                                | Memory changes only after the store accepted the change  |
| `History` | What can be taken back                                           | Every step has a number of its own; old steps are let go |
| `Session` | What was noticed while running                                   | Nothing in it is saved                                   |

A request that needs several of them, such as restoring, is a method of `App` in a file for its topic (`pinning.rs`, `restoring.rs`, `arrival.rs`).

## What follows

- Each rule can be read and tested in one small file.
- Callers and tests did not change.
- `App` still passes many calls on. That is its job: it is where a look at the desktop, a save and an undo step become one change.
