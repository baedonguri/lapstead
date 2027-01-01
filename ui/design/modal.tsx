import { XIcon } from "@phosphor-icons/react";
import { AlertDialog, Button, Dialog, IconButton, Text } from "@radix-ui/themes";
import type { ReactNode } from "react";
import { isOnToast } from "./toast";

type ModalProps = {
  open: boolean;
  title: string;
  text?: string;
  close: string;
  width?: string;
  /** Starts in the first field instead of on the dialog itself. */
  typing?: boolean;
  className?: string;
  onClose: () => void;
  children: ReactNode;
};

/** Every dialog in the app but the question below. The X, Escape and a click outside all close it. */
export function Modal({ open, title, text, close, width = "520px", typing, className, onClose, children }: ModalProps) {
  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && onClose()}>
      <Dialog.Content
        maxWidth={width}
        aria-describedby={undefined}
        className={className ? `dialog ${className}` : "dialog"}
        // Escape first ends a syllable being typed in Korean.
        onEscapeKeyDown={(e) => e.isComposing && e.preventDefault()}
        onInteractOutside={(e) => isOnToast(e.target) && e.preventDefault()}
        onOpenAutoFocus={(e) => {
          if (typing) return;
          e.preventDefault();
          (e.currentTarget as HTMLElement).focus();
        }}
      >
        <div className="dialog-top">
          <Dialog.Title size="4" mb="0">
            {title}
          </Dialog.Title>
          {/* No tooltip here: it would take the first Escape. */}
          <Dialog.Close>
            <IconButton type="button" size="2" variant="ghost" color="gray" aria-label={close}>
              <XIcon size={16} />
            </IconButton>
          </Dialog.Close>
        </div>
        {text && (
          <Text as="p" size="2" color="gray">
            {text}
          </Text>
        )}
        {children}
      </Dialog.Content>
    </Dialog.Root>
  );
}

type ConfirmProps = {
  title: string;
  text: string;
  cancel: string;
  confirm: string;
  onCancel: () => void;
  onConfirm: () => void;
};

/** Asks before something is deleted. It starts on Cancel, so Return and Escape both leave everything as it is. */
export const Confirm = ({ title, text, cancel, confirm, onCancel, onConfirm }: ConfirmProps) => (
  <AlertDialog.Root open onOpenChange={(open) => !open && onCancel()}>
    <AlertDialog.Content maxWidth="340px" className="confirm">
      <AlertDialog.Title size="4" mb="0">
        {title}
      </AlertDialog.Title>
      <AlertDialog.Description size="2" color="gray">
        {text}
      </AlertDialog.Description>
      <div className="answers">
        <AlertDialog.Cancel>
          <Button type="button" variant="soft" color="gray" highContrast>
            {cancel}
          </Button>
        </AlertDialog.Cancel>
        <Button type="button" color="red" onClick={onConfirm}>
          {confirm}
        </Button>
      </div>
    </AlertDialog.Content>
  </AlertDialog.Root>
);
