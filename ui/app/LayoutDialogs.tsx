import { Confirm, LayoutDialog, Modal, SetupList } from "../design";
import { setups } from "./setups";
import type { Basics, Shown, Workspaces } from "./useScreen";

/** What is asked about a layout: its name and icon, other displays for it, and whether to delete it. */
export function LayoutDialogs({ screen }: { screen: Basics & Shown & Workspaces }) {
  const { t, desk, state, run, busy, locked, own, dialog } = screen;
  const { toChange, setChanging, setDisplays, toDelete, setDeleting } = screen;
  const options = toChange ? setups(t, toChange.monitors, state.monitors, own) : [];
  return (
    <>
      <LayoutDialog
        open={dialog.open}
        title={dialog.editing ? t.editTitle : t.newLayout}
        words={t.dialog}
        look={dialog.look}
        problem={dialog.taken ? t.nameTaken : undefined}
        save={t.save}
        disabled={busy || locked || !dialog.ready}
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
            void run(desk.ask({ type: "deleteLayout", layout: toDelete.id }), {
              say: t.deleted(toDelete.name),
              undo: true,
            });
          }}
        />
      )}
    </>
  );
}
