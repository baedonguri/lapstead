/**
 * Takes every picture in public/ again, except the icon. Needs `npm start` running here and `npm run dev` in the folder
 * above, whose sample data the pictures of the app show: nobody's windows end up on the web.
 */
import { writeFileSync } from "node:fs";
import { chromium } from "playwright";
import { ORDER } from "../src/places.js";
import { text } from "../src/text.mjs";

const SITE = "http://localhost:8123";
const APP = "http://localhost:5173";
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

/** The app, always the whole window at one size, so that only its content changes from picture to picture. */
const FEATURES = {
  place: (page) => page.locator("main").getByText("Zed", { exact: true }).first().click(),
  auto: (page, words) => page.getByRole("button", { name: words.settings, exact: true }).click(),
  displays: async (page, words) => {
    await page.locator(".row", { hasText: "Office" }).first().click();
    await page.locator("header").getByText(words.arrange).first().click();
  },
};
/** The window buttons, which macOS draws. */
const BUTTONS = `body::before {
  content: ""; position: fixed; z-index: 9; left: 18px; top: 18px; width: 12px; height: 12px; border-radius: 50%;
  background: #ff5f57; box-shadow: 20px 0 #febc2e, 40px 0 #28c840;
}`;
async function feature(name, lang) {
  const { [lang]: words } = await import(`../../ui/app/strings/${lang}.ts`);
  const page = await browser.newPage({ viewport: { width: 1080, height: 720 }, deviceScaleFactor: 2 });
  await page.addInitScript((language) => {
    localStorage.setItem("language", language);
    localStorage.setItem("welcome", "done");
  }, lang);
  await page.goto(APP);
  await page.addStyleTag({ content: BUTTONS });
  await FEATURES[name](page, words);
  await page.mouse.move(300, 700);
  await page.waitForTimeout(1000);
  await save(page, `shot-${name}-${lang}`);
}

const langs = Object.keys(text);
await Promise.all([
  desks(),
  ...langs.map(link),
  ...langs.flatMap((lang) => Object.keys(FEATURES).map((name) => feature(name, lang))),
]);
await browser.close();
