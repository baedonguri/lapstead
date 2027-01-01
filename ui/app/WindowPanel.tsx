import { useEffect, useState } from "react";
import {
  AppIcon,
  BackButton,
  Beside,
  EmptyText,
  LooseWindows,
  Panel,
  PanelTitle,
  Rows,
  Views,
  WindowRow,
} from "../design";
import { DisplayDetails, LayoutDetails, WindowDetails } from "./Details";
import { monitorOf } from "./geometry";
import type { Item } from "./items";
import { useStored } from "./store";
import type { Basics, Pins, Placing, Shown, Workspaces } from "./useScreen";
import { noteOf } from "./words";

/** The right panel: the windows, as a list or the one that was clicked, and what is set for the whole workspace. */
export function WindowPanel({ screen }: { screen: Basics & Shown & Pins & Placing & Workspaces }) {
  const { t, layout, items, drawn, picked, focus, detailed, setDetailed, arranging, preview, hovered, zoom } = screen;
  const isWorkspace = detailed && !picked && !focus;
  const [allPlaces, setAllPlaces] = useState(false);
  // What was pointed at may be gone without the pointer leaving it.
  useEffect(() => {
    preview.set([]);
    hovered.set(null);
  }, [picked?.key, focus?.key, detailed, preview, hovered]);
  /** Saved windows stand by their display, in the order of the picture. The others go by name alone. */
  const placeInList = (w: Item) => (w.pinned ? drawn.indexOf(monitorOf(w.home ?? w.rect, drawn)!) : 0);
  const byName = items.toSorted((a, b) => a.app.localeCompare(b.app) || a.title.localeCompare(b.title));
  const listed = byName.toSorted((a, b) => placeInList(a) - placeInList(b));
  return (
    <Panel
      side="right"
      label={t.windowsPanel}
      resting={arranging.on}
      head={
        <Views
          label={t.windowsPanel}
          view={isWorkspace ? "workspace" : "list"}
          views={[
            ["list", t.windowList],
            ["workspace", t.workspaceSettings],
          ]}
          onPick={(view) => {
            // The workspace is all of its displays, so nothing stays picked.
            if (view === "workspace") zoom(null);
            setDetailed(view === "workspace");
          }}
        />
      }
    >
      {!detailed && (
        <Rows>
          {[
            { title: t.savedWindows, windows: listed.filter((w) => w.pinned) },
            { title: t.otherWindows, windows: listed.filter((w) => !w.pinned) },
          ].flatMap(({ title, windows }) =>
            windows.length
              ? [
                  <PanelTitle key={title} detail={`${windows.length}`}>
                    {title}
                  </PanelTitle>,
                  ...windows.map((w) => <Row key={w.key} screen={screen} window={w} />),
                ]
              : [],
          )}
        </Rows>
      )}
      {!detailed && !listed.length && <EmptyText>{t.noWindows}</EmptyText>}
      {detailed && !isWorkspace && <BackButton label={t.windowList} onClick={() => setDetailed(false)} />}
      {detailed && layout && (
        <div className="details">
          {picked ? (
            <WindowDetails
              screen={screen}
              window={picked}
              allPlaces={allPlaces}
              onAllPlaces={() => setAllPlaces(!allPlaces)}
            />
          ) : focus ? (
            <DisplayDetails screen={screen} display={focus} />
          ) : (
            <LayoutDetails screen={screen} layout={layout} />
          )}
        </div>
      )}
    </Panel>
  );
}

/** With the panel closed: the settings of the window that is picked, next to it. Out of the way during a drag. */
export function WindowBeside({ screen }: { screen: Basics & Shown & Pins & Placing }) {
  const { t, picked, preview, drag, clear } = screen;
  const isDragging = useStored(drag.live, (live) => !!live);
  useEffect(() => () => preview.set([]), [picked?.key, preview]);
  if (!picked || isDragging) return null;
  return (
    <Beside key={picked.key} label={picked.app} close={t.close} onClose={clear}>
      <ShortDetails screen={screen} window={picked} />
    </Beside>
  );
}

/** Starts short for every window, so the box opens where it can stay. */
function ShortDetails(p: { screen: Basics & Shown & Pins & Placing; window: Item }) {
  const [allPlaces, setAllPlaces] = useState(false);
  return <WindowDetails {...p} isBox allPlaces={allPlaces} onAllPlaces={() => setAllPlaces(!allPlaces)} />;
}

/** How many windows are named before the rest is only counted. */
const NAMED = 2;

/** With the panel closed: the open windows without a saved position. */
export function LooseList({ screen, onMore }: { screen: Basics & Shown & Pins; onMore: () => void }) {
  const { t, items, icons, busy, blocked, toggle } = screen;
  const loose = items.filter((i) => !i.pinned);
  if (!loose.length) return null;
  return (
    <LooseWindows
      title={t.otherWindows}
      disabled={busy || blocked}
      windows={loose.slice(0, NAMED).map((w) => ({
        key: w.key,
        icon: <AppIcon src={icons[w.bundleId]} />,
        label: t.savePosition(w.app),
        onSave: () => toggle(w),
      }))}
      more={loose.length > NAMED ? { label: t.moreWindows(loose.length - NAMED), onClick: onMore } : undefined}
    />
  );
}

function Row({ screen, window: w }: { screen: Basics & Shown & Pins & Placing; window: Item }) {
  const { t, busy, blocked, icons, items, drag, hovered, selected, select, follow, toggle } = screen;
  const isPointedAt = useStored(hovered, (key) => key === w.key);
  const isTwice = items.some((i) => i !== w && i.app === w.app);
  return (
    <WindowRow
      app={isTwice && w.title ? `${w.app}: ${w.title}` : w.app}
      icon={icons[w.bundleId]}
      title={w.title}
      note={noteOf(screen, w)}
      on={w.pinned}
      moved={!!w.home}
      switchLabel={t.savePosition(w.app)}
      disabled={busy || (!w.pinned && blocked)}
      active={isPointedAt}
      selected={w.key === selected}
      onSelect={() => {
        select(w.key);
        follow(w.monitor);
      }}
      onHover={(on) => hovered.set(on ? w.key : null)}
      onSwitch={() => toggle(w)}
      onGrab={(e) => !blocked && drag.start(e, w.key, w.rect, undefined, true)}
      onMove={drag.move}
      onEnd={drag.end}
    />
  );
}
