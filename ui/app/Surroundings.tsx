import { useState } from "react";
import type { LayoutView } from "../bridge";
import { EmptyText, Picker, Pictures, Section, Setting, Toggle } from "../design";
import type { Basics } from "./useScreen";

const AS_IS = "";
/** `Picker` takes no empty value. */
const NONE = "none";

type Props = { screen: Basics; layout: LayoutView };

/** Where sound comes out in a layout. */
export function SoundSection({ screen, layout: l }: Props) {
  const { t, desk, state, run, busy, locked } = screen;
  const { sound } = l;
  const isMissing = sound && !state.soundOutputs.some((o) => o.id === sound.id);
  const outputs = isMissing ? [...state.soundOutputs, sound] : state.soundOutputs;
  const pick = (id: string) =>
    void run(desk.ask({ type: "setSound", layout: l.id, sound: outputs.find((o) => o.id === id) ?? null }));
  return (
    <Section title={t.sound}>
      <Picker
        label={t.soundLabel}
        value={sound?.id ?? NONE}
        disabled={busy || locked}
        options={[
          [NONE, t.leaveAsIs],
          ...outputs.map((o): [string, string] => [o.id, isMissing && o === sound ? t.notConnected(o.name) : o.name]),
        ]}
        onPick={pick}
      />
      {isMissing && l.connected && <EmptyText>{t.notConnectedHint}</EmptyText>}
      <Setting label={t.mute}>
        <Toggle
          label={t.mute}
          on={l.silent}
          disabled={busy || locked}
          onChange={(muted) => void run(desk.ask({ type: "setMuted", layout: l.id, muted }))}
        />
      </Setting>
    </Section>
  );
}

const nameOf = (file: string) => file.replace(/^.*[/\\]/, "").replace(/\.\w+$/, "");

/** One picture for all the displays with these keys. */
export function WallpaperSection({ screen, layout: l, displays }: Props & { displays: string[] }) {
  const { t, desk, state, run, fail, pictures, busy, locked } = screen;
  const [choosing, setChoosing] = useState(false);
  const chosen = new Set(displays.map((key) => l.wallpapers[key] ?? AS_IS));
  const only = chosen.size === 1 ? [...chosen][0]! : null;
  /** Whatever was chosen anywhere can be used here, too. */
  const files = [...new Set(state.layouts.flatMap((other) => Object.values(other.wallpapers)))].sort();
  const isOneWay = displays.some((key) => l.oneWayWallpapers.includes(key));
  const hint = isOneWay ? t.wallpaperOneWay : displays.length > 1 && t.wallpaperEach;
  const pick = (file: string | null) =>
    run(desk.ask({ type: "setWallpaper", layout: l.id, monitors: displays, file: file || null }));
  const choose = () => {
    setChoosing(true); // The file dialog leaves this window usable, and one is enough.
    void desk
      .choosePicture()
      .then((file) => file && pick(file), fail)
      .finally(() => setChoosing(false));
  };
  return (
    <Section title={t.wallpaper} value={only === null ? t.wallpapersDiffer : undefined}>
      <Pictures
        disabled={busy || locked || choosing}
        none={{ name: t.leaveAsIs, active: only === AS_IS, onPick: () => void pick(null) }}
        pictures={files.map((file) => ({
          key: file,
          name: nameOf(file),
          src: pictures[file],
          active: only === file,
          onPick: () => void pick(file),
        }))}
        add={{ name: t.choosePicture, onPick: choose }}
      />
      {hint && <EmptyText>{hint}</EmptyText>}
    </Section>
  );
}
