// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import type { AppState, Desk } from "../bridge";
import { useDesk } from "./useDesk";

const at = (revision: number): AppState => ({
  revision,
  hasAccess: true,
  can: { scene: true, drags: true, peek: true, desks: true, fullScreen: true },
  storeError: null,
  settingsError: null,
  monitors: [],
  layouts: [],
  soundOutputs: [],
  canUndo: true,
  canRedo: false,
  settings: {
    auto: "on",
    animate: true,
    place: true,
    magnet: true,
    throw: false,
    shake: false,
    hide: true,
    shortcuts: {},
    updates: false,
  },
  switching: null,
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
  expect(result.current.message).toEqual({ text: "Unpinned.", undo: true, lasts: false });
  await act(() => result.current.run(Promise.resolve({ state: at(3), value: null })));
  expect(result.current.message).toBeNull();
});

test("a message about something that fell short stays longer, and as long as someone points at it", async () => {
  vi.useFakeTimers();
  try {
    const { result } = setup();
    const say = (fellShort: boolean) =>
      act(() =>
        result.current.run(Promise.resolve({ state: at(2), value: null }), {
          say: "Done.",
          fellShort: () => fellShort,
        }),
      );
    const wait = (ms: number) => act(async () => void vi.advanceTimersByTime(ms));
    await say(false);
    await wait(3100);
    expect(result.current.message).toBeNull();
    await say(true);
    await wait(3100);
    expect(result.current.message).not.toBeNull();
    act(() => result.current.hold(true));
    await wait(20000);
    expect(result.current.message).not.toBeNull();
    act(() => result.current.hold(false));
    await wait(6100);
    expect(result.current.message).toBeNull();
  } finally {
    vi.useRealTimers();
  }
});

test("a failure is shown and the state is read again", async () => {
  const { now, result } = setup();
  await act(async () => {});
  now.revision = 7;
  await act(() => result.current.run(Promise.reject({ code: "moveRefused" })));
  expect(result.current.message).toEqual({ error: { code: "moveRefused" } });
  expect(result.current.state?.revision).toBe(7);
});
