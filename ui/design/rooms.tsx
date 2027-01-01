import { Theme } from "@radix-ui/themes";
import type { ReactNode } from "react";
import type { Rect } from "./map";
import { bareTheme } from "./theme";

/** Where a workspace is: a wall and a table. Their colors are at the top of design.css. */
export const ROOMS = ["wood", "white", "red", "green"] as const;
export type Room = (typeof ROOMS)[number];

/** The open workspace fills its room. The red one is dark by day too, so words and buttons on it are light. */
export const Place = ({ room, dark, children }: { room: Room; dark: boolean; children: ReactNode }) => (
  <Theme
    {...bareTheme}
    asChild
    hasBackground={false}
    appearance={dark || room === "red" ? "dark" : "light"}
    className={`place at-${room}${dark ? " night" : ""}`}
  >
    <main>{children}</main>
  </Theme>
);

/** The wall and the table of a room, as small as a word. */
export const RoomMark = ({ room }: { room: Room }) => <i className={`room-mark at-${room}`} aria-hidden />;

export type SceneDisplay = {
  key: string;
  laptop: boolean;
  rect: Rect;
  /** The saved windows on it. */
  windows: { key: string; rect: Rect; icon?: string }[];
};

/** The size of the picture, and what its displays may take of it. Monitors stand as high as FEET, a laptop lies. */
const [W, H, TABLE, FEET, BASE] = [192, 100, 80, 8, 2];
const ROOM = { w: 160, h: 58 };
const ICON = 11;

/** A workspace in small: its room, its displays as they stand, and the saved windows on them. */
export function DeskScene({ room, displays }: { room: Room; displays: SceneDisplay[] }) {
  const all = displays.map((d) => d.rect);
  const [x0, y0] = [Math.min(...all.map((r) => r.x)), Math.min(...all.map((r) => r.y))];
  const [x1, y1] = [Math.max(...all.map((r) => r.x + r.w)), Math.max(...all.map((r) => r.y + r.h))];
  const k = Math.min(ROOM.w / (x1 - x0), ROOM.h / (y1 - y0));
  const lift = displays.every((d) => d.laptop) ? BASE : FEET;
  const small = (r: Rect) => ({
    x: W / 2 + (r.x - (x0 + x1) / 2) * k,
    y: TABLE - lift - (y1 - r.y) * k,
    width: r.w * k,
    height: r.h * k,
  });
  return (
    <svg className={`scene at-${room}`} viewBox={`0 0 ${W} ${H}`} aria-hidden>
      <rect className="scene-wall" width={W} height={H} />
      <rect className="scene-table" y={TABLE - 6} width={W} height={H} />
      {/* The feet are behind every display, so one that stands above another is held from behind. */}
      {displays.map((d) => {
        const r = small(d.rect);
        const [middle, bottom] = [r.x + r.width / 2, r.y + r.height];
        if (bottom + BASE >= TABLE) return null;
        return (
          <path
            key={d.key}
            className="scene-foot"
            d={`M${middle} ${bottom}V${TABLE}m${-r.width / 6} 0h${r.width / 3}`}
          />
        );
      })}
      {displays.map((d) => {
        const r = small(d.rect);
        return (
          <g key={d.key}>
            {d.laptop && <path className="scene-foot" d={`M${r.x - 3} ${r.y + r.height + 1.5}h${r.width + 6}`} />}
            <rect className="scene-display" {...r} rx="2" />
            {d.windows.map((w) => {
              const s = small(w.rect);
              const icon = Math.min(ICON, s.width - 4, s.height - 4);
              return (
                <g key={w.key}>
                  <rect
                    className="scene-window"
                    x={s.x + 1.5}
                    y={s.y + 1.5}
                    width={Math.max(1, s.width - 3)}
                    height={Math.max(1, s.height - 3)}
                    rx="1"
                  />
                  {w.icon && icon > 4 && (
                    <image
                      href={w.icon}
                      x={s.x + (s.width - icon) / 2}
                      y={s.y + (s.height - icon) / 2}
                      width={icon}
                      height={icon}
                    />
                  )}
                </g>
              );
            })}
          </g>
        );
      })}
    </svg>
  );
}

type RoomPicksProps = { label: string; names: Record<Room, string>; value: Room; onPick: (room: Room) => void };

/** Chosen by looking, with the name below for those who can't. */
export const RoomPicks = ({ label, names, value, onPick }: RoomPicksProps) => (
  <div className="room-picks" role="group" aria-label={label}>
    {ROOMS.map((room) => (
      <button key={room} type="button" aria-pressed={room === value} onClick={() => onPick(room)}>
        <RoomMark room={room} />
        {names[room]}
      </button>
    ))}
  </div>
);

/** The table the displays stand on. It belongs to the map, because it starts right below them. */
export const Table = () => <div className="table" data-under="table" aria-hidden />;

/** How far a display is above the table, as a share of its own height. */
export const dropOf = (rect: Rect, area: Rect) => (area.y + area.h - rect.y - rect.h) / rect.h;
