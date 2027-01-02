# Releasing

Three files are published. `Lapstead.dmg` is the installer for macOS and `Lapstead-setup.exe` the one for Windows, which is a beta. Their names never change, so these addresses always give the latest version:

- https://github.com/baedonguri/lapstead/releases/latest/download/Lapstead.dmg
- https://github.com/baedonguri/lapstead/releases/latest/download/Lapstead-setup.exe

`Lapstead-update.zip` holds the same signed app as the one for macOS. Both run on Apple silicon and Intel. Installed copies download it to [update themselves](decisions/0016-an-update-is-the-same-app.md). They look for this name in the release tagged `v` and the version, so keep both as they are.

## A new version

1. Start `release/0.2.0` from `develop`. Change `version` in `Cargo.toml`, the only place that has it. Run `cargo check` so `Cargo.lock` follows, then commit both. The release is built from exactly the packages in that file, and fails when it doesn't fit.
2. Merge the branch into `main` and into `develop`.
3. Tag the merge on `main` and push the tag: `git tag v0.2.0 && git push origin v0.2.0`.
4. The Release workflow builds the app for both systems, [goes through the one for Windows](#what-is-checked-on-windows) and then waits. Open the run and check that its tag is the one you pushed, and that its commit is the merge on `main` from step 2. Then choose **Review deployments** and approve `release`. Reject a run you did not start. The built app is kept for seven days. After that, choose **Re-run all jobs** first.
5. The workflow signs the app for macOS, [attests](#where-a-file-was-made) all files and adds them to a **draft** release. Nobody else sees the draft. The packages the app uses run only in the jobs that build it, which have neither the certificate nor the right to publish.
6. Download all files from the draft and [check where they were made](#where-a-file-was-made), with `--source-digest` and the commit of the merge on `main` from step 2 as well. Check also that `codesign -dvv` names the same certificate as before. Install the app on a Mac.
7. [Rehearse the update](#rehearse-an-update) when the code for it, the signing or this workflow changed. A version that can't update itself can't be repaired by an update.
8. Correct the notes and publish. From then on the settings of older versions offer it.

## Where a file was made

Every file of a release after 0.3.1 has an [attestation](https://docs.github.com/en/actions/security-guides/using-artifact-attestations-to-establish-provenance-for-builds): a signed public record that the Release workflow of this repository made exactly this file, and from which commit. It is checked with the [command line tool of GitHub](https://cli.github.com), after signing in with `gh auth login`. Put in the version you downloaded:

```sh
gh attestation verify ~/Downloads/Lapstead.dmg --repo baedonguri/lapstead \
  --signer-workflow baedonguri/lapstead/.github/workflows/release.yml \
  --source-ref refs/tags/v0.4.0 --deny-self-hosted-runners
```

It fails for a file that was changed, came from elsewhere or belongs to another version. The record tells where a file was made. It is no proof that the maintainer approved that version, and no approval by Apple, so macOS still blocks the first start.

The release page also shows the SHA-256 of each file, to compare with `shasum -a 256 ~/Downloads/Lapstead.dmg`. That finds a broken download or a changed copy from another site, but not a file that was replaced on the release page itself.

## What is checked on Windows

`scripts/check-windows.mjs` installs the app on a Windows of GitHub and goes through it like a person: the first start, saving and restoring windows, the shortcut, a notification, windows that open later, another resolution, a wallpaper, another start, an installer that replaces the running app, and uninstalling. CI does the same with the development build. That computer has one display and no sound, and nobody sits in front of it. So these are never tried there: connecting displays, sleep, sound outputs and what things look like.

The installer is not signed, because there is no certificate for Windows. SmartScreen warns about it until **More info** and **Run anyway** are clicked. The app only tells when there is a newer version, and that one is installed over it.

## Rehearse an update

Only needed when the code for the update, its restart, the signing or the release workflow changed since the last release. Do it **before** publishing. A test app with the new code updates itself to the version that is public now, so no other repository is needed.

1. Keep a copy of the installed app and of `~/.config/lapstead`.
2. In a copy of the source, set `version` in `Cargo.toml` to one below the public version, and leave `repository` as it is. Build it with `scripts/build-release.sh` and sign it with `scripts/sign-release.sh` and the real certificate. Never publish this app.
3. Put it into Applications in place of an installed Lapstead that has Accessibility access. In its settings click **Check now**, then **Install and restart**.
4. Lapstead has to restart as the public version, still have Accessibility access and show the same workspaces.
5. Put the copies back if a file changed.

This tries the new code for updates, but not the new files. So check in the draft that the app in `Lapstead-update.zip` has the new version and that `codesign -d -r-` names the same requirement as for the installed app: that is what an installed copy asks for.

The licenses of everything in the app are collected by `scripts/licenses.mjs` and go into the app. Look at that list when a dependency is added: all of them allow this use now, and a new one has to.

## Set up once

Run `scripts/make-certificate.sh ~/lapstead-certificate`. It makes a certificate that is valid for 20 years.

Then make an environment named `release` in the repository's settings, under Environments:

- **Required reviewers:** the maintainer. Leave **Prevent self-review** off when the same person pushes the tags.
- **Allow administrators to bypass configured protection rules:** off.
- **Deployment branches and tags:** only tags that match `v*`.

Add two secrets to this environment:

- `LAPSTEAD_CERTIFICATE`: the output of `base64 -i ~/lapstead-certificate/lapstead.p12`
- `LAPSTEAD_CERTIFICATE_PASSWORD`: the text in `password.txt`

They must not be secrets of the repository as well, because any workflow could use those without approval.

**Keep a copy of both files, and never put them in the repository.** macOS ties Accessibility access to the certificate. With another one, everybody has to allow Lapstead again, and installed copies refuse the update.

## Why macOS blocks the first start

Apple only approves ("notarizes") apps of paying members of its developer program, and Lapstead's certificate is its own. So everyone has to allow the app in System Settings after a download, as the README explains. Joining later removes that step, but changes the certificate.

## Try it without a certificate

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
app=$(scripts/build-release.sh | tail -1)
scripts/sign-release.sh "$app"
```

This makes the same two files, signed ad hoc. Don't publish it: every update would lose Accessibility access.
