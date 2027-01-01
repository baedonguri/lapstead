import { useRef, useState, type ReactNode } from "react";

type Drag = { from: number; to: number; dy: number; heights: number[] };

/** A list whose rows can be dragged up and down. A press that hardly moves stays a click. */
export function Sortable({
  ids: saved,
  onMove,
  children,
}: {
  ids: string[];
  /** Until this settles the row stays where it was dropped, so the old order never flashes back. */
  onMove: (from: number, to: number) => Promise<unknown>;
  children: (id: string) => ReactNode;
}) {
  const list = useRef<HTMLDivElement>(null);
  const press = useRef<{ index: number; y: number } | null>(null);
  const dragged = useRef(false);
  const [drag, setDrag] = useState<Drag | null>(null);
  const [dropped, setDropped] = useState<string[] | null>(null);
  const isCurrent = dropped?.length === saved.length && dropped.every((id) => saved.includes(id));
  const ids = isCurrent ? dropped : saved;
  const drop = async (from: number, to: number) => {
    const next = ids.filter((_, i) => i !== from);
    next.splice(to, 0, ids[from]!);
    setDropped(next);
    try {
      await onMove(from, to);
    } finally {
      setDropped((now) => (now === next ? null : now));
    }
  };
  const stop = () => {
    press.current = null;
    setDrag(null);
  };
  const shift = (i: number) => {
    if (!drag) return 0;
    const { from, to, dy, heights } = drag;
    if (i === from) return dy;
    if (i > from && i <= to) return -heights[from]!;
    if (i < from && i >= to) return heights[from]!;
    return 0;
  };
  return (
    <div
      ref={list}
      className="sortable"
      onPointerDown={(e) => {
        dragged.current = false;
        stop();
        if (dropped || e.button !== 0 || (e.target as Element).closest("input, .reveal, .mute")) return;
        const index = [...list.current!.children].findIndex((c) => c.contains(e.target as Node));
        if (index >= 0) press.current = { index, y: e.clientY };
      }}
      onPointerMove={(e) => {
        const p = press.current;
        if (!p) return;
        // The button went up out of sight, as when another app came to the front meanwhile.
        if (e.buttons === 0) return stop();
        const dy = e.clientY - p.y;
        if (!drag && Math.abs(dy) < 5) return;
        if (!drag) list.current!.setPointerCapture(e.pointerId);
        dragged.current = true;
        const heights = drag?.heights ?? [...list.current!.children].map((c) => (c as HTMLElement).offsetHeight + 2);
        const steps = Math.round(dy / heights[p.index]!);
        const to = Math.max(0, Math.min(ids.length - 1, p.index + steps));
        setDrag({ from: p.index, to, dy, heights });
      }}
      onPointerUp={() => {
        if (drag && drag.from !== drag.to) void drop(drag.from, drag.to);
        stop();
      }}
      onPointerCancel={stop}
      onClickCapture={(e) => {
        if (!dragged.current) return;
        dragged.current = false;
        e.stopPropagation();
        e.preventDefault();
      }}
    >
      {ids.map((id, i) => (
        <div
          key={id}
          className={drag ? (drag.from === i ? "held" : "aside") : undefined}
          style={drag ? { transform: `translateY(${shift(i)}px)` } : undefined}
        >
          {children(id)}
        </div>
      ))}
    </div>
  );
}
