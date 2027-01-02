/** The words of the site as HTML and as the files for search engines and AI. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { common, guides } from "./guides.mjs";
import { MARK } from "./desk-code.js";
import { drawings } from "./drawings.mjs";

export const esc = (s) =>
  String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const json = (value) => JSON.stringify(value).replace(/</g, "\\u003c");
export const each = (items, write) => items.map(write).join("\n");

// From Phosphor Icons (MIT), bold, the set the app uses.
const icon = (path) =>
  `<svg viewBox="0 0 256 256" width="20" height="20" fill="currentColor" aria-hidden="true"><path d="${path}"/></svg>`;
export const LOGO = readFileSync(new URL("./logo.svg", import.meta.url), "utf8").trim();
const GLOBE = icon(
  "M128,20A108,108,0,1,0,236,128,108.12,108.12,0,0,0,128,20Zm0,187a113.4,113.4,0,0,1-20.39-35h40.82a116.94,116.94,0,0,1-10,20.77A108.61,108.61,0,0,1,128,207Zm-26.49-59a135.42,135.42,0,0,1,0-40h53a135.42,135.42,0,0,1,0,40ZM44,128a83.49,83.49,0,0,1,2.43-20H77.25a160.63,160.63,0,0,0,0,40H46.43A83.49,83.49,0,0,1,44,128Zm84-79a113.4,113.4,0,0,1,20.39,35H107.59a116.94,116.94,0,0,1,10-20.77A108.61,108.61,0,0,1,128,49Zm50.73,59h30.82a83.52,83.52,0,0,1,0,40H178.75a160.63,160.63,0,0,0,0-40Zm20.77-24H173.71a140.82,140.82,0,0,0-15.5-34.36A84.51,84.51,0,0,1,199.52,84ZM97.79,49.64A140.82,140.82,0,0,0,82.29,84H56.48A84.51,84.51,0,0,1,97.79,49.64ZM56.48,172H82.29a140.82,140.82,0,0,0,15.5,34.36A84.51,84.51,0,0,1,56.48,172Zm101.73,34.36A140.82,140.82,0,0,0,173.71,172h25.81A84.51,84.51,0,0,1,158.21,206.36Z",
);
const STAR = icon(
  "M243,96a20.33,20.33,0,0,0-17.74-14l-56.59-4.57L146.83,24.62a20.36,20.36,0,0,0-37.66,0L87.35,77.44,30.76,82A20.45,20.45,0,0,0,19.1,117.88l43.18,37.24-13.2,55.7A20.37,20.37,0,0,0,79.57,233L128,203.19,176.43,233a20.39,20.39,0,0,0,30.49-22.15l-13.2-55.7,43.18-37.24A20.43,20.43,0,0,0,243,96ZM172.53,141.7a12,12,0,0,0-3.84,11.86L181.58,208l-47.29-29.08a12,12,0,0,0-12.58,0L74.42,208l12.89-54.4a12,12,0,0,0-3.84-11.86L41.2,105.24l55.4-4.47a12,12,0,0,0,10.13-7.38L128,41.89l21.27,51.5a12,12,0,0,0,10.13,7.38l55.4,4.47Z",
);
const CHECK = icon(
  "M232.49,80.49l-128,128a12,12,0,0,1-17,0l-56-56a12,12,0,1,1,17-17L96,183,215.51,63.51a12,12,0,0,1,17,17Z",
);
export const INSTALLER = "/releases/latest/download/Lapstead.dmg";
const WINDOWS = "/releases/latest/download/Lapstead-setup.exe";
/** Where the README says what the version for Windows lacks, by language. */
const MISSING = { en: "/blob/main/README.md#windows-beta", ko: "/blob/main/README.ko.md#windows-베타" };
const ISSUES = "/issues";
const CONTRIBUTING = "/blob/main/CONTRIBUTING.md";

/** The apps in the comparison, in the order of its columns. */
export const APPS = [
  ["Lapstead"],
  ["Display Maid", "https://apps.apple.com/us/app/display-maid/id450063525"],
  ["Stay", "https://cordlessdog.com/stay/"],
  ["Moom", "https://manytricks.com/moom/"],
];

// The check has its word in the text too: what reads the page without drawing it would find an empty cell.
export const cell = (t, x) => {
  if (x === null) return `<td class="none">${esc(t.unknown)}</td>`;
  return `<td>${x === true ? `${CHECK}<span class="unseen">${esc(t.yes)}</span>` : esc(x)}</td>`;
};

/** The apps side by side. */
export const table = (t) => `<table>
    <thead><tr><td></td>${each(APPS, ([name, url]) => `<th scope="col">${url ? `<a href="${url}">${name}</a>` : name}</th>`)}</tr></thead>
    <tbody>${each(
      t.rows,
      ([what, ...apps]) => `<tr><th scope="row">${esc(what)}</th>${each(apps, (x) => cell(t, x))}</tr>`,
    )}</tbody>
  </table>`;

/** The links to guides at the end of a page, under a title that says they are not about the app. */
export const tips = (title, links, up) =>
  links.length
    ? `<nav class="guides" aria-labelledby="tips"><strong id="tips">${esc(title)}</strong>${each(links, (g) => `<a href="${up}${g.path}">${esc(g.h1)}</a>`)}</nav>`
    : "";

/** Has to be there before anything that loads. Everything comes from the site itself; `inline` are the scripts in the page. */
export const policy = (...inline) => {
  const hashes = inline.map((script) => ` 'sha256-${createHash("sha256").update(script).digest("base64")}'`).join("");
  const own = ["style", "img", "font", "media"].map((kind) => `${kind}-src 'self'`).join("; ");
  return `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self'${hashes}; ${own}; base-uri 'none'; form-action 'none'">`;
};

const head = (lang, text, site) => {
  const t = text[lang];
  const app = {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: "Lapstead",
    description: t.description,
    url: site.url + t.path,
    image: `${site.url}og.png`,
    applicationCategory: "UtilitiesApplication",
    operatingSystem: "macOS 14 or later, Windows 10 or later",
    isAccessibleForFree: true,
    inLanguage: lang,
    license: "https://opensource.org/license/mit",
    offers: { "@type": "Offer", price: 0, priceCurrency: "USD" },
    author: { "@type": "Person", name: "baedonguri", url: "https://github.com/baedonguri" },
    sameAs: site.repo,
    downloadUrl: site.repo + INSTALLER,
  };
  return `<title>${esc(t.title)}</title>
<meta name="description" content="${esc(t.description)}">
<link rel="canonical" href="${site.url}${t.path}">
${each(Object.entries(text), ([l, x]) => `<link rel="alternate" hreflang="${l}" href="${site.url}${x.path}">`)}
<link rel="alternate" hreflang="x-default" href="${site.url}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Lapstead">
<meta property="og:title" content="${esc(t.title)}">
<meta property="og:description" content="${esc(t.description)}">
<meta property="og:url" content="${site.url}${t.path}">
<meta property="og:locale" content="${t.ogLocale}">
<meta property="og:image" content="${site.url}og${lang === "en" ? "" : `-${lang}`}.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image">
<script type="application/ld+json">${json(app)}</script>`;
};

export function page(lang, text, site) {
  const t = text[lang];
  const scene = t.scene;
  const up = "../".repeat(t.path.split("/").length - 1);
  const repo = (style, label, to = "", icon = "") =>
    `<a class="${style}" href="${site.repo}${to}">${icon}${esc(label)}</a>`;
  const drawn = drawings(t.install.drawn, `${up}icon.png`);
  // The script puts the number of windows where the # is.
  const words = {
    ...scene,
    play: t.features.play,
    pause: t.features.pause,
    moved: scene.moved("#"),
    moved1: scene.moved(1),
    restore: scene.restore("#"),
    restore1: scene.restore(1),
    desk: t.desk,
  };
  const place = (id, hue = id) => `<section class="place on-${hue}" id="${id}">`;
  const early = `if (location.hash.startsWith("${MARK}")) document.documentElement.classList.add("shared")`;
  return `<!DOCTYPE html>
<html lang="${lang}">
<head>
<meta charset="utf-8">
${policy(early)}
<meta name="viewport" content="width=device-width,initial-scale=1">
${head(lang, text, site)}
<link rel="icon" href="${up}icon.png">
<link rel="preload" href="${up}font/${lang === "ko" ? "korean" : "latin"}.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${up}style.css">
<script>${early}</script>
</head>
<body>
<a class="skip" href="#main">${esc(t.skip)}</a>
<canvas id="stage" role="img" aria-label="${esc(scene.label)}"></canvas>
<header>
  <a href="./" aria-label="Lapstead">${LOGO}</a>
  <nav>
    ${each(Object.entries(t.nav), ([id, label]) => `<a class="wide" href="#${id}">${esc(label)}</a>`)}
    <details class="lang">
      <summary aria-label="${esc(t.language)}: ${t.name}">${GLOBE}<span lang="${lang}">${t.name}</span></summary>
      <ul>${each(Object.entries(text), ([l, x]) => {
        const here = l === lang ? ' aria-current="true"' : "";
        return `<li><a href="${up + x.path || "./"}" lang="${l}" hreflang="${l}"${here}>${x.name}</a></li>`;
      })}</ul>
    </details>
  </nav>
</header>
<main id="main">
${place("desk", "home")}
  <div class="say">
    <h2>${esc(t.desk.h)}</h2>
    <p id="what"></p>
    <p id="apps"></p>
    <div class="acts" id="take" hidden>
      <a class="btn" id="open" hidden>${esc(t.desk.open)}</a>
      <button class="btn" id="send" hidden>${esc(t.desk.send)}</button>
      ${repo("btn line", t.download, INSTALLER)}
    </div>
    <small id="needs" hidden>${esc(t.desk.needs)}</small>
    <button class="btn go again" hidden></button>
  </div>
</section>
${place("home")}
  <div class="say">
    <h1>${esc(t.h1).replace("\n", "<br>")}</h1>
    <p>${esc(t.lead)}</p>
    <div class="acts">${repo("btn", t.download, INSTALLER)}${repo("btn line", t.windows, WINDOWS)}${repo("btn line", t.github)}</div>
    <small>${esc(t.needs)}<br>${esc(t.next)}</small>
  </div>
  <div class="state" data-is="off">
    <div role="status"><strong id="state">${esc(scene.off[0])}</strong><span id="detail">${esc(scene.off[1])}</span></div>
    <button class="btn" id="do">${esc(scene.plug)}</button>
  </div>
</section>
${each(
  Object.entries(t.places),
  ([id, { h, p }]) => `${place(id)}
  <div class="say"><h2>${esc(h)}</h2><p>${esc(p)}</p><button class="btn go again" hidden></button></div>
</section>`,
)}

<div class="page">
<section id="why">
  <h2>${esc(t.why.h)}</h2>
  <p class="lead">${esc(t.why.p)}</p>
  <ul class="three">${each(t.why.items, ([h, p]) => `<li><h3>${esc(h)}</h3><p>${esc(p)}</p></li>`)}</ul>
</section>

<section id="features">
  <h2>${esc(t.features.h)}</h2>
  <ul class="tour">${each(
    t.features.items,
    ([name, h, p], i) => `<li${i ? "" : ' class="on"'}>
    <div><h3><button aria-pressed="${!i}">${esc(h)}</button></h3><p>${esc(p)}</p></div>
    <div class="film">
      <img src="${up}film-${name}-${lang}.webp" alt="${esc(t.features.alt(h, t.films[name]))}" width="2160" height="1440" loading="lazy">
      <button hidden data-film="${up}film-${name}-${lang}.mp4"></button>
    </div>
  </li>`,
  )}</ul>
</section>

<section id="compare">
  <h2>${esc(t.compare.h)}</h2>
  ${table(t.compare)}
  <p class="note">${esc(t.compare.note)}</p>
</section>

<section id="install">
  <h2>${esc(t.install.h)}</h2>
  <p class="lead">${esc(t.install.p)}</p>
  <ol class="steps">${each(t.install.steps, ([h, p], i) => `<li>${drawn[i]}<h3>${i + 1}. ${esc(h)}</h3><p>${esc(p)}</p></li>`)}</ol>
  <p class="note">${esc(t.install.note)}</p>
  <h3 class="other">${esc(t.install.windows.h)}</h3>
  <p class="lead">${esc(t.install.windows.p)}</p>
  <p class="note">${esc(t.install.windows.note)} ${repo("", t.install.windows.missing, MISSING[lang])}</p>
</section>

<section id="faq">
  <h2>${esc(t.faq.h)}</h2>
  <div class="faq">${each(t.faq.items, ([q, a]) => `<details><summary>${esc(q)}</summary><p>${esc(a)}</p></details>`)}</div>
</section>

<footer>
  <div>
    <p class="ask">${esc(t.star.ask)}</p>
    <div class="acts">${repo("btn", t.download, INSTALLER)}${repo("btn line", t.star.button, "", STAR)}</div>
  </div>
  <p class="help">${esc(t.help.p)}<br>${repo("", t.help.issues, ISSUES)}${repo("", t.help.contribute, CONTRIBUTING)}</p>
  ${tips(
    common[lang].more,
    guides.filter((g) => g.lang === lang),
    up,
  )}
  <p>${esc(t.foot)}</p>
</footer>
</div>
</main>
<script type="application/json" id="words">${json(words)}</script>
<script type="module" src="${up}site.js"></script>
</body>
</html>
`;
}

export const sitemap = (text, site) => {
  const versions = Object.entries(text).map(
    ([l, t]) => `<xhtml:link rel="alternate" hreflang="${l}" href="${site.url}${t.path}"/>`,
  );
  return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${each(Object.values(text), (t) => `<url><loc>${site.url}${t.path}</loc>${versions.join("")}</url>`)}
${each(guides, (g) => `<url><loc>${site.url}${g.path}</loc></url>`)}
</urlset>
`;
};

/** The same facts as plain text, see llmstxt.org. */
export const llms = (text, site) => {
  const t = text.en;
  const facts = [
    ...t.features.items.map(([, h, p]) => [h, p]),
    ...Object.values(t.places).map(({ h, p }) => [h, p]),
    ...t.why.items,
  ];
  return `# Lapstead

> ${t.description}

- Price: free, MIT license
- Needs: ${t.needs}
- ${t.next}
- Code: ${site.repo}
- ${t.help.issues}: ${site.repo}${ISSUES}
- ${t.help.contribute}: ${site.repo}${CONTRIBUTING}

## What it does

${t.why.p}

${each(facts, ([h, p]) => `- ${h}: ${p}`)}

## ${t.compare.h}

| | ${APPS.map(([name]) => name).join(" | ")} |
| --- | --- | --- | --- | --- |
${each(t.compare.rows, (row) => `| ${row.map((x) => (x === true ? t.compare.yes : (x ?? t.compare.unknown))).join(" | ")} |`)}

${t.compare.note}

## ${t.install.h}

${t.install.p}

${each(t.install.steps, ([h, p], i) => `${i + 1}. ${h}: ${p}`)}

${t.install.note}

## ${t.install.windows.h}

${t.install.windows.p} ${t.install.windows.note}

## Questions

${t.faq.items.map(([q, a]) => `### ${q}\n\n${a}`).join("\n\n")}

## Pages

${each(Object.values(text), (x) => `- [${x.name}](${site.url}${x.path})`)}
${each(guides, (g) => `- [${g.h1}](${site.url}${g.path})`)}
`;
};
