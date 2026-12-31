import type { LayoutView } from "../bridge";
import { Button, Head, ShareButton, Views } from "../design";
import { setups } from "./setups";
import type { Basics, Pins, Shown, Workspaces } from "./useScreen";

type Props = { screen: Basics & Shown & Pins & Workspaces; layout: LayoutView; onPicture: () => void };

/** The name of the layout, its two views, and what comes next. */
export function Header({ screen, layout: l, onPicture }: Props) {
  const { t, real, arranging, locked, zoom } = screen;
  const show = (view: "windows" | "displays") => {
    if (view === "windows") return arranging.stop();
    zoom(null);
    arranging.begin();
  };
  return (
    <Head
      title={l.name}
      views={
        real.length > 1 && (
          <Views
            label={l.name}
            view={arranging.on ? "displays" : "windows"}
            views={[
              ["windows", t.place],
              ["displays", t.arrange],
            ]}
            disabled={locked}
            onPick={show}
          />
        )
      }
    >
      {!arranging.on && l.pins.length > 0 && <ShareButton label={t.picture.share} onClick={onPicture} />}
      <Next screen={screen} layout={l} />
    </Head>
  );
}

/** At most one primary button. */
function Next({ screen, layout: l }: Omit<Props, "onPicture">) {
  const { t, desk, state, run, busy, blocked, locked, isEmpty, drawn, own, pinned, loose, moved } = screen;
  const { arranging, setChanging, addDisplays, pin } = screen;
  const opens = l.openApps && l.pins.some((p) => p.status === "notRunning");
  const canRestore = moved.length > 0 || l.displaysMoved || l.surroundingsDiffer || opens;
  if (isEmpty)
    return (
      <>
        {setups(t, [], state.monitors, own).length > 1 && (
          <Button large onClick={() => setChanging(l.id)}>
            {t.otherDisplays}
          </Button>
        )}
        <Button primary disabled={busy || locked || !drawn.length} onClick={addDisplays}>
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
      {l.fitting && (
        <Button
          large
          disabled={busy || blocked}
          onClick={() => void run(desk.ask({ type: "fit", layout: l.fitting!.layout }), { say: t.restored })}
        >
          {t.fit(l.fitting.name)}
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
            onClick={() => void run(desk.ask({ type: "restore", layout: l.id }), { say: t.restored })}
          >
            {moved.length ? t.restoreCount(moved.length) : canRestore || blocked ? t.restore : t.nothingToRestore}
          </Button>
        )
      )}
    </>
  );
}
