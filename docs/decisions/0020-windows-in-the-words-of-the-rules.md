# 20. Windows in the words of the rules

## Situation

The rules were written while there was only macOS. They know apps by a bundle ID, a running app from one that is not, and a window by its frame. Windows differs in all three. Most of its programs have no ID. Many go on without a window, next to the clock. And a maximized window is a state, not a size: it goes a few pixels beyond its display, and can't be moved before it is restored.

## Decision

`crates/windows` says what Windows has in the words the rules know. The rules and the saved files stay as they are.

- **An app is its program.** Its ID is the one of its package if it has one, and the path of the program otherwise. Some installers put every version into a folder such as `app-4.35.0`. That part of the path becomes `app-*`, and starting the app takes the newest one.
- **An app runs while it has a window.** Starting it again brings a hidden window back, so this is what the person means. It starts when its first window opens.
- **A frame that fills the usable area of a display means maximized,** in both directions. A window that was maximized is saved with that frame, and is maximized again where it goes.
- **A frame is what one can see.** Windows adds edges around a window that can be grabbed but not seen. They are left out when reading and added when moving.
- **All coordinates are physical pixels,** the unit in which Windows itself arranges displays with different scaling.

Everything is called through the crate `windows` of Microsoft, which Tauri brings along anyway. Nothing was added to the app for it.

## What follows

- A window someone dragged to exactly the usable area comes back maximized. It looks the same.
- An app that moves to another folder is another app, and its positions have to be saved again.
- A file with workspaces can't be taken from one system to the other, since the IDs differ. Displays belong to a computer anyway.
- Windows of apps that run as administrator are listed, but can't be moved.
- Without a certificate for Windows nothing tells a real update from another file. The app looks for new versions there, but leads to the download page instead of installing one.
