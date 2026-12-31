import { useEffect, useState } from "react";
import type { AppState, Desk, LayoutView } from "../bridge";
import { Banner, Button, Caption, Carried, Shell, Stage, Start, TopBar } from "../design";
import { DisplayMap, WindowMap } from "./DeskMap";
import { DisplayPicker } from "./DisplayPicker";
import { Header } from "./Header";
import { LayoutDialogs } from "./LayoutDialogs";
import { LayoutList } from "./LayoutList";
import { OnDemand, PictureDialog, SettingsDialog, WelcomeSteps } from "./OnDemand";
import { useStored } from "./store";
import { errorText } from "./strings/errors";
import { useDesk } from "./useDesk";
import { IN_PICTURE, useIcons } from "./useIcons";
import { useKeys } from "./useKeys";
import { useScreen, type Basics, type Placing, type Shown, type Workspaces } from "./useScreen";
import { useSettings } from "./useSettings";
import { useWelcome } from "./useWelcome";
import { WindowPanel } from "./WindowPanel";
import { textOf } from "./words";

export function App({ desk }: { desk: Desk }) {
  const requests = useDesk(desk);
  const settings = useSettings(desk, requests);
  const { t, ready } = settings;
  useEffect(() => {
    // Only then: the app starts acting by itself with these, and it has to know the choices first.
    if (ready) void desk.setArrivals({ laptop: t.laptop, ...t.arrival });
  }, [desk, ready, t]);
  useEffect(() => void desk.setMenuWords({ laptop: t.laptop, ...t.menu }), [desk, t]);
  return requests.state && <Main desk={desk} state={requests.state} requests={requests} settings={settings} />;
}

type MainProps = {
  desk: Desk;
  state: AppState;
  requests: ReturnType<typeof useDesk>;
  settings: ReturnType<typeof useSettings>;
};

/** The window, from the moment there is something to show. */
function Main(props: MainProps) {
  const screen = useScreen(props);
  const welcome = useWelcome(props.state, props.settings);
  const { t, desk, state, layout, real, focus, arranging, dialog } = screen;
  const [left, setLeft] = useState(true);
  const [right, setRight] = useState(true);
  const [settingsOpen, setSettingsOpen] = useState(false);
  /** The workspace whose picture is open, as it was then: the picture stays still while windows move. */
  const [pictured, setPictured] = useState<LayoutView | null>(null);
  // Other displays open another workspace. The dialog must not come back with the old one.
  if (pictured && pictured.id !== layout?.id) setPictured(null);
  const largeIcons = useIcons(desk, pictured?.pins.map((p) => p.bundleId) ?? [], IN_PICTURE);
  const openSettings = () => setSettingsOpen(true);
  const inDialog =
    !!welcome.step || settingsOpen || !!pictured || dialog.open || !!screen.toChange || !!screen.toDelete;
  useKeys(screen, inDialog, openSettings);
  const caption = <Status screen={screen} />;

  return (
    <Shell
      dark={props.settings.dark}
      top={
        <TopBar
          leftLabel={t.layoutsPanel}
          rightLabel={t.windowsPanel}
          left={left}
          right={right}
          undo={`${t.undo} (⌘Z)`}
          onUndo={screen.undo}
          onLeft={() => setLeft(!left)}
          onRight={() => setRight(!right)}
        />
      }
      left={left && <LayoutList screen={screen} onSettings={openSettings} />}
      right={right && !!real.length && <WindowPanel screen={screen} />}
    >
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
      <LayoutDialogs screen={screen} />
      {layout && <Header screen={screen} layout={layout} onPicture={() => setPictured(layout)} />}
      <OnDemand open={!!pictured}>
        {pictured && (
          <PictureDialog screen={screen} layout={pictured} icons={largeIcons} onClose={() => setPictured(null)} />
        )}
      </OnDemand>
      {!state.hasAccess && !welcome.step && (
        <Banner text={t.needAccess}>
          <Button onClick={() => void desk.openAccessSettings()}>{t.openSettings}</Button>
          <Button onClick={() => void desk.restart()}>{t.restart}</Button>
        </Banner>
      )}
      {state.storeError && <Banner text={t.storeError(errorText(t.errors, state.storeError))} />}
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

/** The one line for results and hints. */
function Status({ screen }: { screen: Basics & Shown & Workspaces }) {
  const { t, layout, arranging, message, undo } = screen;
  return (
    <Caption
      text={!layout ? "" : arranging.on ? t.arrangeText(layout.connected) : textOf(screen, layout)}
      message={
        message &&
        ("error" in message
          ? { text: errorText(t.errors, message.error), failed: true }
          : { text: message.text, onUndo: message.undo ? undo : undefined })
      }
      undo={t.undo}
    />
  );
}
