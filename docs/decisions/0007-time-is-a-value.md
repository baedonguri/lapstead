# 7. Time is a value for the rules about waiting

## Situation

Much of what the app does unasked depends on time: displays get three seconds to settle, the windows of a starting app are looked for six times in twenty seconds, unknown displays are offered as a layout only after the windows were left alone. These rules lived in the loop of the worker thread, between a channel and the clock. They ran on a Mac only and had no tests.

## Decision

`Automation` in the core holds these rules. It owns no thread and reads no clock. Whoever runs it passes in an `Event` and the time, gets back a `Reaction` (what to tell the person, and whether to look again), and asks `next` how long to wait. The worker thread does only that. What a notification says is decided outside, since the words belong to the interface.

## What follows

- The tests in `crates/core/tests/automation.rs` let twenty seconds pass by adding to a value.
- Another system gets the same behavior by sending the same events.
- The price is one more indirection: to see why a notification appeared, read `Automation::on`, then the loop that carries out its effects.
