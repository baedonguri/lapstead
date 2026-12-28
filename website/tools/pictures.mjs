/** Takes the pictures of the desks in public/ again. Needs `npm start` running here. `films.mjs` takes those of the app. */
import { writeFileSync } from "node:fs";
import { chromium } from "playwright";
import { ORDER } from "../src/places.js";
import { text } from "../src/text.mjs";

const SITE = "http://localhost:8123";
const folder = `${import.meta.dirname}/../public`;

// Draws the desks on a computer without a graphics card too.
const browser = await chromium.launch({
  args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});

/** Playwright writes no WebP, but the browser does. */
async function save(page, name) {
  const png = (await page.screenshot()).toString("base64");
  const webp = await page.evaluate(async (data) => {
    const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
    const canvas = Object.assign(document.createElement("canvas"), { width: image.width, height: image.height });
    canvas.getContext("2d").drawImage(image, 0, 0);
    return canvas.toDataURL("image/webp", 0.86).split(",")[1];
  }, png);
  writeFileSync(`${folder}/${name}.webp`, Buffer.from(webp, "base64"));
}

async function site(path, width, height, style) {
  const page = await browser.newPage({ viewport: { width, height }, reducedMotion: "reduce" });
  await page.goto(`${SITE}/${path}`);
  await page.waitForFunction(() => document.querySelector("canvas").dataset.ready);
  await page.evaluate(() => document.querySelector("#do").click());
  await page.addStyleTag({ content: style });
  await page.waitForTimeout(900);
  return page;
}

/** Shown where somebody shares a link to the site. */
async function link(lang) {
  const page = await site(
    text[lang].path,
    1200,
    630,
    `header { background: none !important; border: 0 !important; color: #1a0d05 !important; }
     .logo .mark { color: #fff; }
     .logo .pane { fill: #1b1310 !important; }
     nav, .acts, small, .state { display: none !important; }
     #home h1 { font-size: 56px !important; }`,
  );
  await page.screenshot({ path: `${folder}/og${lang === "en" ? "" : `-${lang}`}.png` });
}

/** Shown instead of the 3D desks where there is no WebGL. */
async function desks() {
  const page = await site("", 1600, 900, "header, .place > * { visibility: hidden !important; }");
  for (const id of ORDER) {
    await page.evaluate((place) => scrollTo(0, document.getElementById(place).offsetTop), id);
    await page.waitForTimeout(700);
    await save(page, `desk-${id}`);
  }
}

await Promise.all([desks(), ...Object.keys(text).map(link)]);
await browser.close();
