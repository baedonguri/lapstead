# 25. A link only shows a desk

## Situation

A desk already travels in a link ([24](0024-a-desk-travels-in-its-link.md)). Whoever clicks one should see the desk, also on a phone or without the app, and get it into the app without copying anything.

An app that takes addresses of its own can be opened by any website, with whatever that website writes into the address.

## Decision

- The website shows the desk of the link in 3D in place of its own. Everything happens in the browser: the part after `#` is not sent to the server, and there is nothing to keep.
- Its button opens `lapstead://open#desk=…`, which carries the same letters. The app hands the address to `Desk::read` like a pasted link or a QR code, so there is one place that decides what a desk is.
- An address can do one thing: show the dialog with the desk. No other command will ever go into one. Saving takes a click in the app.
- An address that starts the app comes before there is a screen. So the app keeps the newest one until the screen takes it (`src-tauri/src/opened.rs`).
- A desk that arrives while another dialog is open is shown once that one closes, so nothing the person was doing is lost.
- On anything but a Mac the website offers to send the link on instead of opening the app.

## What follows

- The bytes are read twice, in Rust and in JavaScript. Both have to agree on every line of `crates/core/tests/desk_links.txt`, and the website reads the names from the same `known_apps.txt`.
- Any website can bring Lapstead to the front with a desk nobody asked for. Browsers ask before they do that, and closing the dialog is all it takes.
- A new shape of the link has to be on the website before an app that writes it is released.
- A browser can't tell whether the app is installed. With an older version the button does nothing, so the page says which one it needs.
