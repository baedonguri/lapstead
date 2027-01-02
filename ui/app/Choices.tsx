import type { Switching } from "../bridge";
import { LayoutChoices, PeekShell } from "../design";
import type { PeekProps } from "./Peek";
import { sceneOf } from "./setups";
import { errorText } from "./strings/errors";
import { roomsNow } from "./useRooms";
import { useLook } from "./useSettings";

/** The workspaces to pick from while the shortcut is held. Letting go of the keys changes to the picked one. */
export function Choices({
  desk,
  state,
  requests: { run, message },
  icons,
  switching: { choices, inUse, picked, canCancel },
}: PeekProps & { switching: Switching }) {
  const { t, dark } = useLook(desk.system);
  const rooms = roomsNow(state.layouts);
  const layouts = choices.flatMap((id) => state.layouts.filter((l) => l.id === id));
  const how = canCancel ? t.switching.howOrCancel : t.switching.how;
  const text = !state.hasAccess ? t.needAccess : layouts.length > 1 ? how : t.switching.alone;
  return (
    <PeekShell dark={dark}>
      <LayoutChoices
        label={t.layouts}
        choices={layouts.map((l) => ({
          key: l.id,
          name: l.isDefault ? t.laptop : l.name,
          room: rooms[l.id]!,
          scene: sceneOf(l, icons),
          picked: l.id === picked,
          note: l.id === inUse ? t.switching.inUse : undefined,
        }))}
        text={message && "error" in message ? errorText(t.errors, message.error) : text}
        failed={!!message && "error" in message}
        onPick={(layout) => void run(desk.ask({ type: "pickLayout", layout }))}
      />
    </PeekShell>
  );
}
