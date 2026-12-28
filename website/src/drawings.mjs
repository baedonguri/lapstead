/**
 * What to press on the way to the first start, drawn: only what matters has words, and what to press has the colour of the
 * site. The text next to each drawing says the same, so they are hidden from screen readers.
 */
const esc = (s) => s.replace(/&/g, "&amp;");
const label = (x, y, words, more = "") => `<text x="${x}" y="${y}" ${more}>${esc(words)}</text>`;
const line = (x, y, width) => `<rect class="line" x="${x}" y="${y}" width="${width}" height="8" rx="4"/>`;
const button = (x, y, width, words, kind) =>
  `<rect class="${kind}" x="${x}" y="${y}" width="${width}" height="28" rx="8"/>` +
  label(x + width / 2, y + 18.5, words, `class="on-${kind}" text-anchor="middle"`);
const pointer = (x, y) =>
  `<path class="pointer" transform="translate(${x} ${y})" d="M0 0v17l4-4 3.4 7.4 3.4-1.6L7.6 12H13z"/>`;
const frame = (x, y, width, height) =>
  `<rect class="window" x="${x}" y="${y}" width="${width}" height="${height}" rx="12"/>`;
const lights = (x, y) => `<path class="lights" d="M${x} ${y}h0M${x + 12} ${y}h0M${x + 24} ${y}h0"/>`;
const toggle = (x, y, on) =>
  `<rect class="${on ? "press" : "line"}" x="${x}" y="${y}" width="34" height="20" rx="10"/>` +
  `<circle class="knob" cx="${x + (on ? 24 : 10)}" cy="${y + 10}" r="7.5"/>`;

export function drawings(t, icon) {
  const app = (x, y, size) => `<image href="${icon}" x="${x}" y="${y}" width="${size}" height="${size}"/>`;
  const settings = frame(24, 20, 272, 160) + lights(42, 37) + `<path class="edge" d="M96 20v160"/>`;
  const side = [62, 82, 102, 122].map((y) => line(38, y, 42)).join("");
  return [
    frame(24, 20, 272, 160) +
      lights(42, 37) +
      app(58, 64, 64) +
      label(90, 150, "Lapstead", 'text-anchor="middle"') +
      `<path class="way" d="M138 96h42m-9-9 9 9-9 9"/>` +
      `<path class="folder" d="M198 78a6 6 0 0 1 6-6h16l7 7h29a6 6 0 0 1 6 6v33a6 6 0 0 1-6 6h-52a6 6 0 0 1-6-6z"/>` +
      label(230, 150, t.folder, 'text-anchor="middle"'),
    frame(76, 14, 168, 172) +
      app(140, 28, 40) +
      `<path class="warn" d="M178 54l12 20h-24z"/><path class="mark" d="M178 61v6M178 70.500v0"/>` +
      line(104, 84, 112) +
      line(118, 98, 84) +
      button(92, 114, 136, t.done, "press") +
      button(92, 148, 136, t.trash, "other") +
      pointer(212, 132),
    settings +
      side +
      label(110, 48, t.privacy) +
      line(110, 66, 172) +
      line(110, 82, 150) +
      `<path class="edge" d="M110 104h172"/>` +
      app(108, 114, 26) +
      label(140, 131, "Lapstead") +
      button(162, 144, 120, t.open, "press") +
      pointer(268, 162),
    settings +
      side +
      label(110, 48, t.access) +
      `<circle class="line" cx="121" cy="77" r="9"/>` +
      line(140, 73, 60) +
      toggle(248, 67, false) +
      `<path class="edge" d="M110 97h172"/>` +
      app(108, 105, 26) +
      label(140, 123, "Lapstead") +
      toggle(248, 108, true) +
      `<path class="edge" d="M110 139h172"/>` +
      `<circle class="line" cx="121" cy="159" r="9"/>` +
      line(140, 155, 72) +
      toggle(248, 149, false) +
      pointer(270, 121),
  ].map((inside) => `<svg class="drawn" viewBox="0 0 320 200" aria-hidden="true">${inside}</svg>`);
}
