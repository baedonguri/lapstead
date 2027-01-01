import { useCallback, useEffect, useRef, useState } from "react";
import type { AppState, Desk, Reply } from "../bridge";

/** The result of a request in words, or why it failed. */
export type Message = { text: string; undo: boolean; lasts: boolean } | { error: unknown };
/** `say` is only for results the screen doesn't show by itself. */
type Done<T> = {
  say?: string | ((value: T) => string);
  undo?: boolean;
  /** Something did not go as asked, which takes longer to read and matters more. */
  fellShort?: (value: T) => boolean;
};

/** How long a message stays, in milliseconds. */
const SHORT = 3000;
const LONG = 6000;

/** Holds the latest state from Rust and keeps the message of the last request. */
export function useDesk(desk: Desk) {
  const [state, setState] = useState<AppState | null>(null);
  const [message, setMessage] = useState<Message | null>(null);
  /** Someone points at the message, and may still be reading. */
  const [held, setHeld] = useState(false);
  const [busy, setBusy] = useState(false);
  const pending = useRef(0);

  // Answers and background updates can cross, so an older state never replaces a newer one.
  const accept = useCallback(
    (next: AppState) => setState((now) => (now && now.revision > next.revision ? now : next)),
    [],
  );

  const run = useCallback(
    async <T>(request: Promise<Reply<T>>, done: Done<T> = {}): Promise<T | undefined> => {
      pending.current++;
      setBusy(true);
      try {
        const { state, value } = await request;
        accept(state);
        const text = typeof done.say === "function" ? done.say(value) : done.say;
        // Without a text of its own a change still clears the message, whose Undo would now take back something else.
        setMessage(text ? { text, undo: done.undo ?? false, lasts: done.fellShort?.(value) ?? false } : null);
        return value;
      } catch (e) {
        setMessage({ error: e });
        // A failure carries no state, and part of the request may have gone through.
        desk.ask({ type: "getState" }).then(
          (reply) => accept(reply.state),
          () => {},
        );
      } finally {
        setBusy(--pending.current > 0);
      }
    },
    [desk, accept],
  );

  useEffect(() => {
    const stop = desk.onState(accept);
    // oxlint-disable-next-line react/set-state-in-effect -- marks the first request as busy, like every other
    void run(desk.ask({ type: "getState" }));
    return stop;
  }, [desk, accept, run]);

  useEffect(() => {
    if (!message || held) return;
    const isShort = "text" in message && !message.undo && !message.lasts;
    const timer = setTimeout(() => setMessage(null), isShort ? SHORT : LONG);
    return () => clearTimeout(timer);
  }, [message, held]);

  /** Takes over the state from a request that goes on beside everything else: nothing waits for it. */
  const takeState = useCallback(async (request: Promise<Reply>) => accept((await request).state), [accept]);
  const fail = useCallback((error: unknown) => setMessage({ error }), []);

  /** Drops the message once it is about something no longer on screen. */
  const hush = useCallback(() => setMessage(null), []);

  return { state, message, busy, run, takeState, fail, hush, hold: setHeld };
}
