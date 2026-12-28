# 1. The rules know nothing about the system

## Situation

Moving windows needs macOS: Accessibility, AppKit, a main thread. Code that calls these can only be tested on a Mac, by hand, with real windows. Most of what can go wrong is not there, though. It is in the rules: which window a saved position stands for, what one undo takes back, what happens when a display is unplugged halfway.

## Decision

`crates/core` holds every rule and depends on nothing but `serde` and `uuid`. The outside comes in through two traits it defines itself: `Desktop` (displays, windows, moving them) and `LayoutStore` (load and save). `crates/mac` and `crates/store` implement them. The compiler keeps it that way: `core` has no dependency it could reach the system through, and it forbids `unsafe`.

## What follows

- Every rule is tested against a desktop that exists only in memory, on Linux and Windows too, in milliseconds.
- A version for another system is a new crate that implements `Desktop`. The rules are not touched.
- The price is a narrow door. `Desktop` speaks of window numbers and rectangles, so anything only macOS has, such as accessibility elements, must stay behind it.
