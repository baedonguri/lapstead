import { useEffect, useMemo, useRef } from "react";
import type { AppState, Desk, Rect } from "../bridge";
import { Caption, MapWindow, MonitorMap, Overlay, PeekShell } from "../design";
import { createFollower } from "./follow";
import { bounds, spreadToFit } from "./geometry";
import { layoutItems, toReal, type Item } from "./items";
import { isExternal } from "./setups";
import { useStored } from "./store";
import { errorText } from "./strings/errors";
import { useDesk } from "./useDesk";
import { ON_MAP, useIcons } from "./useIcons";
import { useImages } from "./useImages";
import { useMapDrag } from "./useMapDrag";
import { useLook } from "./useSettings";
import { useSize } from "./useSize";
import { NAME_HEIGHT } from "./useView";

/** The connected displays in small, over the app in front while the shortcut is held. Dragging moves real windows. */
export function Peek({ desk }: { desk: Desk }) {
  const requests = useDesk(desk);
  return requests.state && <Displays desk={desk} state={requests.state} requests={requests} />;
}

type DisplaysProps = { desk: Desk; state: AppState; requests: ReturnType<typeof useDesk> };

function Displays({ desk, state, requests: { run, message } }: DisplaysProps) {
  const { t, dark, snapping } = useLook(desk.system);
  const [fitRef, box] = useSize({ w: 620, h: 300 });
  const map = useRef<HTMLDivElement>(null);
  // Every window on screen is either pinned or open in each layout for these displays.
  const layout = state.layouts.find((l) => l.connected);
  const drawn = spreadToFit(state.monitors, box, NAME_HEIGHT);
  const area = bounds(drawn.map((m) => m.frame));
  const windows = layout ? layoutItems(layout, drawn).filter((w) => w.openId !== undefined) : [];
  const icons = useIcons(
    desk,
    windows.map((w) => w.bundleId),
    ON_MAP,
  );
  const pictures = useImages(desk.smallPicture, Object.values(layout?.wallpapers ?? {}));

  const follower = useMemo(
    () =>
      createFollower(({ id, rect }: { id: number; rect: Rect }, goesOn) => {
        const request = desk.ask({ type: "moveOpen", window: id, rect, goesOn });
        return goesOn ? request : run(request);
      }),
    [desk, run],
  );
  const real = (key: string, rect: Rect) => ({
    id: windows.find((w) => w.key === key)!.openId!,
    rect: toReal(rect, drawn),
  });
  const drag = useMapDrag({
    map,
    area,
    monitors: drawn,
    snapping,
    ignoresOption: true,
    exists: (key) => windows.some((w) => w.key === key),
    others: (key) => windows.filter((w) => w.key !== key).map((w) => w.rect),
    commit: (key, rect) => follower.land(real(key, rect)),
    onMove: (key, rect) => follower.follow(real(key, rect)),
  });
  const letGo = useRef(drag.letGo);
  useEffect(() => void (letGo.current = drag.letGo));
  useEffect(() => desk.onLetGo(() => void letGo.current()), [desk]);
  const target = useStored(drag.live, (live) => live?.target);

  return (
    <PeekShell dark={dark}>
      <MonitorMap
        ref={map}
        fitRef={fitRef}
        area={area}
        caption={
          <Caption
            text={state.hasAccess ? t.peekText : t.needAccess}
            undo={t.undo}
            message={message && "error" in message ? { text: errorText(t.errors, message.error), failed: true } : null}
          />
        }
        monitors={drawn.map((m) => ({
          key: m.key,
          name: m.name,
          laptop: !isExternal(m),
          rect: m.frame,
          size: `${m.frame.w} × ${m.frame.h}`,
          picture: pictures[layout?.wallpapers[m.key] ?? ""],
          target: target === m.key,
        }))}
      >
        {windows.map((w) => (
          <PeekWindow key={w.key} window={w} area={area} icon={icons[w.bundleId]} drag={drag} />
        ))}
      </MonitorMap>
    </PeekShell>
  );
}

type PeekWindowProps = { window: Item; area: Rect; icon?: string; drag: ReturnType<typeof useMapDrag> };

function PeekWindow({ window: w, area, icon, drag }: PeekWindowProps) {
  const dragged = useStored(drag.live, (live) => (live?.key === w.key ? live : null));
  return (
    <>
      <MapWindow
        area={area}
        rect={dragged?.rect ?? w.rect}
        on={w.monitor}
        app={w.app}
        icon={icon}
        title={w.title}
        pinned
        dragging={!!dragged}
        onStart={(e) => drag.start(e, w.key, w.rect)}
        onMove={drag.move}
        onEnd={drag.end}
      />
      {dragged?.zone && <Overlay kind="zone" area={area} rect={dragged.zone} />}
    </>
  );
}
