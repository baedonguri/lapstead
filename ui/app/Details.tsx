import { useState } from "react";
import {
  AppIcon,
  Button,
  DetailHead,
  DisplayMark,
  DisplayRow,
  EmptyText,
  Group,
  More,
  Notice,
  RoomMark,
  Section,
  Setting,
  SizeFields,
  Tiles,
  Toggle,
} from "../design";
import type { LayoutView } from "../bridge";
import { DisplayPicker } from "./DisplayPicker";
import { keepInside, MIN_HEIGHT, MIN_WIDTH, monitorOf, type Monitor } from "./geometry";
import type { Item } from "./items";
import { SoundSection, WallpaperSection } from "./Surroundings";
import { assign, isSplit, splits } from "./splits";
import { RATIOS, tileOf, tileRect, TILES, withRatio } from "./tiles";
import { usePlace } from "./usePlacing";
import type { Basics, Pins, Placing, Shown, Workspaces } from "./useScreen";
import { placeOf, preferredHint } from "./words";

/** From this width of the app window on, the box has two columns next to the list of workspaces. */
const TWO_COLUMNS = 977;

type WindowDetailsProps = {
  screen: Basics & Shown & Pins & Placing;
  window: Item;
  /** In the box next to the window, which has two columns. */
  isBox?: boolean;
  allPlaces: boolean;
  onAllPlaces: () => void;
};

/** Whether the position of a window is saved, and everything that changes it. */
export function WindowDetails({ screen, window, isBox, allPlaces, onAllPlaces }: WindowDetailsProps) {
  const { t, state, busy, blocked, icons, real, drawn, setRect, toggle, preview } = screen;
  const w = { ...window, rect: usePlace(screen, window) };
  const on = monitorOf(w.rect, drawn);
  const canPlace = on && (w.pinned || !blocked);
  const resize = (width: number, height: number) => {
    const size = { w: Math.max(MIN_WIDTH, width), h: Math.max(MIN_HEIGHT, height) };
    if (on) void setRect(w.key, keepInside({ ...w.rect, ...size }, on.visible));
  };
  const hasDisplays = real.length > 1;
  // With room for two columns the size fills the first one, unless the note about a moved window already does. Decided
  // when the box opens, so that nothing in it changes places while it is used.
  const [sizeFirst] = useState(() => isBox && !w.home && innerWidth >= TWO_COLUMNS);
  const size = canPlace && !w.fullScreen && (
    <Section title={t.size}>
      <SizeFields
        key={w.key}
        widthLabel={t.width}
        heightLabel={t.height}
        ratioLabel={t.ratio}
        width={Math.round(w.rect.w)}
        height={Math.round(w.rect.h)}
        onSize={resize}
        ratios={RATIOS.map(([label, ratio]) => ({
          label,
          hint: t.ratioHint(label),
          onPick: () => void setRect(w.key, withRatio(w.rect, ratio, on)),
        }))}
      />
    </Section>
  );
  return (
    <>
      <DetailHead icon={<AppIcon src={icons[w.bundleId]} />} title={w.app} text={w.title} />
      <Group>
        <Setting label={t.saveThis} hint={w.pinned ? placeOf(screen, w) : t.saveThisHint}>
          <Toggle
            label={t.savePosition(w.app)}
            on={w.pinned}
            disabled={busy || (!w.pinned && blocked)}
            onChange={() => toggle(w)}
          />
        </Setting>
        {w.pinned && state.can.fullScreen && (
          <Setting label={t.fullScreen} hint={t.fullScreenHint}>
            <Toggle
              label={t.fullScreen}
              on={w.savedFull}
              disabled={busy}
              onChange={(on) => screen.setFullScreen(w, on)}
            />
          </Setting>
        )}
        {w.home && (
          <Notice text={t.offPlace}>
            <Button onClick={() => void setRect(w.key, w.home!)}>{t.putBack}</Button>
            <Button onClick={() => void setRect(w.key, w.rect)}>{t.pinHere(1)}</Button>
          </Notice>
        )}
      </Group>
      {sizeFirst && size}
      {canPlace && hasDisplays && (
        <Section title={t.putOn} value={on.name} startsColumn={sizeFirst}>
          <DisplayPicker screen={screen} label={t.putOn} current={on.key} onPick={(key) => screen.putOn(w, key)} />
        </Section>
      )}
      {canPlace && (
        <Section title={t.position} startsColumn={!sizeFirst || !hasDisplays}>
          <Tiles
            tiles={(allPlaces ? TILES : TILES.slice(0, 1)).flat().map((tile) => ({
              name: t.tiles[tile.name],
              parts: [tile.part],
              active: tileOf(w.rect, on) === tile,
              onPick: () => void setRect(w.key, tileRect(tile, on)),
              onPreview: (show) => preview.set(show ? [tileRect(tile, on)] : []),
            }))}
          />
          <More open={allPlaces} label={allPlaces ? t.fewerPlaces : t.morePlaces} onClick={onAllPlaces} />
        </Section>
      )}
      {!sizeFirst && size}
    </>
  );
}

/** How the windows of one display share it. */
export function DisplayDetails({ screen, display: m }: { screen: Basics & Shown & Placing; display: Monitor }) {
  const { t, layout, onFocus, divide, preview } = screen;
  const rectsOnFocus = onFocus.map((w) => w.rect);
  return (
    <>
      <DetailHead icon={<DisplayMark />} title={m.name} text={`${m.frame.w} × ${m.frame.h}`} />
      {layout && <WallpaperSection screen={screen} layout={layout} displays={[m.key]} />}
      <Section title={t.splitText}>
        {onFocus.length > 1 ? (
          <>
            <Tiles
              tiles={splits(onFocus.length).map((s) => ({
                name: t.splits[s.name],
                parts: s.parts,
                active: isSplit(s, rectsOnFocus, m),
                onPick: () => divide(assign(s, rectsOnFocus, m)),
                onPreview: (show) => preview.set(show ? assign(s, rectsOnFocus, m) : []),
              }))}
            />
            <div className="evenly">
              <Button onClick={() => divide(rectsOnFocus.map((_, i) => rectsOnFocus[(i + 1) % rectsOnFocus.length]!))}>
                {t.rotate}
              </Button>
            </div>
          </>
        ) : (
          <EmptyText>{t.splitNeedsTwo}</EmptyText>
        )}
      </Section>
    </>
  );
}

/** What a layout does and which displays it is for. */
export function LayoutDetails({ screen, layout: l }: { screen: Basics & Shown & Workspaces; layout: LayoutView }) {
  const { t, desk, settings, run, busy, locked, real, own, zoom } = screen;
  return (
    <>
      <DetailHead
        icon={<RoomMark room={screen.roomOf(l.id)} />}
        title={l.name}
        text={t.layoutSummary(real.length, l.pins.length)}
        action={!l.isDefault && <Button onClick={() => screen.dialog.startEdit(l)}>{t.editLook}</Button>}
      />
      <Setting label={t.dialog.openApps} hint={t.dialog.openAppsHint}>
        <Toggle
          label={t.dialog.openApps}
          on={l.openApps}
          disabled={busy || locked}
          onChange={(openApps) =>
            void run(desk.ask({ type: "editLayout", layout: l.id, look: { name: l.name, icon: l.icon, openApps } }))
          }
        />
      </Setting>
      {settings.arrivals === "on" && l.shared && (
        <Setting label={t.preferred} hint={preferredHint(screen, l)}>
          <Toggle
            label={t.preferred}
            on={l.shared.preferred === l.id}
            disabled={busy || locked}
            onChange={(preferred) => void run(desk.ask({ type: "setPreferred", layout: l.id, preferred }))}
          />
        </Setting>
      )}
      <SoundSection screen={screen} layout={l} />
      <WallpaperSection screen={screen} layout={l} displays={real.map((m) => m.key)} />
      <Section title={t.displays}>
        <div>
          {real.map((m) => (
            <DisplayRow
              key={m.key}
              name={m.name}
              size={`${m.frame.w} × ${m.frame.h}`}
              onOpen={real.length > 1 ? () => zoom(m.key) : undefined}
            />
          ))}
        </div>
        {own.includes(l) && (
          <div className="evenly">
            <Button onClick={() => screen.setChanging(l.id)}>{t.changeDisplays}</Button>
          </div>
        )}
      </Section>
      <EmptyText>{t.detailsHint}</EmptyText>
    </>
  );
}
