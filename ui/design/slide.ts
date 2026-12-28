import { useLayoutEffect, useRef, type RefObject } from "react";

const MOVE = { duration: 320, easing: "cubic-bezier(0.22, 1, 0.36, 1)", pseudoElement: "::before" };

/** The mark of what is picked (its `::before`) slides there from what was picked before. `picked` says which one it is. */
export function useSlide(list: RefObject<HTMLElement | null>, selector: string, picked: string | undefined) {
  const last = useRef<{ picked?: string; el?: Element }>({});
  useLayoutEffect(() => {
    const [el, before] = [list.current?.querySelector(selector) ?? undefined, last.current];
    last.current = { picked, el };
    if (!el?.animate || !before.el?.isConnected || before.picked === picked || before.el === el) return;
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const [from, to] = [before.el.getBoundingClientRect(), el.getBoundingClientRect()];
    if (!from.width || !to.width) return;
    const start = `translate(${from.left - to.left}px, ${from.top - to.top}px) scaleX(${from.width / to.width})`;
    el.animate(
      [
        { transformOrigin: "0 0", transform: start },
        { transformOrigin: "0 0", transform: "none" },
      ],
      MOVE,
    );
  });
}
