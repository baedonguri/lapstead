import { useEffect, useRef, useState } from "react";

/** Images by their name, each loaded once. `load` answers with something an `img` can show, or null. */
export function useImages(load: (name: string) => Promise<string | null>, names: string[]): Record<string, string> {
  const [images, setImages] = useState<Record<string, string>>({});
  const asked = useRef(new Set<string>());
  const wanted = [...new Set(names)].sort().join("\n");
  useEffect(() => {
    for (const name of wanted.split("\n")) {
      if (!name || asked.current.has(name)) continue;
      asked.current.add(name);
      load(name).then(
        (src) => src && setImages((now) => ({ ...now, [name]: src })),
        () => {},
      );
    }
  }, [load, wanted]);
  return images;
}
