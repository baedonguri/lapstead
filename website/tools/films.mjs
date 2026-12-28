/**
 * Films the app for the features on the page, with its sample data: nobody's windows end up on the web. Needs `npm run dev`
 * in the folder above and ffmpeg. `node tools/films.mjs place-ko` films only one. Every film ends as it began, so it
 * repeats without a jump, and its first picture is shown until it plays.
 *
 * The clock of the page stands still between two pictures, so a slow computer films as smoothly as a fast one.
 */
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { chromium } from "playwright";
import { text } from "../src/text.mjs";

const APP = "http://localhost:5173";
const FPS = 30;
const SCALE = 2;
/** Where the pointer rests: on nothing. */
const REST = [610, 650];
const folder = `${import.meta.dirname}/../public`;

/** The window buttons, which macOS draws, and a pointer, which a picture of a page doesn't have. */
const STYLE = `body::before {
  content: ""; position: fixed; z-index: 9; left: 18px; top: 18px; width: 12px; height: 12px; border-radius: 50%;
  background: #ff5f57; box-shadow: 20px 0 #febc2e, 40px 0 #28c840;
}
#pointer { position: fixed; z-index: 99; left: -2px; top: -2px; width: 20px; pointer-events: none; }`;
const POINTER = `<svg id="pointer" viewBox="0 0 22 30"><path d="M2 2v21l5-5 4 9 4-2-4-8h7z" stroke="#fff" stroke-width="1.6"/></svg>`;

const middle = async (it) => {
  const { x, y, width, height } = await it.boundingBox();
  return [x + width / 2, y + height / 2];
};
const windowOf = (page, name) => page.locator(".window", { hasText: name }).first();
const displayOf = (page, id) => page.locator(`[data-display="${id}"]`).first();

/** What happens in each film. `before` is not filmed. */
const FILMS = {
  auto: {
    before: ({ page, words }) => page.getByRole("button", { name: words.restoreCount(1) }).click(),
    async film({ page, wait }) {
      const plug = () => page.evaluate(() => globalThis.desk.unplug());
      await wait(1200);
      await plug();
      await wait(1900);
      await plug();
      await wait(1700);
    },
  },
  place: {
    async before({ page, words }) {
      await page.getByRole("button", { name: words.restoreCount(1) }).click();
      await windowOf(page, "Zed").click();
    },
    async film({ page, words, wait, go, drag }) {
      await wait(500);
      const [x, y] = await middle(windowOf(page, "Zed"));
      await go([x, y], 600);
      await drag([x - 62, y + 18], 900);
      await wait(700);
      await go(await middle(page.getByRole("button", { name: words.tiles.rightHalf }).first()), 800);
      await page.mouse.down();
      await page.mouse.up();
      await wait(1300);
    },
  },
  displays: {
    async before({ page, words }) {
      await page.getByRole("button", { name: words.restoreCount(1) }).click();
      await page.locator("header").getByText(words.arrange).first().click();
    },
    async film({ page, wait, go, drag }) {
      await wait(500);
      const from = await middle(displayOf(page, "builtin"));
      const { x, y, width, height } = await displayOf(page, "benq").boundingBox();
      await go(from, 600);
      await drag([x + width / 2, y + height + 60], 1000);
      await wait(900);
      await go(await middle(displayOf(page, "builtin")), 300);
      const beside = await displayOf(page, "benq").boundingBox();
      await drag([beside.x + beside.width + 80, beside.y + beside.height - 45], 1000);
      await wait(700);
    },
  },
};

const browser = await chromium.launch();

async function shoot(name, lang) {
  const { [lang]: words } = await import(`../../ui/app/strings/${lang}.ts`);
  const page = await browser.newPage({ viewport: { width: 1080, height: 720 }, deviceScaleFactor: SCALE });
  await page.addInitScript((language) => {
    localStorage.setItem("language", language);
    localStorage.setItem("welcome", "done");
  }, lang);
  // The sample data can connect and disconnect the displays, which nothing in the app does.
  await page.route("**/ui/bridge/index.ts*", (route) =>
    route.fulfill({
      contentType: "text/javascript",
      body: `import { fakeDesk } from "/ui/bridge/fake.ts"; export const connect = async () => (globalThis.desk = fakeDesk());`,
    }),
  );
  await page.clock.install();
  await page.goto(APP);
  await page.addStyleTag({ content: STYLE });
  await page.locator(".window").first().waitFor();
  const scene = FILMS[name];
  await scene.before({ page, words });
  let at = REST;
  await page.mouse.move(...at);
  // Longer than any message stays, and then the time it takes to go.
  await page.clock.fastForward(10_000);
  await page.waitForTimeout(900);
  // What still moves from before is not part of the film.
  await page.evaluate(() => {
    for (const a of document.getAnimations()) if (Number.isFinite(a.effect.getComputedTiming().endTime)) a.finish();
  });
  await page.evaluate((svg) => document.body.insertAdjacentHTML("beforeend", svg), POINTER);
  await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1000);

  const pictures = mkdtempSync(`${tmpdir()}/film-`);
  let count = 0;
  const picture = async () => {
    await page.clock.runFor(1000 / FPS);
    await page.evaluate(
      ([ms, [x, y]]) => {
        document.querySelector("#pointer").style.transform = `translate(${x}px, ${y}px)`;
        const seen = (globalThis.seen ??= new Map());
        for (const a of document.getAnimations()) {
          const now = seen.has(a) ? seen.get(a) + ms : 0;
          seen.set(a, now);
          a.pause();
          if (now >= a.effect.getComputedTiming().endTime) a.finish();
          else a.currentTime = now;
        }
      },
      [1000 / FPS, at],
    );
    const jpeg = await page.screenshot({ type: "jpeg", quality: 95 });
    writeFileSync(`${pictures}/${String(count++).padStart(4, "0")}.jpg`, jpeg);
  };
  const wait = async (ms) => {
    for (let n = 0; n < (ms / 1000) * FPS; n++) await picture();
  };
  const go = async (to, ms) => {
    const from = at,
      steps = Math.round((ms / 1000) * FPS);
    for (let n = 1; n <= steps; n++) {
      const t = n / steps,
        k = t < 0.5 ? 2 * t * t : 1 - (2 - 2 * t) ** 2 / 2;
      at = from.map((v, i) => v + (to[i] - v) * k);
      await page.mouse.move(...at);
      await picture();
    }
  };
  const drag = async (to, ms) => {
    await page.mouse.down();
    await go(to, ms);
    await wait(250);
    await page.mouse.up();
  };
  await scene.film({ page, words, wait, go, drag });
  await go(REST, 600);
  await page.close();

  const run = (...args) =>
    new Promise((done, fail) =>
      spawn("ffmpeg", ["-y", "-v", "error", ...args], { stdio: "inherit" }).on("exit", (code) =>
        code ? fail(new Error(`ffmpeg ${code}`)) : done(),
      ),
    );
  // Pictures and films write colours differently. Browsers believe what the film says about its own.
  const exact = "flags=accurate_rnd+full_chroma_int+full_chroma_inp+bicubic";
  const colours = ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"];
  const smaller = ["-c:v", "libx264", "-preset", "slow", "-crf", "25", "-movflags", "+faststart", "-an"];
  const asFilm = ["-vf", `scale=out_color_matrix=bt709:out_range=tv:${exact},format=yuv420p`, ...colours];
  const file = `${folder}/film-${name}-${lang}`;
  await run("-framerate", `${FPS}`, "-i", `${pictures}/%04d.jpg`, ...asFilm, ...smaller, `${file}.mp4`);
  await run("-i", `${pictures}/0000.jpg`, "-vf", `scale=${exact}`, "-quality", "88", `${file}.webp`);
  rmSync(pictures, { recursive: true });
  // oxlint-disable-next-line no-console -- Says what is done while the rest is still filmed.
  console.log(name, lang, `${(count / FPS).toFixed(1)} s`);
}

const all = Object.keys(text).flatMap((lang) => Object.keys(FILMS).map((name) => [name, lang]));
const chosen = all.filter(([name, lang]) => !process.argv[2] || process.argv.slice(2).includes(`${name}-${lang}`));
await Promise.all(chosen.map((film) => shoot(...film)));
await browser.close();
