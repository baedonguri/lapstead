import { useCallback, useState } from "react";
import type { Size } from "./geometry";

/** The size of an element on screen, kept up to date. Put the returned ref on it. */
export function useSize(initial: Size) {
  const [size, setSize] = useState(initial);
  const ref = useCallback((el: HTMLElement | null) => {
    if (!el) return;
    const read = () => {
      const [w, h] = [el.clientWidth, el.clientHeight];
      if (w && h) setSize((now) => (now.w === w && now.h === h ? now : { w, h }));
    };
    read();
    const observer = new ResizeObserver(read);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  return [ref, size] as const;
}
