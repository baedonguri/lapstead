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
import { useEffect, useId, useLayoutEffect, useRef, useState, type PointerEvent, type ReactNode } from "react";
import { AppIcon, IconButton } from "./basics";
import { DeskScene, RoomMark, type Room, type SceneDisplay } from "./rooms";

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

/** What gets selected elsewhere, such as on the map, comes into view here. It scrolls its list and nothing else. */
function useInView(selected: boolean) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const [el, list] = [ref.current, ref.current?.closest(".panel-scroll")];
    if (!selected || !el || !list) return;
    const [r, l] = [el.getBoundingClientRect(), list.getBoundingClientRect()];
    const above = r.top - l.top - 12;
    const below = r.bottom - l.bottom + 12;
    if (r.top < l.top) list.scrollBy({ top: above, behavior: "smooth" });
    else if (r.bottom > l.bottom) list.scrollBy({ top: Math.min(below, above), behavior: "smooth" });
  }, [selected]);
  return ref;
}

type LayoutText = {
  name: string;
  /** Its displays in a few words, or that nothing in it is saved. */
  detail: string;
  /** Every display by its name, for whoever points at it. */
  hint?: string;
  /** Set while its displays are connected. */
  connectedText?: string;
  /** The apps with a saved window. */
  apps: string[];
  room: Room;
  /** With it the row is a card: the desk in small above the name. */
  scene?: SceneDisplay[];
};

/**
 * What a layout is: its desk, its name, its displays. `field` takes the place of the name while that is changed, and
 * nothing else moves.
 */
function LayoutFace({
  name,
  detail,
  hint,
  connectedText,
  apps,
  room,
  scene,
  unsaved,
  field,
}: LayoutText & { unsaved?: boolean; field?: ReactNode }) {
  // The name too, because a long one is cut.
  const title = [name, hint].filter(Boolean).join("\n");
  const heading = field ?? (
    <Text as="span" size="2" weight="medium" truncate>
      {name}
    </Text>
  );
  const connected = connectedText && <Connected>{connectedText}</Connected>;
  const where = (
    <Text as="span" size="1" color="gray" truncate>
      {detail}
    </Text>
  );
  if (!scene)
    return (
      <>
        <RoomMark room={room} />
        <span className="lines" title={title}>
          {heading}
          <span className="where-it-is">
            {where}
            {connected}
          </span>
        </span>
      </>
    );
  return (
    <>
      <span className="lines" title={title}>
        <span className="where-it-is">
          {heading}
          {connected}
        </span>
        {/* The picture shows the displays. That nothing is saved yet can't be seen in it. */}
        {(unsaved || !scene.length) && where}
      </span>
      {/* Above the name on screen, but after it for those who hear it. */}
      <span
        className="scene-box"
        {...(apps.length ? { role: "img", "aria-label": apps.join(", ") } : { "aria-hidden": true })}
      >
        <DeskScene room={room} displays={scene} />
      </span>
    </>
  );
}

const layoutRow = (selected: boolean, scene?: SceneDisplay[], unsaved?: boolean) =>
  row(selected, "layout", !!scene && "card", !!unsaved && "unsaved");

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

type FixedRowProps = Mute &
  Picture &
  LayoutText & {
    selected: boolean;
    /** Nothing in it is stored yet. */
    unsaved?: boolean;
    onSelect: () => void;
  };

/** A layout that is there on its own: nothing to rename, sort or delete, but it opens like every other. */
export const FixedRow = ({ selected, unsaved, onSelect, pictureText, onPicture, ...rest }: FixedRowProps) => {
  const { muted, muteText, muteDisabled, onMute, ...text } = rest;
  const ref = useInView(selected);
  return (
    <ContextMenu.Root>
      <ContextMenu.Trigger>
        <div ref={ref} className={layoutRow(selected, text.scene, unsaved)}>
          <button type="button" className="row-main" aria-current={selected} onClick={onSelect}>
            <LayoutFace {...text} unsaved={unsaved} />
          </button>
          <MuteButton {...{ muted, muteText, muteDisabled, onMute }} />
          {selected && <i className="slide" />}
        </div>
      </ContextMenu.Trigger>
      <ContextMenu.Content size="1" variant="soft">
        <PictureItem {...{ pictureText, onPicture }} />
      </ContextMenu.Content>
    </ContextMenu.Root>
  );
};

type LayoutRowProps = Mute &
  Picture &
  LayoutText & {
    renameText: string;
    nameLabel: string;
    deleteText: string;
    deleteLabel: string;
    selected: boolean;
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
    /** Why a name can't be used, if it can't. */
    nameProblem: (name: string) => string | undefined;
    onDelete: () => void;
  };

/** Right-click opens the menu; renaming happens in the row itself, as in Finder. */
export function LayoutRow({
  name: saved,
  detail,
  hint,
  renameText,
  nameLabel,
  deleteText,
  deleteLabel,
  connectedText,
  apps,
  room,
  scene,
  selected,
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
  nameProblem,
  onDelete,
  pictureText,
  onPicture,
  ...mute
}: LayoutRowProps) {
  const ref = useInView(selected);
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
  const text = { name, detail, hint, connectedText, apps, room, scene };
  if (renaming) {
    return (
      <div className={layoutRow(selected, scene)}>
        <div className="row-main">
          <LayoutFace
            {...text}
            field={
              <NameField
                label={nameLabel}
                name={name}
                problemOf={nameProblem}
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
        <div ref={ref} className={layoutRow(selected, scene)}>
          <button type="button" className="row-main" aria-current={selected} onClick={onSelect}>
            <LayoutFace {...text} />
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

/** Enter or leaving the field saves, Escape cancels. A name that can't be used stays in the field until it is left. */
function NameField({
  label,
  name,
  problemOf,
  onRename,
  onClose,
}: {
  label: string;
  name: string;
  problemOf: (name: string) => string | undefined;
  onRename: (name: string) => void;
  onClose: () => void;
}) {
  const [draft, setDraft] = useState(name);
  const closed = useRef(false);
  const problem = problemOf(draft.trim());
  const problemId = useId();
  const all = useRef<HTMLSpanElement>(null);
  // The list may end right below the field.
  useEffect(() => {
    if (problem) all.current!.scrollIntoView({ block: "nearest" });
  }, [problem]);
  const close = (save: boolean) => {
    if (closed.current) return;
    closed.current = true;
    if (save && !problem && draft.trim() && draft.trim() !== name) onRename(draft.trim());
    onClose();
  };
  return (
    <span className="renaming" ref={all}>
      <TextField.Root
        className="name-field"
        size="1"
        autoFocus
        autoComplete="off"
        maxLength={30}
        aria-label={label}
        aria-invalid={!!problem}
        aria-describedby={problemId}
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        onFocus={(e) => e.target.select()}
        onBlur={() => close(true)}
        onKeyDown={(e) => {
          // 229: the key belongs to the input method, such as Enter finishing a Korean syllable.
          if (e.nativeEvent.isComposing || e.keyCode === 229) return;
          if (e.key === "Escape") close(false);
          else if (e.key === "Enter" && !problem) close(true);
        }}
      />
      <Text as="span" id={problemId} size="1" color="red" className="name-problem" role="alert">
        {problem}
      </Text>
    </span>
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
  const ref = useInView(selected);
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
