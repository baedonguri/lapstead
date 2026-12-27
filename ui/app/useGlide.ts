import { useLayoutEffect, useRef, type RefObject } from "react";

const MOVE: KeyframeAnimationOptions = { duration: 280, easing: "cubic-bezier(0.2, 0, 0, 1)" };
/** Windows are gone before the names of the displays take their place. */
const FADE = 140;
type Box = { x: number; y: number; w: number };
/** Where the displays are right now, and how much there is to see of the windows on them. */
type Look = { boxes: Map<string, Box>; seen: number };

const boxOf = (el: Element): Box => {
  const r = el.getBoundingClientRect();
  return { x: r.left, y: r.top, w: r.width };
};
const displaysIn = (map: HTMLElement) => [...map.querySelectorAll<HTMLElement>("[data-display]")];
const windowsIn = (map: HTMLElement) => [...map.querySelectorAll<HTMLElement>("[data-on]")];
const lookAt = (map: HTMLElement): Look => {
  const [first] = windowsIn(map);
  return {
    boxes: new Map(displaysIn(map).map((d) => [d.dataset.display!, boxOf(d)])),
    seen: first ? Number(getComputedStyle(first).opacity) : 0,
  };
};
/** Puts `el` where it has to be for its part `now` to cover `before`, and lets it go from there. */
const glide = (el: HTMLElement, now: Box, before: Box) => {
  if (!now.w || !before.w) return;
  const at = boxOf(el);
  const k = before.w / now.w;
  const [x, y] = [before.x - at.x - (now.x - at.x) * k, before.y - at.y - (now.y - at.y) * k];
  const from = { transformOrigin: "0 0", transform: `translate(${x}px, ${y}px) scale(${k})` };
  el.animate([from, { transformOrigin: "0 0", transform: "none" }], MOVE);
};

/**
 * Displays keep their identity between views: zooming in, going back and arranging all start from where
 * the display just was, and its windows (`data-on`) stay on it. `scope` is what must stay the same,
 * `view` what changes.
 */
export function useGlide(map: RefObject<HTMLDivElement | null>, scope: string, view: string) {
  const last = useRef({ scope, view });
  /* oxlint-disable react/refs -- only this moment knows where the old view is, and nothing rendered depends on it */
  // The old view is still there while the new one renders. It may be moving, if the last change was just now.
  const isNew = last.current.scope === scope && last.current.view !== view;
  const before = isNew && map.current ? lookAt(map.current) : null;
  /* oxlint-enable react/refs */
  useLayoutEffect(() => {
    last.current = { scope, view };
    const el = map.current;
    if (!before || !el?.animate || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const { boxes, seen } = lookAt(el);
    const shared = [...boxes.keys()].filter((key) => before.boxes.has(key));
    if (!shared.length) {
      el.animate([{ opacity: 0 }, { opacity: 1 }], MOVE);
      return;
    }
    if (boxes.size !== before.boxes.size) {
      // Between one display and all of them the whole map moves.
      glide(el, boxes.get(shared[0]!)!, before.boxes.get(shared[0]!)!);
    } else {
      for (const part of [...displaysIn(el), ...windowsIn(el)]) {
        const key = (part.dataset.display ?? part.dataset.on)!;
        if (boxes.has(key) && before.boxes.has(key)) glide(part, boxes.get(key)!, before.boxes.get(key)!);
      }
    }
    if (seen !== before.seen)
      for (const w of windowsIn(el)) w.animate([{ opacity: before.seen }, { opacity: seen }], FADE);
  });
}
