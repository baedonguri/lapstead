import { useState } from "react";
import type { Desk, LayoutView, Look } from "../bridge";
import type { Room } from "../design";
import { isTaken } from "./setups";
import type { useDesk } from "./useDesk";
import type { useRooms } from "./useRooms";

const BLANK: Look = { name: "", icon: null, openApps: false };

/** The dialog that adds a layout or edits one. Closing it keeps a new layout's draft, so a stray click loses nothing. */
export function useLayoutDialog(
  desk: Desk,
  run: ReturnType<typeof useDesk>["run"],
  layouts: LayoutView[],
  onCreated: (id: string) => void,
  { roomOf, nextRoom, setRoom }: ReturnType<typeof useRooms>,
) {
  const [draft, setDraft] = useState(BLANK);
  const [edit, setEdit] = useState<{ id: string; look: Look } | null>(null);
  const [open, setOpen] = useState(false);
  /** Null until one is picked in the dialog. */
  const [picked, setPicked] = useState<Room | null>(null);
  const look = edit?.look ?? draft;
  const room = picked ?? (edit ? roomOf(edit.id) : nextRoom);

  const name = look.name.trim();
  const taken = isTaken(layouts, name, edit?.id);

  /** The dialog stays until the answer is there, so nothing that was typed is lost when saving fails. */
  const save = async () => {
    if (edit) {
      const now = layouts.find((l) => l.id === edit.id);
      // The room is not in the saved file, so a change to it alone leaves nothing for Rust to do or to undo.
      const isSame = now?.name === name && now.openApps === look.openApps && now.icon === look.icon;
      const request = async () => ({ ...(await desk.ask({ type: "editLayout", layout: edit.id, look })), value: true });
      if (!isSame && !(await run(request()))) return;
      setRoom(edit.id, room);
      setOpen(false);
      return;
    }
    const id = await run(desk.ask({ type: "createLayout", look }));
    if (!id) return;
    setOpen(false);
    setRoom(id, room);
    setDraft(BLANK);
    setPicked(null);
    onCreated(id);
  };
  return {
    open,
    editing: edit !== null,
    look,
    room,
    setRoom: setPicked,
    taken,
    ready: !!name && !taken,
    setLook: (next: Look) => (edit ? setEdit({ ...edit, look: next }) : setDraft(next)),
    startNew: () => {
      if (edit) setPicked(null);
      setEdit(null);
      setOpen(true);
    },
    startEdit: ({ id, name, icon, openApps }: LayoutView) => {
      setPicked(null);
      setEdit({ id, look: { name, icon, openApps } });
      setOpen(true);
    },
    save,
    close: () => setOpen(false),
  };
}
