# 4. An error is a code

## Situation

The app speaks nine languages, and the words are in the interface. Rust decides what went wrong. An error written as an English sentence in Rust could not be translated, and nothing could tell which ones exist.

## Decision

`Error` in `crates/core` is an enum. On the way to the screen a variant is `{ code, detail }`, and the screen has a sentence for every code in every language. What the system itself said, such as "disk full", travels as the detail.

## What follows

- A new error without its sentence in some language is a type error in TypeScript, found by `npm run build`.
- Tests compare errors as values, not as text.
- All errors share one enum, from an empty name to a full disk. It stays one as long as the screen treats them alike.
