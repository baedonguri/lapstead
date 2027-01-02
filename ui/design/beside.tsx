import { XIcon } from "@phosphor-icons/react";
import { useLayoutEffect, useRef, type ReactNode } from "react";
import { IconButton } from "./basics";

/** Pixels between the window and its settings, and to the edge of the stage. */
const GAP = 14;
/** How much of it is in view at least, when the window of the app gets lower. */
const LEAST = 240;

type Box = { x: number; y: number; w: number; h: number };
/** How much of `b` is under `a`, from 0 to 1. */
const covered = (a: Box, b: Box) =>
  (Math.max(0, Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x)) *
    Math.max(0, Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y))) /
  (b.w * b.h);

/**
 * Where the box covers the least of the other windows, and as little as possible of its own. It stays next to its window
 * unless another place is clearly better.
 */
export function placeBeside(
  size: { w: number; h: number },
  stage: { w: number; h: number },
  own: Box,
  others: Box[],
  /** Where it is now. It stays there while its window can be seen, so its buttons don't move away from the pointer. */
  now?: { x: number; y: number },
) {
  const inside = (value: number, to: number, from = GAP) => Math.max(from, Math.min(to - GAP, value));
  const [maxX, maxY] = [stage.w - size.w, stage.h - size.h];
  if (now) {
    // When there is more in it, it gets longer as far as there is room, and scrolls from there on.
    const y = inside(now.y, stage.h - Math.min(size.h, LEAST), 0);
    const stay = { x: inside(now.x, maxX), y, h: Math.min(size.h, stage.h - GAP - y) };
    if (covered({ ...stay, w: size.w }, own) <= 0.5) return stay;
  }
  const next = [own.x + own.w + GAP, own.x - GAP - size.w, own.x + own.w / 2 - size.w / 2];
  const ys = [own.y + own.h / 2 - size.h / 2, 0, maxY].map((y) => inside(y, maxY, 0));
  let best = { x: 0, y: 0, h: size.h, cost: Infinity };
  for (const [i, x] of [...next, maxX, 0].map((x) => inside(x, maxX)).entries())
    for (const [j, y] of ys.entries()) {
      const box = { x, y, ...size };
      const hidden = others.reduce((sum, o) => sum + covered(box, o) ** 2, 0);
      const cost = hidden + 6 * covered(box, own) ** 2 + (i < next.length ? i * 0.05 : 0.3) + (j ? 0.1 : 0);
      if (cost < best.cost) best = { x, y, h: size.h, cost };
    }
  return best;
}

type BesideProps = { label: string; close: string; onClose: () => void; children: ReactNode };

/**
 * The settings of the window that is picked, next to it. Measured after every change, because both the window and what
 * can be set for it change size.
 */
export function Beside({ label, close, onClose, children }: BesideProps) {
  const ref = useRef<HTMLDivElement>(null);
  const last = useRef<{ x: number; y: number }>(undefined);
  const pickedIn = (el: Element) => el.closest(".stage")!.querySelector<HTMLElement>(".window.selected");
  useLayoutEffect(() => {
    const el = ref.current!;
    const stage = el.closest(".stage")!;
    const place = () => {
      const picked = pickedIn(el);
      if (!picked) return;
      const map = picked.parentElement!.getBoundingClientRect();
      const s = stage.getBoundingClientRect();
      const share = (value: string, of: number) => (parseFloat(value) / 100) * of;
      // Where a window goes, not where it is on its way there.
      const boxOf = ({ style }: HTMLElement) => ({
        x: map.left - s.left + share(style.left, map.width),
        y: map.top - s.top + share(style.top, map.height),
        w: share(style.width, map.width),
        h: share(style.height, map.height),
      });
      const others = [...stage.querySelectorAll<HTMLElement>(".window:not(.selected)")].map(boxOf);
      const at = placeBeside(
        // All of it, also what is scrolled away now.
        { w: el.offsetWidth, h: Math.min(el.scrollHeight, s.height - GAP) },
        { w: s.width, h: s.height },
        boxOf(picked),
        others,
        last.current,
      );
      last.current = at;
      el.style.left = `${at.x}px`;
      el.style.top = `${at.y}px`;
      el.style.maxHeight = `${at.h}px`;
    };
    place();
    const watch = new ResizeObserver(place);
    watch.observe(el);
    watch.observe(stage);
    return () => watch.disconnect();
  });
  /** The keyboard goes on where it came from. */
  const leave = () => {
    pickedIn(ref.current!)?.querySelector<HTMLElement>(".face")?.focus();
    onClose();
  };
  return (
    // oxlint-disable-next-line jsx-a11y/no-noninteractive-element-interactions -- Escape is only heard on its way up
    <div
      ref={ref}
      className="beside"
      role="region"
      aria-label={label}
      onKeyDown={(e) => {
        // In a field, Escape is for the field.
        if (e.key !== "Escape" || e.target instanceof HTMLInputElement) return;
        e.stopPropagation();
        leave();
      }}
    >
      <IconButton label={close} className="beside-close" onClick={leave}>
        <XIcon size={16} />
      </IconButton>
      <div className="details">{children}</div>
    </div>
  );
}

type LooseProps = {
  title: string;
  windows: { key: string; icon: ReactNode; label: string; onSave: () => void }[];
  more?: { label: string; onClick: () => void };
  disabled: boolean;
};

/** Open windows without a saved position, in the corner. One click saves one. */
export const LooseWindows = ({ title, windows, more, disabled }: LooseProps) => (
  <div className="loose-windows">
    <span className="loose-title">{title}</span>
    {windows.map((w) => (
      <button key={w.key} type="button" className="loose-window" disabled={disabled} onClick={w.onSave}>
        {w.icon}
        <span>{w.label}</span>
      </button>
    ))}
    {more && (
      <button type="button" className="loose-more" onClick={more.onClick}>
        {more.label}
      </button>
    )}
  </div>
);
