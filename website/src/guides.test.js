import { existsSync } from "node:fs";
import { expect, test } from "vitest";
import { guide } from "./guide.mjs";
import { common, guides } from "./guides.mjs";
import { page, sitemap } from "./page.mjs";
import { text } from "./text.mjs";

const site = { url: "https://example.org/", repo: "https://example.org/repo" };
const picture = (name) => existsSync(new URL(`../public/${name}`, import.meta.url));

test("every guide has its own address, and the home page of its language links to it", () => {
  expect(new Set(guides.map((g) => g.path)).size).toBe(guides.length);
  for (const g of guides) {
    const up = "../".repeat(text[g.lang].path.split("/").length - 1);
    expect(page(g.lang, text, site)).toContain(`href="${up}${g.path}"`);
    expect(sitemap(text, site)).toContain(`<loc>${site.url}${g.path}</loc>`);
  }
});

test.each(guides)("$path has its words, its desk and its films", (g) => {
  const html = guide(g, text, site);
  expect(common[g.lang]).toBeDefined();
  expect(html).not.toContain("undefined");
  expect(html).toContain(`<link rel="canonical" href="${site.url}${g.path}">`);
  expect(picture(`desk-${g.hue}.webp`)).toBe(true);
  for (const [, film] of html.matchAll(/(film-[\w-]+\.(?:mp4|webp))/g)) expect(picture(film)).toBe(true);
});
