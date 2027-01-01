import {
  ArrowCircleUpIcon,
  ClockCounterClockwiseIcon,
  GearSixIcon,
  LayoutIcon,
  type Icon,
} from "@phosphor-icons/react";
import { Heading, SegmentedControl, Select, Switch, Tabs, Text } from "@radix-ui/themes";
import type { ReactNode } from "react";
import { Modal } from "./modal";

type SettingsButtonProps = {
  label: string;
  /** Something new to find there. */
  news?: string;
  onClick: () => void;
};

export function SettingsButton({ label, news, onClick }: SettingsButtonProps) {
  return (
    <button type="button" className="row settings-button" aria-haspopup="dialog" onClick={onClick}>
      <GearSixIcon size={16} />
      <Text size="2">{label}</Text>
      {news && (
        <Text size="1" className="news">
          {news}
        </Text>
      )}
    </button>
  );
}

export type SettingsGroup = "general" | "restoring" | "placing" | "updates";
const MARKS: Record<SettingsGroup, Icon> = {
  general: GearSixIcon,
  restoring: ClockCounterClockwiseIcon,
  placing: LayoutIcon,
  updates: ArrowCircleUpIcon,
};
type SettingsWindowProps = {
  open: boolean;
  title: string;
  close: string;
  group: SettingsGroup;
  groups: [group: SettingsGroup, name: string][];
  /** The group with something new in it, and what that is. */
  news?: { group: SettingsGroup; text: string };
  onPick: (group: SettingsGroup) => void;
  onClose: () => void;
  children: ReactNode;
};

/** What the settings are about on the left, the settings of the chosen group on the right. */
export function SettingsWindow({
  open,
  title,
  close,
  group,
  groups,
  news,
  onPick,
  onClose,
  children,
}: SettingsWindowProps) {
  return (
    <Modal open={open} title={title} close={close} width="700px" className="settings" onClose={onClose}>
      <Tabs.Root
        className="settings-groups"
        orientation="vertical"
        value={group}
        onValueChange={(next) => onPick(next as SettingsGroup)}
      >
        <Tabs.List aria-label={title}>
          {groups.map(([key, name]) => {
            const Mark = MARKS[key];
            return (
              <Tabs.Trigger key={key} value={key}>
                <Mark size={16} />
                {name}
                {news?.group === key && <i className="news-dot" role="img" aria-label={news.text} />}
              </Tabs.Trigger>
            );
          })}
        </Tabs.List>
        <Heading as="h2" size="4" trim="start" aria-hidden>
          {groups.find(([key]) => key === group)?.[1]}
        </Heading>
        {/* A new group starts at its top. */}
        <Tabs.Content key={group} value={group}>
          {children}
        </Tabs.Content>
      </Tabs.Root>
    </Modal>
  );
}

type SettingProps = {
  label: string;
  hint?: string;
  /** The hint takes a few lines, so what is set goes below it instead of next to it. */
  long?: boolean;
  children?: ReactNode;
};

export function Setting({ label, hint, long, children }: SettingProps) {
  return (
    <div className={long ? "setting long" : "setting"}>
      <span className="lines">
        <Text size="2" weight="medium">
          {label}
        </Text>
        {hint && (
          <Text size="1" color="gray">
            {hint}
          </Text>
        )}
      </span>
      {children}
    </div>
  );
}

/** A keyboard shortcut in the signs of macOS, next to what can be done with it. */
export const Keys = ({ signs, children }: { signs: string; children: ReactNode }) => (
  <div className="keys">
    <Text size="2">{signs}</Text>
    {children}
  </div>
);

type ChoiceProps = {
  label: string;
  value: string;
  options: [value: string, label: string][];
  onPick: (value: string) => void;
};

export function Choice({ label, value, options, onPick }: ChoiceProps) {
  return (
    <SegmentedControl.Root size="1" aria-label={label} value={value} onValueChange={onPick}>
      {options.map(([v, text]) => (
        <SegmentedControl.Item key={v} value={v}>
          {text}
        </SegmentedControl.Item>
      ))}
    </SegmentedControl.Root>
  );
}

/** The two forms of the list of workspaces, drawn with what each of them shows. */
export const ListForms = ({ label, value, options, onPick }: ChoiceProps) => (
  <div className="list-forms" role="group" aria-label={label}>
    {options.map(([v, text]) => (
      <button key={v} type="button" aria-pressed={v === value} onClick={() => onPick(v)}>
        <i className={`list-form at-wood as-${v}`} aria-hidden>
          <i />
          <i />
          <i />
        </i>
        {text}
      </button>
    ))}
  </div>
);

/** A `Choice` with too many options to show side by side. */
export const Picker = ({ label, value, options, disabled, onPick }: ChoiceProps & { disabled?: boolean }) => (
  <Select.Root value={value} disabled={disabled} onValueChange={onPick}>
    <Select.Trigger className="control" variant="soft" color="gray" aria-label={label} />
    <Select.Content position="popper">
      {options.map(([v, text]) => (
        <Select.Item key={v} value={v}>
          {text}
        </Select.Item>
      ))}
    </Select.Content>
  </Select.Root>
);

export const Toggle = ({
  label,
  on,
  disabled,
  onChange,
}: {
  label: string;
  on: boolean;
  disabled?: boolean;
  onChange: (on: boolean) => void;
}) => <Switch size="1" aria-label={label} checked={on} disabled={disabled} onCheckedChange={onChange} />;
