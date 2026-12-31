import { useEffect, useMemo, useRef, useState } from "react";
import type { DeskError, LayoutView } from "../bridge";
import {
  AppPicks,
  Button,
  Choice,
  DeskPicture,
  Failure,
  Modal,
  Setting,
  Toggle,
  type Exporter,
  type Mood,
  type Shape,
} from "../design";
import { codeOf } from "./qr";
import { sceneOf } from "./scene";
import { errorText } from "./strings/errors";
import type { Basics } from "./useScreen";

const NAME = "Lapstead";
/** Leads whoever sees the picture to the app. */
const LINK = "github.com/baedonguri/lapstead";
/** How long the button says that the picture was copied, in milliseconds. */
const COPIED = 2000;

/** `layout` is a copy from when the dialog opened, so the picture is not drawn again for every window that moves. */
type Props = { screen: Basics; layout: LayoutView; icons: Record<string, string>; onClose: () => void };

/** A picture of the desk to show others. Of everything that is saved it has only the displays and the app icons. */
export function PictureDialog({ screen, layout: l, icons: large, onClose }: Props) {
  const { t, desk, icons: small } = screen;
  const words = t.picture;
  // The ones from the map stand in until the large ones are there.
  const icons = useMemo(() => ({ ...small, ...large }), [small, large]);
  const picture = useRef<Exporter>(null);
  const [mood, setMood] = useState<Mood>("sunset");
  const [shape, setShape] = useState<Shape>("wide");
  /** Apps that are left out. */
  const [without, setWithout] = useState<string[]>([]);
  const [hasCode, setHasCode] = useState(true);
  /** The code of the desk with these apps. Null when it doesn't fit into a picture. */
  const [made, setMade] = useState<{ apps: string; code: boolean[][] | null } | null>(null);
  /** Until the picture is out. The file dialog doesn't block the window, so this keeps a second one away. */
  const [isBusy, setIsBusy] = useState(false);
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
  const kept = [...apps.keys()].filter((id) => !without.includes(id)).join("\n");
  const { id } = l;
  useEffect(() => {
    if (!hasCode) return;
    let isGone = false;
    const show = (code: boolean[][] | null) => !isGone && setMade({ apps: kept, code });
    desk
      .ask({ type: "shareDesk", layout: id, apps: kept.split("\n") })
      .then(({ value }) => codeOf(value))
      .then(show, () => show(null));
    return () => {
      isGone = true;
    };
  }, [desk, id, kept, hasCode]);
  /** The code on screen still belongs to the choice before, so the picture can't leave yet. */
  const isWaiting = hasCode && made?.apps !== kept;
  const code = hasCode ? made?.code : undefined;
  const pick = (id: string) => setWithout(without.includes(id) ? without.filter((w) => w !== id) : [...without, id]);
  const share = async (send: (png: Blob) => Promise<void>) => {
    setError(null);
    setIsBusy(true);
    try {
      const png = await picture.current!.png();
      if (!png) {
        setError({ code: "pictureFailed" } satisfies DeskError);
        return false;
      }
      await send(png);
      return true;
    } catch (e) {
      setError(e);
      return false;
    } finally {
      setIsBusy(false);
    }
  };

  return (
    <Modal open title={words.title} close={t.close} width="760px" onClose={onClose}>
      <DeskPicture
        ref={picture}
        scene={scene}
        mood={mood}
        shape={shape}
        icons={icons}
        name={NAME}
        link={LINK}
        code={code ?? undefined}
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
        <Setting label={words.code} hint={code === null ? words.codeTooLarge : words.codeHint}>
          <Toggle label={words.code} on={hasCode} onChange={setHasCode} />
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
        <Button large disabled={isBusy || isWaiting} onClick={() => void share((png) => desk.savePicture(png))}>
          {words.save}
        </Button>
        <Button
          primary
          disabled={isBusy || isWaiting}
          onClick={() => void share((png) => desk.copyPicture(png)).then(setCopied)}
        >
          {copied ? words.copied : words.copy}
        </Button>
      </div>
    </Modal>
  );
}
