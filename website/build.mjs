/** Writes the site as it is hosted into dist/. Everything to read is in the HTML, so search engines need no scripts. */
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { build } from "esbuild";
import subset from "subset-font";
import { guide } from "./src/guide.mjs";
import { common, guides } from "./src/guides.mjs";
import { llms, page, sitemap } from "./src/page.mjs";
import { HUES } from "./src/places.js";
import { text } from "./src/text.mjs";

const site = {
  url: "https://baedonguri.github.io/lapstead/",
  repo: "https://github.com/baedonguri/lapstead",
};

process.chdir(import.meta.dirname);
rmSync("dist", { recursive: true, force: true });
cpSync("public", "dist", { recursive: true });
const write = (file, content) => {
  mkdirSync(`dist/${file}`.replace(/[^/]*$/, ""), { recursive: true });
  writeFileSync(`dist/${file}`, content);
};

for (const [lang, t] of Object.entries(text)) write(`${t.path}index.html`, page(lang, text, site));
for (const g of guides) write(`${g.path}index.html`, guide(g, text, site));
write("sitemap.xml", sitemap(text, site));
write("llms.txt", llms(text, site));
// Only read at the root of a host: it does nothing under github.io/lapstead/ and counts with a domain of its own.
write("robots.txt", `User-agent: *\nAllow: /\n\nSitemap: ${site.url}sitemap.xml\n`);
// Google Search Console looks for this file again and again, so it has to stay.
const google = "googlef2d12aa99c24308f.html";
write(google, `google-site-verification: ${google}`);

// The Korean part of the font is a megabyte, so it is cut down to the letters the site uses.
const font = "node_modules/@fontsource-variable/wanted-sans";
const part = (name) => readFileSync(`${font}/files/wanted-sans-${name}-wght-normal.woff2`);
const letters = (x) =>
  typeof x === "string"
    ? x
    : typeof x === "function"
      ? String(x)
      : Object.values(x ?? {})
          .map(letters)
          .join("");
write("font/latin.woff2", part("latin"));
write("font/korean.woff2", await subset(part("korean"), letters([text, guides, common]), { targetFormat: "woff2" }));
write("font/LICENSE.txt", readFileSync(`${font}/LICENSE`));

const faces = readFileSync(`${font}/index.css`, "utf8");
const range = (name) => faces.slice(faces.indexOf(`-${name}-wght`)).match(/unicode-range: ([^;]+);/)[1];
const style = readFileSync("src/style.css", "utf8");
const hues = Object.entries(HUES).map(
  ([name, { bg, ink }]) => `.on-${name} { --bg: ${bg}; --on: ${ink}; --desk: url(desk-${name}.webp); }\n`,
);
write("style.css", hues.join("") + style.replace("LATIN", range("latin")).replace("KOREAN", range("korean")));

await build({
  entryPoints: ["src/site.js", "src/guide.js"],
  outdir: "dist",
  bundle: true,
  // What only the desk of a link needs is loaded for one.
  splitting: true,
  loader: { ".txt": "text" },
  minify: true,
  format: "esm",
  target: "safari17",
  legalComments: "linked",
});
