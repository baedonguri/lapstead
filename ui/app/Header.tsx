import type { LayoutView } from "../bridge";
import { Button, Head, NamedButton, PanelButton, Views } from "../design";
import { setups } from "./setups";
import type { Basics, Pins, Shown, Workspaces } from "./useScreen";
import { fellShort } from "./words";

type Props = { screen: Basics & Shown & Pins & Workspaces; layout: LayoutView };
/** What the panel below shows. Null while it is closed. */
export type PanelView = "list" | "workspace" | null;
type HeaderProps = Props & { panel: { view: PanelView; toggle: (view: "list" | "workspace") => void } };

/** The name of the layout, its two views, and what comes next. */
export function Header({ screen, layout: l, panel }: HeaderProps) {
  const { t, real, arranging, locked, zoom } = screen;
  const show = (view: "windows" | "displays") => {
    if (view === "windows") return arranging.stop();
    zoom(null);
    arranging.begin();
  };
  return (
    <Head
      title={l.name}
      settings={
        real.length > 0 && {
          label: t.openWorkspaceSettings,
          open: panel.view === "workspace",
          disabled: arranging.on,
          onClick: () => panel.toggle("workspace"),
        }
      }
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
      panel={
        real.length > 0 && (
          <PanelButton
            text={t.windowList}
            label={t.windowsPanel}
            open={panel.view === "list"}
            disabled={arranging.on}
            onClick={() => panel.toggle("list")}
          />
        )
      }
    >
      <Next screen={screen} layout={l} />
    </Head>
  );
}

/** At most one primary button. */
function Next({ screen, layout: l }: Props) {
  const { t, desk, state, run, busy, blocked, locked, isEmpty, drawn, own, pinned, loose, moved } = screen;
  const { arranging, setChanging, addDisplays, pin, keep } = screen;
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
      {/* With the displays arranged differently, the windows are not where the person put them. */}
      {l.connected && moved.length > 0 && !l.displaysMoved && (
        <Button large disabled={busy || blocked} onClick={() => keep(moved)}>
          {t.pinHere(moved.length)}
        </Button>
      )}
      {!pinned.length && loose.length > 0 ? (
        <Button primary={!l.fitting} large disabled={busy || blocked} onClick={() => pin(loose)}>
          {t.pinOpen(loose.length)}
        </Button>
      ) : (
        l.connected &&
        !l.fitting && (
          <Button
            primary
            disabled={busy || blocked || !canRestore}
            onClick={() => void run(desk.ask({ type: "restore", layout: l.id }), { say: t.restored, fellShort })}
          >
            {moved.length ? t.restoreCount(moved.length) : canRestore || blocked ? t.restore : t.nothingToRestore}
          </Button>
        )
      )}
      {/* The windows may stand anywhere on displays that are new, so saving them is not what comes first. */}
      {l.fitting && (
        <NamedButton
          primary
          label={t.fit(l.fitting.name)}
          disabled={busy || blocked}
          onClick={() => void run(desk.ask({ type: "fit", layout: l.fitting!.layout }), { say: t.restored, fellShort })}
        />
      )}
    </>
  );
}
