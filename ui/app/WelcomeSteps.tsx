import { useEffect, useState } from "react";
import type { Rect } from "../bridge";
import {
  AccessPicture,
  Allowed,
  Answers,
  Button,
  LanguageField,
  Logo,
  Picture,
  Privacy,
  Scenes,
  Setting,
  Toggle,
  Welcome,
} from "../design";
import { bounds, spreadToFit } from "./geometry";
import { layoutItems } from "./items";
import { languageNames, languagesFor } from "./strings";
import { errorText } from "./strings/errors";
import { ON_MAP, useIcons } from "./useIcons";
import { useLogin } from "./useLogin";
import type { Basics, Shown } from "./useScreen";
import { STEPS, type useWelcome } from "./useWelcome";

const r = (x: number, y: number, w: number, h: number): Rect => ({ x, y, w, h });
const DISPLAY = r(0, 0, 1920, 1080);
const LAPTOP = r(2010, 390, 1100, 690);
/** Apps that every Mac has. */
const STORY = [
  { app: "com.apple.Safari", apart: r(0, 0, 960, 1080), piled: r(2060, 440, 620, 520) },
  { app: "com.apple.MobileSMS", apart: r(960, 0, 960, 1080), piled: r(2270, 500, 600, 480) },
  { app: "com.apple.Music", apart: r(2010, 390, 1100, 690), piled: r(2480, 560, 580, 470) },
];
/** How long each of the three scenes stays, in milliseconds. The same as in design.css. */
const SCENE = 3200;
/** The size of the picture of the open windows, in pixels. */
const BOX = { w: 460, h: 236 };

/** The dialog of the first start, on the step where it stands. */
export function WelcomeSteps({ screen, welcome }: { screen: Basics & Shown; welcome: ReturnType<typeof useWelcome> }) {
  const { t, desk, state, settings } = screen;
  const login = useLogin(desk, welcome.step === "settings");
  /** The one for the displays connected now, with the open windows. */
  const layout = screen.layouts.find((l) => l.connected);
  const words = t.welcome;
  const { step, at } = welcome;
  const [scene, setScene] = useState(0);
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const [playing, setPlaying] = useState(!still);
  /** System Settings was opened from here, so it may be time for a restart. */
  const [asked, setAsked] = useState(false);
  /** Null until the switch is touched. */
  const [pickedLogin, setPickedLogin] = useState<boolean | null>(null);
  /** The first start suggests it: after a restart of the Mac, only a running app can bring the windows back. */
  const wantsLogin = pickedLogin ?? (login.on || !welcome.isAgain);
  /** Only now, so nothing is added to the login items before the person has seen it and gone on. */
  const finish = async () => {
    const isRefused = login.failed !== null || login.on === null;
    // When macOS refuses, the step stays to say so. The next click goes on without it.
    if (!isRefused && wantsLogin !== login.on && (await login.change(wantsLogin)) !== wantsLogin) return;
    welcome.next();
  };
  const isHow = step === "how";
  useEffect(() => {
    if (!isHow || !playing) return;
    const timer = setTimeout(() => setScene((scene + 1) % STORY.length), SCENE);
    return () => clearTimeout(timer);
  }, [isHow, playing, scene]);

  const monitors = layout?.monitors ?? [];
  const drawn = spreadToFit(monitors, BOX, 26);
  const items = layout ? layoutItems(layout, drawn) : [];
  const icons = useIcons(desk, [...STORY.map((w) => w.app), ...items.map((i) => i.bundleId)], ON_MAP);
  if (!step) return null;

  const frame = { step: at, steps: STEPS.length, back: words.back, next: words.next, onNext: welcome.next };
  const onBack = welcome.back;

  if (step === "hello")
    return (
      <Welcome {...frame} picture={<Logo />} title={words.hello} text={words.helloText}>
        <LanguageField
          label={t.language}
          value={settings.used}
          onPick={settings.setLanguage}
          options={languagesFor(navigator.languages).map((l) => [l, languageNames[l]])}
        />
      </Welcome>
    );

  if (step === "how")
    return (
      <Welcome
        {...frame}
        onBack={onBack}
        picture={
          <Picture
            area={bounds([DISPLAY, LAPTOP])}
            displays={[
              { key: "display", name: t.dialog.icons.monitor!, rect: DISPLAY, gone: scene === 1 },
              { key: "laptop", name: t.dialog.icons.laptop!, rect: LAPTOP },
            ]}
            windows={STORY.map((w) => ({
              key: w.app,
              icon: icons[w.app],
              rect: scene === 1 ? w.piled : w.apart,
              saved: true,
              lit: scene === 0,
            }))}
          />
        }
        title={words.how}
      >
        <Scenes
          scenes={words.scenes}
          current={scene}
          running={playing}
          onPick={(picked) => {
            setPlaying(false);
            setScene(picked);
          }}
        />
      </Welcome>
    );

  if (step === "access")
    return (
      <Welcome
        {...frame}
        onBack={onBack}
        picture={<AccessPicture pane={words.pane} on={state.hasAccess} />}
        title={state.hasAccess ? words.allowed : words.access}
        text={state.hasAccess ? undefined : words.accessText}
        {...(!state.hasAccess && {
          skip: words.later,
          onSkip: welcome.next,
          next: t.openSettings,
          onNext: () => {
            setAsked(true);
            void desk.openAccessSettings();
          },
        })}
      >
        {state.hasAccess ? <Allowed>{t.accessOn}</Allowed> : <Privacy>{words.privacy}</Privacy>}
        {!state.hasAccess && asked && (
          <div className="welcome-aside">
            <span>{words.stuck}</span>
            <Button onClick={() => void desk.restart()}>{t.restart}</Button>
          </div>
        )}
      </Welcome>
    );

  if (step === "save") {
    const open = items.flatMap((i) => (i.pinned || i.openId === undefined ? [] : [i.openId]));
    const isSaved = items.some((i) => i.pinned);
    const failed = screen.message && "error" in screen.message ? errorText(t.errors, screen.message.error) : undefined;
    const save = async () => {
      if ((await screen.run(desk.ask({ type: "pin", layout: layout!.id, windows: open }))) !== undefined)
        welcome.next();
    };
    return (
      <Welcome
        {...frame}
        onBack={onBack}
        picture={
          <Picture
            area={bounds(drawn.map((m) => m.frame))}
            displays={drawn.map((m) => ({ key: m.key, name: m.name, rect: m.frame }))}
            windows={[...items]
              .sort((a, b) => b.rect.w * b.rect.h - a.rect.w * a.rect.h)
              .map((i) => ({ key: i.key, icon: icons[i.bundleId], app: i.app, rect: i.rect, saved: i.pinned }))}
          />
        }
        title={isSaved ? words.saved : words.save}
        text={failed ?? words.saveText}
        {...(!isSaved && {
          skip: words.later,
          onSkip: welcome.next,
          next: t.pinOpen(open.length),
          onNext: () => void save(),
          disabled: screen.busy,
        })}
      />
    );
  }

  return (
    <Welcome
      {...frame}
      onBack={onBack}
      title={words.settings}
      text={words.settingsText}
      next={words.start}
      onNext={() => void finish()}
    >
      <Answers
        label={words.settings}
        value={settings.arrivals}
        onPick={settings.setArrivals}
        answers={(["on", "ask", "off"] as const).map((key) => ({ key, ...words.answers[key] }))}
      />
      <Setting
        label={t.login}
        hint={login.failed ? errorText(t.errors, login.failed) : login.on === null ? t.loginBlocked : words.loginWhy}
      >
        {login.on === null ? (
          <Button onClick={() => void desk.openLoginSettings()}>{t.openSettings}</Button>
        ) : (
          <Toggle label={t.login} on={wantsLogin} onChange={setPickedLogin} />
        )}
      </Setting>
    </Welcome>
  );
}
