# 16. An update is the same app to macOS

## Situation

People had to download every new version themselves and allow it in System Settings again. The app should replace itself, but whatever it installs gets its Accessibility access, so it must never install something of someone else.

The usual way with Tauri is its updater. It brings a library for the network with about a hundred packages, and a second key that signs each update. That key would lie next to the certificate in the settings of the repository, and losing it would end all updates.

## Decision

The app installs a download only if macOS takes it for another version of the running app. `crates/mac/src/signature.rs` asks macOS for the designated requirement of the running app, which is its bundle ID and its certificate, and checks the download against it. Accessibility access is tied to the same requirement, so an update that is accepted also keeps the access. The version is read from the signed app and has to be the one asked for and newer, so an old release can't come back as an update. `scripts/check-update.sh` shows on a Mac, with certificates it throws away, what is accepted and what is refused.

Downloading and unpacking is left to `curl` and `ditto`, which are part of macOS. The new app is checked where it will be moved from, and then changes places with the running one in one step.

The app uses the network only when the person clicks the button, or once a day after they turned that on. The screen itself still can't reach any address: its content security policy and its capabilities stay as they were.

## What follows

- No package, no key and no step of the release that knows a secret was added. The certificate alone decides what reaches people.
- A build without a certificate, or with another bundle ID such as Lapstead Dev, refuses every update.
- **Another certificate ends this way of updating.** Before Lapstead joins the developer program of Apple, one release has to accept both certificates, or everybody downloads once more by themselves.
- `curl` ignores the proxy set in System Settings. Where one is needed, the app says that GitHub can't be reached, and the installer still works.
- An app that is not in a folder the person may change, or that still runs from the disk image, can't be replaced. The settings then lead to the download page.
