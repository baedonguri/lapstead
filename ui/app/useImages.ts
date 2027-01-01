import { useEffect, useRef, useState } from "react";

/** When to ask again for an image that did not come, in milliseconds after the time before. The system may be busy. */
const AGAIN = [2_000, 10_000];

/**
 * Images by their name, each loaded once. `load` answers with something an `img` can show, or null. That can mean that
 * there is none, as for an app that is gone, or that it is not ready yet, so it is asked a few times.
 */
export function useImages(load: (name: string) => Promise<string | null>, names: string[]): Record<string, string> {
  const [images, setImages] = useState<Record<string, string>>({});
  const asked = useRef(new Set<string>());
  const timers = useRef(new Set<number>());
  const wanted = [...new Set(names)].sort().join("\n");
  useEffect(() => {
    const ask = async (name: string, times = 0) => {
      const src = await load(name).catch(() => null);
      if (src) return setImages((now) => ({ ...now, [name]: src }));
      const wait = AGAIN[times];
      if (wait === undefined) return;
      const timer = window.setTimeout(() => {
        timers.current.delete(timer);
        void ask(name, times + 1);
      }, wait);
      timers.current.add(timer);
    };
    for (const name of wanted.split("\n")) {
      if (!name || asked.current.has(name)) continue;
      asked.current.add(name);
      void ask(name);
    }
  }, [load, wanted]);
  useEffect(() => {
    const waiting = timers.current;
    return () => waiting.forEach((timer) => clearTimeout(timer));
  }, []);
  return images;
}
