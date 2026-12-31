import { useMemo, useState } from "react";
import { AppPicks, Button, DeskPicture, Modal, Setting } from "../design";
import { sceneOf } from "./scene";
import type { Received } from "./useReceived";
import type { Basics, Workspaces } from "./useScreen";

type Props = { screen: Basics & Workspaces; received: Received; onClose: () => void };

/** The desk of somebody else, as it would be on the displays connected now. It only becomes a workspace with the button. */
export function ReceivedDialog({ screen, received: { link, desk: found, icons }, onClose }: Props) {
  const { t, desk, run, open, busy, locked } = screen;
  const words = t.received;
  /** Apps that are left out. */
  const [without, setWithout] = useState<string[]>([]);
  // Strangers choose these ids. One can be named like something every object has.
  const isInstalled = (id: string) => Object.hasOwn(icons, id);
  const names = new Map(found.windows.map((w) => [w.bundleId, w.app]));
  const installed = [...names].filter(([id]) => isInstalled(id));
  const missing = [...names].filter(([id]) => !isInstalled(id)).map(([, name]) => name);
  const kept = installed.map(([id]) => id).filter((id) => !without.includes(id));
  const scene = useMemo(
    () =>
      sceneOf(
        found.monitors,
        found.windows.filter((w) => Object.hasOwn(icons, w.bundleId) && !without.includes(w.bundleId)),
      ),
    [found, icons, without],
  );
  const pick = (id: string) => setWithout(without.includes(id) ? without.filter((w) => w !== id) : [...without, id]);
  const add = async () => {
    onClose();
    const id = await run(desk.ask({ type: "addDesk", link, name: words.name, apps: kept }));
    if (id) open(id);
  };
  const text = [words.text, found.leftOut > 0 && words.leftOut(found.leftOut)].filter(Boolean).join(" ");

  return (
    <Modal open title={words.title} text={text} close={t.close} width="760px" onClose={onClose}>
      <DeskPicture scene={scene} mood="day" shape="wide" icons={icons} label={words.title} />
      <div className="picture-settings">
        <Setting label={words.apps} hint={missing.length ? words.missing(missing.join(", ")) : undefined}>
          <AppPicks
            label={words.apps}
            apps={installed.map(([id, name]) => ({ id, name, icon: icons[id], on: !without.includes(id) }))}
            onPick={pick}
          />
        </Setting>
      </div>
      <div className="dialog-end">
        <Button primary disabled={busy || locked || !kept.length} onClick={() => void add()}>
          {words.add}
        </Button>
      </div>
    </Modal>
  );
}
