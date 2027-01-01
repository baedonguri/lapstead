// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, test } from "vitest";
import type { LayoutView } from "../bridge";
import { useRooms } from "./useRooms";

const layout = (id: string, more: Partial<LayoutView> = {}) =>
  ({ id, saved: true, isDefault: false, ...more }) as LayoutView;
const [laptop, home, office] = [layout("laptop", { isDefault: true }), layout("home"), layout("office")];

const start = (layouts: LayoutView[]) => renderHook((now: LayoutView[]) => useRooms(now), { initialProps: layouts });
beforeEach(() => localStorage.clear());
afterEach(cleanup);

test("workspaces differ, and the next one gets a room that is still free", () => {
  const { result } = start([laptop, home, office]);
  expect(["laptop", "home", "office"].map(result.current.roomOf)).toEqual(["green", "wood", "white"]);
  expect(result.current.nextRoom).toBe("red");
});

test("a room stays when others are deleted, and comes back with a deleted workspace", () => {
  const { result, rerender } = start([laptop, home, office]);
  act(() => result.current.setRoom("home", "red"));
  rerender([laptop, office]);
  expect(result.current.roomOf("office")).toBe("white");
  rerender([laptop, home, office]);
  expect(result.current.roomOf("home")).toBe("red");
});

test("displays nobody saved yet keep no room", () => {
  start([laptop, layout("new", { saved: false })]);
  expect(JSON.parse(localStorage.getItem("rooms")!)).toEqual({ laptop: "green" });
});

test("what can't be read or is no room is passed over", () => {
  for (const kept of ["{", "null", "7", '{"home":"blue","office":"red"}']) {
    cleanup();
    localStorage.setItem("rooms", kept);
    const { result } = start([home, office]);
    expect([result.current.roomOf("home"), result.current.roomOf("office")]).toEqual([
      "wood",
      kept.includes("office") ? "red" : "white",
    ]);
  }
});
