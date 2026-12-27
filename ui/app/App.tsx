import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import type { Desk, LayoutView, Rect } from "../bridge";
import {
  AddButton,
  AppIcon,
  ArrangeMap,
  Banner,
  Button,
  Caption,
  Carried,
  Choice,
  Confirm,
  DetailHead,
  DisplayMark,
  DisplayRow,
  EmptyText,
  FixedRow,
  Group,
  Head,
  LayoutDialog,
  LayoutMark,
  LeavingWindow,
  MapWindow,
  MiniMap,
  Modal,
  MonitorMap,
  More,
  Notice,
  Overlay,
  Panel,
  PanelTitle,
  Picker,
  Rows,
  LayoutRow,
  Section,
  Setting,
  SizeFields,
  SettingsButton,
  SetupList,
  Shell,
  Sortable,
  Stage,
  Start,
  Tiles,
  Toggle,
  TopBar,
  Views,
  WindowRow,
} from "../design";
import { bounds, keepInside, MIN_HEIGHT, MIN_WIDTH, monitorOf, spreadToFit, type Monitor } from "./geometry";
import { layoutItems, toReal, type Item } from "./items";
import { TILES, tileOf, tileRect, RATIOS, withRatio } from "./tiles";
import { CONNECTED, detailOf, keys, missing, setups } from "./setups";
import { mainOf } from "./arrange";
import { assign, isSplit, splits } from "./splits";
import { useArrange } from "./useArrange";
import { useDesk } from "./useDesk";
import { useGlide } from "./useGlide";
import { useIcons } from "./useIcons";
import { useLogin } from "./useLogin";
import { useLayoutDialog } from "./useLayoutDialog";
import { useMapDrag } from "./useMapDrag";
import { languageNames, languages } from "./strings";
import { useSettings } from "./useSettings";
import { useSize } from "./useSize";

const ARROWS: Record<string, [number, number]> = {
  ArrowLeft: [-20, 0],
  ArrowRight: [20, 0],
  ArrowUp: [0, -20],
  ArrowDown: [0, 20],
};
/** Room for a monitor's name above it, in pixels. */
const NAME_HEIGHT = 48;

export function App({ desk }: { desk: Desk }) {
  const { state, message, busy, run, hush } = useDesk(desk);
  const { t, dark, ...settings } = useSettings();
  useEffect(() => {
    void desk.setArrivals({ auto: settings.arrivals, place: settings.placing, laptop: t.laptop, ...t.arrival });
  }, [desk, settings.arrivals, settings.placing, t]);
  useEffect(() => void desk.setMenuWords({ laptop: t.laptop, ...t.menu }), [desk, t]);
  const [left, setLeft] = useState(true);
  const [right, setRight] = useState(true);
  const [chosen, setChosen] = useState<string | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [hovered, setHovered] = useState<string | null>(null);
  const [zoomed, setZoomed] = useState<string | null>(null);
  /** The layout whose displays are being changed. */
  const [changing, setChanging] = useState<string | null>(null);
  const [deleting, setDeleting] = useState<string | null>(null);
  /** The layout that had no pinned windows when it was opened. Its open windows stay in sight to pick from. */
  const [fresh, setFresh] = useState<string | null>(null);
  /** Windows taken off the map. Only those that are not saved can be off it, and only until another layout opens. */
  const [removed, setRemoved] = useState<string[]>([]);
  /** The right panel shows the details of what was clicked, or the list of windows. */
  const [detailed, setDetailed] = useState(false);
  const [allPlaces, setAllPlaces] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const login = useLogin(desk, settingsOpen);
  const map = useRef<HTMLDivElement>(null);
  const [fitRef, box] = useSize({ w: 620, h: 560 });

  const layouts = (state?.layouts ?? []).map((l) => (l.isDefault ? { ...l, name: t.laptop, icon: "laptop" } : l));
  const standard = layouts.find((l) => l.isDefault);
  const own = layouts.filter((l) => l.saved && !l.isDefault);
  /** The connected displays, as long as nobody saved a layout for them. */
  const unsaved = layouts.find((l) => !l.saved && !l.isDefault);
  const inUse = layouts.filter((l) => l.connected);
  const layout = layouts.find((l) => l.id === chosen) ?? inUse.find((l) => l.pins.length > 0) ?? inUse[0] ?? layouts[0];
  const real = layout?.monitors ?? [];
  const isEmpty = !!layout && !real.length;
  // Until it has displays, the ones connected now stand there as outlines.
  const drawn = spreadToFit(isEmpty ? (state?.monitors ?? []) : real, box, NAME_HEIGHT);
  const focus = !isEmpty && drawn.length > 1 ? drawn.find((m) => m.key === zoomed) : undefined;
  const shown = focus ? [focus] : drawn;
  const area = bounds(shown.map((m) => m.frame));
  const items = layout && !isEmpty ? layoutItems(layout, drawn) : [];
  const icons = useIcons(
    desk,
    items.map((i) => i.bundleId),
  );
  const pinned = items.filter((i) => i.pinned);
  const loose = items.filter((i) => !i.pinned && !removed.includes(i.key));
  if (layout && !isEmpty && !pinned.length && fresh !== layout.id) setFresh(layout.id);
  // Without its displays, a window that is not pinned is not really where the map shows it.
  const visible = items.filter(
    (i) =>
      shown.some((m) => m.key === i.monitor) &&
      (i.pinned ||
        i.key === selected ||
        (loose.includes(i) && (fresh === layout?.id || (settings.unpinned && layout?.connected)))),
  );
  const onFocus = focus ? items.filter((i) => i.pinned && i.monitor === focus.key) : [];
  const moved = items.filter((i) => i.home);
  const arranging = useArrange(map, real, async (monitors) => {
    if (!layout) return;
    const origins = Object.fromEntries(monitors.map((m) => [m.key, [m.frame.x, m.frame.y] as [number, number]]));
    await run(desk.arrange(layout.id, origins));
  });
  useGlide(map, layout?.id ?? "", isEmpty ? "add" : arranging.on ? "arrange" : `show ${focus?.key ?? "all"}`);

  /** Putting a window somewhere saves that place, also when it had none before. */
  const setRect = (key: string, rect: Rect) => {
    const item = items.find((i) => i.key === key);
    if (!item || !layout) return Promise.resolve();
    const to = toReal(rect, drawn);
    if (item.pinId) return run(desk.setPinRects(layout.id, [[item.pinId, to]]));
    return item.openId === undefined ? Promise.resolve() : run(pinAt(layout, item.openId, to));
  };
  const pinAt = async (l: LayoutView, openId: number, rect: Rect) => {
    const reply = await desk.pin(l.id, [openId]);
    const pins = reply.state.layouts.find((p) => p.id === l.id)?.pins ?? [];
    const added = pins.find((p) => !l.pins.some((old) => old.id === p.id));
    return added ? desk.setPinRects(l.id, [[added.id, rect]]) : reply;
  };
  /** Gives the pinned windows of the zoomed display new places, in the order of `onFocus`. */
  const place = (rects: Rect[]) => {
    if (!layout) return;
    const to = onFocus.map((w, i): [string, Rect] => [w.pinId!, toReal(rects[i]!, drawn)]);
    void run(desk.setPinRects(layout.id, to), { say: (refused) => t.windowsRefused(refused) });
  };
  /** The same part of another display. */
  const putOn = (w: Item, key: string) => {
    const [from, to] = [monitorOf(w.rect, drawn), drawn.find((m) => m.key === key)];
    if (!from || !to || from === to) return;
    const v = from.visible;
    const part = { x: (w.rect.x - v.x) / v.w, y: (w.rect.y - v.y) / v.h, w: w.rect.w / v.w, h: w.rect.h / v.h };
    void setRect(w.key, keepInside(tileRect({ part }, to), to.visible));
    if (focus) setZoomed(key);
  };
  const select = (key: string) => {
    if (!items.some((i) => i.key === key)) return;
    setSelected(key);
    setDetailed(true);
  };
  /** Back to the list, once nothing is picked any more. */
  const clear = () => {
    if (!selected) return;
    setSelected(null);
    if (!focus) setDetailed(false);
  };
  const { live, start, move, end } = useMapDrag({
    map,
    area,
    monitors: shown,
    snapping: settings.snapping,
    exists: (key) => items.some((i) => i.key === key),
    others: (key) => visible.filter((i) => i.key !== key).map((i) => i.rect),
    onClick: select,
    // Selecting opens the size bar, which resizes the map, so it waits until the drag is over.
    commit: async (key, rect) => {
      await setRect(key, rect);
      if (layout) setSelected(key);
    },
  });

  // A window dragged in from the list may not be on the map yet.
  const onMap = live && !live.outside ? items.filter((i) => visible.includes(i) || i.key === live.key) : visible;
  /** The same windows where the displays really are, without the space for their names. */
  const leaving =
    layout && arranging.on
      ? layoutItems(
          layout,
          real.map((m) => ({ ...m, dx: 0, dy: 0 })),
        ).filter((i) => visible.some((w) => w.key === i.key))
      : [];
  const dragged = (w: Item) => live?.key === w.key && !live.outside;

  const undo = () => run(desk.undo());
  const pin = (windows: Item[]) => {
    const ids = windows.flatMap((w) => (w.openId === undefined ? [] : [w.openId]));
    if (layout && ids.length) void run(desk.pin(layout.id, ids));
  };
  const toggle = (w: Item) => {
    if (!layout) return;
    if (w.pinId) {
      void run(desk.unpin(layout.id, w.pinId));
    } else {
      pin([w]);
    }
  };

  /** Takes a window off the map, for the x on it and the delete key. The list on the right still has it. */
  const remove = (w: Item) => {
    setRemoved([...removed, w.key]);
    if (w.key === selected) clear();
    if (w.pinId) toggle(w);
  };

  const zoom = (key: string | null) => {
    setSelected(null);
    setZoomed(key);
    setDetailed(key !== null);
  };
  const open = (id: string | null) => {
    if (id !== layout?.id) hush();
    arranging.stop();
    setChosen(id);
    setSelected(null);
    setZoomed(null);
    setFresh(null);
    setRemoved([]);
    setDetailed(false);
  };
  const dialog = useLayoutDialog(desk, run, own, open);
  const toChange = own.find((p) => p.id === changing);
  const toDelete = own.find((p) => p.id === deleting);
  const inDialog = settingsOpen || dialog.open || !!toChange || !!toDelete;
  const moveLayout = (from: number, to: number) => run(desk.moveLayout(own[from]!.id, to));

  const setDisplays = (l: LayoutView, key: string) => {
    setChanging(null);
    setSelected(null);
    setZoomed(null);
    setDetailed(false);
    return run(desk.setMonitors(l.id, key === CONNECTED ? null : key), { say: t.displaysChanged });
  };

  const canUndo = state?.canUndo ?? false;
  useEffect(() => {
    const onKey = (e: globalThis.KeyboardEvent) => {
      if (e.metaKey && e.key === ",") {
        e.preventDefault();
        if (!inDialog) setSettingsOpen(true);
        return;
      }
      if (e.metaKey && e.key === "n") {
        e.preventDefault();
        if (!inDialog) dialog.startNew();
        return;
      }
      if (e.key === "Escape" && !inDialog && !(e.target instanceof HTMLInputElement)) {
        if (arranging.on) arranging.stop();
        else if (selected) clear();
        else zoom(null);
        return;
      }
      // A click on a window doesn't give it the keyboard on macOS, so its keys are also heard here.
      const picked = items.find((i) => i.key === selected);
      const isDelete = e.key === "Delete" || e.key === "Backspace";
      const isTyping = e.target instanceof HTMLInputElement;
      if (picked && !live && !e.defaultPrevented && !isTyping && !inDialog) {
        if (isDelete || (e.target === document.body && ARROWS[e.key])) return onWindowKey(e, picked);
      }
      if (inDialog || !e.metaKey || e.shiftKey || e.key !== "z" || isTyping) return;
      e.preventDefault();
      if (canUndo) void undo();
    };
    addEventListener("keydown", onKey);
    return () => removeEventListener("keydown", onKey);
  });

  // Other displays: go to the layout that is in use now.
  const here = state && keys(state.monitors);
  const before = useRef(here);
  useEffect(() => {
    if (before.current && before.current !== here && layouts.some((l) => l.connected)) open(null);
    before.current = here;
  });

  const onWindowKey = (e: KeyboardEvent | globalThis.KeyboardEvent, w: Item) => {
    const step = ARROWS[e.key];
    const on = monitorOf(w.rect, drawn);
    if (step && on) {
      e.preventDefault();
      const [dx, dy] = step;
      const r = w.rect;
      const next = e.shiftKey
        ? { ...r, w: Math.max(MIN_WIDTH, r.w + dx), h: Math.max(MIN_HEIGHT, r.h + dy) }
        : { ...r, x: r.x + dx, y: r.y + dy };
      void setRect(w.key, keepInside(next, on.visible));
    } else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      select(w.key);
    } else if (e.key === "Delete" || e.key === "Backspace") {
      e.preventDefault();
      remove(w);
    }
  };

  if (!state) return null;
  const blocked = !state.hasAccess || state.storeError !== null;
  const note = (w: Item) =>
    !w.pinned
      ? undefined
      : w.guessed && w.home
        ? t.movedGuess
        : w.status === "inPlace" || w.status === "unknown"
          ? placeOf(w)
          : t.status[w.status!];
  const pinLabel = (w: Item) => (w.pinned ? t.dontSave : t.savePosition)(w.app);
  /** In words where a window belongs. */
  const placeOf = (w: Item) => {
    const rect = w.home ?? w.rect;
    const on = monitorOf(rect, drawn);
    const tile = on && tileOf(rect, on);
    return [tile && t.tiles[tile.name], on?.name].filter(Boolean).join(", ");
  };
  const options = toChange ? setups(t, toChange.monitors, state.monitors, own) : [];
  const picked = items.find((i) => i.key === selected);
  const rectsOnFocus = onFocus.map((i) => i.rect);
  /** Saved windows stand by their display, in the order of the picture. The others go by name alone. */
  const placeInList = (w: Item) => (w.pinned ? drawn.indexOf(monitorOf(w.home ?? w.rect, drawn)!) : 0);
  const byName = [...items].sort((a, b) => a.app.localeCompare(b.app) || a.title.localeCompare(b.title));
  const listed = byName.sort((a, b) => placeInList(a) - placeInList(b));
  const isTwice = (w: Item) => items.some((i) => i !== w && i.app === w.app);
  const opens = layout?.openApps && layout.pins.some((p) => p.status === "notRunning");
  const canRestore = moved.length > 0 || layout?.displaysMoved || opens;

  const windowRow = (w: Item) => (
    <WindowRow
      key={w.key}
      app={isTwice(w) && w.title ? `${w.app}: ${w.title}` : w.app}
      icon={icons[w.bundleId]}
      title={w.title}
      note={note(w)}
      on={w.pinned}
      moved={!!w.home}
      switchLabel={t.savePosition(w.app)}
      disabled={busy || (!w.pinned && blocked)}
      active={w.key === hovered}
      selected={w.key === selected}
      onSelect={() => {
        select(w.key);
        if (focus) setZoomed(w.monitor ?? null);
      }}
      onHover={(on) => setHovered(on ? w.key : null)}
      onSwitch={() => toggle(w)}
      onGrab={(e) => !blocked && start(e, w.key, w.rect, undefined, true)}
      onMove={move}
      onEnd={end}
    />
  );
  const windowDetails = (w: Item) => {
    const on = monitorOf(w.rect, drawn);
    const canPlace = on && (w.pinned || !blocked);
    const resize = (width: number, height: number) =>
      on &&
      void setRect(
        w.key,
        keepInside({ ...w.rect, w: Math.max(MIN_WIDTH, width), h: Math.max(MIN_HEIGHT, height) }, on.visible),
      );
    return (
      <>
        <DetailHead icon={<AppIcon src={icons[w.bundleId]} />} title={w.app} text={w.title} />
        <Group>
          <Setting label={t.saveThis} hint={w.pinned ? placeOf(w) : t.saveThisHint}>
            <Toggle
              label={t.savePosition(w.app)}
              on={w.pinned}
              disabled={busy || (!w.pinned && blocked)}
              onChange={() => toggle(w)}
            />
          </Setting>
          {w.home && (
            <Notice text={t.offPlace}>
              <Button onClick={() => void setRect(w.key, w.home!)}>{t.putBack}</Button>
              <Button onClick={() => void setRect(w.key, w.rect)}>{t.pinHere}</Button>
            </Notice>
          )}
        </Group>
        {canPlace && real.length > 1 && (
          <Section title={t.putOn} value={on.name}>
            {displayMap(t.putOn, on.key, (key) => putOn(w, key))}
          </Section>
        )}
        {canPlace && (
          <Section title={t.position}>
            <Tiles
              tiles={(allPlaces ? TILES : TILES.slice(0, 1)).flat().map((tile) => ({
                name: t.tiles[tile.name],
                parts: [tile.part],
                active: tileOf(w.rect, on) === tile,
                onPick: () => void setRect(w.key, tileRect(tile, on)),
              }))}
            />
            <More
              open={allPlaces}
              label={allPlaces ? t.fewerPlaces : t.morePlaces}
              onClick={() => setAllPlaces(!allPlaces)}
            />
          </Section>
        )}
        {canPlace && (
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
        )}
      </>
    );
  };
  const displayDetails = (m: Monitor) => (
    <>
      <DetailHead icon={<DisplayMark />} title={m.name} text={`${m.frame.w} × ${m.frame.h}`} />
      <Section title={t.splitText}>
        {onFocus.length > 1 ? (
          <>
            <Tiles
              tiles={splits(onFocus.length).map((s) => ({
                name: t.splits[s.name],
                parts: s.parts,
                active: isSplit(s, rectsOnFocus, m),
                onPick: () => place(assign(s, rectsOnFocus, m)),
              }))}
            />
            <div className="evenly">
              <Button onClick={() => place(rectsOnFocus.map((_, i) => rectsOnFocus[(i + 1) % rectsOnFocus.length]!))}>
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
  const layoutDetails = (l: LayoutView) => (
    <>
      <DetailHead
        icon={<LayoutMark icon={l.icon} />}
        title={l.name}
        text={t.layoutSummary(real.length, l.pins.length)}
        action={!l.isDefault && <Button onClick={() => dialog.startEdit(l)}>{t.editLook}</Button>}
      />
      <Setting label={t.dialog.openApps} hint={t.dialog.openAppsHint}>
        <Toggle
          label={t.dialog.openApps}
          on={l.openApps}
          disabled={busy || state.storeError !== null}
          onChange={(openApps) => void run(desk.editLayout(l.id, { name: l.name, icon: l.icon, openApps }))}
        />
      </Setting>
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
            <Button onClick={() => setChanging(l.id)}>{t.changeDisplays}</Button>
          </div>
        )}
      </Section>
      <EmptyText>{t.detailsHint}</EmptyText>
    </>
  );
  const displayMap = (label: string, current: string, onPick: (key: string) => void) => (
    <MiniMap
      label={label}
      area={bounds(real.map((m) => m.frame))}
      displays={real.map((m) => ({ key: m.key, name: m.name, rect: m.frame, current: m.key === current }))}
      onPick={onPick}
    />
  );

  const showView = (view: "windows" | "displays") => {
    if (view === "windows") return arranging.stop();
    zoom(null);
    arranging.begin();
  };
  /** Several layouts for the same displays are never restored without asking. */
  const textOf = (l: LayoutView) => {
    const isOnly = !layouts.some((o) => o !== l && o.pins.length > 0 && keys(o.monitors) === keys(l.monitors));
    const arrival = settings.arrivals === "on" && !isOnly ? "ask" : settings.arrivals;
    return t.layoutText(l, missing(l, state.monitors), arrival);
  };
  const addDisplays = () => layout && void setDisplays(layout, CONNECTED);
  /** The header: at most one primary button, for what comes next. */
  const actions = (l: LayoutView) => {
    if (isEmpty)
      return (
        <>
          {setups(t, [], state.monitors, own).length > 1 && (
            <Button large onClick={() => setChanging(l.id)}>
              {t.otherDisplays}
            </Button>
          )}
          <Button primary disabled={busy || state.storeError !== null || !drawn.length} onClick={addDisplays}>
            {t.addDisplays(drawn.length)}
          </Button>
        </>
      );
    if (arranging.on) return null;
    return (
      <>
        {!l.connected && own.includes(l) && (
          <Button large onClick={() => setChanging(l.id)}>
            {t.changeDisplays}
          </Button>
        )}
        {!pinned.length && loose.length > 0 ? (
          <Button primary disabled={busy || blocked} onClick={() => pin(loose)}>
            {t.pinOpen(loose.length)}
          </Button>
        ) : (
          l.connected && (
            <Button
              primary
              disabled={busy || blocked || !canRestore}
              onClick={() => run(desk.restore(l.id), { say: t.restored })}
            >
              {moved.length ? t.restoreCount(moved.length) : canRestore || blocked ? t.restore : t.nothingToRestore}
            </Button>
          )
        )}
      </>
    );
  };

  const caption = (
    <Caption
      text={!layout ? "" : arranging.on ? t.arrangeText(layout.connected) : textOf(layout)}
      message={
        message && {
          ...message,
          text: message.failed ? t.error(message.text) : message.text,
          onUndo: message.undo && canUndo ? () => void undo() : undefined,
        }
      }
      undo={t.undo}
    />
  );

  return (
    <Shell
      dark={dark}
      top={
        <TopBar
          leftLabel={t.layoutsPanel}
          rightLabel={t.windowsPanel}
          left={left}
          right={right}
          undo={`${t.undo} (⌘Z)`}
          onUndo={canUndo ? () => void undo() : undefined}
          onLeft={() => setLeft(!left)}
          onRight={() => setRight(!right)}
        />
      }
      left={
        left && (
          <Panel
            side="left"
            label={t.layouts}
            footer={<SettingsButton label={t.settings} onClick={() => setSettingsOpen(true)} />}
          >
            {standard && (
              <>
                <PanelTitle>{t.standard}</PanelTitle>
                <FixedRow
                  name={standard.name}
                  detail={t.laptopText}
                  icon={standard.icon}
                  connectedText={standard.connected ? t.connected : undefined}
                  selected={standard === layout}
                  onSelect={() => open(standard.id)}
                />
              </>
            )}
            <PanelTitle action={<AddButton label={`${t.newLayout} (⌘N)`} onClick={() => dialog.startNew()} />}>
              {t.layouts}
            </PanelTitle>
            {unsaved && (
              <FixedRow
                name={unsaved.name}
                detail={t.notSaved}
                icon={unsaved.icon}
                connectedText={t.connected}
                selected={unsaved === layout}
                unsaved
                onSelect={() => open(unsaved.id)}
              />
            )}
            <Sortable ids={own.map((p) => p.id)} onMove={moveLayout}>
              {(id) => {
                const i = own.findIndex((p) => p.id === id);
                const p = own[i]!;
                return (
                  <LayoutRow
                    name={p.name}
                    detail={p.monitors.length ? detailOf(p) : t.noDisplays}
                    icon={p.icon}
                    renameText={t.rename}
                    nameLabel={t.layoutName}
                    editText={t.edit}
                    upText={t.moveUp}
                    downText={t.moveDown}
                    deleteText={t.delete}
                    deleteLabel={t.deleteLayout(p.name)}
                    connectedText={p.connected ? t.connected : undefined}
                    selected={p === layout}
                    onUp={i > 0 ? () => void moveLayout(i, i - 1) : undefined}
                    onDown={i < own.length - 1 ? () => void moveLayout(i, i + 1) : undefined}
                    displaysText={t.changeDisplays}
                    onEdit={() => dialog.startEdit(p)}
                    onDisplays={() => (p.monitors.length ? setChanging(p.id) : open(p.id))}
                    onSelect={() => open(p.id)}
                    onRename={(to) => run(desk.renameLayout(p.id, to))}
                    onDelete={() => setDeleting(p.id)}
                  />
                );
              }}
            </Sortable>
            {!own.length && !unsaved && <EmptyText>{t.noLayouts}</EmptyText>}
          </Panel>
        )
      }
      right={
        right &&
        !!real.length && (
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
                        ...windows.map(windowRow),
                      ]
                    : [],
                )}
              </Rows>
            )}
            {!detailed && !listed.length && <EmptyText>{t.noWindows}</EmptyText>}
            {detailed && layout && (
              <div className="details">
                {picked ? windowDetails(picked) : focus ? displayDetails(focus) : layoutDetails(layout)}
              </div>
            )}
          </Panel>
        )
      }
    >
      <Modal open={settingsOpen} title={t.settings} close={t.close} onClose={() => setSettingsOpen(false)}>
        <Setting label={t.language}>
          <Picker
            label={t.language}
            value={settings.language}
            onPick={settings.setLanguage}
            options={[["system", t.system], ...languages.map((l): [string, string] => [l, languageNames[l]])]}
          />
        </Setting>
        <Setting label={t.appearance}>
          <Choice
            label={t.appearance}
            value={settings.appearance}
            onPick={settings.setAppearance}
            options={[
              ["system", t.system],
              ["light", t.light],
              ["dark", t.dark],
            ]}
          />
        </Setting>
        <Setting label={t.arrivals} hint={t.arrivalsHint[settings.arrivals]}>
          <Choice
            label={t.arrivals}
            value={settings.arrivals}
            onPick={settings.setArrivals}
            options={[
              ["on", t.arrivalsOn],
              ["ask", t.arrivalsAsk],
              ["off", t.arrivalsOff],
            ]}
          />
        </Setting>
        <Setting label={t.placing} hint={t.placingHint}>
          <Toggle label={t.placing} on={settings.placing} onChange={settings.setPlacing} />
        </Setting>
        <Setting
          label={t.login}
          hint={login.failed ? t.error(login.failed) : login.on === null ? t.loginBlocked : t.loginHint}
        >
          {login.on === null ? (
            <Button onClick={() => void desk.openLoginSettings()}>{t.openSettings}</Button>
          ) : (
            <Toggle label={t.login} on={login.on} onChange={(on) => void login.change(on)} />
          )}
        </Setting>
        <Setting label={t.snapping} hint={t.snappingHint}>
          <Toggle label={t.snapping} on={settings.snapping} onChange={settings.setSnapping} />
        </Setting>
        <Setting label={t.showUnpinned} hint={t.showUnpinnedHint}>
          <Toggle label={t.showUnpinned} on={settings.unpinned} onChange={settings.setUnpinned} />
        </Setting>
        <Setting label={t.access} hint={state.hasAccess ? t.accessOn : t.accessOff}>
          <Button onClick={() => void desk.openAccessSettings()}>{t.openSettings}</Button>
        </Setting>
      </Modal>
      <LayoutDialog
        open={dialog.open}
        title={dialog.editing ? t.editTitle : t.newLayout}
        words={t.dialog}
        look={dialog.look}
        problem={dialog.taken ? t.nameTaken : undefined}
        save={t.save}
        disabled={busy || state.storeError !== null || !dialog.ready}
        onLook={dialog.setLook}
        onSave={() => void dialog.save()}
        onClose={dialog.close}
      />
      {toChange && (
        <Modal
          open
          title={t.changeTitle(toChange.name)}
          text={options.length ? t.changeText : t.noOtherDisplays}
          close={t.close}
          onClose={() => setChanging(null)}
        >
          <SetupList setups={options} onPick={(key) => void setDisplays(toChange, key)} />
        </Modal>
      )}
      {toDelete && (
        <Confirm
          title={t.deleteTitle(toDelete.name)}
          text={t.deleteText(toDelete.pins.length)}
          cancel={t.cancel}
          confirm={t.delete}
          onCancel={() => setDeleting(null)}
          onConfirm={() => {
            setDeleting(null);
            void run(desk.deleteLayout(toDelete.id), { say: t.deleted(toDelete.name), undo: true });
          }}
        />
      )}
      {layout && (
        <Head
          title={layout.name}
          views={
            real.length > 1 && (
              <Views
                label={layout.name}
                view={arranging.on ? "displays" : "windows"}
                views={[
                  ["windows", t.place],
                  ["displays", t.arrange],
                ]}
                disabled={state.storeError !== null}
                onPick={showView}
              />
            )
          }
        >
          {actions(layout)}
        </Head>
      )}
      {!state.hasAccess && (
        <Banner text={t.needAccess}>
          <Button onClick={() => void desk.openAccessSettings()}>{t.openSettings}</Button>
          <Button onClick={() => void desk.restart()}>{t.restart}</Button>
        </Banner>
      )}
      {state.storeError && <Banner text={t.storeError(state.storeError)} />}
      <Stage onClear={clear}>
        {!layout && (
          <Start title={t.startTitle} text={t.startText}>
            <Button primary onClick={() => dialog.startNew()}>
              {t.newLayout}
            </Button>
          </Start>
        )}
        {!layout && caption}
        {arranging.on && (
          <ArrangeMap
            ref={map}
            fitRef={fitRef}
            caption={caption}
            area={arranging.area}
            mainLabel={t.mainDisplay}
            zone={arranging.live?.landed.find((m) => m.key === arranging.live?.key)?.frame}
            displays={arranging.draft.map((m) => {
              const isDragged = arranging.live?.key === m.key;
              const frame = arranging.live?.landed.find((l) => l.key === m.key)?.frame ?? m.frame;
              return {
                key: m.key,
                name: m.name,
                size: `${m.frame.w} × ${m.frame.h}`,
                rect: isDragged ? arranging.live!.rect : frame,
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
        )}
        {layout && !arranging.on && (
          <MonitorMap
            ref={map}
            fitRef={fitRef}
            caption={caption}
            back={focus && { label: t.zoomOut, onBack: () => zoom(null) }}
            area={area}
            monitors={shown.map((m) => ({
              key: m.key,
              name: m.name,
              rect: m.frame,
              visible: m.visible,
              size: `${m.frame.w} × ${m.frame.h}`,
              target: live?.target === m.key,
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
              <MapWindow
                key={w.key}
                area={area}
                rect={dragged(w) ? live!.rect : w.rect}
                on={w.monitor}
                app={w.app}
                icon={icons[w.bundleId]}
                title={w.title}
                detail={focus && `${Math.round(w.rect.w)} × ${Math.round(w.rect.h)}`}
                pinned={w.pinned}
                away={w.away}
                selected={w.key === selected || dragged(w)}
                lit={w.key === hovered}
                dragging={dragged(w)}
                pinLabel={pinLabel(w)}
                onStart={(e, edge) => start(e, w.key, w.rect, edge)}
                onMove={move}
                onEnd={end}
                onKey={(e) => onWindowKey(e, w)}
                onPin={() => (w.pinned ? remove(w) : toggle(w))}
              />
            ))}
            {live?.zone && <Overlay kind="zone" area={area} rect={live.zone} />}
            {live?.guides.map((g) => (
              <Overlay
                key={g.axis}
                kind="guide"
                area={area}
                rect={
                  g.axis === "x" ? { x: g.at, y: area.y, w: 0, h: area.h } : { x: area.x, y: g.at, w: area.w, h: 0 }
                }
              />
            ))}
            {live?.size && (
              <Overlay
                kind="label"
                area={area}
                rect={live.zone ?? live.rect}
                text={[live.tile && t.tiles[live.tile], live.size].filter(Boolean).join("  ")}
              />
            )}
          </MonitorMap>
        )}
        {focus && displayMap(t.displays, focus.key, zoom)}
      </Stage>
      {live?.outside && (
        <Carried icon={icons[items.find((i) => i.key === live.key)?.bundleId ?? ""]} {...live.outside} />
      )}
    </Shell>
  );
}
