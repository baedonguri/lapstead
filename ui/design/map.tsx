import { CornersInIcon, CornersOutIcon, PlusIcon, XIcon } from "@phosphor-icons/react";
import { Text, Tooltip } from "@radix-ui/themes";
import {
  useLayoutEffect,
  useRef,
  type CSSProperties,
  type KeyboardEvent,
  type PointerEvent,
  type ReactNode,
  type Ref,
} from "react";
import { AppIcon } from "./basics";
import { dropOf, Table } from "./rooms";

export type Rect = { x: number; y: number; w: number; h: number };
type Edge = "n" | "s" | "e" | "w" | "sw" | "se";
const EDGES: Edge[] = ["n", "s", "e", "w", "sw", "se"];

export const at = (r: Rect, area: Rect): CSSProperties => ({
  left: `${((r.x - area.x) / area.w) * 100}%`,
  top: `${((r.y - area.y) / area.h) * 100}%`,
  width: `${(r.w / area.w) * 100}%`,
  height: `${(r.h / area.h) * 100}%`,
});

/** Smaller windows go on top, so a full-size one never hides the rest. */
const layer = (r: Rect, area: Rect) =>
  ({ "--layer": 10 + Math.round(100 * (1 - (r.w * r.h) / (area.w * area.h))) }) as CSSProperties;

type MapMonitor = {
  key: string;
  /** The screen of the laptop itself, drawn as one. */
  laptop: boolean;
  name: string;
  size: string;
  rect: Rect;
  /** The wallpaper. Without one it is drawn with the colors of the app. */
  picture?: string;
  target: boolean;
  /** What a click does, see `onPick`. */
  hint?: string;
  /** Not part of the layout yet: only an outline that waits to be added. */
  ghost?: boolean;
  onPick?: () => void;
};

/**
 * What a display stands on. Monitors have a stand, and one above another display is held from behind. The laptop lies on
 * a riser, unless something is in its way.
 */
const footOf = (m: MapMonitor, all: MapMonitor[], area: Rect) => {
  const { x, y, w, h } = m.rect;
  const isTaken = all.some(({ rect: o }) => o.y >= y + h && o.x < x + w && o.x + o.w > x);
  if (m.ghost || (m.laptop && isTaken)) return false;
  if (!m.laptop) return "stand";
  return dropOf(m.rect, area) > 0.3 ? "laptop high" : "laptop";
};

/** Another display is above it. */
const isUnder = ({ rect: { x, y, w } }: MapMonitor, all: MapMonitor[]) =>
  all.some(({ rect: o }) => o.y + o.h <= y && o.x < x + w && o.x + o.w > x);

/** A display with its own wallpaper instead of the colors of the app. */
const hung = (src?: string) => src && ({ "--wallpaper": `center / cover url("${src}")` } as CSSProperties);

export function MonitorMap({
  ref,
  fitRef,
  area,
  caption,
  back,
  monitors,
  children,
}: {
  ref: Ref<HTMLDivElement>;
  fitRef: Ref<HTMLDivElement>;
  area: Rect;
  /** Right under the displays. */
  caption: ReactNode;
  /** The way back to all displays, while there is only one. */
  back?: { label: string; onBack: () => void };
  monitors: MapMonitor[];
  children: ReactNode;
}) {
  return (
    <div className="map-fit" ref={fitRef} style={{ "--ratio": area.w / area.h } as CSSProperties}>
      <Table />
      {caption}
      <div className="map" ref={ref}>
        {monitors.map((m) => (
          // oxlint-disable-next-line jsx-a11y/click-events-have-key-events, jsx-a11y/no-static-element-interactions -- the button inside does the same
          <div
            key={m.key}
            data-display={m.key}
            className={[
              "monitor",
              m.target && "target",
              m.ghost ? "ghost" : "screen",
              m.picture && "pictured",
              footOf(m, monitors, area),
              isUnder(m, monitors) && "under",
            ]
              .filter(Boolean)
              .join(" ")}
            style={{ ...at(m.rect, area), ...hung(m.picture), "--drop": dropOf(m.rect, area) } as CSSProperties}
            onClick={m.ghost ? m.onPick : undefined}
            onDoubleClick={m.ghost ? undefined : m.onPick}
          >
            <button
              type="button"
              className="monitor-name"
              title={m.onPick ? m.hint : m.name}
              disabled={!m.onPick}
              onClick={(e) => {
                e.stopPropagation();
                m.onPick?.();
              }}
            >
              <Text size="2" weight="bold" truncate>
                {m.name}
              </Text>
              <Text size="1" color="gray">
                {m.size}
              </Text>
              {m.onPick && (m.ghost ? <PlusIcon size={14} /> : <CornersOutIcon size={14} />)}
            </button>
          </div>
        ))}
        {back && (
          <button type="button" className="monitor-name back" onClick={back.onBack}>
            <CornersInIcon size={14} />
            <Text size="2">{back.label}</Text>
          </button>
        )}
        {children}
      </div>
    </div>
  );
}

/** The displays in small, as they stand. Shows which one is on screen and goes to the others. */
export function MiniMap({
  label,
  area,
  displays,
  onPick,
}: {
  label: string;
  area: Rect;
  displays: { key: string; name: string; rect: Rect; current: boolean }[];
  onPick: (key: string) => void;
}) {
  return (
    <nav className="mini" aria-label={label}>
      <div style={{ "--ratio": area.w / area.h } as CSSProperties}>
        {displays.map((d) => (
          <Tooltip key={d.key} content={d.name}>
            <button
              type="button"
              style={at(d.rect, area)}
              aria-label={d.name}
              aria-current={d.current}
              onClick={() => onPick(d.key)}
            />
          </Tooltip>
        ))}
      </div>
    </nav>
  );
}

type ArrangeMapProps = {
  ref: Ref<HTMLDivElement>;
  fitRef: Ref<HTMLDivElement>;
  area: Rect;
  /** Right under the displays. One that is dragged there covers it. */
  caption: ReactNode;
  mainLabel: string;
  displays: {
    key: string;
    name: string;
    size: string;
    rect: Rect;
    picture?: string;
    main: boolean;
    dragging: boolean;
  }[];
  /** Where the dragged display lands. */
  zone?: Rect;
  onStart: (e: PointerEvent<HTMLElement>, key: string) => void;
  onMove: (e: PointerEvent) => void;
  onEnd: (e: PointerEvent) => void;
  onKey: (e: KeyboardEvent, key: string) => void;
  /** Windows on their way out, see `LeavingWindow`. */
  children: ReactNode;
};

/** The displays alone, to drag them around. */
export function ArrangeMap({
  ref,
  fitRef,
  area,
  caption,
  mainLabel,
  displays,
  zone,
  onStart,
  onMove,
  onEnd,
  onKey,
  children,
}: ArrangeMapProps) {
  const lowest = Math.max(...displays.filter((d) => !d.dragging).map((d) => d.rect.y + d.rect.h));
  const free = (area.y + area.h - lowest) / area.h;
  return (
    <div className="map-fit" ref={fitRef} style={{ "--ratio": area.w / area.h, "--free": free } as CSSProperties}>
      <Table />
      {caption}
      <div className="map" ref={ref}>
        {displays.map((d) => (
          <button
            key={d.key}
            type="button"
            data-display={d.key}
            className={["display screen", d.picture && "pictured", d.dragging && "dragging"].filter(Boolean).join(" ")}
            style={{ ...at(d.rect, area), ...hung(d.picture) }}
            onPointerDown={(e) => onStart(e, d.key)}
            onPointerMove={onMove}
            onPointerUp={onEnd}
            onPointerCancel={onEnd}
            onKeyDown={(e) => onKey(e, d.key)}
          >
            {d.main && <i className="menu-bar" title={mainLabel} />}
            <span className="display-words">
              <Text size="2" weight="bold" className="display-name">
                {d.name}
              </Text>
              <Text size="1" color="gray" truncate className="detail">
                {d.size}
              </Text>
              {d.main && (
                <Text size="1" color="gray" truncate className="detail">
                  {mainLabel}
                </Text>
              )}
            </span>
          </button>
        ))}
        {children}
        {zone && <Overlay kind="zone" area={area} rect={zone} />}
      </div>
    </div>
  );
}

/** Marks on the map that can't be clicked. */
export function Overlay({
  kind,
  area,
  rect,
  on,
  text,
}: {
  kind: "home" | "zone" | "guide" | "label";
  area: Rect;
  rect: Rect;
  /** The display it belongs to. */
  on?: string;
  text?: string;
}) {
  return (
    <div className={`overlay ${kind}`} data-on={on} style={at(rect, area)}>
      {text && <span>{text}</span>}
    </div>
  );
}

type MapWindowProps = {
  area: Rect;
  rect: Rect;
  /** The display it is on. It moves with it from view to view. */
  on?: string;
  app: string;
  icon?: string;
  title: string;
  /** A second line, when there is room for it. */
  detail?: string;
  pinned: boolean;
  away?: boolean;
  /** Not where it belongs right now. */
  moved?: boolean;
  selected?: boolean;
  lit?: boolean;
  dragging: boolean;
  onStart: (e: PointerEvent<HTMLElement>, edge?: Edge) => void;
  onMove: (e: PointerEvent) => void;
  onEnd: (e: PointerEvent) => void;
  onKey?: (e: KeyboardEvent) => void;
  onHover?: (on: boolean) => void;
  /** For more than moving: edges to drag unless it keeps its size, and a button in the corner that saves the position or
      no longer. */
  edit?: { keepsSize?: boolean; pinLabel: string; onPin: () => void };
};

/** A ring goes out from a window that is back where it belongs. */
const LANDED: Keyframe[] = [
  { boxShadow: "0 0 0 0 var(--mark)" },
  { boxShadow: "0 0 0 2px var(--mark)", offset: 0.25 },
  { boxShadow: "0 0 0 10px transparent" },
];

export function MapWindow({
  area,
  rect,
  on,
  app,
  icon,
  title,
  detail,
  pinned,
  away,
  moved = false,
  selected,
  lit,
  dragging,
  onStart,
  onMove,
  onEnd,
  onKey,
  onHover,
  edit,
}: MapWindowProps) {
  const ring = useRef<HTMLElement>(null);
  const wasMoved = useRef(moved);
  useLayoutEffect(() => {
    if (wasMoved.current && !moved && !matchMedia("(prefers-reduced-motion: reduce)").matches)
      ring.current?.animate?.(LANDED, { duration: 700, delay: 320, easing: "ease-out" });
    wasMoved.current = moved;
  }, [moved]);
  const names = [
    "window",
    pinned ? "pinned" : "loose",
    away && "away",
    selected && "selected",
    lit && "lit",
    dragging && "dragging",
  ];
  return (
    <div
      className={names.filter(Boolean).join(" ")}
      data-on={on}
      style={{ ...at(rect, area), ...layer(rect, area) }}
      onPointerEnter={() => onHover?.(true)}
      onPointerLeave={() => onHover?.(false)}
      onPointerMove={onMove}
      onPointerUp={onEnd}
      onPointerCancel={onEnd}
      onPointerDown={(e) => {
        const target = e.target as HTMLElement;
        if (!target.closest(".corner")) onStart(e, target.dataset.edge as Edge | undefined);
      }}
    >
      <button type="button" className="face" aria-label={title ? `${app}, ${title}` : app} onKeyDown={onKey}>
        <AppIcon src={icon} />
        <span className="name">{app}</span>
        {detail && <span className="name detail">{detail}</span>}
      </button>
      <i className="ring" ref={ring} />
      {edit && !edit.keepsSize && EDGES.map((edge) => <i key={edge} className="handle" data-edge={edge} />)}
      {edit && (
        <button
          type="button"
          className="corner"
          aria-label={edit.pinLabel}
          title={pinned ? `${edit.pinLabel} (⌫)` : edit.pinLabel}
          onClick={edit.onPin}
        >
          {pinned ? <XIcon size={14} weight="bold" /> : <PlusIcon size={14} weight="bold" />}
        </button>
      )}
    </div>
  );
}

/** What was on a display a moment ago. It can't be seen, except while it fades. */
export const LeavingWindow = ({
  area,
  rect,
  on,
  app,
  icon,
  pinned,
  away,
}: Pick<MapWindowProps, "area" | "rect" | "on" | "app" | "icon" | "pinned" | "away">) => (
  <div
    className={["window leaving", pinned ? "pinned" : "loose", away && "away"].filter(Boolean).join(" ")}
    data-on={on}
    style={{ ...at(rect, area), ...layer(rect, area) }}
    aria-hidden
  >
    <div className="face">
      <AppIcon src={icon} />
      <span className="name">{app}</span>
    </div>
  </div>
);

/** Follows the pointer while a window is dragged from the list to the map. */
export const Carried = ({ icon, x, y }: { icon?: string; x: number; y: number }) => (
  <div className="carried" style={{ left: x, top: y }}>
    <AppIcon src={icon} />
  </div>
);
