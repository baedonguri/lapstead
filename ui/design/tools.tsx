import { CaretDownIcon, CaretLeftIcon, PlusIcon, ProhibitIcon } from "@phosphor-icons/react";
import { Button as RadixButton, Text, TextField, Tooltip } from "@radix-ui/themes";
import { useState, type ReactNode } from "react";
import type { Rect } from "./map";

/** Names what is being set. The details of anything start with it. */
export function DetailHead({ icon, title, text, action }: DetailHeadProps) {
  return (
    <div className="detail-head">
      {icon}
      <span className="lines">
        <Text size="3" weight="bold" truncate>
          {title}
        </Text>
        <Text size="1" color="gray" truncate>
          {text}
        </Text>
      </span>
      {action}
    </div>
  );
}
type DetailHeadProps = { icon: ReactNode; title: string; text: string; action?: ReactNode };

/** From the details of one thing back to the list it was picked from. */
export const BackButton = ({ label, onClick }: { label: string; onClick: () => void }) => (
  <button type="button" className="back" onClick={onClick}>
    <CaretLeftIcon size={12} aria-hidden />
    {label}
  </button>
);

/** One thing to set, with its name above it and what it is set to at the end of that line. */
export const Section = ({
  title,
  value,
  startsColumn,
  children,
}: {
  title: string;
  value?: string;
  /** Where there are two columns, the second one starts with it. */
  startsColumn?: boolean;
  children: ReactNode;
}) => (
  <section className={startsColumn ? "section second" : "section"} aria-label={title}>
    <Text as="div" size="1" color="gray" className="section-title">
      <Text weight="medium">{title}</Text>
      {value && <Text truncate>{value}</Text>}
    </Text>
    {children}
  </section>
);

/** Things that belong together, so no line comes between them. */
export const Group = ({ children }: { children: ReactNode }) => <div className="together">{children}</div>;

/** Something about the item that waits for a decision. */
export const Notice = ({ text, children }: { text: string; children: ReactNode }) => (
  <div className="notice">
    <Text as="p" size="1">
      {text}
    </Text>
    <div className="evenly">{children}</div>
  </div>
);

type TileButton = {
  name: string;
  parts: Rect[];
  active: boolean;
  onPick: () => void;
  /** Pointed at, or not any more: the map shows what it would do. */
  onPreview: (on: boolean) => void;
};

/** Pictures of places with their names, so nobody has to guess what a picture means. */
export const Tiles = ({ tiles }: { tiles: TileButton[] }) => (
  <div className="tiles">
    {tiles.map((t) => (
      <button
        key={t.name}
        type="button"
        className="tile"
        aria-pressed={t.active}
        onPointerEnter={() => t.onPreview(true)}
        onPointerLeave={() => t.onPreview(false)}
        onClick={() => {
          t.onPreview(false);
          t.onPick();
        }}
      >
        <TileIcon parts={t.parts} />
        <span>{t.name}</span>
      </button>
    ))}
  </div>
);

type PictureButton = { name: string; active: boolean; onPick: () => void };
type PicturesProps = {
  none: PictureButton;
  /** `src` is missing while a picture loads, and when its file is gone. */
  pictures: (PictureButton & { key: string; src?: string })[];
  add: Omit<PictureButton, "active">;
  disabled: boolean;
};

/** Pictures to choose one from, after the choice of none and before the way to add another. */
export const Pictures = ({ none, pictures, add, disabled }: PicturesProps) => (
  <div className="pictures">
    <button type="button" className="tile" aria-pressed={none.active} disabled={disabled} onClick={none.onPick}>
      <i>
        <ProhibitIcon size={18} />
      </i>
      <span>{none.name}</span>
    </button>
    {pictures.map((p) => (
      <button
        key={p.key}
        type="button"
        className="tile"
        title={p.name}
        aria-pressed={p.active}
        disabled={disabled}
        onClick={p.onPick}
      >
        <i style={p.src ? { backgroundImage: `url("${p.src}")` } : undefined} />
        <span>{p.name}</span>
      </button>
    ))}
    <button type="button" className="tile" disabled={disabled} onClick={add.onPick}>
      <i>
        <PlusIcon size={18} />
      </i>
      <span>{add.name}</span>
    </button>
  </div>
);

export const More = ({ open, label, onClick }: { open: boolean; label: string; onClick: () => void }) => (
  <button type="button" className="more" aria-expanded={open} onClick={onClick}>
    {label}
    <CaretDownIcon size={12} />
  </button>
);

type SizeFieldsProps = {
  widthLabel: string;
  heightLabel: string;
  ratioLabel: string;
  width: number;
  height: number;
  onSize: (w: number, h: number) => void;
  ratios: { label: string; hint: string; onPick: () => void }[];
};

/** One line for each thing: its name on the left, its value on the right. */
export const SizeFields = (p: SizeFieldsProps) => (
  <div className="fields">
    <Text size="2">{p.widthLabel}</Text>
    <NumberField label={p.widthLabel} value={p.width} onCommit={(v) => p.onSize(v, p.height)} />
    <Text size="2">{p.heightLabel}</Text>
    <NumberField label={p.heightLabel} value={p.height} onCommit={(v) => p.onSize(p.width, v)} />
    <Text size="2">{p.ratioLabel}</Text>
    <div className="ratios" role="group" aria-label={p.ratioLabel}>
      {p.ratios.map((r) => (
        <Tooltip key={r.label} content={r.hint}>
          <RadixButton
            type="button"
            size="1"
            variant="soft"
            color="gray"
            highContrast
            className="control"
            onClick={r.onPick}
          >
            {r.label}
          </RadixButton>
        </Tooltip>
      ))}
    </div>
  </div>
);

/** A monitor with the parts windows would take, on the same grid and stroke as the icon set. */
export function TileIcon({ parts }: { parts: Rect[] }) {
  return (
    <svg width="26" height="18" viewBox="0 0 26 18" aria-hidden>
      <rect
        x="0.75"
        y="0.75"
        width="24.5"
        height="16.5"
        rx="3"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.25"
        opacity="0.55"
      />
      {parts.map((p, i) => (
        <rect
          key={i}
          x={3 + p.x * 20 + (p.x > 0 ? 0.5 : 0)}
          y={3 + p.y * 12 + (p.y > 0 ? 0.5 : 0)}
          width={p.w * 20 - (p.w < 1 ? 1 : 0)}
          height={p.h * 12 - (p.h < 1 ? 1 : 0)}
          rx="1"
          fill="currentColor"
        />
      ))}
    </svg>
  );
}

/** Commits on Enter or when leaving the field, so half-typed numbers never move a window. */
function NumberField({ label, value, onCommit }: { label: string; value: number; onCommit: (value: number) => void }) {
  const [draft, setDraft] = useState<string | null>(null);
  const commit = () => {
    const next = Math.round(Number(draft));
    if (draft !== null && next > 0 && next !== value) onCommit(next);
    setDraft(null);
  };
  return (
    <TextField.Root
      variant="soft"
      color="gray"
      className="number"
      inputMode="numeric"
      aria-label={label}
      value={draft ?? value}
      onChange={(e) => setDraft(e.target.value)}
      onFocus={(e) => e.target.select()}
      onBlur={commit}
      onKeyDown={(e) => (e.key === "Enter" ? commit() : e.key === "Escape" && setDraft(null))}
    />
  );
}
