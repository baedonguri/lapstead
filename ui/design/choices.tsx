import { Text } from "@radix-ui/themes";
import { useEffect, useRef } from "react";
import { Caption } from "./head";
import { DeskScene, type Room, type SceneDisplay } from "./rooms";

type Choice = {
  key: string;
  name: string;
  room: Room;
  scene: SceneDisplay[];
  picked: boolean;
  /** A word beside the name. */
  note?: string;
};

type Props = {
  label: string;
  choices: Choice[];
  /** The line below them. */
  text: string;
  failed: boolean;
  onPick: (key: string) => void;
};

/** Workspaces side by side as pictures, one of them picked. */
export function LayoutChoices({ label, choices, text, failed, onPick }: Props) {
  const picked = useRef<HTMLButtonElement>(null);
  const key = choices.find((c) => c.picked)?.key;
  // With more of them than fit, the keys may pick one out of sight.
  useEffect(() => picked.current?.scrollIntoView({ block: "nearest" }), [key]);
  return (
    <div className="choices">
      <div role="group" aria-label={label}>
        {choices.map((c) => (
          <button
            key={c.key}
            ref={c.picked ? picked : undefined}
            type="button"
            aria-pressed={c.picked}
            title={c.name}
            onClick={() => onPick(c.key)}
          >
            <span className="scene-box">
              <DeskScene room={c.room} displays={c.scene} />
            </span>
            <span className="choice-name">
              <Text size="2" weight="medium" truncate>
                {c.name}
              </Text>
              {c.note && (
                <Text size="1" color="gray">
                  {c.note}
                </Text>
              )}
            </span>
          </button>
        ))}
      </div>
      <Caption text={text} failed={failed} />
    </div>
  );
}
