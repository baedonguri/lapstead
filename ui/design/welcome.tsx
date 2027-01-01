import { CheckIcon, CursorIcon, GlobeIcon, ShieldCheckIcon } from "@phosphor-icons/react";
import { Button, Dialog, RadioCards, Select, Text } from "@radix-ui/themes";
import type { CSSProperties, ReactNode } from "react";
import { AppIcon } from "./basics";
import logo from "./icon.png";
import { at, type Rect } from "./map";

type WelcomeProps = {
  /** Which of `steps` this is, from 0. */
  step: number;
  steps: number;
  /** Fills the upper part. Without one the rest starts at the top. */
  picture?: ReactNode;
  title: string;
  text?: string;
  back: string;
  onBack?: () => void;
  /** The way past this step. */
  skip?: string;
  onSkip?: () => void;
  next: string;
  onNext: () => void;
  disabled?: boolean;
  children?: ReactNode;
};

/**
 * The first start, one thing at a time. It keeps its size from step to step, so the buttons never move.
 * A click outside or Escape doesn't close it: whoever is new here would not find it again.
 */
export function Welcome(p: WelcomeProps) {
  return (
    <Dialog.Root open>
      <Dialog.Content
        maxWidth="580px"
        aria-describedby={undefined}
        className="dialog welcome"
        onEscapeKeyDown={(e) => e.preventDefault()}
        onInteractOutside={(e) => e.preventDefault()}
        // Return goes on, unless something else has the keyboard.
        onKeyDown={(e) => e.key === "Enter" && e.target === e.currentTarget && !p.disabled && p.onNext()}
        onOpenAutoFocus={(e) => {
          e.preventDefault();
          (e.currentTarget as HTMLElement).focus();
        }}
      >
        {/* The dialog covers the title bar, so its picture moves the window instead. */}
        {p.picture && (
          <div className="welcome-picture at-wood" data-tauri-drag-region>
            {p.picture}
          </div>
        )}
        <div className="welcome-main" key={p.step}>
          <Dialog.Title size="5" mb="0">
            {p.title}
          </Dialog.Title>
          {p.text && (
            <Text as="p" size="2" color="gray" className="welcome-text">
              {p.text}
            </Text>
          )}
          {p.children}
        </div>
        <div className="welcome-end">
          <div>
            {p.onBack && (
              <Button type="button" variant="soft" color="gray" highContrast onClick={p.onBack}>
                {p.back}
              </Button>
            )}
          </div>
          <div className="dots" role="img" aria-label={`${p.step + 1} / ${p.steps}`}>
            {Array.from({ length: p.steps }, (_, i) => (
              <i key={i} className={i === p.step ? "now" : undefined} />
            ))}
          </div>
          <div>
            {p.onSkip && (
              <Button type="button" variant="soft" color="gray" highContrast onClick={p.onSkip}>
                {p.skip}
              </Button>
            )}
            <Button type="button" disabled={p.disabled} onClick={p.onNext}>
              {p.next}
            </Button>
          </div>
        </div>
      </Dialog.Content>
    </Dialog.Root>
  );
}

/** The icon of Lapstead itself. */
export const Logo = () => <img className="welcome-icon" src={logo} alt="" draggable={false} />;

type LanguageFieldProps = {
  label: string;
  value: string;
  options: [value: string, name: string][];
  onPick: (value: string) => void;
};

/** One line with the language in use. The globe says what it is to people who can't read the label yet. */
export const LanguageField = ({ label, value, options, onPick }: LanguageFieldProps) => (
  <Select.Root size="3" value={value} onValueChange={onPick}>
    <Select.Trigger className="language" variant="soft" color="gray" aria-label={label}>
      <span className="language-name">
        <GlobeIcon size={18} />
        {options.find(([key]) => key === value)?.[1]}
      </span>
    </Select.Trigger>
    {/* Always below, and scrolling when the window is low. */}
    <Select.Content position="popper" side="bottom" sideOffset={4} avoidCollisions={false}>
      {options.map(([key, name]) => (
        <Select.Item key={key} value={key} lang={key}>
          {name}
        </Select.Item>
      ))}
    </Select.Content>
  </Select.Root>
);

type AnswersProps = {
  label: string;
  value: string;
  answers: { key: string; title: string; text: string }[];
  onPick: (key: string) => void;
};

/** One of a few, each with what it means. */
export const Answers = ({ label, value, answers, onPick }: AnswersProps) => (
  <RadioCards.Root
    className="answer-list"
    size="1"
    gap="2"
    columns="1"
    aria-label={label}
    value={value}
    onValueChange={onPick}
  >
    {answers.map((a) => (
      <RadioCards.Item key={a.key} value={a.key}>
        <span className="lines">
          <Text size="2" weight="medium">
            {a.title}
          </Text>
          <Text size="1" color="gray">
            {a.text}
          </Text>
        </span>
      </RadioCards.Item>
    ))}
  </RadioCards.Root>
);

type PictureProps = {
  area: Rect;
  displays: { key: string; name: string; rect: Rect; gone?: boolean }[];
  windows: { key: string; icon?: string; app?: string; rect: Rect; saved: boolean; lit?: boolean }[];
};

/** Displays and windows as the app draws them, only to look at. */
export const Picture = ({ area, displays, windows }: PictureProps) => (
  <div className="picture" aria-hidden style={{ "--ratio": area.w / area.h } as CSSProperties}>
    <div className="map">
      {displays.map((d) => (
        <div key={d.key} className={d.gone ? "monitor screen gone" : "monitor screen"} style={at(d.rect, area)}>
          <span className="monitor-name">
            <Text size="1" weight="medium" truncate>
              {d.name}
            </Text>
          </span>
        </div>
      ))}
      {windows.map((w) => (
        <div
          key={w.key}
          className={["window", w.saved ? "pinned" : "loose", w.lit && "lit"].filter(Boolean).join(" ")}
          style={at(w.rect, area)}
        >
          <div className="face">
            <AppIcon src={w.icon} />
            {w.app && <span className="name">{w.app}</span>}
          </div>
        </div>
      ))}
    </div>
  </div>
);

/** What happens one after the other. The current one runs its course and can be picked too. */
export const Scenes = ({
  scenes,
  current,
  running,
  onPick,
}: {
  scenes: string[];
  current: number;
  running: boolean;
  onPick: (scene: number) => void;
}) => (
  <div className="scenes">
    {scenes.map((text, i) => (
      <button key={i} type="button" className="scene" aria-current={i === current} onClick={() => onPick(i)}>
        <span className={running ? "scene-bar running" : "scene-bar"} />
        <Text size="2">{text}</Text>
      </button>
    ))}
  </div>
);

/** The list in System Settings where the app is turned on, with the same words and in the same place. */
export const AccessPicture = ({ pane, on }: { pane: string; on: boolean }) => (
  <div className={on ? "access on" : "access"} aria-hidden>
    <Text as="div" size="2" weight="bold">
      {pane}
    </Text>
    <div className="access-list">
      <div className="access-row">
        <img src={logo} alt="" draggable={false} />
        <Text size="2">Lapstead</Text>
        <span className="mac-switch" />
        {!on && <CursorIcon size={22} weight="fill" className="access-cursor" />}
      </div>
      <div className="access-row rest">
        <i />
        <b />
        <span className="mac-switch" />
      </div>
    </div>
  </div>
);

export const Allowed = ({ children }: { children: ReactNode }) => (
  <Text as="p" size="2" color="green" className="allowed" role="status">
    <CheckIcon size={16} weight="bold" />
    {children}
  </Text>
);

/** What the app reads, and what it leaves alone. */
export const Privacy = ({ children }: { children: ReactNode }) => (
  <Text as="p" size="1" color="gray" className="allowed">
    <ShieldCheckIcon size={16} />
    {children}
  </Text>
);
