import type { System } from "../bridge";

/** What only works on macOS so far. "Windows" in docs/architecture.md says why. The screen leaves the rest out. */
export function abilitiesOf(system: System) {
  const isMac = system === "macos";
  return {
    /** Draws where windows fly when displays are connected. */
    scene: isMac,
    /** Hears which window the mouse drags on the desktop: the magnet, throwing and shaking. */
    drags: isMac,
    /** Shows all displays in small while a shortcut is held. */
    peek: isMac,
    /** Names apps the same on every computer, so a desk can go to others as a link or in an image. */
    desks: isMac,
  };
}
