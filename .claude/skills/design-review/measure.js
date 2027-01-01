// Paste this into the console of the browser, or run it in the page with a test tool. It changes nothing and returns
// what the eye gets wrong: faint words, words that are cut, and buttons that are hard to hit. Every line is a lead to
// look at, not a finding.
(() => {
  const canvas = Object.assign(document.createElement("canvas"), { width: 1, height: 1 });
  const pen = canvas.getContext("2d", { willReadFrequently: true });
  /** Any color CSS can name, as red, green, blue and how solid it is. */
  const read = (color) => {
    pen.clearRect(0, 0, 1, 1);
    pen.fillStyle = color;
    pen.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = pen.getImageData(0, 0, 1, 1).data;
    return [r, g, b, a / 255];
  };
  const over = (top, below) => [0, 1, 2].map((i) => top[i] * top[3] + below[i] * (1 - top[3])).concat(1);
  const light = (c) => {
    const [r, g, b] = c.map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const contrast = (a, b) => {
    const [x, y] = [light(a), light(b)].sort((p, q) => q - p);
    return (x + 0.05) / (y + 0.05);
  };
  const COLOR = /(?:rgba?|hsla?|oklch|oklab|color)\([^()]*\)/g;

  /** Every color that may be behind an element. Of a gradient it takes all stops, so the worst one counts. */
  const behind = (el) => {
    const layers = [];
    const at = el.getBoundingClientRect();
    for (let e = el; e; e = e.parentElement) {
      // A name can hang outside of what it belongs to, and then lies on something else.
      const r = e.getBoundingClientRect();
      const [x, y] = [at.x + at.width / 2, at.y + at.height / 2];
      if (x < r.left || x > r.right || y < r.top || y > r.bottom) continue;
      const s = getComputedStyle(e);
      const flat = read(s.backgroundColor);
      // One layer for each gradient, the top one first, and the plain color below them all.
      const own = s.backgroundImage
        .split(/,\s*(?=[a-z-]*(?:gradient|url)\()/)
        .map((g) => (g.match(COLOR) ?? []).map(read));
      for (const layer of [...own, flat[3] ? [flat] : []]) if (layer.length) layers.push(layer);
      if (layers.at(-1)?.every((c) => c[3] === 1)) break;
    }
    let found = [[255, 255, 255, 1]];
    for (const layer of layers.reverse()) found = layer.flatMap((c) => found.map((f) => over(c, f))).slice(0, 64);
    return found;
  };
  const solid = (el) => {
    let all = 1;
    for (let e = el; e; e = e.parentElement) all *= Number(getComputedStyle(e).opacity);
    return all;
  };
  const shown = (el) => {
    const r = el.getBoundingClientRect();
    return (
      solid(el) > 0.05 &&
      r.width > 1 &&
      r.height > 1 &&
      el.checkVisibility({ visibilityProperty: true }) &&
      !el.closest("[inert]")
    );
  };
  const name = (el) => {
    const words = (el.getAttribute("aria-label") || el.textContent || el.title || "").trim().slice(0, 40);
    return `${words} (${el.tagName.toLowerCase()}.${[...el.classList].slice(0, 3).join(".")})`;
  };

  // While a dialog is open, only what is in it can be used.
  const root = [...document.querySelectorAll("[role=dialog], [role=alertdialog], [role=menu]")].at(-1) ?? document.body;
  const [faint, cut, small] = [[], [], []];
  for (const el of root.querySelectorAll("*")) {
    if (!shown(el)) continue;
    const s = getComputedStyle(el);
    const words = [...el.childNodes].some((n) => n.nodeType === Node.TEXT_NODE && n.data.trim());
    if (words && !el.closest(":disabled, [aria-disabled=true], [data-disabled]")) {
      const ink = read(s.color);
      ink[3] *= solid(el);
      const worst = Math.min(...behind(el).map((b) => contrast(over(ink, b), b)));
      const size = Number.parseFloat(s.fontSize);
      const large = size >= 24 || (size >= 18.66 && Number(s.fontWeight) >= 700);
      if (worst < (large ? 3 : 4.5)) faint.push(`${worst.toFixed(1)} ${size}px ${name(el)}`);
    }
    if (words && el.scrollWidth > el.clientWidth + 1 && s.overflowX !== "visible") cut.push(name(el));
    if (el.matches("button:not([role=switch]), a[href], [role=checkbox], [role=radio]")) {
      const r = el.getBoundingClientRect();
      if (Math.min(r.width, r.height) < 20) small.push(`${Math.round(r.width)}×${Math.round(r.height)} ${name(el)}`);
    }
  }
  const wide = document.documentElement.scrollWidth > innerWidth;
  return { faint: [...new Set(faint)], cut: [...new Set(cut)], small: [...new Set(small)], wide };
})();
