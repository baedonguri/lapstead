# 19. A scene covers the move

## Situation

After connecting displays, the windows were suddenly somewhere else. The app should show where each one goes.

macOS has no public way to animate the windows of other apps. Moving them in small steps stutters, because every step waits for the app that owns the window. Flying pictures of the windows would need the permission to record the screen, which is a lot to ask for a decoration.

## Decision

- Only the icons of the apps fly, which need no permission. One after the other, they open into sheets that cover the places of the windows. Once the last place is covered, the real windows move there in one go, and the sheets fade together. The first sheets wait for that, because a window that is slow to move would otherwise show up late behind a sheet that is already gone.
- `Scene` in `crates/core` works out where everything is at which moment. The system only draws it, so another system shows the same scene, and tests check it without a screen.
- `Desktop::play_scene` returns once the places are covered, like `move_displays` returns once the displays have moved. So a restore stays one job from the start to the end, with one undo step.
- It plays only when an external display was connected and the app restores its workspace unasked. A Mac that is turned on at the desk counts, too. Whoever clicks or presses the shortcut wants the windows right away, and whoever unplugs a display is about to leave. It doesn't play behind the lock screen either, nor for someone who asked macOS for less motion.

## What follows

- The windows arrive about two seconds later than without the scene, and the thread that owns the data is busy until then. A click in Lapstead waits that long.
- The mouse and the keyboard work as always meanwhile. A window that someone drags during the scene still goes to its place, and the undo puts it where it was before the scene.
- The icons come from another process of macOS. When it has not answered after two seconds, the windows move without a scene, because putting them back matters more.
- Windows that can't be moved have a flight too, since nobody knows that before trying.
- Windows that show up late, see [17](0017-late-windows-go-once-they-show.md), go to their places without a scene.
