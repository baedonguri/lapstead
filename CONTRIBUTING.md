# Contributing

Bug reports, corrections of a translation and small fixes are welcome right away. For something larger, open an issue first, so nobody works for nothing.

## Set up

To work on the interface, on any system, run `npm ci && npm run dev` and open http://localhost:5173. It uses sample data and never touches your windows. Add `?no-access`, `?no-notices`, `?store-error`, `?settings-error`, `?guess`, `?new-displays`, `?another-desk`, `?more-at-home`, `?update` or `?empty` to see those states, `?many` for a desk with 30 windows, `?peek` and `?peek&switching` for what shows while a shortcut is held, and `?windows` for the app on Windows.

To build the app for macOS you need a Mac with [Rust](https://rustup.rs) 1.92, [Node.js](https://nodejs.org) 22 and the Xcode command line tools:

```sh
npm ci
scripts/build-app.sh
```

This makes **Lapstead Dev** and prints where it is. Allow it in System Settings, Privacy & Security, Accessibility, and restart it. It keeps its own workspaces in `~/.config/lapstead-dev`. Without a certificate macOS asks for Accessibility again after every build; the script explains how to avoid that.

On Windows, install the C++ build tools of Visual Studio in place of Xcode, and run `scripts/build-windows.sh --dev` in Git Bash. It prints where the installer is.

CI starts the app on macOS 15, 26 and 27, and [goes through it on Windows](docs/release.md#what-is-checked-on-windows). GitHub has no macOS 14 any more, and the app has not been tried there yet.

## Branches

The repository follows git flow:

- `main` holds what is released. Every version is a tag on it.
- `develop` holds what the next version will contain.
- `feat/…` starts from `develop` and goes back into it with a pull request. One branch does one thing.
- `release/…` starts from `develop` when a version is ready, and `hotfix/…` from `main` when a released one needs a repair. Both go into `main` and `develop`.

Merge with a merge commit, not by squashing, so the commits of a branch stay together.

Titles of commits and pull requests follow [Conventional Commits](https://www.conventionalcommits.org): a type, a colon and what the change does, such as `fix: keep windows on their display`. The types are `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci` and `chore`. Add `(website)` after the type for a change to the website alone. Merge commits keep the title git gives them. `scripts/check-titles.sh origin/develop` checks the commits of your branch, and GitHub checks the pull request too.

## Before a pull request

```sh
npm run check                                       # format, lint, types, build and tests of the interface
cargo test -p lapstead-core -p lapstead-store   # the rules, on any system
cargo clippy --workspace --all-targets -- -D warnings   # needs macOS or Windows
cargo test -p lapstead-windows   # needs Windows, and opens and moves windows of its own
```

`npm run format` and `cargo fmt --all` fix the format. CI runs all of this too.

`cargo test` also writes `ui/bridge/types`. Commit those files when they change, and never edit them by hand.

## Where things go

[Architecture](docs/architecture.md) shows the layers and what each one may use. A few habits follow from it:

- **A rule belongs in `crates/core`,** with a test in `crates/core/tests/app.rs`. The interface shows the result and decides nothing.
- **A rule about waiting** belongs in `Automation` (`crates/core/src/automation.rs`), with a test in `crates/core/tests/automation.rs`. The worker thread in `src-tauri` only passes events on.
- **A decision about structure** gets a record in [docs/decisions](docs/decisions/README.md).
- **`ui/design` gets values and reports clicks.** It never sees the state of the app or a word it wasn't given.
- **A new request** about workspaces or windows is a variant of `Request` in `crates/core/src/request.rs` and its line in `carry_out` there. `cargo test` writes its type for the screen, and TypeScript then asks for it in `ui/bridge/fake.ts`. When it answers with a value, name that in `Values` in `ui/bridge/desk.ts`.
- **A new error** is a variant of `Error` in `crates/core/src/error.rs`, never a sentence. Run `cargo test`, and TypeScript lists every language that misses it.
- **A new text** goes into every file of `ui/app/strings`, and into `windows.ts` there too when it names macOS, its keys or its places, see [docs/languages.md](docs/languages.md).
- **A new shape of `layouts.json`** needs a step in `STEPS` of `crates/store` that converts the version before, and a file of that version in its tests. People's files must stay readable.
- **A new setting** belongs in `Settings` (`crates/core/src/settings.rs`) when the app acts on it while no window is open, and in `ui/app/useSettings.ts` when it only changes how the screen looks.
- **A change on screen** follows the [screen rules](docs/screen-rules.md). The [usability review](.claude/skills/usability-review/SKILL.md) helps to find what is still hard to use, for people as well as for coding agents.
- **The website** is in [website](website/README.md), with its own packages. It repeats a few facts from the README: the macOS versions, the installation and the limits. Change both.
- **The README** is there in English and [Korean](README.ko.md). Change both.

## Names and comments

- Use the words in the [table](docs/architecture.md#words). One thing has one name.
- A name says what something is. Yes-or-no values read like one: `isEmpty`, `hasAccess`, `connected`.
- A comment says why, or what can't be seen from the code: a limit of macOS, a unit, an order that matters. It never repeats the code.
- Every Rust file starts with one line on what it is for. In TypeScript the main export has that line.
- Write plain, full sentences. No history ("now", "new", "fixed"): Git knows that.
- Every `unsafe` block says why it is safe, which clippy checks. A lint is only turned off with its reason next to it.

## Good to know

- Coding agents start with [AGENTS.md](AGENTS.md), a summary of this page. Change both when a rule there changes.
- Be kind: the [code of conduct](CODE_OF_CONDUCT.md) is short.
- A security problem doesn't belong in an issue, see [SECURITY.md](SECURITY.md).
- What you contribute is published under the [MIT license](LICENSE), like the rest.
