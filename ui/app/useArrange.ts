import { useState, type PointerEvent, type RefObject } from "react";
import type { Rect } from "../bridge";
import { drop, nudge } from "./arrange";
import { bounds, shift, type Monitor } from "./geometry";
import { useStore } from "./store";
import { useBurst } from "./useBurst";

type Drag = { id: number; key: string; x: number; y: number; dx: number; dy: number };

/** Space around the displays to drag one into, as a share of the largest. */
const ROOM = 0.35;
/** Displays take a while to move, so macOS waits this long for another arrow key, in milliseconds. */
const PAUSE = 600;

const keysOf = (list: Monitor[]) =>
  list
    .map((m) => m.key)
    .sort()
    .join();

/** Moving whole displays. Like everything else on the map, a drop is saved right away. */
export function useArrange(
  map: RefObject<HTMLDivElement | null>,
  current: Monitor[],
  save: (monitors: Monitor[]) => Promise<unknown>,
) {
  const [on, setOn] = useState(false);
  /** What was dropped, until the answer to it arrives. */
  const [edited, setEdited] = useState<Monitor[] | null>(null);
  const drag = useStore<Drag | null>(null);
  const burst = useBurst(PAUSE);
  // Another set of displays, for example after one was unplugged, makes the draft worthless.
  const draft = edited && keysOf(edited) === keysOf(current) ? edited : current;

  const frame = bounds(draft.map((m) => m.frame));
  const [w, h] = (["w", "h"] as const).map((k) => ROOM * Math.max(0, ...current.map((m) => m.frame[k]))) as [
    number,
    number,
  ];
  const area: Rect = { x: frame.x - w, y: frame.y - h, w: frame.w + 2 * w, h: frame.h + 2 * h };

  /** The display under the pointer, and all displays as they would be on release. */
  const landing = (now: Drag | null) => {
    const held = now && draft.find((m) => m.key === now.key);
    if (!held) return null;
    const rect = shift(held.frame, now.dx, now.dy);
    return { key: now.key, rect, landed: drop(draft, now.key, rect) };
  };

  /** Shows the new places at once and returns what saves them. */
  const settle = (next: Monitor[]) => {
    setEdited(next);
    return () => void save(next).finally(() => setEdited((now) => (now === next ? null : now)));
  };

  return {
    on: on && current.length > 1,
    draft,
    area,
    drag,
    landing,
    begin: () => setOn(true),
    stop: () => {
      burst.flush();
      setOn(false);
      drag.set(null);
    },
    start: (e: PointerEvent<HTMLElement>, key: string) => {
      if (e.button !== 0 || drag.get()) return;
      e.currentTarget.setPointerCapture(e.pointerId);
      drag.set({ id: e.pointerId, key, x: e.clientX, y: e.clientY, dx: 0, dy: 0 });
    },
    move: (e: PointerEvent) => {
      const now = drag.get();
      if (now?.id !== e.pointerId) return;
      // The button went up out of sight, as when another app came to the front meanwhile.
      if (e.buttons === 0) return drag.set(null);
      const k = area.w / (map.current?.getBoundingClientRect().width || 1);
      drag.set({ ...now, dx: (e.clientX - now.x) * k, dy: (e.clientY - now.y) * k });
    },
    end: (e: PointerEvent) => {
      const now = drag.get();
      if (now?.id !== e.pointerId) return;
      const landed = landing(now)?.landed;
      drag.set(null);
      const isMoved = (list: Monitor[]) =>
        list.some((m, i) => m.frame.x !== draft[i]!.frame.x || m.frame.y !== draft[i]!.frame.y);
      if (e.type === "pointerup" && landed && isMoved(landed)) settle(landed)();
    },
    nudge: (key: string, step: [number, number]) => {
      const next = nudge(draft, key, step);
      if (next !== draft) burst.later(settle(next));
    },
  };
}
