import { Confirm, LayoutDialog, Modal, SetupList } from "../design";
import { abilitiesOf } from "./abilities";
import { setups } from "./setups";
import { errorText } from "./strings/errors";
import type { Basics, Shown, Workspaces } from "./useScreen";

type Props = {
  screen: Basics & Shown & Workspaces;
  /** Reads a desk from an image. */
  onImage: (file: File) => void;
};

/** What is asked about a layout: its name and desk, other displays for it, and whether to delete it. */
export function LayoutDialogs({ screen, onImage }: Props) {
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
        room={dialog.room}
        problem={state.storeError ? errorText(t.errors, state.storeError) : dialog.taken ? t.nameTaken : undefined}
        save={t.save}
        disabled={busy || locked || !dialog.ready}
        onLook={dialog.setLook}
        onRoom={dialog.setRoom}
        onSave={() => void dialog.save()}
        onClose={dialog.close}
        fromImage={
          dialog.editing || !abilitiesOf(desk.system).desks
            ? undefined
            : {
                text: t.received.fromImage,
                onPick: (file) => {
                  dialog.close();
                  onImage(file);
                },
              }
        }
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
