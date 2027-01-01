import { createHash } from "node:crypto";
import { expect, test } from "vitest";
import { guide } from "./guide.mjs";
import { guides } from "./guides.mjs";
import { page } from "./page.mjs";
import { text } from "./text.mjs";

const site = { url: "https://example.org/", repo: "https://example.org/repo" };
const pages = [
  ...Object.keys(text).map((lang) => [`home ${lang}`, page(lang, text, site)]),
  ...guides.map((g) => [g.path, guide(g, text, site)]),
];

test.each(pages)("%s holds nothing that its own policy blocks", (_, html) => {
  const policy = html.match(/http-equiv="Content-Security-Policy" content="([^"]+)"/)[1];
  expect(policy).not.toContain("unsafe");
  expect(html.indexOf("Content-Security-Policy")).toBeLessThan(html.search(/<(script|link|img)/));
  for (const [, script] of html.matchAll(/<script>([^]*?)<\/script>/g))
    expect(policy).toContain(createHash("sha256").update(script).digest("base64"));
  expect(html).not.toMatch(/<style|\sstyle="|\son[a-z]+="/);
});
