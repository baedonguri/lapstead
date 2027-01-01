// Installs Lapstead on a Windows computer that nobody uses, such as one of GitHub, and goes through it like a person:
// the first start, saving, restoring, the shortcut, another start, a newer installer and uninstalling.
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
  const child = spawn("powershell.exe", args, { stdio: ["pipe", "pipe", "inherit"], windowsHide: true });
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

const done = [];
async function step(what, work) {
  const from = Date.now();
  await work();
  done.push(what);
  say(`ok: ${what} (${((Date.now() - from) / 1000).toFixed(1)} s)`);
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
    check(!opensAtLogin(), "It is still opened at login.");
    rmSync(data, { recursive: true, force: true });
  });
  say(`OK, ${done.length} steps`);
} catch (e) {
  say(`::error::After "${done.at(-1) ?? "nothing"}": ${e.message}`);
  // Whether the app and its parts are there.
  const list = `Get-Process Lapstead*, msedgewebview2 | Select-Object Name, Id, StartTime, Responding | Format-Table`;
  say("The app ended with", app?.exitCode, spawnSync("powershell.exe", ["-c", list], { encoding: "utf8" }).stdout);
  say("Its window shows:", await windows.say(`shows ${TITLE}`));
  const look = async () => page.state().then((s) => s.layouts.find((l) => l.connected).pins);
  say(await Promise.race([look().catch((e) => e.message), sleep(5000)]));
  const text = page?.run("document.body.innerText").catch((e) => e.message);
  say(await Promise.race([text, sleep(5000)]));
  process.exitCode = 1;
} finally {
  if (app && !hasEnded(app)) spawnSync("taskkill", ["/F", "/T", "/PID", `${app.pid}`]);
  page?.close();
  windows.end();
  closePort();
}
