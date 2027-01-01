# 21. A fit is asked for

## Situation

Displays of the same models borrow the positions of a saved workspace. In a hotel or a meeting room the display is another model, and mostly there are fewer than at the desk. Nothing happened there but an offer to save the windows, after the person had arranged all of them by hand.

Positions are shares of a display ([5](0005-positions-are-shares.md)), so they can go on any other. Which workspace is meant, and which display stands for which, is a guess.

## Decision

- The app offers one saved workspace by name, and moves nothing before the answer. This holds also when restoring is automatic, and for the shortcut the first time.
- It is the one with the most displays of the same models as here, then with about as many displays, then with the most windows to place, then the first in the list. One without a running app is not offered.
- The very same displays go together first, then the same models, then the others from the left. Two displays never become one, because their windows would lie on top of each other. With too few displays, those with the most windows get a place, and the display of the laptop takes one of the others if it has no windows of its own. Windows of the rest stay where they are.
- Only the positions are taken over. The sound output, the mute and the wallpapers belong to the other place, and nothing there says that they are wanted here.
- After a yes the unsaved workspace for these displays has the positions, like one that borrowed them. That ends when the displays change or the move is undone. It is not saved, or every meeting room would stay in the list.
- The offer replaces the one to save the windows. An offer without a yes is not repeated for the same displays until the app restarts. The button in the window stays, and so does the shortcut.

## What follows

- `App::is_unknown` still says whether to ask at all, and `App::fitting` what to offer.
- Before a yes the workspace for these displays is empty, so someone who sets up a new desk saves the windows as they are, as before.
- Someone who ignores the offer and arranges the windows by hand is not asked to save them. The button for that is the next step in the window.
- Nothing is adapted but the size: a left third of a very wide display is a narrow window on a small one, and apps with a minimum size may overlap there.
