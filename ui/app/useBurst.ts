import { useCallback, useEffect, useRef } from "react";
import { ARROWS } from "./geometry";

/**
 * Arrow keys come in bursts, and every request moves something real and writes to the disk. So the last one is sent
 * once no other came for `pause` milliseconds, or earlier as soon as the person does anything else: what they do next,
 * such as undo, has to come after it.
 */
export function useBurst(pause: number) {
  const waiting = useRef<{ timer: number; send: () => void } | null>(null);
  const last = useRef(-Infinity);
  const cancel = useCallback(() => {
    clearTimeout(waiting.current?.timer);
    waiting.current = null;
  }, []);
  const flush = useCallback(() => {
    const send = waiting.current?.send;
    cancel();
    send?.();
  }, [cancel]);
  const later = (send: () => void) => {
    cancel();
    waiting.current = { send, timer: window.setTimeout(flush, pause) };
  };
  /** Like `later`, but the first of a burst goes out at once, so a single press is not held up. */
  const soon = (send: () => void) => {
    const isFirst = performance.now() - last.current > pause;
    last.current = performance.now();
    if (!isFirst) return later(send);
    flush();
    send();
  };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!ARROWS[e.key] && e.key !== "Shift") flush();
    };
    // Heard before anything on the screen reacts.
    addEventListener("keydown", onKey, { capture: true });
    addEventListener("pointerdown", flush, { capture: true });
    addEventListener("blur", flush);
    return () => {
      removeEventListener("keydown", onKey, { capture: true });
      removeEventListener("pointerdown", flush, { capture: true });
      removeEventListener("blur", flush);
      cancel();
    };
  }, [flush, cancel]);
  return { later, soon, flush };
}
