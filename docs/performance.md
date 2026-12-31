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

The interface alone, with the sample data of 30 windows (`?many`, unsaved windows shown on the map) in Chrome 1280 × 800 on Linux:

| Metric                                         | Limit  | Before     | Now    | Checked by              |
| ---------------------------------------------- | ------ | ---------- | ------ | ----------------------- |
| Requests for a burst of arrow keys on a window | 2      | 1 per key  | 2      | `ui/app/load.test.tsx`  |
| Windows drawn for one step of a drag           | 1      | all        | 1      | `ui/app/load.test.tsx`  |
| Rows drawn for one step of a drag              | 0      | all        | 0      | `ui/app/load.test.tsx`  |
| Script time for one step of a drag             | 2 ms   | 5.7–6.8 ms | 0.6 ms | by hand                 |
| Script time for one step of dragging a display | 2 ms   | 5.3–5.7 ms | 1.1 ms | by hand                 |
| Script time for pointing at another window     | 3 ms   | 6.1–6.5 ms | 1.3 ms | by hand                 |
| Styles                                         | 300 KB | 709 KB     | 271 KB | `scripts/check-size.sh` |
| Scripts                                        | 800 KB | 721 KB     | 726 KB | `scripts/check-size.sh` |

"Now" shows both runs where they differ. A limit is a reason to look, not a promise: other Macs and other open apps give other numbers.

## Rules for the interface

- What changes with every movement of the pointer goes into a store (`ui/app/store.ts`), and only the part that shows it reads it with `useStored`. State in `useScreen` draws everything again.
- Keys that repeat go through `useBurst`: the screen follows at once, the requests in between are left out.
- A dialog that opens now and then goes through `ui/app/OnDemand.tsx`, so its code is read when it first opens. `Scripts` counts what every start reads, without those dialogs.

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

### 2026-12-30

| Change                                                                    | Effect                                                                                     |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| Of a burst of arrow keys on a window only the first and the last are sent | Two moves, writes to the disk and steps to undo instead of one of each for every key       |
| Dragging and pointing draw only what they are about                       | Script time for one step of dragging a window down by about 90%, for pointing by about 80% |
| Radix styles without unused colors and widths of the window               | Styles 709 KB to 271 KB. The start of the page showed no clear difference in Chrome        |

Resizing the window still draws everything, 7 to 8 ms of script for each step, as before.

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
