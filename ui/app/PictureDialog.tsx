import { useEffect, useMemo, useRef, useState } from "react";
import type { DeskError, LayoutView } from "../bridge";
import { AppPicks, Button, Choice, DeskPicture, Failure, Modal, Setting, type Mood, type Shape } from "../design";
import { sceneOf } from "./scene";
import { errorText } from "./strings/errors";
import type { Basics } from "./useScreen";

const NAME = "Lapstead";
/** Leads whoever sees the picture to the app. */
const LINK = "github.com/baedonguri/lapstead";
/** How long the button says that the picture was copied, in milliseconds. */
const COPIED = 2000;

type Props = { screen: Basics; layout: LayoutView; onClose: () => void };

/** A picture of the desk to show others. Of everything that is saved it has only the displays and the app icons. */
export function PictureDialog({ screen, layout: l, onClose }: Props) {
  const { t, desk, icons } = screen;
  const words = t.picture;
  const canvas = useRef<HTMLCanvasElement>(null);
  const [mood, setMood] = useState<Mood>("sunset");
  const [shape, setShape] = useState<Shape>("wide");
  /** Apps that are left out. */
  const [without, setWithout] = useState<string[]>([]);
  const [copied, setCopied] = useState(false);
  const [error, setError] = useState<unknown>(null);
  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), COPIED);
    return () => clearTimeout(timer);
  }, [copied]);

  const { monitors, pins } = l;
  const scene = useMemo(
    () =>
      sceneOf(
        monitors,
        pins.filter((p) => !without.includes(p.bundleId)),
      ),
    [monitors, pins, without],
  );
  const apps = new Map(pins.map((p) => [p.bundleId, p.app]));
  const pick = (id: string) => setWithout(without.includes(id) ? without.filter((w) => w !== id) : [...without, id]);
  const share = async (send: (png: Blob) => Promise<void>) => {
    setError(null);
    try {
      await send(await pngOf(canvas.current!));
      return true;
    } catch (e) {
      setError(e);
      return false;
    }
  };

  return (
    <Modal open title={words.title} close={t.close} width="760px" onClose={onClose}>
      <DeskPicture
        ref={canvas}
        scene={scene}
        mood={mood}
        shape={shape}
        icons={icons}
        name={NAME}
        link={LINK}
        label={words.title}
      />
      <div className="picture-settings">
        <Setting label={words.mood}>
          <Choice
            label={words.mood}
            value={mood}
            options={[
              ["sunset", words.sunset],
              ["day", words.day],
              ["night", words.night],
            ]}
            onPick={(value) => setMood(value as Mood)}
          />
        </Setting>
        <Setting label={words.shape}>
          <Choice
            label={words.shape}
            value={shape}
            options={[
              ["wide", words.wide],
              ["square", words.square],
            ]}
            onPick={(value) => setShape(value as Shape)}
          />
        </Setting>
        <Setting label={words.apps} hint={words.appsHint}>
          <AppPicks
            label={words.apps}
            apps={[...apps].map(([id, name]) => ({ id, name, icon: icons[id], on: !without.includes(id) }))}
            onPick={pick}
          />
        </Setting>
      </div>
      <div className="dialog-end">
        {error !== null && <Failure>{errorText(t.errors, error)}</Failure>}
        <Button large onClick={() => void share((png) => desk.savePicture(png))}>
          {words.save}
        </Button>
        <Button primary onClick={() => void share((png) => desk.copyPicture(png)).then(setCopied)}>
          {copied ? words.copied : words.copy}
        </Button>
      </div>
    </Modal>
  );
}

const pngOf = (canvas: HTMLCanvasElement) =>
  new Promise<Blob>((resolve, reject) => {
    const failed = { code: "pictureFailed" } satisfies DeskError;
    // oxlint-disable-next-line typescript/prefer-promise-reject-errors -- failures from Rust look the same
    canvas.toBlob((png) => (png ? resolve(png) : reject(failed)), "image/png");
  });
