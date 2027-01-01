import { useLayoutEffect, useRef, type RefObject } from "react";

const MOVE: KeyframeAnimationOptions = { id: "glide", duration: 380, easing: "cubic-bezier(0.22, 1, 0.36, 1)" };
/** Windows are gone before the names of the displays take their place. */
const FADE = 140;
type Box = { x: number; y: number; w: number };
/** Where the displays are right now, and how much there is to see of the windows on them. */
type Look = { boxes: Map<string, Box>; seen: number; under: Map<string, Box> };

const boxOf = (el: Element): Box => {
  const r = el.getBoundingClientRect();
  return { x: r.left, y: r.top, w: r.width };
};
const displaysIn = (map: HTMLElement) => [...map.querySelectorAll<HTMLElement>("[data-display]")];
const windowsIn = (map: HTMLElement) => [...map.querySelectorAll<HTMLElement>("[data-on]")];
/** What lies under the displays and moves with their feet: the table, and the line on it. */
const underIn = (map: HTMLElement) => [
  ...(map.parentElement?.querySelectorAll<HTMLElement>(":scope > [data-under]") ?? []),
];
const lookAt = (map: HTMLElement): Look => {
  const [first] = windowsIn(map);
  return {
    boxes: new Map(displaysIn(map).map((d) => [d.dataset.display!, boxOf(d)])),
    seen: first ? Number(getComputedStyle(first).opacity) : 0,
    under: new Map(underIn(map).map((u) => [u.dataset.under!, boxOf(u)])),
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

/** Ends what still moves, so that everything can be measured where it is going to be. */
const settle = (map: HTMLElement) => {
  for (const el of [map, ...displaysIn(map), ...windowsIn(map), ...underIn(map)])
    for (const move of el.getAnimations?.() ?? []) if (move.id === MOVE.id) move.cancel();
};

/** Another layout opens: its displays come up one after the other, then the windows on them. */
const enter = (map: HTMLElement) => {
  const rise = (parts: HTMLElement[], from: Keyframe, wait: number, step: number) =>
    parts.forEach((el, i) =>
      el.animate([{ opacity: 0, ...from }, {}], { ...MOVE, delay: wait + i * step, fill: "backwards" }),
    );
  rise(displaysIn(map), { transform: "translateY(14px) scale(0.98)" }, 0, 50);
  rise(windowsIn(map), { transform: "scale(0.9)" }, 90, 28);
};

/**
 * Displays keep their identity between views: zooming in, going back and arranging all start from where
 * the display just was, and its windows (`data-on`) stay on it. `scope` is what must stay the same,
 * `view` what changes.
 */
export function useGlide(map: RefObject<HTMLDivElement | null>, scope: string, view: string) {
  const last = useRef({ scope: "", view });
  /* oxlint-disable react/refs -- only this moment knows where the old view is, and nothing rendered depends on it */
  // The old view is still there while the new one renders. It may be moving, if the last change was just now.
  const isNew = last.current.scope === scope && last.current.view !== view;
  const before = isNew && map.current ? lookAt(map.current) : null;
  /* oxlint-enable react/refs */
  useLayoutEffect(() => {
    const isOther = last.current.scope !== scope;
    last.current = { scope, view };
    const el = map.current;
    if (isOther && el?.animate && !document.hidden && !matchMedia("(prefers-reduced-motion: reduce)").matches)
      return enter(el);
    if (!before || !el?.animate || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    settle(el);
    const { boxes, seen, under } = lookAt(el);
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
    for (const moved of underIn(el)) {
      const [old, now] = [before.under.get(moved.dataset.under!), under.get(moved.dataset.under!)!];
      if (!old) continue;
      const [x, y] = [old.x + old.w / 2 - now.x - now.w / 2, old.y - now.y];
      if (x || y) moved.animate([{ transform: `translate(${x}px, ${y}px)` }, { transform: "none" }], MOVE);
    }
    if (seen !== before.seen)
      for (const w of windowsIn(el)) w.animate([{ opacity: before.seen }, { opacity: seen }], FADE);
  });
}
