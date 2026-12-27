// @vitest-environment jsdom
import { act, cleanup, renderHook, waitFor } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import type { Desk } from "../bridge";
import { useLogin } from "./useLogin";

afterEach(cleanup);

test("the login setting comes from macOS, and a refusal leaves it as it was", async () => {
  let real: boolean | null = false;
  const desk = {
    opensAtLogin: async () => real,
    setOpensAtLogin: async (on: boolean) => {
      if (!on) throw { code: "loginRefused" };
      return (real = on);
    },
  } as unknown as Desk;
  const { result, rerender } = renderHook(({ open }) => useLogin(desk, open), { initialProps: { open: true } });
  await act(() => result.current.change(true));
  expect(result.current).toMatchObject({ on: true, failed: null });
  await act(() => result.current.change(false));
  expect(result.current).toMatchObject({ on: true, failed: { code: "loginRefused" } });
  real = null; // Turned off in System Settings meanwhile.
  rerender({ open: false });
  rerender({ open: true });
  await waitFor(() => expect(result.current).toMatchObject({ on: null, failed: null }));
});
