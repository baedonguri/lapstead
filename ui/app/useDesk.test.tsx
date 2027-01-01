// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import type { AppState, Desk } from "../bridge";
import { useDesk } from "./useDesk";

const at = (revision: number): AppState => ({
  revision,
  hasAccess: true,
  storeError: null,
  settingsError: null,
  monitors: [],
  layouts: [],
  soundOutputs: [],
  canUndo: true,
  settings: {
    auto: "on",
    animate: true,
    place: true,
    magnet: true,
    throw: false,
    shake: false,
    shortcuts: {},
    updates: false,
  },
  refusedShortcuts: [],
  version: "0.1.0",
  update: null,
});

/** A desk that answers every request with whatever revision is current. */
function setup() {
  const now = { revision: 1, push: (_: AppState) => {} };
  const desk = {
    ask: async () => ({ state: at(now.revision), value: null }),
    onState: (listener: (state: AppState) => void) => ((now.push = listener), () => {}),
  } as unknown as Desk;
  return { now, ...renderHook(() => useDesk(desk)) };
}
afterEach(cleanup);

test("an older state never replaces a newer one", async () => {
  const { now, result } = setup();
  await act(async () => {});
  act(() => now.push(at(5)));
  await act(() => result.current.run(Promise.resolve({ state: at(4), value: null })));
  expect(result.current.state?.revision).toBe(5);
});

test("a later change clears a message whose Undo would take back the wrong thing", async () => {
  const { result } = setup();
  await act(() => result.current.run(Promise.resolve({ state: at(2), value: null }), { say: "Unpinned.", undo: true }));
  expect(result.current.message).toEqual({ text: "Unpinned.", undo: true });
  await act(() => result.current.run(Promise.resolve({ state: at(3), value: null })));
  expect(result.current.message).toBeNull();
});

test("a failure is shown and the state is read again", async () => {
  const { now, result } = setup();
  await act(async () => {});
  now.revision = 7;
  await act(() => result.current.run(Promise.reject({ code: "moveRefused" })));
  expect(result.current.message).toEqual({ error: { code: "moveRefused" } });
  expect(result.current.state?.revision).toBe(7);
});
