import { AddButton, EmptyText, FixedRow, LayoutRow, Panel, PanelTitle, SettingsButton, Sortable } from "../design";
import type { LayoutView } from "../bridge";
import { appsOf, detailOf } from "./setups";
import { commandSigns } from "./shortcut";
import type { Basics, Shown, Workspaces } from "./useScreen";

type Props = {
  screen: Basics & Shown & Workspaces;
  onSettings: () => void;
  /** Opens the picture of a layout. */
  onPicture: (layout: LayoutView) => void;
};

/** The left panel: the default layout, and below it the others in the order the person gave them. */
export function LayoutList({ screen, onSettings, onPicture }: Props) {
  const { t, desk, state, icons, run, layout, standard, own, unsaved, dialog, open, busy, locked } = screen;
  const moveLayout = (from: number, to: number) => run(desk.ask({ type: "moveLayout", layout: own[from]!.id, to }));
  /** What every row has in the same way: the apps with a saved window, a picture of them, and the speaker. */
  const common = (l: LayoutView) => ({
    apps: appsOf(l).map((app) => ({ ...app, icon: icons[app.id] })),
    pictureText: t.picture.create,
    onPicture: l.pins.length ? () => onPicture(l) : undefined,
    muted: l.silent,
    muteText: l.silent ? t.unmuteLayout(l.name) : t.muteLayout(l.name),
    muteDisabled: busy || locked,
    onMute: () => void run(desk.ask({ type: "setMuted", layout: l.id, muted: !l.silent })),
  });
  return (
    <Panel
      side="left"
      label={t.layouts}
      picked={layout?.id}
      footer={
        <SettingsButton label={t.settings} news={state.update ? t.update.news : undefined} onClick={onSettings} />
      }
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
            {...common(standard)}
          />
        </>
      )}
      <PanelTitle
        action={
          <AddButton label={`${t.newLayout} (${commandSigns("N", desk.system)})`} onClick={() => dialog.startNew()} />
        }
      >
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
          {...common(unsaved)}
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
              onDisplays={() => (p.monitors.length ? screen.setChanging(p.id) : open(p.id))}
              onSelect={() => open(p.id)}
              onRename={(to) => run(desk.ask({ type: "renameLayout", layout: p.id, name: to }))}
              onDelete={() => screen.setDeleting(p.id)}
              {...common(p)}
            />
          );
        }}
      </Sortable>
      {!own.length && !unsaved && <EmptyText>{t.noLayouts}</EmptyText>}
    </Panel>
  );
}
