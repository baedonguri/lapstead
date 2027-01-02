import type { ReactNode } from "react";
import type { LayoutView } from "../bridge";
import { ArrangeMap, LeavingWindow, MapWindow, MonitorMap, Overlay } from "../design";
import { mainOf } from "./arrange";
import { ARROWS, monitorOf } from "./geometry";
import { layoutItems, type Item } from "./items";
import { isExternal } from "./setups";
import { useStored } from "./store";
import { usePlace } from "./usePlacing";
import type { Basics, Pins, Placing, Shown, Workspaces } from "./useScreen";

/** `caption` is the line right under the displays. */
type Props<S> = { screen: S; caption: ReactNode };

type MapScreen = Basics & Shown & Pins & Placing & Workspaces;

/** The displays with the windows on them. A step of a drag draws only the window that is dragged and the marks. */
export function WindowMap({ screen, caption }: Props<MapScreen>) {
  const { t, area, items, visible, drawn, shown, focus, isEmpty } = screen;
  const { map, fitRef, zoom, addDisplays, drag, layout, pictures } = screen;
  const target = useStored(drag.live, (live) => live?.target);
  const dragged = useStored(drag.live, (live) => (live && !live.outside ? live.key : null));
  // A window dragged in from the list may not be on the map yet.
  const onMap = dragged ? items.filter((i) => visible.includes(i) || i.key === dragged) : visible;
  return (
    <MonitorMap
      ref={map}
      fitRef={fitRef}
      caption={caption}
      back={focus && { label: t.zoomOut, onBack: () => zoom(null) }}
      area={area}
      monitors={shown.map((m) => ({
        key: m.key,
        name: m.name,
        laptop: !isExternal(m),
        rect: m.frame,
        size: `${m.frame.w} × ${m.frame.h}`,
        picture: pictures[layout?.wallpapers[m.key] ?? ""],
        target: target === m.key,
        hint: isEmpty ? t.addDisplays(drawn.length) : t.zoomIn(m.name),
        ghost: isEmpty,
        onPick: isEmpty ? addDisplays : drawn.length > 1 && !focus ? () => zoom(m.key) : undefined,
      }))}
    >
      {onMap.map(
        (w) =>
          w.home && (
            <Overlay
              key={`home-${w.key}`}
              kind="home"
              area={area}
              rect={w.home}
              on={monitorOf(w.home, shown)?.key}
              text={t.savedPlace(w.app)}
            />
          ),
      )}
      {onMap.map((w) => (
        <WindowOnMap key={w.key} screen={screen} window={w} />
      ))}
      <Marks screen={screen} />
    </MonitorMap>
  );
}

function WindowOnMap({ screen, window: w }: { screen: MapScreen; window: Item }) {
  const { t, area, focus, icons, selected, hovered, drag, toggle, remove, onWindowKey } = screen;
  const isPointedAt = useStored(hovered, (key) => key === w.key);
  const dragged = useStored(drag.live, (live) => (live?.key === w.key && !live.outside ? live.rect : null));
  const place = usePlace(screen, w);
  const rect = dragged ?? place;
  return (
    <MapWindow
      area={area}
      rect={rect}
      on={w.monitor}
      app={w.app}
      icon={icons[w.bundleId]}
      title={w.title}
      detail={focus && `${Math.round(rect.w)} × ${Math.round(rect.h)}`}
      pinned={w.pinned}
      away={w.away}
      moved={!!w.home}
      selected={w.key === selected || !!dragged}
      lit={isPointedAt}
      dragging={!!dragged}
      onStart={(e, edge) => drag.start(e, w.key, rect, edge)}
      onMove={drag.move}
      onEnd={drag.end}
      onKey={(e) => onWindowKey(e, w)}
      onHover={(on) => hovered.set(on ? w.key : null)}
      edit={{
        keepsSize: w.fullScreen,
        pinLabel: (w.pinned ? t.dontSave : t.savePosition)(w.app),
        onPin: () => (w.pinned ? remove(w) : toggle(w)),
      }}
    />
  );
}

/** Where a window would go: with what is pointed at in the panel, or with the drag that is going on. */
function Marks({ screen }: { screen: MapScreen }) {
  const { t, area, drag } = screen;
  const live = useStored(drag.live, (now) => now);
  const preview = useStored(screen.preview, (rects) => rects);
  if (!live) return preview.map((rect, i) => <Overlay key={i} kind="zone" area={area} rect={rect} />);
  return (
    <>
      {live.zone && <Overlay kind="zone" area={area} rect={live.zone} />}
      {live.guides.map((g) => (
        <Overlay
          key={g.axis}
          kind="guide"
          area={area}
          rect={g.axis === "x" ? { x: g.at, y: area.y, w: 0, h: area.h } : { x: area.x, y: g.at, w: area.w, h: 0 }}
        />
      ))}
      {live.size && (
        <Overlay
          kind="label"
          area={area}
          rect={live.zone ?? live.rect}
          text={[live.tile && t.tiles[live.tile], live.size].filter(Boolean).join("  ")}
        />
      )}
    </>
  );
}

/** The displays alone, to say where they stand. */
export function DisplayMap({ screen, caption, layout }: Props<Basics & Shown & Workspaces> & { layout: LayoutView }) {
  const { t, real, visible, icons, map, fitRef, arranging, pictures } = screen;
  const live = arranging.landing(useStored(arranging.drag, (drag) => drag));
  /** The same windows where the displays really are, without the space for their names. */
  const leaving = layoutItems(
    layout,
    real.map((m) => ({ ...m, dx: 0, dy: 0 })),
  ).filter((i) => visible.some((w) => w.key === i.key));
  return (
    <ArrangeMap
      ref={map}
      fitRef={fitRef}
      caption={caption}
      area={arranging.area}
      mainLabel={t.mainDisplay}
      zone={live?.landed.find((m) => m.key === live?.key)?.frame}
      displays={arranging.draft.map((m) => {
        const isDragged = live?.key === m.key;
        const frame = live?.landed.find((l) => l.key === m.key)?.frame ?? m.frame;
        return {
          key: m.key,
          name: m.name,
          size: `${m.frame.w} × ${m.frame.h}`,
          picture: pictures[layout.wallpapers[m.key] ?? ""],
          rect: isDragged ? live!.rect : frame,
          main: m.key === mainOf(real),
          dragging: isDragged,
        };
      })}
      onStart={arranging.start}
      onMove={arranging.move}
      onEnd={arranging.end}
      onKey={(e, key) => {
        const step = ARROWS[e.key];
        if (!step) return;
        e.preventDefault();
        arranging.nudge(key, [Math.sign(step[0]), Math.sign(step[1])]);
      }}
    >
      {leaving.map((w) => (
        <LeavingWindow
          key={w.key}
          area={arranging.area}
          rect={w.rect}
          on={w.monitor}
          app={w.app}
          icon={icons[w.bundleId]}
          pinned={w.pinned}
          away={w.away}
        />
      ))}
    </ArrangeMap>
  );
}
