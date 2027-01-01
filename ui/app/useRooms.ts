import { useEffect, useState } from "react";
import type { LayoutView } from "../bridge";
import { ROOMS, type Room } from "../design";

const KEY = "rooms";
type Rooms = Record<string, Room>;

function stored(): Rooms {
  try {
    const entries = Object.entries(JSON.parse(localStorage.getItem(KEY) ?? "{}") as Record<string, unknown>);
    return Object.fromEntries(entries.filter((e): e is [string, Room] => ROOMS.includes(e[1] as Room)));
  } catch {
    return {};
  }
}

/** The same rooms for another window of the app, which only looks. */
export const roomsNow = (layouts: LayoutView[]) => roomsFor(layouts, stored());

/** The room that the fewest others have, so that workspaces differ as long as they can. */
export const freeRoom = (taken: Room[]): Room => {
  const count = (room: Room) => taken.filter((t) => t === room).length;
  return ROOMS.reduce((best, room) => (count(room) < count(best) ? room : best));
};

/** Gives a room to every layout without one. The laptop on its own is a place apart, with a room no other starts with. */
export function roomsFor(layouts: LayoutView[], chosen: Rooms): Rooms {
  const rooms: Rooms = {};
  for (const l of layouts) if (chosen[l.id]) rooms[l.id] = chosen[l.id]!;
  const standard = layouts.find((l) => l.isDefault);
  if (standard) rooms[standard.id] ??= "green";
  for (const l of layouts) rooms[l.id] ??= freeRoom(Object.values(rooms));
  return rooms;
}

/**
 * The room of every layout, which is only how it looks here, so it is kept by the screen. A saved layout keeps the room
 * it was first seen in, whatever is added or deleted later.
 */
export function useRooms(layouts: LayoutView[]) {
  const [chosen, setChosen] = useState(stored);
  const rooms = roomsFor(layouts, chosen);
  const kept = JSON.stringify({
    ...chosen,
    ...Object.fromEntries(layouts.filter((l) => l.saved).map((l) => [l.id, rooms[l.id]!])),
  });
  if (JSON.stringify(chosen) !== kept) setChosen(JSON.parse(kept) as Rooms);
  useEffect(() => localStorage.setItem(KEY, kept), [kept]);
  return {
    roomOf: (id: string | undefined): Room => (id && rooms[id]) || "wood",
    /** What a new layout starts with. */
    nextRoom: freeRoom(Object.values(rooms)),
    setRoom: (id: string, room: Room) => setChosen((now) => ({ ...now, [id]: room })),
  };
}
