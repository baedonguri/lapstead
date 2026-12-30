import { useCallback } from "react";
import type { Desk } from "../bridge";
import { useImages } from "./useImages";

/** Pixels that are enough for the map on a Retina screen, and for the picture of a desk, where icons are larger. */
export const ON_MAP = 128;
export const IN_PICTURE = 256;

/** App icons by bundle ID, about `size` pixels wide. */
export function useIcons(desk: Desk, bundleIds: string[], size: number): Record<string, string> {
  const load = useCallback((bundleId: string) => desk.appIcon(bundleId, size), [desk, size]);
  return useImages(load, bundleIds);
}
