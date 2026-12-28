import { AddButton, EmptyText, FixedRow, LayoutRow, Panel, PanelTitle, SettingsButton, Sortable } from "../design";
import { detailOf } from "./setups";
import type { Basics, Shown, Workspaces } from "./useScreen";

/** The left panel: the default layout, and below it the others in the order the person gave them. */
export function LayoutList({ screen, onSettings }: { screen: Basics & Shown & Workspaces; onSettings: () => void }) {
  const { t, desk, state, run, layout, standard, own, unsaved, dialog, open } = screen;
  const moveLayout = (from: number, to: number) => run(desk.ask({ type: "moveLayout", layout: own[from]!.id, to }));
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
              onDisplays={() => (p.monitors.length ? screen.setChanging(p.id) : open(p.id))}
              onSelect={() => open(p.id)}
              onRename={(to) => run(desk.ask({ type: "renameLayout", layout: p.id, name: to }))}
              onDelete={() => screen.setDeleting(p.id)}
            />
          );
        }}
      </Sortable>
      {!own.length && !unsaved && <EmptyText>{t.noLayouts}</EmptyText>}
    </Panel>
  );
}
