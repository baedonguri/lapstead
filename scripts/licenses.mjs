// Prints the licenses of everything that ends up in the app, for the copy that is handed out with it.
// Run `npm ci` first, and name the targets the app is built for. The scripts that build it put the result into it.
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";

/** Every version of a package, by its name and version. */
const parts = new Map();

function add(folder, { name, version, license, source }) {
  const texts = readdirSync(folder, { withFileTypes: true })
    .filter((f) => f.isFile() && /^(licen[cs]e|copying|notice|copyright)/i.test(f.name))
    .map((f) => readFileSync(join(folder, f.name), "utf8").trim());
  parts.set(`${name} ${version}`, { license: license ?? "see below", source, texts });
}

/** Node looks for a package next to the one that wants it, then further up. */
function find(name, from) {
  for (let at = from; ; at = dirname(at)) {
    const folder = join(at, "node_modules", name);
    if (existsSync(join(folder, "package.json"))) return folder;
    if (at === dirname(at)) return null;
  }
}

const read = (folder) => JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
const seen = new Set();
function addPackage(name, from) {
  const folder = find(name, from);
  if (!folder || seen.has(folder)) return; // An optional one that isn't installed, or known.
  seen.add(folder);
  const { version, license, homepage, dependencies = {}, peerDependencies = {} } = read(folder);
  add(folder, { name, version, license, source: homepage });
  for (const next of Object.keys({ ...dependencies, ...peerDependencies }))
    if (!next.startsWith("@types/")) addPackage(next, folder);
}
const root = process.cwd();
// The sample data with its logos is part of the build, too.
for (const name of [...Object.keys(read(root).dependencies), "simple-icons"]) addPackage(name, root);

const cargo = (...args) => execFileSync("cargo", args, { encoding: "utf8", maxBuffer: 1 << 28 });
const crates = JSON.parse(cargo("metadata", "--format-version", "1", "--locked")).packages;
const targets = process.argv.slice(2);
if (!targets.length) throw new Error("Name at least one target, such as aarch64-apple-darwin.");
for (const target of targets) {
  const used = cargo("tree", "-p", "lapstead", "-e", "normal", "--target", target, "--prefix", "none", "--locked");
  for (const line of new Set(used.split("\n").filter(Boolean))) {
    const [name, version] = line.split(" ");
    const crate = crates.find((c) => c.name === name && `v${c.version}` === version);
    if (crate.source) add(dirname(crate.manifest_path), { ...crate, source: crate.repository }); // Without: our own.
  }
}

// Most licenses are the same text many times over, so each text is printed once.
const numbers = new Map();
const list = [...parts].sort(([a], [b]) => a.localeCompare(b, "en"));
const lines = [
  "Lapstead contains the software below. The numbers say which of the texts after the list belong to it.\n",
];
for (const [name, { license, source, texts }] of list) {
  for (const text of texts) if (!numbers.has(text)) numbers.set(text, numbers.size + 1);
  lines.push([name, license, source, texts.map((t) => `[${numbers.get(t)}]`).join(" ")].filter(Boolean).join(" · "));
}
for (const [text, number] of numbers) lines.push(`\n${"-".repeat(80)}\n[${number}]\n\n${text}`);
process.stdout.write(`${lines.join("\n")}\n`);
