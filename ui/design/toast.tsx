import { WarningCircleIcon } from "@phosphor-icons/react";
import { Theme } from "@radix-ui/themes";
import { useEffect } from "react";
import { createPortal } from "react-dom";
import { bareTheme } from "./theme";

type ToastProps = {
  dark: boolean;
  /** The list of workspaces is open. The toast stands in the middle of what is left. */
  besideList: boolean;
  message: { text: string; failed?: boolean; onUndo?: () => void } | null;
  undo: string;
  /** It stays as long as someone points at it or has the keyboard on it. */
  onHold: (held: boolean) => void;
};

/**
 * What happened, when the screen doesn't show it. Above everything, because it may be about something done in a dialog.
 * The box is always there, or a screen reader would not notice that something appeared in it.
 */
export const Toast = ({ dark, besideList, message, undo, onHold }: ToastProps) =>
  createPortal(
    <Theme
      {...bareTheme}
      appearance={dark ? "dark" : "light"}
      className={besideList ? "toasts beside-list" : "toasts"}
      role="status"
      aria-live="polite"
    >
      {message && <Words key={message.text} {...{ message, undo, onHold }} />}
    </Theme>,
    document.body,
  );

type WordsProps = Pick<ToastProps, "undo" | "onHold"> & { message: NonNullable<ToastProps["message"]> };

function Words({ message, undo, onHold }: WordsProps) {
  // Nothing tells that the pointer left when this goes away under it, as after a click on Undo.
  useEffect(() => () => onHold(false), [onHold]);
  return (
    <div
      className={message.failed ? "toast failed" : "toast"}
      onPointerEnter={() => onHold(true)}
      onPointerLeave={() => onHold(false)}
      onFocus={() => onHold(true)}
      onBlur={() => onHold(false)}
    >
      {message.failed && <WarningCircleIcon size={16} weight="fill" aria-hidden />}
      <span>{message.text}</span>
      {message.onUndo && (
        <button type="button" onClick={message.onUndo}>
          {undo}
        </button>
      )}
    </div>
  );
}

/**
 * Whether something happened on a toast. It belongs to no dialog, so it is not outside of one either.
 * After a click on Undo the toast is gone from the page, so this looks for the toast and not for what was around it.
 */
export const isOnToast = (target: EventTarget | null) => target instanceof Element && !!target.closest(".toast");
