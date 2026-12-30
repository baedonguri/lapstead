import { useEffect, useRef, useState } from "react";
import type { Desk } from "../bridge";

/** Pixels that are enough for the map on a Retina screen, and for the picture of a desk, where icons are larger. */
export const ON_MAP = 128;
export const IN_PICTURE = 256;

/** App icons by bundle ID, each loaded once. */
export function useIcons(desk: Desk, bundleIds: string[], size: number): Record<string, string> {
  const [icons, setIcons] = useState<Record<string, string>>({});
  const asked = useRef(new Set<string>());
  const wanted = [...new Set(bundleIds)].sort().join("\n");
  useEffect(() => {
    for (const id of wanted.split("\n")) {
      if (!id || asked.current.has(id)) continue;
      asked.current.add(id);
      desk.appIcon(id, size).then(
        (src) => src && setIcons((now) => ({ ...now, [id]: src })),
        () => {},
      );
    }
  }, [desk, wanted, size]);
  return icons;
}
