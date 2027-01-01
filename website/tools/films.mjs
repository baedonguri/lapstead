/**
 * Films the app for the features on the page and for the README, with its sample data: nobody's windows end up on the
 * web. Needs `npm run dev` in the folder above and ffmpeg. `node tools/films.mjs setup-ko` films only one. Every film
 * ends as it began, so it repeats without a jump, and its first picture is shown until it plays. The words under it are
 * in `../src/text.mjs`.
 *
 * The clock of the page stands still between two pictures, so a slow computer films as smoothly as a fast one.
 */
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { chromium } from "playwright";
import { text } from "../src/text.mjs";

const APP = "http://localhost:5173";
const FPS = 30;
const SCALE = 2;
/** Where the pointer rests: on the table, which the settings of a window leave free. */
const REST = [690, 590];
const folder = `${import.meta.dirname}/../public`;
const docs = `${import.meta.dirname}/../../docs`;
const stage = (name) => readFileSync(`${import.meta.dirname}/film/${name}`, "utf8");

/** A pointer and its button, which a picture of a page doesn't have. */
const POINTER = `<i id="press"></i><svg id="pointer" viewBox="0 0 22 30"><path d="M2 2v21l5-5 4 9 4-2-4-8h7z" stroke="#fff" stroke-width="1.6"/></svg>`;

const middle = async (it) => {
  const { x, y, width, height } = await it.boundingBox();
  return [x + width / 2, y + height / 2];
};
const windowOf = (app, name) => app.locator(".window", { hasText: name }).first();
const displayOf = (app, id) => app.locator(`[data-display="${id}"]`).first();

/** What happens in each film. `before` is not filmed, and `say` shows the words with that number. */
const FILMS = {
  auto: {
    async film({ page, say, picture }) {
      const { LENGTH, WORDS } = await page.evaluate(async () => {
        const { desk, ...times } = await import("/film/desk.js");
        globalThis.draw = desk(document.body);
        return times;
      });
      for (let n = 0; n < LENGTH * FPS; n++) {
        const next = WORDS.findIndex((time) => Math.round(time * FPS) === n);
        if (next >= 0) await say(next);
        await page.evaluate((time) => globalThis.draw(time), n / FPS);
        await picture();
      }
    },
  },
  // From two displays in the wrong places to a workspace: first the displays, then what is on them.
  setup: {
    async before({ page, app, words }) {
      const carry = async (from, to) => {
        await page.mouse.move(...from);
        await page.mouse.down();
        await page.mouse.move(...to, { steps: 12 });
        await page.mouse.up();
        await page.waitForTimeout(900);
      };
      // Everything starts on the laptop, one window over the other.
      for (const [name, side] of [
        ["Chrome", 0],
        ["Zed", 1],
      ]) {
        const { x, y, width, height } = await displayOf(app, "builtin").boundingBox();
        await carry(await middle(windowOf(app, name)), [x + 6 + side * (width - 12), y + height / 2]);
        // The settings of a window open next to it once it is moved.
        await page.keyboard.press("Escape");
        await page.waitForTimeout(400);
      }
      await app.locator("header").getByText(words.arrange).first().click();
      await page.waitForTimeout(900);
      const { x, y, width, height } = await displayOf(app, "benq").boundingBox();
      await carry(await middle(displayOf(app, "builtin")), [x + width / 2, y + height + 60]);
    },
    async film({ app, words, say, wait, go, drag, click, startAgain }) {
      await say(0);
      await wait(1000);
      await go(await middle(displayOf(app, "builtin")), 700);
      const benq = await displayOf(app, "benq").boundingBox();
      await drag([benq.x + benq.width + 80, benq.y + benq.height - 45], 1400);
      await wait(1000);

      await say(1);
      await go(await middle(app.locator("header").getByText(words.place).first()), 800);
      await click();
      await wait(1000);

      const { x, y, width, height } = await displayOf(app, "benq").boundingBox();
      // Its settings say that the position is saved. A click on the table puts them away.
      const settle = async () => {
        await wait(900);
        await go(REST, 600);
        await click();
      };
      await say(2);
      await go(await middle(windowOf(app, "Notion")), 700);
      await drag([x + 8, y + height / 2], 1400);
      await settle();
      await wait(500);
      await say(3);
      // Not across Zed, which would come to the front.
      const iterm = await middle(windowOf(app, "iTerm2"));
      await go([iterm[0] - 110, iterm[1]], 500);
      await go(iterm, 300);
      await drag([x + width - 8, y + height / 2], 1100);
      await settle();
      await say(4);
      await wait(2200);
      await startAgain();
    },
  },
};

const run = (...args) =>
  new Promise((done, fail) =>
    spawn("ffmpeg", ["-y", "-v", "error", ...args], { stdio: "inherit" }).on("exit", (code) =>
      code ? fail(new Error(`ffmpeg ${code}`)) : done(),
    ),
  );

const browser = await chromium.launch();

async function shoot(name, lang) {
  const { [lang]: words } = await import(`../../ui/app/strings/${lang}.ts`);
  const page = await browser.newPage({ viewport: { width: 1080, height: 720 }, deviceScaleFactor: SCALE });
  await page.addInitScript((language) => {
    localStorage.setItem("language", language);
    localStorage.setItem("welcome", "done");
  }, lang);
  const serve = (path, contentType, body) => page.route(path, (route) => route.fulfill({ contentType, body }));
  await serve("**/film/stage.html", "text/html", stage("stage.html"));
  await serve("**/film/desk.js", "text/javascript", stage("desk.js"));
  // The connection to the app, which there is only in the app.
  await serve(
    "**/ui/bridge/index.ts*",
    "text/javascript",
    `import { fakeDesk } from "/ui/bridge/fake.ts"; export const connect = async () => fakeDesk();`,
  );
  await page.clock.install();
  await page.goto(`${APP}/film/stage.html`);
  const scene = FILMS[name];
  const app = page.frameLocator("iframe");
  let at = REST;
  if (scene.before) {
    await page.evaluate(() => {
      document.body.innerHTML = '<div id="app"><iframe src="/"></iframe></div>';
    });
    await app.locator(".window").first().waitFor();
    // Without the list of workspaces, the displays are as large as they can be.
    await app.getByRole("button").first().click();
    // The displays glide to their new size, and nothing can be dragged to them before they stand.
    await page.waitForTimeout(900);
    await app.getByRole("button", { name: words.restoreCount(1) }).click();
    await scene.before({ page, app, words });
    await page.mouse.move(...at);
    // Longer than any message stays, and then the time it takes to go.
    await page.clock.fastForward(10_000);
    await page.waitForTimeout(900);
    // What still moves from before is not part of the film.
    for (const frame of page.frames())
      await frame.evaluate(() => {
        for (const a of document.getAnimations()) if (Number.isFinite(a.effect.getComputedTiming().endTime)) a.finish();
      });
    await page.evaluate((svg) => document.body.insertAdjacentHTML("beforeend", svg), POINTER);
  }
  await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1000);
  let down = false;

  const pictures = mkdtempSync(`${tmpdir()}/film-`);
  let count = 0;
  const picture = async () => {
    await page.clock.runFor(1000 / FPS);
    await page.evaluate(
      ([[x, y], isDown]) => {
        for (const it of document.querySelectorAll("#pointer, #press"))
          it.style.transform = `translate(${x}px, ${y}px)`;
        document.querySelector("#press")?.toggleAttribute("hidden", !isDown);
      },
      [at, down],
    );
    for (const frame of page.frames())
      await frame.evaluate((ms) => {
        const seen = (globalThis.seen ??= new Map());
        for (const a of document.getAnimations()) {
          const now = seen.has(a) ? seen.get(a) + ms : 0;
          seen.set(a, now);
          a.pause();
          if (now >= a.effect.getComputedTiming().endTime) a.finish();
          else a.currentTime = now;
        }
      }, 1000 / FPS);
    const jpeg = await page.screenshot({ type: "jpeg", quality: 95 });
    writeFileSync(`${pictures}/${String(count++).padStart(4, "0")}.jpg`, jpeg);
  };
  // The first words are there from the start, since the first picture is shown until the film plays.
  const say = (number) =>
    page.evaluate(
      ([line, isFirst]) => {
        document.querySelector("#words")?.remove();
        const words = Object.assign(document.createElement("div"), { id: "words", textContent: line });
        if (isFirst) words.style.animation = "none";
        document.body.append(words);
      },
      [text[lang].films[name][number], number === 0],
    );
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
  const press = async (isDown) => {
    down = isDown;
    await (isDown ? page.mouse.down() : page.mouse.up());
  };
  const drag = async (to, ms) => {
    await press(true);
    await wait(200);
    await go(to, ms);
    await wait(300);
    await press(false);
  };
  const click = async () => {
    await press(true);
    await wait(150);
    await press(false);
  };
  /** Fades to the first picture, so the film repeats without a jump. */
  const startAgain = async () => {
    const first = readFileSync(`${pictures}/0000.jpg`).toString("base64");
    await page.evaluate(async (data) => {
      const image = Object.assign(new Image(), { id: "first", src: `data:image/jpeg;base64,${data}` });
      await image.decode();
      document.body.append(image);
    }, first);
    for (let n = 1; n <= FPS / 2; n++) {
      await page.evaluate((opacity) => (document.querySelector("#first").style.opacity = opacity), n / (FPS / 2));
      await picture();
    }
  };
  await scene.film({ page, app, words, say, picture, wait, go, drag, click, startAgain });
  await page.close();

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

/** GitHub plays no films in a README, so it gets both as one picture that moves. */
const README = ["setup", "auto"];
for (const lang of new Set(chosen.filter(([name]) => README.includes(name)).map(([, lang]) => lang))) {
  const parts = README.map((name) => `${folder}/film-${name}-${lang}.mp4`);
  if (!parts.every(existsSync)) continue;
  const small = "concat=n=2,fps=15,scale=800:-1:flags=lanczos,split[a][b]";
  const colours = "[a]palettegen=stats_mode=full[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle";
  const inputs = parts.flatMap((file) => ["-i", file]);
  await run(...inputs, "-filter_complex", `${small};${colours}`, `${docs}/demo${lang === "en" ? "" : `.${lang}`}.gif`);
}
