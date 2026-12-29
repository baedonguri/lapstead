import { useEffect, useState } from "react";
import { EmptyText, Panel, PanelTitle, Rows, Views, WindowRow } from "../design";
import { DisplayDetails, LayoutDetails, WindowDetails } from "./Details";
import { monitorOf } from "./geometry";
import type { Item } from "./items";
import { useStored } from "./store";
import type { Basics, Pins, Placing, Shown, Workspaces } from "./useScreen";
import { noteOf } from "./words";

/** The right panel: the list of windows, or the details of what was clicked. */
export function WindowPanel({ screen }: { screen: Basics & Shown & Pins & Placing & Workspaces }) {
  const { t, layout, items, drawn, picked, focus, detailed, setDetailed, arranging, preview } = screen;
  const [allPlaces, setAllPlaces] = useState(false);
  // What was pointed at may be gone without the pointer leaving it.
  useEffect(() => preview.set([]), [picked?.key, focus?.key, detailed, preview]);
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
          view={detailed ? "details" : "list"}
          views={[
            ["list", t.windowList],
            ["details", t.details],
          ]}
          onPick={(view) => setDetailed(view === "details")}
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
