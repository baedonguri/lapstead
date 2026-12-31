import {
  BookOpenIcon,
  BriefcaseIcon,
  BuildingsIcon,
  CaretRightIcon,
  CodeIcon,
  CoffeeIcon,
  GameControllerIcon,
  HouseIcon,
  LaptopIcon,
  MonitorIcon,
  PaintBrushIcon,
  PresentationIcon,
  VideoCameraIcon,
  type Icon,
} from "@phosphor-icons/react";
import { Button, Text, TextField } from "@radix-ui/themes";
import { useRef, type ReactNode } from "react";
import { at, type Rect } from "./map";
import { Modal } from "./modal";
import { Setting, Toggle } from "./settings";

const ICONS: Record<string, Icon> = {
  monitor: MonitorIcon,
  laptop: LaptopIcon,
  house: HouseIcon,
  buildings: BuildingsIcon,
  briefcase: BriefcaseIcon,
  code: CodeIcon,
  brush: PaintBrushIcon,
  video: VideoCameraIcon,
  present: PresentationIcon,
  book: BookOpenIcon,
  coffee: CoffeeIcon,
  game: GameControllerIcon,
};
/** The mark of a layout everywhere. */
export function LayoutMark({ icon }: { icon: string | null }) {
  const Mark = (icon && ICONS[icon]) || MonitorIcon;
  return (
    <span className="mark" aria-hidden>
      <Mark size={20} weight="duotone" />
    </span>
  );
}

/** The mark of a display, in the same frame as a layout's. */
export const DisplayMark = () => <LayoutMark icon="monitor" />;

type Look = { name: string; icon: string | null; openApps: boolean };

type Words = {
  close: string;
  name: string;
  namePlaceholder: string;
  icon: string;
  icons: Record<string, string>;
  openApps: string;
  openAppsHint: string;
};
type LayoutDialogProps = {
  open: boolean;
  title: string;
  words: Words;
  look: Look;
  problem?: string;
  save: string;
  disabled: boolean;
  onLook: (look: Look) => void;
  onSave: () => void;
  onClose: () => void;
  /** Another way to a layout: from an image. */
  fromImage?: { text: string; onPick: (file: File) => void };
};

/** Only the name is required. */
export function LayoutDialog(p: LayoutDialogProps) {
  const { words: w, look } = p;
  return (
    <Modal open={p.open} title={p.title} close={w.close} width="460px" typing onClose={p.onClose}>
      <form
        id="layout-form"
        onSubmit={(e) => {
          e.preventDefault();
          if (!p.disabled) p.onSave();
        }}
      >
        <Field label={w.name} htmlFor="layout-name">
          <TextField.Root
            id="layout-name"
            size="3"
            autoFocus
            autoComplete="off"
            maxLength={30}
            placeholder={w.namePlaceholder}
            value={look.name}
            aria-invalid={!!p.problem}
            onChange={(e) => p.onLook({ ...look, name: e.target.value })}
          />
          <Text size="1" color="red" className="problem" role="alert">
            {p.problem}
          </Text>
        </Field>
        <Field label={w.icon} group>
          <div className="picks">
            {Object.entries(ICONS).map(([key, Mark]) => (
              <button
                key={key}
                type="button"
                className="pick"
                aria-label={w.icons[key]}
                title={w.icons[key]}
                aria-pressed={(look.icon ?? "monitor") === key}
                onClick={() => p.onLook({ ...look, icon: key })}
              >
                <Mark size={20} />
              </button>
            ))}
          </div>
        </Field>
        <Setting label={w.openApps} hint={w.openAppsHint}>
          <Toggle label={w.openApps} on={look.openApps} onChange={(openApps) => p.onLook({ ...look, openApps })} />
        </Setting>
      </form>
      <div className="dialog-end">
        {p.fromImage && <FileButton {...p.fromImage} />}
        <Button type="submit" form="layout-form" disabled={p.disabled}>
          {p.save}
        </Button>
      </div>
    </Modal>
  );
}

/** Opens the file dialog of the system. */
function FileButton({ text, onPick }: { text: string; onPick: (file: File) => void }) {
  const input = useRef<HTMLInputElement>(null);
  return (
    <>
      <input
        ref={input}
        type="file"
        accept="image/*"
        aria-label={text}
        hidden
        onChange={(e) => {
          const file = e.target.files?.[0];
          e.target.value = ""; // The same file can be chosen again.
          if (file) onPick(file);
        }}
      />
      <Button
        type="button"
        variant="soft"
        color="gray"
        highContrast
        className="aside"
        onClick={() => input.current?.click()}
      >
        {text}
      </Button>
    </>
  );
}

function Field({
  label,
  htmlFor,
  group,
  children,
}: {
  label: string;
  htmlFor?: string;
  group?: boolean;
  children: ReactNode;
}) {
  return (
    <div className="field" role={group ? "group" : undefined} aria-label={group ? label : undefined}>
      <Text as={htmlFor ? "label" : "div"} size="2" weight="medium" {...(htmlFor && { htmlFor })}>
        {label}
      </Text>
      {children}
    </div>
  );
}

type Setup = { key: string; title: string; detail: string; live: boolean; monitors: Rect[]; area: Rect };
type SetupListProps = { setups: Setup[]; onPick: (key: string) => void };

/** Sets of displays to choose from, each with a small picture. The whole row is the button. */
export function SetupList({ setups, onPick }: SetupListProps) {
  return (
    <div className="setups">
      {setups.map((s) => (
        <button key={s.key} type="button" className={s.live ? "setup live" : "setup"} onClick={() => onPick(s.key)}>
          <span className="setup-map" aria-hidden>
            <span
              style={{ aspectRatio: s.area.w / s.area.h, [s.area.w / s.area.h > 1.6 ? "width" : "height"]: "100%" }}
            >
              {s.monitors.map((m, i) => (
                <i key={i} style={at(m, s.area)} />
              ))}
            </span>
          </span>
          <span className="lines">
            <Text size="2" weight="medium">
              {s.title}
            </Text>
            <Text size="1" color="gray">
              {s.detail}
            </Text>
          </span>
          <CaretRightIcon size={14} aria-hidden />
        </button>
      ))}
    </div>
  );
}

export function Start({ title, text, children }: { title: string; text: string; children: ReactNode }) {
  return (
    <div className="center">
      <div className="start">
        <MonitorIcon size={44} weight="light" />
        <Text as="div" size="4" weight="bold">
          {title}
        </Text>
        <Text as="p" size="2" color="gray">
          {text}
        </Text>
        {children}
      </div>
    </div>
  );
}
