# Performance

What is measured, the limits it should stay under, and what each change did.

## Limits

Measured on an M3 Max with 36 GB, macOS 27.2, two displays and 12 open windows. The app was built with `--features measure`.

| Metric                                            | Limit  | Now         |
| ------------------------------------------------- | ------ | ----------- |
| Start until the interface has its data (`launch`) | 500 ms | 394, 401 ms |
| Look at all windows (`refresh`), median           | 50 ms  | 10, 12 ms   |
| Rename a workspace, median                        | 50 ms  | 11, 28 ms   |
| Restore 5 windows, median                         | 100 ms | 35, 51 ms   |
| Memory, app and its web view processes            | 120 MB | 92 MB       |
| Memory growth after 500 refreshes                 | 1 MB   | 0 MB        |
| CPU while in front (100% = one core)              | 2%     | 0.5%        |
| CPU while in the background                       | 0.5%   | 0 to 0.05%  |
| App size                                          | 10 MB  | 6.7 MB      |

"Now" shows both runs where they differ. A limit is a reason to look, not a promise: other Macs and other open apps give other numbers.

## Measure

```sh
npx tauri build --bundles app --config src-tauri/tauri.dev.conf.json --features measure
scripts/measure.sh "$PWD/target/release/bundle/macos/Lapstead Dev.app" after.tsv
```

The build needs Accessibility access, so sign it as `scripts/build-app.sh` does. The script uses its own workspaces file and moves only five TextEdit windows it opens itself.

- Leave the Mac alone while it runs, and build nothing meanwhile.
- Measure the old and the new build in turns: old, new, new, old. The same build varies by half or more between runs, because most of the time is spent waiting for other apps.
- If the two ranges overlap, there is no result. Compare both variants inside one run instead, taking turns.

## Where the time goes

- **Refresh:** over 99% is waiting for other apps to describe their windows.
- **Wallpapers:** asking macOS for the picture of one display took 1.3 to 8 ms on an M3 Max, tried in a small program. So a refresh leaves them out. They are read when the window comes to the front, when the displays change, and before one is changed.
- **Rename and other edits:** no window is asked any more. What remains is most likely waiting for the disk, since a workspace is saved safely before the app answers.
- **Memory:** about 60% belongs to the web view, the rest to the app.

## Changes

### 2026-12-26

| Change                                              | Effect                                                                                                                |
| --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| Edits no longer look at every window                | Saves the 14 to 22 ms scan. Rename went from 23 to 32 ms down to 10 to 11 ms in five of six runs; one stayed at 28 ms |
| Six values per window in one request instead of six | Refresh 4 to 19% faster at the median, compared inside the same run                                                   |
| Link-time optimization, one codegen unit            | App 8.4 MB to 6.7 MB                                                                                                  |

Start went from 439 and 453 ms to 401 and 394 ms with all three together. An earlier comparison showed no clear difference, so treat it as small.

Tried and left out: a higher thread priority for the worker. It showed no steady gain.

### Next

- React to window events instead of looking every two seconds.
- Load only the Radix styles in use: the style sheet is 695 KB.
