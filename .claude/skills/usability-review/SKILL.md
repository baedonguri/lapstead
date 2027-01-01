---
name: usability-review
description: Finds what makes a screen of Lapstead hard to use, with Nielsen's ten heuristics and a walk through real tasks. Use for a usability review, or before a pull request that adds or changes a screen, a label, a message or a setting. It reports and changes nothing.
---

# Usability review

Look at the running interface as someone who opens the app for the first time. Report what would stop them, and change no code unless asked.

## Before you look

Read [the screen rules](../../../docs/screen-rules.md) and [DESIGN.md](../../../DESIGN.md). They are decisions. Where a heuristic suggests something they rule out, they win: no message for what the screen shows anyway, no second question where undo is enough, no search field or breadcrumbs by habit. If a rule itself causes the problem, say so in a part of its own.

Run `npm run dev`. It has sample data from `ui/bridge/fake.ts` and moves no windows. What only the sample data does, such as an old version number, is not a finding. [CONTRIBUTING.md](../../../CONTRIBUTING.md) lists the states to open, such as `?empty`, `?no-access`, `?store-error` and `?new-displays`.

## 1. Walk through the tasks

Take the tasks the change touches. For a review of the whole app, take all of them:

1. Start the app for the first time and save the open windows.
2. Connect displays that have a workspace, and get the windows back.
3. Connect displays the app has never seen.
4. Move a window on the picture, then take it back.
5. Make a second workspace, and delete one.
6. Get going again without access, without notifications, and with a file that can't be read.

At every step ask four questions. Does the person know what they want here? Do they see the control for it? Do its words say that it does this? Do they see afterwards that it worked?

## 2. Go through the heuristics

Look at the same screens once more, one question at a time.

1. **Status.** Is it visible what is connected, moved, saved and still going on? Is a message where people look, and there long enough to read? Would a toast serve better than the line under the map?
2. **Their words.** Would someone who never saw the app understand each label without its hint?
3. **Way out.** Can every step be left or undone, with Esc and ⌘Z too?
4. **Consistency.** Does one thing have one name and one look, and does it behave like other apps on the system?
5. **Prevention.** Can one click lose a saved position, or change what is restored later, without a sign of it?
6. **In sight.** Does anything have to be remembered from another screen? Can a shortcut or gesture be found?
7. **Speed.** Is what people do daily one click or key away?
8. **Only what matters.** What could go without anyone missing it?
9. **Errors.** Does the message say what happened and what to do, with a button that does it?
10. **Help.** Is the explanation where the question comes up?

## 3. Check what you found

- Cause each problem again, in the running interface or in a named line of code. Drop what you can't show. Reviews by a model tend to report problems that aren't there.
- One cause is one finding, even if it breaks several heuristics. Look where else it shows, such as a dialog that opens although nothing can be saved.
- Taste is not a finding.
- Notifications, real windows and real displays can't be seen in the browser. List them as not checked.

Then rate each finding by how often it happens, how much it costs, and how hard it is to recover:

- **High:** people can't finish, lose something saved, or the app does something other than they expect without a sign.
- **Medium:** people finish, but after a detour or a wrong guess.
- **Low:** a small annoyance.

Say so next to the rating when something is rare.

## Report

Start with the verdict in one sentence. Then list the findings, highest first, at most ten, and say how many more there are. Each one has:

- where it is, with the words on screen or the file and line
- how to cause it
- what it does to the person, and which heuristic it breaks
- the smallest change that fixes it and fits the screen rules

End with what you did not check. Only people who use the app can show whether it is easy, so name the one or two tasks worth watching someone do.
