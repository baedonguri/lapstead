# Screen rules

Someone who opens the app for the first time should be able to use it without learning words or places first.

1. **One next step, one place.** What comes next is the only solid button, at the end of the header: add displays, save windows, arrange them like in another workspace, restore. Everything else is quieter. The two things a workspace is made of, windows and displays, are two tabs next to its name.
2. **Nothing floats and nothing is docked.** No toasts, no title bar, no bars at the bottom, no hint boxes. Panels and header start at the top edge, next to the window buttons of macOS. Only Windows draws a title bar of its own above them. The header is a name, two tabs and a button, with quieter ones before it, never a sentence. A quieter one is another answer to what the button asks: next to restoring the windows that were moved stands saving them where they are. What is seldom needed stays out of the header. Below it there is only the map, which never jumps.
3. **What you see needs no message.** Results that the screen shows get none. Others take the line right under the map for a few seconds. That line otherwise tells how to use the map or what the screen can't show, and is empty most of the time. Undo always waits next to the window buttons.
4. **Changes are saved as you make them.** No Save and Cancel for something done on the map. The dialog for a workspace's name is the only form. Only deleting a workspace asks first.
5. **One list, one switch.** Saved windows are on top, display by display, each with where it goes in words. The others are below them. The switch moves a window from one group to the other in plain sight, and nothing else changes places.
6. **Details are a screen of their own.** The right panel has two tabs, like the header: the windows, and what is set for the whole workspace. A tab always shows the same thing. A window or display that was clicked opens in place of the list, with a way back to it above. Details start with the name of what they are for, and everything below has a label.
7. **Displays are chosen on a picture of the displays,** not from tabs or names.
8. **No words of our own.** A label that needs explaining gets replaced, not explained.
9. **The list of workspaces always says what is connected now.** Green means that and nothing else. Each one shows what tells it from the others: its name, its displays, and the apps with a saved window. Buttons stand next to the name.
10. **The default workspace is apart from the others.** The laptop on its own has a place of its own above the list. Displays without a workspace stand in the list like any other, as not saved yet.
11. **Every row opens something to look at.** Clicking one never starts a dialog, and never changes anything. Only a button at its end does, such as the speaker that mutes a workspace.

The settings are grouped by what they are about: the app itself, restoring, positioning windows, and updates (`ui/app/SettingsDialog.tsx`). The groups stand on the side of the dialog and one group shows next to them, without another level below. A new setting goes into the group where someone would look for it. The dialog keeps its size, so nothing jumps between groups.

The picture of the desk, the one thing the app makes for other people, is no part of the daily work. So it stands only in the menu of a workspace, a right-click away, and never in the header. It opens in a dialog of its own (`ui/app/PictureDialog.tsx`). On screen it is called an image to share, because pictures are what wallpapers are chosen from. It shows the picture as it will be shared, with every choice below it, and drops the windows into place once. Its colors are part of the picture and stand in `ui/design/moods.ts`.

A picture from somebody else comes in where things are put down anyway: anywhere on the window. The page gets a frame while a file is held over it, and the line under the map says what will happen. The dialog for a new workspace has a button for people who look for one. What arrives is drawn like the picture to share, but on the person's own displays (`ui/app/ReceivedDialog.tsx`), and has one button.

The small displays that show while a shortcut is held are the one exception to the second rule (`ui/app/Peek.tsx`). They float above every app, but only as long as the keys are down, so there is nothing to close and nothing that stays behind. They never show up unasked. They are the displays and one line below them, with no buttons, and they are there at once, without a movement.

The first start is the one exception to the first rule: a dialog that goes from the language over how the app works and access to saving the open windows and what happens on the next connection, one thing at a time (`ui/app/WelcomeSteps.tsx`). Its pictures are drawn with the parts of the real screen, so they are never out of date and need no translation. The last step suggests opening at login, which is only set when the person goes on from there. macOS is asked for access only from there or from the banner. The settings can show it again.

`ui/app/App.test.tsx` checks the first six and the last three.

A display on the map looks like the thing on the desk: a monitor on its stand, or a laptop. Windows are light sheets on it. One that is saved but not there is only an outline, never a dashed line. What is pointed at in the panel shows on the map: a window in the list lights up, and a position shows where the window would go. Things that move settle softly, and nothing moves for people who ask macOS for less motion. The colors, shadows and movements of all this are the variables at the top of `ui/design/design.css`, and nowhere else, except for the picture to share.

What does the same looks the same. Tabs on the top line switch what is shown below them. Whatever sets something is a quiet gray field or button, 28 px high. Options stand side by side, and only a list as long as the languages opens as a menu. Small gray words name a group. Icons are 16 px next to words and 18 px in a square of their own.
