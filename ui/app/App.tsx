import { useEffect, useMemo, useState } from "react";
import type { AppState, Desk, LayoutView } from "../bridge";
import { Banner, Button, Caption, Carried, Shell, Stage, Start, Toast, TopBar } from "../design";
import { DisplayMap, WindowMap } from "./DeskMap";
import { DisplayPicker } from "./DisplayPicker";
import { Header, type PanelView } from "./Header";
import { LayoutDialogs } from "./LayoutDialogs";
import { LayoutList } from "./LayoutList";
import { OnDemand, PictureDialog, ReceivedDialog, SettingsDialog, WelcomeSteps } from "./OnDemand";
import { nameLaptop } from "./setups";
import { commandSigns, redoSigns } from "./shortcut";
import { useStored } from "./store";
import { errorText } from "./strings/errors";
import { useDesk } from "./useDesk";
import { IN_PICTURE, useIcons } from "./useIcons";
import { useKeys } from "./useKeys";
import { useReceived } from "./useReceived";
import { useScreen, type Basics, type Placing, type Shown, type Workspaces } from "./useScreen";
import { useSettings } from "./useSettings";
import { useWelcome } from "./useWelcome";
import { LooseList, WindowBeside, WindowPanel } from "./WindowPanel";
import { textOf } from "./words";

export function App({ desk }: { desk: Desk }) {
  const requests = useDesk(desk);
  const settings = useSettings(desk, requests);
  const { t, ready } = settings;
  useEffect(() => {
    // Only then: the app starts acting by itself with these, and it has to know the choices first.
    if (ready) void desk.setArrivals({ laptop: t.laptop, ...t.arrival });
  }, [desk, ready, t]);
  useEffect(
    () => void desk.setMenuWords({ laptop: t.laptop, notConnected: t.notConnected("{name}"), ...t.menu }),
    [desk, t],
  );
  const state = useMemo(
    () => requests.state && nameLaptop(requests.state, t.dialog.icons.laptop!),
    [requests.state, t],
  );
  return state && <Main desk={desk} state={state} requests={requests} settings={settings} />;
}

type MainProps = {
  desk: Desk;
  state: AppState;
  requests: ReturnType<typeof useDesk>;
  settings: ReturnType<typeof useSettings>;
};

/** The window, from the moment there is something to show. */
function Main(props: MainProps) {
  const [left, setLeft] = useState(true);
  const screen = useScreen(props, left);
  const welcome = useWelcome(props.desk.system, props.state, props.settings);
  const { t, desk, state, layout, real, focus, arranging, dialog } = screen;
  const [settingsOpen, setSettingsOpen] = useState(false);
  /** The workspace whose picture is open, as it was then: the picture stays still whatever happens behind it. */
  const [pictured, setPictured] = useState<LayoutView | null>(null);
  const largeIcons = useIcons(desk, pictured?.pins.map((p) => p.bundleId) ?? [], IN_PICTURE);
  const { panel: listOpen, setPanel } = props.settings;
  // What can be set for a whole display has its place only in the panel.
  const panelOpen = (listOpen || !!focus) && !!real.length;
  const isWorkspace = screen.detailed && !screen.picked && !focus;
  const panelView: PanelView = !panelOpen ? null : isWorkspace ? "workspace" : "list";
  const togglePanel = (view: "list" | "workspace") => {
    // A window that is picked stays so in the list. The workspace is all of its displays.
    if (focus || view === "workspace") screen.zoom(null);
    if (view === "workspace") screen.setDetailed(panelView !== view);
    else if (isWorkspace) screen.setDetailed(false);
    setPanel(panelView !== view);
  };
  const readAgain = () => {
    const look = desk.ask({ type: "getState" }).then(({ state }) => ({ state, value: state.storeError }));
    void screen.run(look, { say: (error) => (error ? t.stillUnreadable : ""), fellShort: () => true });
  };
  const openSettings = () => setSettingsOpen(true);
  const inOther = !!welcome.step || settingsOpen || !!pictured || dialog.open || !!screen.toChange || !!screen.toDelete;
  const { received, isOver, readImage, close: closeReceived } = useReceived(screen, inOther);
  useKeys(screen, inOther || !!received, openSettings);
  const caption = <Status screen={screen} isOver={isOver} />;

  return (
    <Shell
      dark={props.settings.dark}
      receiving={isOver}
      hasTitleBar={desk.system === "windows"}
      room={screen.roomOf(layout?.id)}
      top={
        <TopBar
          leftLabel={t.layoutsPanel}
          left={left}
          undo={`${t.undo} (${commandSigns("Z", desk.system)})`}
          onUndo={screen.undo}
          redo={`${t.redo} (${redoSigns(desk.system)})`}
          onRedo={screen.redo}
          onLeft={() => setLeft(!left)}
        />
      }
      left={left && <LayoutList screen={screen} onSettings={openSettings} onPicture={setPictured} />}
      head={
        <>
          {layout && <Header screen={screen} layout={layout} panel={{ view: panelView, toggle: togglePanel }} />}
          {!state.hasAccess && !welcome.step && (
            <Banner text={t.needAccess}>
              <Button onClick={() => void desk.openAccessSettings()}>{t.openSettings}</Button>
              <Button onClick={() => void desk.restart()}>{t.restart}</Button>
            </Banner>
          )}
          {/* Where nothing is restored without an answer. Otherwise the settings say it. */}
          {props.settings.isMute && props.settings.arrivals === "ask" && !welcome.step && (
            <Banner text={t.noticesOff}>
              <Button onClick={() => void desk.openNoticeSettings()}>{t.openSettings}</Button>
            </Banner>
          )}
          {state.settingsError && (
            <Banner text={t.settingsError}>
              <Button onClick={openSettings}>{t.settings}</Button>
            </Banner>
          )}
          {state.storeError && (
            <Banner text={t.storeError(errorText(t.errors, state.storeError))}>
              <Button onClick={() => void desk.showLayoutsFile()}>{t.showFile}</Button>
              <Button onClick={readAgain}>{t.readAgain}</Button>
            </Banner>
          )}
        </>
      }
      right={panelOpen && <WindowPanel screen={screen} />}
      dialogs={
        <>
          <Messages screen={screen} dark={props.settings.dark} besideList={left} onHold={props.requests.hold} />
          <OnDemand open={settingsOpen}>
            <SettingsDialog
              screen={screen}
              open={settingsOpen}
              onClose={() => setSettingsOpen(false)}
              onWelcome={() => {
                setSettingsOpen(false);
                welcome.begin();
              }}
            />
          </OnDemand>
          <OnDemand open={!!welcome.step}>
            <WelcomeSteps screen={screen} welcome={welcome} />
          </OnDemand>
          <LayoutDialogs screen={screen} onImage={(file) => void readImage(file)} />
          <OnDemand open={!!pictured}>
            {pictured && (
              <PictureDialog screen={screen} layout={pictured} icons={largeIcons} onClose={() => setPictured(null)} />
            )}
          </OnDemand>
          <OnDemand open={!!received}>
            {received && (
              <ReceivedDialog key={received.link} screen={screen} received={received} onClose={closeReceived} />
            )}
          </OnDemand>
        </>
      }
    >
      <Stage onClear={screen.clear}>
        {!layout && (
          <>
            <Start title={t.startTitle} text={t.startText}>
              <Button primary onClick={() => dialog.startNew()}>
                {t.newLayout}
              </Button>
            </Start>
            {caption}
          </>
        )}
        {layout && arranging.on && <DisplayMap screen={screen} caption={caption} layout={layout} />}
        {layout && !arranging.on && <WindowMap screen={screen} caption={caption} />}
        {layout && !panelOpen && !arranging.on && !!real.length && (
          <>
            {layout.connected && !!screen.pinned.length && !screen.picked && (
              <LooseList screen={screen} onMore={() => setPanel(true)} />
            )}
            <WindowBeside screen={screen} />
          </>
        )}
        {focus && <DisplayPicker screen={screen} label={t.displays} current={focus.key} onPick={screen.zoom} />}
      </Stage>
      <CarriedWindow screen={screen} />
    </Shell>
  );
}

/** A window on its way from the list to the map. */
function CarriedWindow({ screen: { drag, icons, items } }: { screen: Basics & Shown & Placing }) {
  const live = useStored(drag.live, (now) => (now?.outside ? now : null));
  return (
    live?.outside && <Carried icon={icons[items.find((i) => i.key === live.key)?.bundleId ?? ""]} {...live.outside} />
  );
}

/** The one line for hints. */
function Status({ screen, isOver }: { screen: Basics & Shown & Workspaces; isOver: boolean }) {
  const { t, layout, arranging } = screen;
  const hint = !layout ? "" : arranging.on ? t.arrangeText(layout.connected, t.systemName) : textOf(screen, layout);
  return <Caption text={isOver ? t.received.drop : hint} />;
}

type MessagesProps = { screen: Basics; dark: boolean; besideList: boolean; onHold: (held: boolean) => void };

/** Results the screen doesn't show, and failures. */
function Messages({ screen: { t, message, undo }, ...rest }: MessagesProps) {
  const shown =
    message &&
    ("error" in message
      ? { text: errorText(t.errors, message.error), failed: true }
      : { text: message.text, onUndo: message.undo ? undo : undefined });
  return <Toast message={shown} undo={t.undo} {...rest} />;
}
