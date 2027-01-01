# 29. Settings that can't be read move nothing

## Situation

A settings file that could not be read counted as nothing chosen ([12](0012-the-app-keeps-what-it-acts-on.md)). Nothing chosen means that windows are restored by themselves, so someone who had turned that off got it back without a word, and the next choice wrote over the old file. Going back to an older version of the app was enough for that, when a newer one had raised the version of the file.

## Decision

- While the file can't be read, everything the app does by itself is off, and the state names the error, so the screen can say it.
- The file is read again with every request, so a repaired one counts at once.
- It stays that way until the person chooses what happens when displays change. Other settings can be changed meanwhile, and are saved together with that choice: one of them alone would end the warning and leave restoring off without a word.
- That choice copies the old file to `settings.unread.json`. Without that copy nothing is written.
- New settings are added to the file without raising its version, as long as an older app can ignore them. The shortcut that restores windows is also written the way 0.3.0 reads it.

## What follows

- A damaged file costs a few clicks and never moves a window.
- The shortcut stands in the file twice. The list of all shortcuts wins when both are there.
- The version only goes up when an older app would misread the file, and that app then keeps its hands still.
