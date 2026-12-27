import { MiniMap } from "../design";
import { bounds } from "./geometry";
import type { Screen } from "./useScreen";

type Props = { screen: Screen; label: string; current: string; onPick: (key: string) => void };

/** Chooses a display of the open layout on a small picture of all of them. */
export const DisplayPicker = ({ screen: { real }, label, current, onPick }: Props) => (
  <MiniMap
    label={label}
    area={bounds(real.map((m) => m.frame))}
    displays={real.map((m) => ({ key: m.key, name: m.name, rect: m.frame, current: m.key === current }))}
    onPick={onPick}
  />
);
