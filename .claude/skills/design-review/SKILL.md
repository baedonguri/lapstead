---
name: design-review
description: Finds what looks or moves wrong in Lapstead, measured against DESIGN.md. It covers contrast, spacing, states, cut text, the four rooms by day and night, motion, dragging, and looks that don't belong on macOS. Use for a design review, or before a pull request that changes how a screen looks or moves. It reports and changes nothing.
---

# Design review

Look at the running interface the way someone does who cares how their desk looks. Report what breaks the picture, and change no code unless asked.

What people do on a screen, and whether they understand it, is for the [usability review](../usability-review/SKILL.md): words, tasks, errors, messages, undo and the keyboard. Words that are too faint to read belong here.

## Before you look

Read [DESIGN.md](../../../DESIGN.md) and the [screen rules](../../../docs/screen-rules.md). They are decisions, so a screen that breaks one is a finding, and general advice that breaks one is not. No accent color, no blur behind panels and four strong rooms are on purpose. If a rule itself makes a screen worse, say so in a part of its own.

Run `npm run dev`. [CONTRIBUTING.md](../../../CONTRIBUTING.md) lists the states to open. What only the sample data does is not a finding.

## 1. Take the pictures

Look at pictures, not at code. Take the screens the change touches. For a review of the whole app, take all of them: the map with few and with many windows, a picked window, the list, displays, an empty workspace, every group of the settings, every dialog, the first start, the banners, and the small displays of the shortcut (`?peek`).

Nobody looks at every mix. These find most of it:

- each of the four rooms, by day and by night, on the map with a window picked
- the smallest window, 760 × 480, in German
- a large one, 1680 × 1050
- a long name for a workspace, a long title of a window, no workspace at all, and `?many`

In each of them wait until nothing moves any more, and run [measure.js](measure.js) in the page. It lists faint words, cut words and small buttons. What fades in just then looks faint to it, and it can't see what a wallpaper does to the words on it. Check each in the picture: a name that is cut on purpose is fine as long as the whole of it shows somewhere.

## 2. Go through the questions

1. **First look.** Squint. Is the desk what you see first, then the one solid button? Does anything else pull the eye?
2. **Rooms.** Do the workspaces look like different places next to each other? Does every button, line and word belong to its room, also by night and in the red one?
3. **Contrast.** Words need 4.5 to 1, large ones 3 to 1. So do icons that are buttons, and the edge of what is picked. Look where words lie on a picture or a gradient.
4. **Type.** Is there one large text? Are there more sizes and weights than there are kinds of things? Do words of one kind have one size everywhere?
5. **Lines and gaps.** Do things that belong together stand closer than things that don't? Do edges line up across the panel, the header and the map? Is a single value off by a pixel or two?
6. **Shape and depth.** Do corners follow DESIGN.md, and does an inner corner fit the outer one? Is there a shadow on something that lies nowhere?
7. **States.** Point at it, press it, go there with Tab, turn it off. Is each one visible, and can picked, pointed at and off be told apart? Nothing may show that it is off by being faint alone if its words matter.
8. **Room for words.** What happens to long names, German, one item, and thirty? Nothing wraps in a button, overlaps, or pushes a button away.
9. **On a Mac.** Does it fit between other Mac apps: the window buttons, the font and the cursor of the system, a real focus ring, menus that look like menus? Hands and blue links belong to websites.
10. **Made by a machine.** Cover the name. Could this screen belong to any other app? Signs are a small icon in a tinted square before every row, a card around everything, a card in a card, one radius and one gap everywhere, small gray words that repeat the title, a pill or a dot that says nothing, gradients on words, glows, and sparkles.

## 3. Look at what moves

Record it or go through it frame by frame. Judge movement only from what you saw.

- **While something is held,** it stays under the pointer where it was taken, without a delay and without a jump at the start. It passes other things in front of them.
- **When it is let go,** it goes on from where it is. It may go a little too far only after a drag, never after a click or a key.
- **When it is caught again** before it has arrived, or undone, it turns around from there.
- **What opens** comes from where it was asked for and leaves the same way, faster than it came.
- **How long:** a press about 0.1 s, a small thing under 0.2 s, a panel or dialog under 0.3 s. Whatever comes from a key people press all day is there at once. Things start fast and end softly.
- **Less motion:** nothing travels, and it still shows what happened.
- **Smooth:** what moves is `transform` or `opacity`. A width or a position that changes on every frame is a lead, and a dropped frame is a finding.

## 4. Check what you found

- Show each finding in a picture or with a number. Drop what you can't show.
- One cause is one finding. Look where else it shows, such as the same gray in another room.
- Taste is not a finding. Name the rule of DESIGN.md, the number or the question above that it breaks.
- The browser of `npm run dev` is not the WebKit of the built app. Fonts, scroll bars, movement and the window buttons need a look there. List what you didn't see as not checked.

Then rate each one:

- **High:** something can't be read, seen or reached, or the picture is broken in a state many people get.
- **Medium:** it is plainly wrong next to the rest, or breaks a rule of DESIGN.md where people look often.
- **Low:** only someone who looks for it sees it.

Say so next to the rating when something is rare.

## Report

Start with the verdict in one sentence. Then list the findings, highest first, at most ten, and say how many more there are. Each one has:

- where it is, with the room, day or night, and the size of the window
- a picture, with the place marked
- what is wrong, with the number or the rule
- the smallest change that fixes it, as a value at the top of `design.css` where one exists

End with what you did not check, and with what is good and should stay.
