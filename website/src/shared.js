/** The desk behind a link as a place for the stage. Only loaded for such a link. */
import KNOWN from "../../crates/core/src/known_apps.txt";
import ICONS from "./icons.json" with { type: "json" };
import { readDesk } from "./desk-code.js";
import { HUES, LAPTOP } from "./places.js";

/** For apps without an icon here, always the same one for the same app. */
const COLORS = ["#4a5bd4", "#0b8f7a", "#b5470f", "#8a3fc7", "#c22f5e", "#2d7d32", "#36567d", "#6b5a3a"];
/** The space between two displays side by side and one above the other, and what a desk may measure across. In units, see places.js. */
const GAP = 0.7,
  STACKED = 0.45,
  WIDEST = 17;

/** Null when the link is broken. */
export function shared(hash) {
  try {
    const { displays, windows } = readDesk(hash, KNOWN);
    // Small windows stand in front of large ones, so none is hidden.
    windows.sort((a, b) => b.w * b.h - a.w * a.h);
    return {
      displays: displays.length,
      windows: windows.length,
      names: [...new Set(windows.map((w) => w.app.name))],
      apps: windows.map(({ app }, i) => ({ id: `w${i}`, name: app.name, ...lookOf(app.id) })),
      plan: { desk: placeOf(displays, windows) },
    };
  } catch {
    return null;
  }
}

function lookOf(id) {
  if (Object.hasOwn(ICONS, id)) {
    const [color, glyph] = ICONS[id];
    return { color, glyph, ink: isLight(color) ? "#17181a" : "#ffffff" };
  }
  let sum = 0;
  for (const letter of id) sum = (sum * 31 + letter.charCodeAt(0)) % 65521;
  return { color: COLORS[sum % COLORS.length] };
}
function isLight(color) {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16));
  return r * 0.3 + g * 0.59 + b * 0.11 > 175;
}

/** Links tell the points of a display and not how large it is. Sharper ones are a little larger, as on most desks. */
function sizeOf({ w, h }) {
  const unit = (6.2 / 2560) * ((2560 * 1440) / (w * h)) ** 0.35;
  return [w * unit, h * unit];
}

/** Displays one above the other share a stand. */
function columnsOf(monitors) {
  const columns = [];
  for (const m of monitors.toSorted((a, b) => b.y + b.h - (a.y + a.h))) {
    const below = columns.find((c) =>
      c.every(
        (o) => o.y >= m.y + m.h - 1 && Math.min(o.x + o.w, m.x + m.w) - Math.max(o.x, m.x) > Math.min(o.w, m.w) / 2,
      ),
    );
    if (below) below.push(m);
    else columns.push([m]);
  }
  return columns;
}

/** The displays in one row on the desk, from left to right as they are arranged, and turned to whoever sits there. */
function placeOf(displays, windows) {
  const all = displays.map((d, i) => ({ ...d, id: d.laptop ? "l" : `m${i}`, middle: d.x + d.w / 2 }));
  const slots = Object.fromEntries(windows.map((w, i) => [`w${i}`, [all[w.display].id, w.x, w.y, w.w, w.h]]));
  const ids = Object.keys(slots);
  const covers = ([d, x, y, w, h], [e, u, v, s, t]) => d === e && x < u + s && u < x + w && y < v + t && v < y + h;
  const layers = {};
  ids.forEach((id, i) => {
    const under = ids.slice(0, i).filter((other) => covers(slots[id], slots[other]));
    layers[id] = Math.max(-1, ...under.map((other) => layers[other])) + 1;
  });
  // Where they come from: a heap in the middle of their display.
  const pile = Object.fromEntries(
    ids.map((id, i) => {
      const [d, , , w, h] = slots[id],
        [pw, ph] = [Math.min(w, 0.5), Math.min(h, 0.5)],
        off = ((i % 5) - 2) * 0.03;
      return [id, [d, (1 - pw) / 2 + off, (1 - ph) / 2 + off, pw, ph]];
    }),
  );
  const place = { hue: HUES.home, windows: slots, pile, layers, things: [], displays: {} };

  const laptop = all.find((d) => d.laptop),
    monitors = all.filter((d) => !d.laptop);
  if (!monitors.length)
    return {
      ...place,
      mid: 1.35,
      plinth: [8.6, 8.6, 4.3],
      displays: { l: { at: [0, 0, 0.1], turn: -0.12, scale: 1.45 } },
    };

  const row = columnsOf(monitors).map((column) => ({ column, middle: column[0].middle }));
  if (laptop) row.push({ middle: laptop.middle });
  row.sort((a, b) => a.middle - b.middle);
  for (const item of row) item.wide = item.column ? Math.max(...item.column.map((m) => sizeOf(m)[0])) : LAPTOP.w * 1.1;
  const whole = row.reduce((sum, item) => sum + item.wide + GAP, -GAP),
    k = Math.min(1, WIDEST / whole);
  let left = -whole / 2,
    top = LAPTOP.h;
  for (const { column, wide } of row) {
    const x = (left + wide / 2) * k,
      turn = -0.045 * x;
    left += wide + GAP;
    if (!column) {
      place.displays.l = { at: [x, 0, 0.9], turn: turn || 0.1, scale: Math.max(k, 0.8) };
      continue;
    }
    let foot = 1.2 * k;
    column.forEach((m, i) => {
      const size = sizeOf(m).map((v) => v * k);
      place.displays[m.id] = {
        size,
        at: [x, foot + size[1] / 2, -1.2 + Math.abs(x) * 0.08],
        turn,
        above: i ? STACKED : undefined,
      };
      foot += size[1] + STACKED;
    });
    top = Math.max(top, foot);
  }
  // In front of the widest display, where one sits.
  const main = row.filter((item) => item.column).reduce((a, b) => (b.wide > a.wide ? b : a));
  const [seat] = place.displays[main.column[0].id].at;
  place.things = [
    ["keyboard", seat, 0, 1.75],
    ["mouse", seat + 2.4, 0, 1.8, -0.1],
  ];
  return { ...place, mid: top * 0.42, plinth: [Math.max(whole * k, 8) + 1.6, 6.6] };
}
