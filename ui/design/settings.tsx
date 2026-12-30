import { GearSixIcon } from "@phosphor-icons/react";
import { SegmentedControl, Select, Switch, Text } from "@radix-ui/themes";
import type { ReactNode } from "react";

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

export function Setting({ label, hint, children }: { label: string; hint?: string; children?: ReactNode }) {
  return (
    <div className="setting">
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
