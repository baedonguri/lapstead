import { CheckIcon } from "@phosphor-icons/react";
import { Text } from "@radix-ui/themes";
import { useCallback, useEffect, useImperativeHandle, useRef, type ReactNode, type Ref } from "react";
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

export type Exporter = {
  /** The finished picture as a PNG, also while the windows on screen still come in. Null when that fails. */
  png: () => Promise<Blob | null>;
};

type DeskPictureProps = {
  ref?: Ref<Exporter>;
  scene: Scene;
  mood: Mood;
  shape: Shape;
  /** By the `app` of a window. */
  icons: Record<string, string>;
  /** The app and where to find it, for a picture that leaves the app. */
  name?: string;
  link?: string;
  /** The dark parts of a QR code, by row. */
  code?: boolean[][];
  label: string;
};

/** The picture of a desk, as it will be shared. */
export function DeskPicture({ ref, scene, mood, shape, icons, name, link, code, label }: DeskPictureProps) {
  const shown = useRef<HTMLCanvasElement>(null);
  /** By address, so that nothing is read twice. */
  const images = useRef(new Map<string, ReturnType<typeof load>>());
  /** When the windows began to come in. They do that once, whatever is chosen meanwhile. */
  const began = useRef<number | null>(null);

  const prepare = useCallback(
    async (canvas: HTMLCanvasElement) => {
      const read = async ([id, src]: [string, string]) => {
        if (!images.current.has(src)) images.current.set(src, load(src));
        const image = await images.current.get(src);
        return image ? [[id, image] as const] : [];
      };
      const { [LOGO]: mark, ...found } = Object.fromEntries(
        (await Promise.all(Object.entries({ ...icons, [LOGO]: logo }).map(read))).flat(),
      );
      const signature = name && link ? { logo: mark, name, link } : undefined;
      return prepareDesk(canvas, scene, { mood, shape, icons: found, signature, code });
    },
    [scene, mood, shape, icons, name, link, code],
  );

  useImperativeHandle(ref, () => ({
    png: async () => {
      const canvas = document.createElement("canvas");
      ({ width: canvas.width, height: canvas.height } = SHAPES[shape]);
      (await prepare(canvas))(1);
      return new Promise((done) => canvas.toBlob(done, "image/png"));
    },
  }));

  useEffect(() => {
    let frame = 0;
    let isGone = false;
    void prepare(shown.current!).then((draw) => {
      if (isGone) return;
      if (matchMedia("(prefers-reduced-motion: reduce)").matches) return draw(1);
      const step = (now: number) => {
        began.current ??= now;
        const progress = Math.min(1, (now - began.current) / ARRIVAL);
        draw(progress);
        if (progress < 1) frame = requestAnimationFrame(step);
      };
      frame = requestAnimationFrame(step);
    });
    return () => {
      isGone = true;
      cancelAnimationFrame(frame);
    };
  }, [prepare]);

  const { width, height } = SHAPES[shape];
  return (
    <div className="desk-picture">
      <canvas ref={shown} width={width} height={height} role="img" aria-label={label} />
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
        {a.on && (
          <span className="tick">
            <CheckIcon size={8} weight="bold" />
          </span>
        )}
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
