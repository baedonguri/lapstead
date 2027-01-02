// Installs Lapstead on a Windows computer that nobody uses, such as one of GitHub, and goes through it like a person:
// the first start, saving, restoring, the shortcut, another resolution, another start, a newer installer and uninstalling.
// Usage: node scripts/check-windows.mjs "path/to/Lapstead Dev_0.4.0_x64-setup.exe"
// It clicks the real buttons through the debugging port of WebView2 and reads the real windows, see check-windows.ps1.
// Don't run it where you work: it moves windows, and removes the app and its workspaces in the end.
import { spawn, spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { format } from "node:util";

const installer = resolve(process.argv[2]);
const name = basename(installer).includes("Dev") ? "Lapstead Dev" : "Lapstead";
const local = process.env.LOCALAPPDATA;
const folder = join(local, name);
const program = join(folder, `${name}.exe`);
const data = join(local, `io.github.baedonguri.Lapstead${name.endsWith("Dev") ? ".dev" : ""}`);
const RUN = String.raw`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`;
const PORT = 9333;
/** Of the window, the same for both builds. */
const TITLE = "Lapstead";

const say = (...words) => process.stdout.write(`${format(...words)}\n`);
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
const same = (a, b) => a.every((n, i) => Math.abs(n - b[i]) <= 1);
const check = (is, what) => {
  if (!is) throw new Error(what);
};

/** Asks again and again until the answer is something. */
async function until(what, ask, seconds = 20) {
  const end = Date.now() + seconds * 1000;
  let last;
  while (Date.now() < end) {
    last = undefined;
    try {
      const answer = await ask();
      if (answer) return answer;
    } catch (e) {
      last = e;
    }
    await sleep(200);
  }
  throw new Error(`Waited ${seconds} seconds in vain for ${what}.${last ? ` ${last.message}` : ""}`);
}

/** The windows to move. */
function helper() {
  const script = join(dirname(fileURLToPath(import.meta.url)), "check-windows.ps1");
  const args = ["-NoProfile", "-STA", "-ExecutionPolicy", "Bypass", "-File", script];
  const child = spawn("powershell.exe", args, { stdio: ["pipe", "pipe", "inherit"] });
  const waiting = [];
  createInterface({ input: child.stdout }).on("line", (line) => {
    const { value, error } = JSON.parse(line);
    const { done, failed } = waiting.shift();
    if (error) failed(new Error(error));
    else done(value);
  });
  return {
    say(line) {
      child.stdin.write(`${line}\n`);
      return new Promise((done, failed) => waiting.push({ done, failed }));
    },
    end: () => child.kill(),
  };
}

/** The page in the window of the app. */
async function connect() {
  const find = async () => {
    const pages = await (await fetch(`http://127.0.0.1:${PORT}/json`)).json();
    return pages.find((p) => p.type === "page" && p.url.includes("tauri.localhost"));
  };
  const page = await until("the page of the app", find, 60);
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((done, failed) => {
    socket.onopen = done;
    socket.onerror = () => failed(new Error("The debugging port did not answer."));
  });
  const waiting = new Map();
  let last = 0;
  socket.onmessage = (message) => {
    const { id, result, error } = JSON.parse(message.data);
    waiting.get(id)?.(result ?? { exceptionDetails: error });
    waiting.delete(id);
  };
  const run = async (expression) => {
    const id = ++last;
    const params = { expression, awaitPromise: true, returnByValue: true, userGesture: true };
    const answer = new Promise((done) => waiting.set(id, done));
    socket.send(JSON.stringify({ id, method: "Runtime.evaluate", params }));
    const { result, exceptionDetails } = await answer;
    if (exceptionDetails) throw new Error(JSON.stringify(exceptionDetails).slice(0, 500));
    return result.value;
  };
  const invoke = (command, args = {}) =>
    run(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  const ask = (request) => invoke("ask", { request });
  const press = (text) =>
    run(`(() => {
      const wanted = new RegExp(${JSON.stringify(text)});
      const dialog = document.querySelector('[role="dialog"][data-state="open"]') ?? document;
      const button = [...dialog.querySelectorAll("button")].find((b) =>
        !b.disabled && b.offsetParent && (wanted.test(b.innerText.trim()) || wanted.test(b.ariaLabel ?? "")));
      button?.click();
      return !!button;
    })()`);
  return {
    run,
    invoke,
    ask,
    state: async () => (await ask({ type: "getState" })).state,
    /** Clicks the button with this text once it can be clicked. */
    click: (text) => until(`a button "${text}"`, () => press(text)),
    close: () => socket.close(),
  };
}

/**
 * Has WebView2 open its debugging port. GitHub runs everything as an administrator, and then only this place in the
 * registry counts, not the environment variable for it.
 */
const ARGUMENTS = String.raw`HKLM\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments`;
const openPort = () => {
  const value = ["/v", `${name}.exe`, "/d", `--remote-debugging-port=${PORT}`];
  check(spawnSync("reg", ["add", ARGUMENTS, ...value, "/f"]).status === 0, "The debugging port can't be opened.");
};
const closePort = () => spawnSync("reg", ["delete", ARGUMENTS, "/v", `${name}.exe`, "/f"]);

const start = () => spawn(program, [], { stdio: "ignore" });
const hasEnded = (child) => child.exitCode !== null || child.signalCode !== null;
const stop = async (child) => {
  spawnSync("taskkill", ["/F", "/T", "/PID", `${child.pid}`]);
  await until("the end of the app", () => hasEnded(child));
};
const install = () => {
  const { status } = spawnSync(installer, ["/S"], { timeout: 180_000 });
  check(status === 0, `The installer ended with ${status}.`);
};
const opensAtLogin = () => spawnSync("reg", ["query", RUN, "/v", name]).status === 0;

let failures = 0;
/** One that fails doesn't keep the others from being tried, so a single run tells all. */
async function step(what, work) {
  const from = Date.now();
  try {
    await work();
    say(`ok: ${what} (${((Date.now() - from) / 1000).toFixed(1)} s)`);
  } catch (e) {
    failures++;
    say(`::error::${what}: ${e.message}`);
    const look = async () => (await page.state()).layouts.find((l) => l.connected).pins;
    const text = () => page.run("document.body.innerText");
    for (const ask of [look, text]) say(await Promise.race([ask().catch((e) => e.message), sleep(3000)]));
  }
}

const windows = helper();
const frame = (n) => windows.say(`frame ${n}`);
const isAt = (n, place) =>
  until(`${n} at ${place}`, async () => same(await frame(n), place)).catch(async (e) => {
    throw new Error(`${e.message} It is at ${await frame(n)}.`);
  });
/** Where the two windows belong, and where they are moved to. */
const A = [60, 50, 420, 320];
const B = [500, 200, 380, 300];
const ELSEWHERE = [300, 300, 300, 250];
let app, page;

try {
  openPort();
  say(await windows.say("screens"));
  await windows.say(`open A ${A.join(" ")}`);
  await windows.say(`open B ${B.join(" ")}`);

  await step("the installer asks nothing", () => {
    install();
    check(existsSync(program), `There is no ${program}.`);
    say(readdirSync(folder));
  });

  await step("the app starts and shows its window", async () => {
    app = start();
    page = await connect();
    await until("its first data", () => page.state());
    await until("its window", () => windows.say(`shows ${TITLE}`));
  });

  await step("the first start saves the open windows and opens the app at login", async () => {
    await page.click("^Continue$");
    await page.click("^Continue$");
    await page.click("^Save \\d+ windows$");
    await page.click("^Get started$");
    await until("the app to open at login", opensAtLogin);
    const { monitors, layouts } = await page.state();
    const { pins } = layouts.find((l) => l.connected);
    say(
      monitors,
      pins.map((p) => [p.app, p.bundleId, p.title, p.status, p.rect, p.now?.rect]),
    );
    for (const n of ["A", "B"])
      check(
        pins.some((p) => p.title === `Lapstead check ${n}` && p.status === "inPlace"),
        `${n} is not saved.`,
      );
    check(existsSync(join(data, "layouts.json")), "There is no layouts.json.");
  });

  await step("the button restores moved windows, and undo and redo work", async () => {
    await windows.say(`move A ${ELSEWHERE.join(" ")}`);
    await windows.say("move B 20 20 600 400");
    await page.click("^Restore \\d+ windows?$");
    await isAt("A", A);
    await isAt("B", B);
    await page.click("^Undo");
    await isAt("A", ELSEWHERE);
    await page.click("^Redo");
    await isAt("A", A);
  });

  await step("a maximized window goes back to its place", async () => {
    await windows.say("maximize A");
    await page.click("^Restore \\d+ windows?$");
    await isAt("A", A);
    check((await windows.say("state A")) === "Normal", "It is still maximized.");
  });

  await step("the shortcut restores, and a notification tells", async () => {
    const shortcut = { key: "Digit9", label: "9", ctrl: true, alt: true, shift: false, meta: false };
    await page.ask({ type: "changeSettings", change: { shortcuts: { restore: shortcut } } });
    check(!(await page.state()).refusedShortcuts.length, "The shortcut was refused.");
    await windows.say(`move B ${ELSEWHERE.join(" ")}`);
    await windows.say("press 9");
    await isAt("B", B);
    say("Notifications are", await page.invoke("notices"));
    const shown = async () => {
      const notices = await windows.say(`notices baedonguri.${name.replace(" ", ".")}`);
      return notices?.length && notices;
    };
    say(await until("a notification", shown));
  });

  await step("windows of an app that starts go to their places", async () => {
    await windows.say("end A");
    await windows.say("end B");
    await until("the windows to be gone", async () => {
      const { pins } = (await page.state()).layouts.find((l) => l.connected);
      return pins.every((p) => !p.title.startsWith("Lapstead check") || !p.now);
    });
    await windows.say(`open A ${ELSEWHERE.join(" ")}`);
    await windows.say(`open B ${ELSEWHERE.join(" ")}`);
    await isAt("A", A);
    await isAt("B", B);
  });

  await step("with another resolution the windows keep their share of the display", async () => {
    const size = async () => (await page.state()).monitors[0].frame;
    const { w, h } = await size();
    await windows.say("resolution 1280 1024");
    await until("the new size", async () => (await size()).w === 1280);
    await sleep(4000); // The app gives displays three seconds to settle.
    await windows.say("press 9");
    const larger = async () => {
      const [x, y, width, height] = await frame("B");
      return x > B[0] + 50 && y > B[1] && width > B[2] + 50 && height > B[3] + 50;
    };
    await until("B to grow", larger);
    await windows.say(`resolution ${w} ${h}`);
    await until("the old size", async () => (await size()).w === w);
    await sleep(4000);
    await windows.say("press 9");
    await isAt("B", B);
  });

  await step("the app gets icons and hangs up a wallpaper", async () => {
    const icon = `window.__TAURI_INTERNALS__.invoke("app_icon", { bundleId: "C:\\\\Windows\\\\explorer.exe", size: 64 })`;
    check((await page.run(`${icon}.then((png) => png.byteLength)`)) > 100, "There is no icon.");
    const { layouts, monitors } = await page.state();
    const layout = layouts.find((l) => l.connected).id;
    const file = join(folder, "icon.png");
    const before = await windows.say("wallpaper");
    say("Before:", before);
    await page.ask({ type: "setWallpaper", layout, monitors: [monitors[0].key], file });
    const shows = (picture) => async () => (await windows.say("wallpaper")).toLowerCase() === picture.toLowerCase();
    await until("the wallpaper", shows(file));
    await page.ask({ type: "undo" });
    await until("the wallpaper from before", shows(before));
  });

  await step("the app runs on without its window, and another start shows it", async () => {
    await windows.say(`close ${TITLE}`);
    await until("the window to go", async () => !(await windows.say(`shows ${TITLE}`)));
    await windows.say(`move B ${ELSEWHERE.join(" ")}`);
    await windows.say("press 9");
    await isAt("B", B);
    const second = start();
    await until("the end of the second one", () => second.exitCode === 0);
    await until("the window", () => windows.say(`shows ${TITLE}`));
    check(!hasEnded(app), "The first one ended.");
  });

  await step("after a new start it knows the windows and the shortcut", async () => {
    page.close();
    await stop(app);
    await windows.say(`move A ${ELSEWHERE.join(" ")}`);
    app = start();
    page = await connect();
    await until("its first data", () => page.state());
    await windows.say("press 9");
    await isAt("A", A);
  });

  await step("an installer replaces the running app and keeps the workspaces", async () => {
    const before = readFileSync(join(data, "layouts.json"), "utf8");
    page.close();
    install();
    await until("the end of the old one", () => hasEnded(app));
    check(readFileSync(join(data, "layouts.json"), "utf8") === before, "layouts.json is another one.");
    app = start();
    page = await connect();
    const state = await until("its first data", () => page.state());
    check(
      state.layouts.some((l) => l.saved),
      "The workspace is gone.",
    );
  });

  await step("the uninstaller removes the app", async () => {
    page.close();
    await stop(app);
    const { status } = spawnSync(join(folder, "uninstall.exe"), ["/S"], { timeout: 60_000 });
    check(status === 0, `It ended with ${status}.`);
    await until("the program to go", () => !existsSync(program));
    say("Left:", existsSync(folder) && readdirSync(folder), existsSync(data) && readdirSync(data));
    await until("the app to be gone from the login items", () => !opensAtLogin());
    rmSync(data, { recursive: true, force: true });
  });
  process.exitCode = failures ? 1 : 0;
} finally {
  if (app && !hasEnded(app)) spawnSync("taskkill", ["/F", "/T", "/PID", `${app.pid}`]);
  page?.close();
  windows.end();
  closePort();
}
