import { useLayoutEffect, useRef, type ReactNode } from "react";

/** Pixels between the window and its settings, and to the edge of the stage. */
const GAP = 14;

/**
 * The settings of the window that is picked, next to it. It goes to the side with room for it, and stays within the
 * stage. Measured after every change, because both the window and what can be set for it change size.
 */
export function Beside({ label, children }: { label: string; children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const el = ref.current!;
    const stage = el.closest(".stage")!;
    const place = () => {
      const picked = stage.querySelector<HTMLElement>(".window.selected");
      if (!picked) return;
      // Where the window goes, not where it is on its way there.
      const map = picked.parentElement!.getBoundingClientRect();
      const s = stage.getBoundingClientRect();
      const share = (value: string, of: number) => (parseFloat(value) / 100) * of;
      const left = map.left - s.left + share(picked.style.left, map.width);
      const right = left + share(picked.style.width, map.width);
      const middle = map.top - s.top + share(picked.style.top, map.height) + share(picked.style.height, map.height) / 2;
      const { offsetWidth: w, offsetHeight: h } = el;
      const fitsRight = right + GAP + w <= s.width - GAP;
      const x = fitsRight ? right + GAP : left - GAP - w >= GAP ? left - GAP - w : s.width - GAP - w;
      el.style.left = `${Math.max(GAP, x)}px`;
      el.style.top = `${Math.max(0, Math.min(s.height - h - GAP, middle - h / 2))}px`;
    };
    place();
    const watch = new ResizeObserver(place);
    watch.observe(el);
    watch.observe(stage);
    return () => watch.disconnect();
  });
  return (
    <div ref={ref} className="beside" role="region" aria-label={label}>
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

/** Open windows without a saved position, on the table. One click saves one. */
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
