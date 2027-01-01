import { ListBulletsIcon, SlidersHorizontalIcon } from "@phosphor-icons/react";
import { Button, Heading, Tabs, Text, Tooltip } from "@radix-ui/themes";
import { useRef, type ReactNode } from "react";
import { IconButton } from "./basics";
import { useSlide } from "./slide";

type ViewsProps<V> = {
  label: string;
  view: V;
  views: [view: V, name: string][];
  disabled?: boolean;
  onPick: (view: V) => void;
};

/** Switches what is shown below it, always as tabs on the line at the top. A `Choice` sets a value instead. */
export function Views<V extends string>({ label, view, views, disabled, onPick }: ViewsProps<V>) {
  const ref = useRef<HTMLDivElement>(null);
  useSlide(ref, view);
  return (
    <Tabs.Root ref={ref} className="views" value={view} onValueChange={(v) => onPick(v as V)}>
      <Tabs.List aria-label={label}>
        {views.map(([key, name]) => (
          <Tabs.Trigger key={key} value={key} disabled={disabled}>
            {name}
            {key === view && <i className="slide" />}
          </Tabs.Trigger>
        ))}
      </Tabs.List>
    </Tabs.Root>
  );
}

type HeadProps = {
  title: string;
  /** Opens what is set for the thing in the title, right next to it. */
  settings?: false | { label: string; open: boolean; disabled: boolean; onClick: () => void };
  views?: ReactNode;
  /** What to do next, as one primary button at the end. Quieter ones go before it. */
  children?: ReactNode;
  /** Opens the panel below it, see `PanelButton`. */
  panel?: ReactNode;
};

/** One line, as high as the first row of the panels: where you are, what can be set here, what comes next. */
export const Head = ({ title, settings, views, children, panel }: HeadProps) => (
  <header data-tauri-drag-region>
    <Heading as="h1" size="7" weight="bold" className="where" title={title} truncate data-tauri-drag-region>
      {title}
    </Heading>
    {settings && (
      <IconButton
        label={settings.label}
        expanded={settings.open}
        disabled={settings.disabled}
        className="where-settings"
        onClick={settings.onClick}
      >
        <SlidersHorizontalIcon size={18} />
      </IconButton>
    )}
    {views}
    <div className="next">{children}</div>
    {panel}
  </header>
);

type PanelButtonProps = { text: string; label: string; open: boolean; disabled: boolean; onClick: () => void };

/** Shows or hides the panel under it. In a narrow window only its icon is left. */
export const PanelButton = ({ text, label, open, disabled, onClick }: PanelButtonProps) => (
  <Tooltip content={label}>
    <button
      type="button"
      className="panel-button"
      aria-label={label}
      aria-expanded={open}
      disabled={disabled}
      onClick={onClick}
    >
      <ListBulletsIcon size={18} />
      <span>{text}</span>
    </button>
  </Tooltip>
);

type NamedButtonProps = { label: string; primary?: boolean; disabled?: boolean; onClick: () => void };

/** For words with a name the person chose. That can be long, and the button is cut off rather than the tabs. */
export const NamedButton = ({ label, primary, disabled, onClick }: NamedButtonProps) => (
  <Button
    type="button"
    size="2"
    {...(primary ? {} : ({ variant: "soft", color: "gray", highContrast: true } as const))}
    className="named"
    title={label}
    disabled={disabled}
    onClick={onClick}
  >
    <span>{label}</span>
  </Button>
);

type CaptionProps = {
  text: string;
  /** Takes the place of `text` for a moment. */
  message?: { text: string; failed?: boolean; onUndo?: () => void } | null;
  undo: string;
};

/** Belongs to the picture above it: how to use it, or what the screen can't show. Empty most of the time. */
export const Caption = ({ text, message, undo }: CaptionProps) => (
  <Text
    key={message?.text ?? text}
    as="p"
    size="2"
    color={message?.failed ? "amber" : "gray"}
    highContrast={!!message && !message.failed}
    className="status"
    data-under="caption"
    role="status"
  >
    {message?.text ?? text}
    {message?.onUndo && (
      <button type="button" className="link" onClick={message.onUndo}>
        {undo}
      </button>
    )}
  </Text>
);
