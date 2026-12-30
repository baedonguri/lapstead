import { Text } from "@radix-ui/themes";
import { useEffect, useRef, type ReactNode, type RefObject } from "react";
import { AppIcon } from "./basics";
import { prepareDesk, SHAPES, type Scene, type Shape } from "./drawDesk";
import logo from "./icon.png";
import type { Mood } from "./moods";

/** How long the windows take to come in, in milliseconds. */
const ARRIVAL = 1300;
const LOGO = "logo";

/** Null for an icon that can't be read. The picture is fine without it. */
const load = async (src: string) => {
  const image = new Image();
  image.src = src;
  return image.decode().then(
    () => image,
    () => null,
  );
};

type DeskPictureProps = {
  ref: RefObject<HTMLCanvasElement | null>;
  scene: Scene;
  mood: Mood;
  shape: Shape;
  /** By the `app` of a window. */
  icons: Record<string, string>;
  name: string;
  link: string;
  label: string;
};

/** The picture of a desk. What is on this canvas is what gets shared. */
export function DeskPicture({ ref, scene, mood, shape, icons, name, link, label }: DeskPictureProps) {
  const loaded = useRef(new Map<string, HTMLImageElement | null>());
  /** The windows only come in once, not again for every choice. */
  const hasArrived = useRef(false);
  useEffect(() => {
    let frame = 0;
    let isGone = false;
    const start = async () => {
      const images = loaded.current;
      const missing = Object.entries({ ...icons, [LOGO]: logo }).filter(([id]) => !images.has(id));
      await Promise.all(missing.map(async ([id, src]) => images.set(id, await load(src))));
      if (isGone || !ref.current) return;
      const found = Object.fromEntries([...images].flatMap(([id, image]) => (image ? [[id, image]] : [])));
      const draw = prepareDesk(ref.current, scene, { mood, shape, icons: found, logo: found[LOGO], name, link });
      if (hasArrived.current || matchMedia("(prefers-reduced-motion: reduce)").matches) return draw(1);
      const began = performance.now();
      const step = (now: number) => {
        const progress = Math.min(1, Math.max(0, now - began) / ARRIVAL);
        draw(progress);
        if (progress < 1) frame = requestAnimationFrame(step);
        else hasArrived.current = true;
      };
      frame = requestAnimationFrame(step);
    };
    void start();
    return () => {
      isGone = true;
      cancelAnimationFrame(frame);
    };
  }, [ref, scene, mood, shape, icons, name, link]);
  const { width, height } = SHAPES[shape];
  return (
    <div className="desk-picture">
      <canvas ref={ref} width={width} height={height} role="img" aria-label={label} />
    </div>
  );
}

/** Which apps are in it. One that is off stays here in gray. */
export const AppPicks = ({
  label,
  apps,
  onPick,
}: {
  label: string;
  apps: { id: string; name: string; icon?: string; on: boolean }[];
  onPick: (id: string) => void;
}) => (
  <div className="app-picks" role="group" aria-label={label}>
    {apps.map((a) => (
      <button
        key={a.id}
        type="button"
        title={a.name}
        aria-label={a.name}
        aria-pressed={a.on}
        onClick={() => onPick(a.id)}
      >
        <AppIcon src={a.icon} />
      </button>
    ))}
  </div>
);

/** Why the picture did not get out, next to the buttons for that. */
export const Failure = ({ children }: { children: ReactNode }) => (
  <Text size="2" color="amber" role="alert" className="failure">
    {children}
  </Text>
);
