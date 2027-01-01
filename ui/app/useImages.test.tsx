// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { useImages } from "./useImages";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});
const wait = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));

test("an image that did not come is asked for again, but not forever", async () => {
  const load = vi.fn<(name: string) => Promise<string | null>>(async (name) => {
    if (name === "slow" && load.mock.calls.filter(([asked]) => asked === "slow").length < 2) throw new Error("busy");
    return name === "gone" ? null : name;
  });
  const { result } = renderHook(() => useImages(load, ["fast", "slow", "gone"]));
  await wait(0);
  expect(result.current).toEqual({ fast: "fast" });
  await wait(2_000);
  expect(result.current).toEqual({ fast: "fast", slow: "slow" });
  await wait(60_000);
  const times = (name: string) => load.mock.calls.filter(([asked]) => asked === name).length;
  expect([times("fast"), times("slow"), times("gone")]).toEqual([1, 2, 3]);
});
