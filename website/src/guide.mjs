/** One page of guides.mjs as HTML. Its only script plays the film in view; the picture of the desk is the one shown without WebGL. */
import { common, guides } from "./guides.mjs";
import { INSTALLER, LOGO, each, esc, policy, table } from "./page.mjs";

const section = (h, body) => `<section>\n  <h2>${esc(h)}</h2>\n  ${body}\n</section>`;

export function guide(g, text, site) {
  const t = text[g.lang],
    c = common[g.lang];
  const up = "../".repeat(g.path.split("/").length - 1),
    home = up + t.path;
  const url = site.url + g.path;
  const get = `<a class="btn" href="${site.repo}${INSTALLER}">${esc(t.download)}</a>`;
  const film = (name) =>
    `<video class="shown" src="${up}film-${name}-${g.lang}.mp4" poster="${up}film-${name}-${g.lang}.webp" width="2160" height="1440" ` +
    `aria-label="${esc(t.films[name].join(". "))}" controls muted loop playsinline preload="none"></video>`;
  const beside = (words, name) => (name ? `<div class="beside">${words}${film(name)}</div>` : words);
  const steps = ({ h, film: name, items }) =>
    section(
      h,
      beside(
        `<ol class="three">${each(items, ([a, b], i) => `<li><h3>${i + 1}. ${esc(a)}</h3><p>${esc(b)}</p></li>`)}</ol>`,
        name,
      ),
    );
  const ways = ({ h, note, items }) =>
    section(
      h,
      `${note ? `<p class="lead">${esc(note)}</p>` : ""}<ul class="ways">${each(
        items,
        ([a, b, keys]) =>
          `<li><h3>${esc(a)}</h3><p>${esc(b)}</p>${keys.length ? `<div>${each(keys, (k) => `<kbd>${esc(k)}</kbd>`)}</div>` : ""}</li>`,
      )}</ul>`,
    );
  const others = guides.filter((x) => x.lang === g.lang && x !== g);
  const about = {
    "@context": "https://schema.org",
    "@type": "TechArticle",
    headline: g.h1,
    description: g.description,
    inLanguage: g.lang,
    url,
    image: `${site.url}desk-${g.hue}.webp`,
    author: { "@type": "Person", name: "baedonguri", url: "https://github.com/baedonguri" },
  };
  // What was asked comes first: the steps where the title promises them, the choice where the words mean several things.
  const parts = [g.ways && ways(g.ways), steps(g.steps)];
  if (g.more) parts.reverse();
  return `<!DOCTYPE html>
<html lang="${g.lang}">
<head>
<meta charset="utf-8">
${policy()}
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>${esc(g.title)} | Lapstead</title>
<meta name="description" content="${esc(g.description)}">
<link rel="canonical" href="${url}">
<meta property="og:type" content="article">
<meta property="og:site_name" content="Lapstead">
<meta property="og:title" content="${esc(g.title)}">
<meta property="og:description" content="${esc(g.description)}">
<meta property="og:url" content="${url}">
<meta property="og:locale" content="${t.ogLocale}">
<meta property="og:image" content="${site.url}og${g.lang === "en" ? "" : `-${g.lang}`}.png">
<meta name="twitter:card" content="summary_large_image">
<script type="application/ld+json">${JSON.stringify(about).replace(/</g, "\\u003c")}</script>
<link rel="icon" href="${up}icon.png">
<link rel="stylesheet" href="${up}style.css">
</head>
<body class="guide">
<a class="skip" href="#main">${esc(t.skip)}</a>
<header>
  <a href="${home || "./"}" aria-label="Lapstead">${LOGO}</a>
  <nav><a class="wide" href="${home}#install">${esc(t.nav.install)}</a><a class="btn" href="${site.repo}${INSTALLER}">${esc(t.download)}</a></nav>
</header>
<main id="main">
<div class="answer on-${g.hue}">
  <h1>${esc(g.h1)}</h1>
  <p>${esc(g.answer)}</p>
</div>
<div class="page">
${parts.filter(Boolean).join("\n")}
${g.more ? section(g.more.h, beside(`<p class="lead">${esc(g.more.p)}</p>`, g.more.film)) : ""}
${g.compare ? section(t.compare.h, `${table(t.compare)}<p class="note">${esc(t.compare.note)}</p>`) : ""}
${g.faq.length ? section(c.faq, `<dl class="asked">${each(g.faq, ([q, a]) => `<div><dt>${esc(q)}</dt><dd>${esc(a)}</dd></div>`)}</dl>`) : ""}
<section class="get">
  <div><h2>${esc(c.get)}</h2><p class="lead">${esc(t.lead)}</p></div>
  <div class="acts">${get}</div>
  <p class="note">${esc(t.needs)}. ${esc(c.first)} <a href="${home}#install">${esc(c.how)}</a></p>
</section>
<footer>
  <nav class="guides" aria-label="${esc(c.more)}">${each(others, (x) => `<a href="${up}${x.path}">${esc(x.h1)}</a>`)}</nav>
  <p>${esc(t.foot)}</p>
</footer>
</div>
</main>
<script type="module" src="${up}guide.js"></script>
</body>
</html>
`;
}
