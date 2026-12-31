import {
  ArrowDownIcon,
  ArrowUpIcon,
  ImageIcon,
  MonitorIcon,
  PencilSimpleIcon,
  SlidersHorizontalIcon,
  SpeakerHighIcon,
  SpeakerSlashIcon,
  TrashIcon,
} from "@phosphor-icons/react";
import { Badge, ContextMenu, Switch, Text, TextField } from "@radix-ui/themes";
import { useEffect, useLayoutEffect, useRef, useState, type PointerEvent, type ReactNode } from "react";
import { AppIcon, IconButton } from "./basics";
import { LayoutMark } from "./layouts";

const row = (active: boolean, ...names: (string | false)[]) =>
  ["row", active && "active", ...names].filter(Boolean).join(" ");

function Lines({ top, bottom }: { top: string; bottom?: ReactNode }) {
  return (
    <span className="lines">
      <Text as="span" size="2" truncate>
        {top}
      </Text>
      {bottom && (
        <Text as="span" size="1" color="gray" truncate>
          {bottom}
        </Text>
      )}
    </span>
  );
}

/** An app with a saved window. */
type SavedApp = { id: string; name: string; icon?: string };

/** More would not fit next to each other in a narrow panel. */
const APPS_SHOWN = 5;

/**
 * What a layout is, from top to bottom: its name, its displays, and the apps that belong there. `field` takes the
 * place of the name while that is changed, and nothing else moves.
 */
function LayoutLines({ name, detail, connectedText, apps, field }: LayoutText & { field?: ReactNode }) {
  const shown = apps.length > APPS_SHOWN ? apps.slice(0, APPS_SHOWN - 1) : apps;
  return (
    <span className="lines">
      {field ?? (
        <Text as="span" size="2" weight="medium" truncate>
          {name}
        </Text>
      )}
      <span className="where-it-is">
        <Text as="span" size="1" color="gray" truncate>
          {detail}
        </Text>
        {connectedText && <Connected>{connectedText}</Connected>}
      </span>
      {apps.length > 0 && (
        <span className="apps" role="img" aria-label={apps.map((a) => a.name).join(", ")}>
          {shown.map((a) => (
            <AppIcon key={a.id} src={a.icon} />
          ))}
          {apps.length > shown.length && (
            <Text as="span" size="1" color="gray">
              +{apps.length - shown.length}
            </Text>
          )}
        </span>
      )}
    </span>
  );
}

/** The displays that are connected right now. Green says only this, everywhere. */
const Connected = ({ children }: { children: string }) => (
  <Badge color="green" size="1" className="connected" title={children}>
    <i />
    <span>{children}</span>
  </Badge>
);

type Mute = {
  muted: boolean;
  /** What a click does. */
  muteText: string;
  muteDisabled: boolean;
  onMute: () => void;
};

const MuteButton = ({ muted, muteText, muteDisabled, onMute }: Mute) => (
  <IconButton label={muteText} className={muted ? "mute muted" : "mute"} disabled={muteDisabled} onClick={onMute}>
    {muted ? <SpeakerSlashIcon size={16} /> : <SpeakerHighIcon size={16} />}
  </IconButton>
);

type Picture = {
  pictureText: string;
  /** Missing while there is nothing to show in it. */
  onPicture?: () => void;
};

/** Only in the menu of a row: nobody needs it for the daily work. */
const PictureItem = ({ pictureText, onPicture }: Picture) => (
  <ContextMenu.Item disabled={!onPicture} onSelect={onPicture}>
    <ImageIcon size={16} />
    {pictureText}
  </ContextMenu.Item>
);

type LayoutText = {
  name: string;
  detail: string;
  /** Set while its displays are connected. */
  connectedText?: string;
  apps: SavedApp[];
};

type FixedRowProps = Mute &
  Picture &
  LayoutText & {
    icon: string | null;
    selected: boolean;
    /** Nothing in it is stored yet. */
    unsaved?: boolean;
    onSelect: () => void;
  };

/** A layout that is there on its own: nothing to rename, sort or delete, but it opens like every other. */
export const FixedRow = ({
  name,
  detail,
  icon,
  connectedText,
  apps,
  selected,
  unsaved,
  onSelect,
  pictureText,
  onPicture,
  ...mute
}: FixedRowProps) => (
  <ContextMenu.Root>
    <ContextMenu.Trigger>
      <div className={row(selected, "layout", !!connectedText && "in-use", !!unsaved && "unsaved")}>
        <button type="button" className="row-main" aria-current={selected} onClick={onSelect}>
          <LayoutMark icon={icon} />
          <LayoutLines {...{ name, detail, connectedText, apps }} />
        </button>
        <MuteButton {...mute} />
        {selected && <i className="slide" />}
      </div>
    </ContextMenu.Trigger>
    <ContextMenu.Content size="1" variant="soft">
      <PictureItem {...{ pictureText, onPicture }} />
    </ContextMenu.Content>
  </ContextMenu.Root>
);

type LayoutRowProps = Mute &
  Picture &
  LayoutText & {
    renameText: string;
    nameLabel: string;
    deleteText: string;
    deleteLabel: string;
    selected: boolean;
    icon: string | null;
    editText: string;
    upText: string;
    downText: string;
    /** Missing at the end of the list. Dragging does the same. */
    onUp?: () => void;
    onDown?: () => void;
    displaysText: string;
    onEdit: () => void;
    onDisplays: () => void;
    onSelect: () => void;
    /** Until this settles the row shows the new name, so the old one never flashes back. */
    onRename: (name: string) => Promise<unknown>;
    onDelete: () => void;
  };

/** Right-click opens the menu; renaming happens in the row itself, as in Finder. */
export function LayoutRow({
  name: saved,
  detail,
  renameText,
  nameLabel,
  deleteText,
  deleteLabel,
  connectedText,
  apps,
  selected,
  icon,
  editText,
  upText,
  downText,
  onUp,
  onDown,
  displaysText,
  onEdit,
  onDisplays,
  onSelect,
  onRename,
  onDelete,
  pictureText,
  onPicture,
  ...mute
}: LayoutRowProps) {
  const [renaming, setRenaming] = useState(false);
  const [typed, setTyped] = useState<string | null>(null);
  const name = typed ?? saved;
  const rename = async (to: string) => {
    setTyped(to);
    try {
      await onRename(to);
    } finally {
      setTyped(null);
    }
  };
  const mini = <LayoutMark icon={icon} />;
  if (renaming) {
    return (
      <div className={row(selected, "layout", !!connectedText && "in-use")}>
        <div className="row-main">
          {mini}
          <LayoutLines
            {...{ name, detail, connectedText, apps }}
            field={
              <NameField
                label={nameLabel}
                name={name}
                onRename={(to) => void rename(to)}
                onClose={() => setRenaming(false)}
              />
            }
          />
        </div>
        {selected && <i className="slide" />}
      </div>
    );
  }
  return (
    <ContextMenu.Root>
      <ContextMenu.Trigger>
        <div className={row(selected, "layout", !!connectedText && "in-use")}>
          <button type="button" className="row-main" aria-current={selected} onClick={onSelect}>
            {mini}
            <LayoutLines {...{ name, detail, connectedText, apps }} />
          </button>
          <IconButton label={deleteLabel} className="reveal" onClick={onDelete}>
            <TrashIcon size={16} />
          </IconButton>
          <MuteButton {...mute} />
          {selected && <i className="slide" />}
        </div>
      </ContextMenu.Trigger>
      <ContextMenu.Content size="1" variant="soft">
        <ContextMenu.Item onSelect={() => setRenaming(true)}>
          <PencilSimpleIcon size={16} />
          {renameText}
        </ContextMenu.Item>
        <ContextMenu.Item onSelect={onEdit}>
          <SlidersHorizontalIcon size={16} />
          {editText}
        </ContextMenu.Item>
        <ContextMenu.Item onSelect={onDisplays}>
          <MonitorIcon size={16} />
          {displaysText}
        </ContextMenu.Item>
        <ContextMenu.Separator />
        <ContextMenu.Item disabled={!onUp} onSelect={onUp}>
          <ArrowUpIcon size={16} />
          {upText}
        </ContextMenu.Item>
        <ContextMenu.Item disabled={!onDown} onSelect={onDown}>
          <ArrowDownIcon size={16} />
          {downText}
        </ContextMenu.Item>
        <ContextMenu.Separator />
        <PictureItem {...{ pictureText, onPicture }} />
        <ContextMenu.Separator />
        <ContextMenu.Item color="red" onSelect={onDelete}>
          <TrashIcon size={16} />
          {deleteText}
        </ContextMenu.Item>
      </ContextMenu.Content>
    </ContextMenu.Root>
  );
}

/** Enter or leaving the field saves, Escape cancels. */
function NameField({
  label,
  name,
  onRename,
  onClose,
}: {
  label: string;
  name: string;
  onRename: (name: string) => void;
  onClose: () => void;
}) {
  const [draft, setDraft] = useState(name);
  const closed = useRef(false);
  const close = (save: boolean) => {
    if (closed.current) return;
    closed.current = true;
    if (save && draft.trim() && draft.trim() !== name) onRename(draft.trim());
    onClose();
  };
  return (
    <TextField.Root
      className="name-field"
      size="1"
      autoFocus
      autoComplete="off"
      maxLength={30}
      aria-label={label}
      value={draft}
      onChange={(e) => setDraft(e.target.value)}
      onFocus={(e) => e.target.select()}
      onBlur={() => close(true)}
      onKeyDown={(e) => {
        // 229: the key belongs to the input method, such as Enter finishing a Korean syllable.
        if (e.nativeEvent.isComposing || e.keyCode === 229) return;
        if (e.key === "Enter") close(true);
        else if (e.key === "Escape") close(false);
      }}
    />
  );
}

/** Rows that change places glide there, so nobody has to look for the one they just touched. */
export function Rows({ children }: { children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const before = useRef(new Map<Element, number>());
  useLayoutEffect(() => {
    const rows = [...ref.current!.children] as HTMLElement[];
    const now = new Map<Element, number>(rows.map((row) => [row, row.offsetTop]));
    // Behind other windows the page stands still, and rows would wait halfway.
    if (!document.hidden && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
      for (const row of rows) {
        const by = (before.current.get(row) ?? now.get(row)!) - now.get(row)!;
        if (by) row.animate([{ transform: `translateY(${by}px)` }, { transform: "none" }], GLIDE);
      }
    }
    before.current = now;
  });
  return (
    <div className="rows" ref={ref}>
      {children}
    </div>
  );
}
const GLIDE: KeyframeAnimationOptions = { duration: 240, easing: "cubic-bezier(0.2, 0, 0, 1)" };

type WindowRowProps = {
  app: string;
  icon?: string;
  title: string;
  note?: string;
  on: boolean;
  moved: boolean;
  /** Pointed at here or on the map. */
  active: boolean;
  selected: boolean;
  switchLabel: string;
  disabled: boolean;
  onSelect: () => void;
  onHover: (on: boolean) => void;
  onSwitch: () => void;
  /** The row can be dragged onto the map. */
  onGrab: (e: PointerEvent<HTMLElement>) => void;
  onMove: (e: PointerEvent) => void;
  onEnd: (e: PointerEvent) => void;
};

export function WindowRow({
  app,
  icon,
  title,
  note,
  on,
  moved,
  active,
  selected,
  switchLabel,
  disabled,
  onSelect,
  onHover,
  onSwitch,
  onGrab,
  onMove,
  onEnd,
}: WindowRowProps) {
  const ref = useRef<HTMLDivElement>(null);
  // Selecting a window on the map brings its row into view, scrolling the list and nothing else.
  useEffect(() => {
    const [el, list] = [ref.current, ref.current?.closest(".panel-scroll")];
    if (!selected || !el || !list) return;
    const [r, l] = [el.getBoundingClientRect(), list.getBoundingClientRect()];
    const above = r.top - l.top - 12;
    const below = r.bottom - l.bottom + 12;
    if (r.top < l.top) list.scrollBy({ top: above, behavior: "smooth" });
    else if (r.bottom > l.bottom) list.scrollBy({ top: Math.min(below, above), behavior: "smooth" });
  }, [selected]);
  return (
    <div
      ref={ref}
      className={row(active || selected, moved && "moved", !on && "loose")}
      onPointerEnter={() => onHover(true)}
      onPointerLeave={() => onHover(false)}
    >
      <button
        type="button"
        className="row-main"
        title={title}
        aria-current={selected}
        onClick={onSelect}
        // A finger scrolls the list instead.
        onPointerDown={(e) => e.pointerType === "mouse" && onGrab(e)}
        onPointerMove={onMove}
        onPointerUp={onEnd}
        onPointerCancel={onEnd}
      >
        <AppIcon src={icon} />
        <Lines top={app} bottom={note} />
      </button>
      <Switch size="1" checked={on} disabled={disabled} aria-label={switchLabel} onCheckedChange={onSwitch} />
    </div>
  );
}

/** A display in the details of a layout. */
export const DisplayRow = ({ name, size, onOpen }: { name: string; size: string; onOpen?: () => void }) => (
  <button type="button" className="row display-row" disabled={!onOpen} onClick={onOpen}>
    <MonitorIcon size={16} />
    <Text size="2" truncate className="grow">
      {name}
    </Text>
    <Text size="1" color="gray">
      {size}
    </Text>
  </button>
);
