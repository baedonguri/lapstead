import { useLayoutEffect, useRef, type RefObject } from "react";

const MOVE = { duration: 320, easing: "cubic-bezier(0.22, 1, 0.36, 1)" };

/**
 * The mark of what is picked (`.slide`, as wide as its tab or row) slides there from what was picked before. `picked`
 * says which one it is. The mark is an element because a `::before` stays where its slide starts on macOS.
 */
export function useSlide(list: RefObject<HTMLElement | null>, picked: string | undefined) {
  const last = useRef<{ picked?: string; on?: Element | null }>({});
  useLayoutEffect(() => {
    const mark = list.current?.querySelector(".slide");
    const [on, before] = [mark?.closest("button, .row"), last.current];
    last.current = { picked, on };
    if (!mark?.animate || !on || !before.on?.isConnected || before.picked === picked || before.on === on) return;
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const [from, to] = [before.on.getBoundingClientRect(), on.getBoundingClientRect()];
    if (!from.width || !to.width) return;
    const start = `translate(${from.left - to.left}px, ${from.top - to.top}px) scaleX(${from.width / to.width})`;
    mark.animate(
      [
        { transformOrigin: "0 0", transform: start },
        { transformOrigin: "0 0", transform: "none" },
      ],
      MOVE,
    );
  });
}
