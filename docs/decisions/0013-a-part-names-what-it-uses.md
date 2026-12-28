# 13. A part of the screen names what it uses

## Situation

`useScreen` was one function of 180 lines that returned about 60 values and functions: the data, what is picked, dragging, saving positions, the dialogs. Every part of the window got all of it as `screen`. Nothing said which part uses what, so a change to dragging meant reading the list of workspaces too. It was the shape `App` in the core had before it was split.

## Decision

What the parts share is made of five pieces, each a hook in a file of its own with a type of the same name:

| Piece        | Holds                                                        |
| ------------ | ------------------------------------------------------------ |
| `Basics`     | The data, the words, the way to ask for a change, undo       |
| `Shown`      | Which workspace is open, what is picked, where the map is    |
| `Pins`       | Saving the position of a window, letting go of it            |
| `Placing`    | Dragging, the arrow keys, dividing a display                 |
| `Workspaces` | Opening one, its displays and their arrangement, its dialogs |

`useScreen` only puts them together, in the order they build on each other. A part still gets one `screen`, and the type of that prop names the pieces it uses: `screen: Basics & Shown` for the settings, all five for the map of windows. TypeScript then refuses anything else.

## What follows

- The type of a part says what it depends on, and a piece can be read without the others.
- Nothing changed where parts are used: `App.tsx` passes the same `screen` to all of them.
- The object is still one flat list of names, so two pieces must not use the same name. `Screen`, the type of all five together, would silently take the later one.
- A part that needs one function of a piece gets the whole piece. Narrower would mean a list of names per part, which is the hand-copied kind of list the other decisions removed.
