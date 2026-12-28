import { useState } from "react";
import type { Desk, LayoutView, Look } from "../bridge";
import type { useDesk } from "./useDesk";

const BLANK: Look = { name: "", icon: null, openApps: false };

/** The dialog that adds a layout or edits one. Closing it keeps a new layout's draft, so a stray click loses nothing. */
export function useLayoutDialog(
  desk: Desk,
  run: ReturnType<typeof useDesk>["run"],
  layouts: LayoutView[],
  onCreated: (id: string) => void,
) {
  const [draft, setDraft] = useState(BLANK);
  const [edit, setEdit] = useState<{ id: string; look: Look } | null>(null);
  const [open, setOpen] = useState(false);
  const look = edit?.look ?? draft;

  const name = look.name.trim();
  const taken = layouts.some((l) => l.id !== edit?.id && l.name.toLowerCase() === name.toLowerCase());

  const save = async () => {
    setOpen(false);
    if (edit) return void run(desk.ask({ type: "editLayout", layout: edit.id, look }));
    const id = await run(desk.ask({ type: "createLayout", look }));
    if (!id) return;
    setDraft(BLANK);
    onCreated(id);
  };
  return {
    open,
    editing: edit !== null,
    look,
    taken,
    ready: !!name && !taken,
    setLook: (next: Look) => (edit ? setEdit({ ...edit, look: next }) : setDraft(next)),
    startNew: () => {
      setEdit(null);
      setOpen(true);
    },
    startEdit: ({ id, name, icon, openApps }: LayoutView) => {
      setEdit({ id, look: { name, icon, openApps } });
      setOpen(true);
    },
    save,
    close: () => setOpen(false),
  };
}
