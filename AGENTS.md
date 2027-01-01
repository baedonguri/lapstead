# Working on Lapstead with a coding agent

Lapstead saves where windows belong on every set of displays and puts them back. It is a macOS app in Rust and Tauri with an interface in React, and a website in `website`. A version for Windows is in the making.

This page is a short start for any agent. [CONTRIBUTING.md](CONTRIBUTING.md) has the rules in full and applies to people and agents alike. Read it before the first change.

## Branches, titles and pull requests

- Start `feat/…` from `develop` and open the pull request to `develop`, whatever the type of the change is. Only `hotfix/…` starts from `main`. Never push to `main` or `develop` directly, and never rewrite what is already there.
- Give every commit and pull request a title like `fix: keep windows on their display`. The types are `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci` and `chore`, and `fix(website): …` is for the website alone.
- One branch does one thing. Fill in the template of the pull request, and say what you did not check.
- Merging, tagging and publishing a release are up to the maintainer. Do them only when asked to. Never approve the signing of a release, which only the maintainer does.

## Checks before a pull request

```sh
npm run check
cargo fmt --all --check
cargo test -p lapstead-core -p lapstead-store
cargo clippy --workspace --all-targets -- -D warnings   # needs macOS or Windows
scripts/check-titles.sh origin/develop
```

For the website, follow [website/README.md](website/README.md).

## Where things go

Read [docs/architecture.md](docs/architecture.md) before a change to the structure, and [docs/screen-rules.md](docs/screen-rules.md) before a change on screen. After one, go through the [usability review](.claude/skills/usability-review/SKILL.md), and through the [design review](.claude/skills/design-review/SKILL.md) if looks or motion changed.

- `crates/core` decides, with a test for every rule. The interface shows the result and decides nothing.
- `ui/design` only knows looks, `ui/app` the state and the words, and `ui/bridge` talks to Rust.
- `cargo test` writes `ui/bridge/types`. Never edit those files by hand, and commit them when they change.
- A new text goes into every language in `ui/app/strings`, and into `windows.ts` there when it names macOS or its keys.
- People's saved files must stay readable: a new shape of `layouts.json` needs a step that converts the old one.
- Comments say why, in plain and full sentences.

## Take care

- `npm run dev` shows the interface with sample data and is safe to try things in. The built app moves the real windows of the Mac it runs on, so ask before you start it.
- Keep certificates, passwords, personal data and settings of your own machine out of the repository. It is public.
- Ask before you add a dependency. Its license goes into the app, see [docs/release.md](docs/release.md).
