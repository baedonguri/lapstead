import { ArrowUUpLeftIcon, ArrowUUpRightIcon, SidebarSimpleIcon } from "@phosphor-icons/react";
import { Heading, Text, Theme } from "@radix-ui/themes";
import { useRef, type ReactNode } from "react";
import { IconButton } from "./basics";
import { Place, type Room } from "./rooms";
import { useSlide } from "./slide";
import { bareTheme } from "./theme";

type ShellProps = {
  dark: boolean;
  /** The system draws a title bar above, so its window buttons are not in the corner. */
  hasTitleBar: boolean;
  /** A file that can be dropped is held over the window. */
  receiving: boolean;
  /** Where the open workspace is. */
  room: Room;
  top: ReactNode;
  left: ReactNode;
  /** The header and what has to be said before anything else, over the whole width. */
  head: ReactNode;
  right: ReactNode;
  /** What opens over the window. It is as light or dark as the app, whatever the room is. */
  dialogs: ReactNode;
  children: ReactNode;
};

export function Shell({ dark, hasTitleBar, receiving, room, top, left, head, right, dialogs, children }: ShellProps) {
  return (
    <Theme
      {...bareTheme}
      appearance={dark ? "dark" : "light"}
      className={["shell", hasTitleBar && "has-title-bar", receiving && "receiving"].filter(Boolean).join(" ")}
    >
      {top}
      <div className="body">
        {left}
        <Place room={room} dark={dark}>
          {head}
          <div className="work">
            {children}
            {right}
          </div>
        </Place>
      </div>
      {dialogs}
    </Theme>
  );
}

/**
 * The small displays over other apps. macOS takes a click while Control is held for one with the right button, and
 * Control may be a part of the shortcut, so there is no context menu.
 */
export const PeekShell = ({ dark, children }: { dark: boolean; children: ReactNode }) => (
  <Theme
    {...bareTheme}
    appearance={dark ? "dark" : "light"}
    className="shell peek"
    onContextMenu={(e) => e.preventDefault()}
  >
    <div className="stage">{children}</div>
  </Theme>
);

type TopBarProps = {
  leftLabel: string;
  left: boolean;
  undo: string;
  /** Missing when there is nothing to take back. */
  onUndo?: () => void;
  redo: string;
  /** Missing unless something was just taken back, and then the button is, too. */
  onRedo?: () => void;
  onLeft: () => void;
};

/**
 * The buttons of the app window itself, next to those of macOS if they are there. They never move. There is no bar around them: panels
 * and header reach up to the edge, and their empty parts drag the window.
 */
export function TopBar({ leftLabel, left, undo, onUndo, redo, onRedo, onLeft }: TopBarProps) {
  return (
    <nav className="top">
      <div>
        <IconButton label={leftLabel} expanded={left} onClick={onLeft}>
          <SidebarSimpleIcon size={16} />
        </IconButton>
        <IconButton label={undo} disabled={!onUndo} onClick={() => onUndo?.()}>
          <ArrowUUpLeftIcon size={16} />
        </IconButton>
        {onRedo && (
          <IconButton label={redo} onClick={onRedo}>
            <ArrowUUpRightIcon size={16} />
          </IconButton>
        )}
      </div>
    </nav>
  );
}

/** `footer` stays at the bottom while the rest scrolls. */
export function Panel({
  side,
  label,
  resting,
  head,
  footer,
  picked,
  children,
}: {
  side: "left" | "right";
  label: string;
  /** Stays in place but can't be used for now. */
  resting?: boolean;
  /** Stays at the top while the rest scrolls. */
  head?: ReactNode;
  footer?: ReactNode;
  /** The row that is open. Its background slides there from the last one. */
  picked?: string;
  children: ReactNode;
}) {
  const scroll = useRef<HTMLDivElement>(null);
  useSlide(scroll, picked);
  return (
    <aside className={`panel ${side}`} aria-label={label} inert={resting} data-tauri-drag-region>
      {head && (
        <div className="panel-head" data-tauri-drag-region>
          {head}
        </div>
      )}
      <div className="panel-scroll" ref={scroll}>
        {children}
      </div>
      {footer && <div className="panel-footer">{footer}</div>}
    </aside>
  );
}

export function PanelTitle({ children, detail, action }: { children: ReactNode; detail?: string; action?: ReactNode }) {
  return (
    <div className="panel-title">
      <Heading as="h2" size="1" weight="medium" color="gray" truncate>
        {children}
      </Heading>
      {detail && (
        <Text size="1" color="gray">
          {detail}
        </Text>
      )}
      {action}
    </div>
  );
}

/** Everything between the header and the bottom of the window. Nothing floats over it. */
export const Stage = ({ onClear, children }: { onClear: () => void; children: ReactNode }) => (
  <div className="stage" onPointerDown={(e) => !(e.target as Element).closest(".window, .beside, button") && onClear()}>
    {children}
  </div>
);
