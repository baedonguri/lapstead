import { AppWindowIcon, PlusIcon, WarningCircleIcon } from "@phosphor-icons/react";
import { Button as RadixButton, Callout, IconButton as RadixIconButton, Text, Tooltip } from "@radix-ui/themes";
import type { ReactNode } from "react";

type ButtonProps = {
  primary?: boolean;
  large?: boolean;
  disabled?: boolean;
  onClick?: () => void;
  children: ReactNode;
};

export function Button({ primary, large, disabled, onClick, children }: ButtonProps) {
  return (
    <RadixButton
      type="button"
      size={primary || large ? "2" : "1"}
      variant={primary ? "solid" : "soft"}
      className={primary || large ? undefined : "control"}
      color={primary ? undefined : "gray"}
      highContrast={!primary}
      disabled={disabled}
      onClick={onClick}
    >
      {children}
    </RadixButton>
  );
}

type IconButtonProps = {
  label: string;
  on?: boolean;
  pressed?: boolean;
  expanded?: boolean;
  disabled?: boolean;
  className?: string;
  onClick: () => void;
  children: ReactNode;
};

/** Every icon in the app sits in this button, so size, tooltip and hover are always the same. */
export function IconButton({ label, on, pressed, expanded, disabled, className, onClick, children }: IconButtonProps) {
  return (
    <Tooltip content={label}>
      <RadixIconButton
        type="button"
        size="2"
        variant="ghost"
        color={on ? undefined : "gray"}
        className={className}
        aria-label={label}
        aria-pressed={pressed}
        aria-expanded={expanded}
        disabled={disabled}
        onClick={onClick}
      >
        {children}
      </RadixIconButton>
    </Tooltip>
  );
}

/** Sits in the title of the list it adds to. */
export const AddButton = ({ label, onClick }: { label: string; onClick: () => void }) => (
  <IconButton label={label} on onClick={onClick}>
    <PlusIcon size={16} weight="bold" />
  </IconButton>
);

/** The app's own macOS icon. A plain window stands in until it is loaded. */
export function AppIcon({ src }: { src?: string }) {
  return (
    <span className="app-icon" aria-hidden>
      {src ? <img src={src} alt="" draggable={false} /> : <AppWindowIcon weight="light" />}
    </span>
  );
}

export const EmptyText = ({ children }: { children: ReactNode }) => (
  <Text as="p" size="2" color="gray" className="empty">
    {children}
  </Text>
);

export function Banner({ text, children }: { text: string; children?: ReactNode }) {
  return (
    <Callout.Root size="1" color="amber" className="banner">
      <Callout.Icon>
        <WarningCircleIcon size={16} />
      </Callout.Icon>
      <Callout.Text>{text}</Callout.Text>
      {children && <span className="banner-actions">{children}</span>}
    </Callout.Root>
  );
}
