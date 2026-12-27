import { useEffect, useRef, useState, type PointerEvent, type RefObject } from "react";
import type { Rect } from "../bridge";
import { drop, nudge } from "./arrange";
import { bounds, shift, type Monitor } from "./geometry";

type Drag = { id: number; key: string; x: number; y: number; dx: number; dy: number };

/** Space around the displays to drag one into, as a share of the largest. */
const ROOM = 0.35;
/** Arrow keys come in bursts. macOS should follow the last one only. */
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
  const [drag, setDrag] = useState<Drag | null>(null);
  const waiting = useRef<{ timer: number; send: () => void } | null>(null);
  // Another set of displays, for example after one was unplugged, makes the draft worthless.
  const draft = edited && keysOf(edited) === keysOf(current) ? edited : current;

  const frame = bounds(draft.map((m) => m.frame));
  const [w, h] = (["w", "h"] as const).map((k) => ROOM * Math.max(0, ...current.map((m) => m.frame[k]))) as [
    number,
    number,
  ];
  const area: Rect = { x: frame.x - w, y: frame.y - h, w: frame.w + 2 * w, h: frame.h + 2 * h };

  const held = drag && draft.find((m) => m.key === drag.key);
  const rect = held && drag && shift(held.frame, drag.dx, drag.dy);
  const landed = rect && drop(draft, drag.key, rect);

  const flush = () => {
    if (!waiting.current) return;
    clearTimeout(waiting.current.timer);
    waiting.current.send();
  };
  const settle = (next: Monitor[], pause = 0) => {
    if (waiting.current) clearTimeout(waiting.current.timer);
    setEdited(next);
    const send = () => {
      waiting.current = null;
      void save(next).finally(() => setEdited((now) => (now === next ? null : now)));
    };
    if (pause) waiting.current = { timer: window.setTimeout(send, pause), send };
    else send();
  };
  useEffect(() => () => clearTimeout(waiting.current?.timer), []);

  return {
    on: on && current.length > 1,
    draft,
    area,
    /** The display under the pointer, and all displays as they would be on release. */
    live: rect && landed ? { key: drag.key, rect, landed } : null,
    begin: () => setOn(true),
    stop: () => {
      flush();
      setOn(false);
      setDrag(null);
    },
    start: (e: PointerEvent<HTMLElement>, key: string) => {
      if (e.button !== 0 || drag) return;
      e.currentTarget.setPointerCapture(e.pointerId);
      setDrag({ id: e.pointerId, key, x: e.clientX, y: e.clientY, dx: 0, dy: 0 });
    },
    move: (e: PointerEvent) => {
      if (drag?.id !== e.pointerId) return;
      const k = area.w / (map.current?.getBoundingClientRect().width || 1);
      setDrag({ ...drag, dx: (e.clientX - drag.x) * k, dy: (e.clientY - drag.y) * k });
    },
    end: (e: PointerEvent) => {
      if (drag?.id !== e.pointerId) return;
      setDrag(null);
      const isMoved = (list: Monitor[]) =>
        list.some((m, i) => m.frame.x !== draft[i]!.frame.x || m.frame.y !== draft[i]!.frame.y);
      if (e.type === "pointerup" && landed && isMoved(landed)) settle(landed);
    },
    nudge: (key: string, step: [number, number]) => {
      const next = nudge(draft, key, step);
      if (next !== draft) settle(next, PAUSE);
    },
  };
}
