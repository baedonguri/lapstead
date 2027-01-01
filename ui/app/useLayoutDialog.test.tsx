// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import type { Desk, LayoutView, Request } from "../bridge";
import { useLayoutDialog } from "./useLayoutDialog";

const office: LayoutView = {
  id: "1",
  name: "Office",
  icon: null,
  openApps: false,
  isDefault: false,
  saved: true,
  borrowedFrom: null,
  fitting: null,
  connected: false,
  displaysMoved: false,
  sound: null,
  muted: false,
  silent: false,
  wallpapers: {},
  oneWayWallpapers: [],
  surroundingsDiffer: false,
  shared: null,
  monitors: [],
  pins: [],
  open: [],
};

function setup({ fails = false } = {}) {
  const sent: unknown[] = [];
  const desk = { ask: async (request: Request) => sent.push(request) } as unknown as Desk;
  const run = async (request: Promise<unknown>) => (await request, fails ? undefined : "new");
  const created: string[] = [];
  const chosen: unknown[] = [];
  const rooms = {
    roomOf: () => "wood" as const,
    nextRoom: "red" as const,
    setRoom: (id: string, room: string) => void chosen.push([id, room]),
  };
  const hook = renderHook(() =>
    useLayoutDialog(
      desk,
      run as never,
      [office, { ...office, id: "2", name: "Desk" }],
      (id) => created.push(id),
      rooms,
    ),
  );
  return { sent, created, chosen, dialog: hook.result };
}
afterEach(cleanup);

test("only a free name is needed, and closing keeps the draft until it is saved", async () => {
  const { sent, created, dialog } = setup();
  const name = (name: string) => act(() => dialog.current.setLook({ ...dialog.current.look, name }));
  act(() => dialog.current.startNew());
  expect(dialog.current.ready).toBe(false);
  name(" office ");
  expect([dialog.current.taken, dialog.current.ready]).toEqual([true, false]);
  name("Meeting");
  act(() => dialog.current.close());
  act(() => dialog.current.startEdit(office));
  expect(dialog.current.look.name).toBe("Office");
  act(() => dialog.current.startNew());
  expect([dialog.current.look.name, dialog.current.ready]).toEqual(["Meeting", true]);
  await act(() => dialog.current.save());
  expect(sent).toEqual([{ type: "createLayout", look: { name: "Meeting", icon: null, openApps: false } }]);
  expect([created, dialog.current.look.name]).toEqual([["new"], ""]);
});

test("a layout can keep its own name", async () => {
  const { sent, dialog } = setup();
  act(() => dialog.current.startEdit(office));
  expect(dialog.current.ready).toBe(true);
  act(() => dialog.current.setLook({ ...dialog.current.look, icon: "code" }));
  await act(() => dialog.current.save());
  expect(sent).toEqual([{ type: "editLayout", layout: "1", look: { name: "Office", icon: "code", openApps: false } }]);
});

test("another room alone is not a change to undo, and one goes with a change only when that worked", async () => {
  for (const fails of [false, true]) {
    const { sent, chosen, dialog } = setup({ fails });
    act(() => dialog.current.startEdit(office));
    act(() => dialog.current.setRoom("green"));
    await act(() => dialog.current.save());
    expect([sent, chosen]).toEqual([[], [["1", "green"]]]);
    act(() => dialog.current.startEdit(office));
    act(() => dialog.current.setLook({ ...dialog.current.look, name: "Work" }));
    act(() => dialog.current.setRoom("red"));
    await act(() => dialog.current.save());
    expect([sent.length, chosen.length]).toEqual([1, fails ? 1 : 2]);
  }
});

test("the dialog and what was typed stay when saving fails", async () => {
  for (const fails of [true, false]) {
    const { dialog } = setup({ fails });
    for (const begin of [() => dialog.current.startEdit(office), () => dialog.current.startNew()]) {
      act(begin);
      act(() => dialog.current.setLook({ ...dialog.current.look, name: "Work" }));
      await act(() => dialog.current.save());
      const typed = dialog.current.open ? dialog.current.look.name : null;
      expect(typed).toBe(fails ? "Work" : null);
    }
  }
});

test("an answer that comes late leaves a dialog alone that was opened meanwhile", async () => {
  const { dialog, created } = setup();
  for (const begin of [() => dialog.current.startEdit(office), () => dialog.current.startNew()]) {
    act(begin);
    act(() => dialog.current.setLook({ ...dialog.current.look, name: "Work" }));
    await act(async () => {
      const saved = dialog.current.save();
      dialog.current.close();
      dialog.current.startEdit({ ...office, id: "2", name: "Desk" });
      dialog.current.setRoom("white");
      await saved;
    });
    expect([dialog.current.open, dialog.current.look.name, dialog.current.room]).toEqual([true, "Desk", "white"]);
  }
  expect(created).toEqual(["new"]);
  act(() => dialog.current.startNew());
  expect(dialog.current.look.name).toBe("");
});
