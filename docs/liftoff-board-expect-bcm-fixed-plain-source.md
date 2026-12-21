# Expected plain runs under the fixed harness on BCM2712 and BCM2711, from source

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-15 for item expect-bcm-fixed-plain. **A prediction from repository source. Nothing was run, no board was used, no hardware claim is made, and no M1, M2 or M3 claim is made.** It is portability evidence at most, and only after a board run confirms it. Every statement carries one tag: **read from source** (file, commit), **inferred** (reasoning on source or on a recorded page), or **observed (page, date)** (copied from an earlier page, not new evidence). Nothing here is observed by this note.

Scope: the *plain* run (frame file unchanged, no `liftoff-composition-layer`, no modeset option) of the first fixed-harness reruns on the Raspberry Pi 5 (BCM2712) and the reTerminal CM4 (BCM2711). The comp runs have their own prediction items and are not covered here.

## 1. Sources

- Pre-fix Pi 5 run: `liftoff-board-rpi5-rerun-2026-12-03.md` ("Pi5-rerun"), built from `447a7918e30a`.
- reTerminal run: `liftoff-board-reterminal-2026-12-14.md` ("RT"), built from `0d7aba9f3132` plus two new xcheck files, plain mode.
- Fixes, read in the tree at the tip of this item's start (`d1e77ce1`): L-a `dd9a75f4`, L-b `3dcb3ceb`, L-c `6901bda9`, all in `tools/liftoff-crosscheck/`.
- Plane properties: the recorded `probe.txt` / `probe-raw.txt` of RT (composition-drm `probe`, observed (reterminal, 2026-12-14)); the Pi 5 has no probe file in its rerun directory, so its plane properties come from the frame file and the page (observed 2026-11-28 topology lines, read through `frames/board/rpi5-bcm2712.xcheck`).

## 2. What each fix changes in a plain run

| Fix | What the source says | Effect on a plain run | Tag |
|---|---|---|---|
| L-b: `edge=strict\|clip\|accept` | The edge rule is parsed in `src/xcheck.rs` and applied in `src/model.rs` (`Model::check`, `edge` match near line 262, commit `3dcb3ceb`). `src/real.rs` and `src/main.rs` contain no `edge` handling except an unrelated generator text; `real` takes its capabilities from the device and its checks from the kernel. The committed board files carry no `edge=` word (default `strict`). | **None.** The fake model is not in the `real` path. Frames 25 and 26 are decided by the kernel and by libliftoff, not by the model. | read from source (`grep edge` over `real.rs`, `main.rs`, the two board xcheck files); inferred (consequence) |
| L-c: per-plane `scaling=` | `real.rs` `drm_options` now sets `scaling: None` and `PerPlane` copies each file plane line's own `scaling=` onto the device capabilities by plane id (`PerPlane::capabilities`); `options_word` prints `scaling=<id>=<limits>,...` instead of one value. Before `6901bda9` the options carried the first explicit `scaling=` of any plane line for all planes. Where it comes from: the `scaling=` field of each `plane` line of the frame file (`src/xcheck.rs` `parse_scaling`: `none` gives no limit). | The header line changes (section 3). The **limits do not**: all 16 plane lines of both board files say `scaling=none`, so the first-explicit value was none and the per-plane values are none. | read from source (`real.rs:180-301`, `6901bda9`; `xcheck.rs:487-505`); `grep -o scaling=` over the two files shows only `scaling=none` |
| L-c, planes not in the file | A device plane whose id is not a plane line of the file keeps what the device reports (`PerPlane::capabilities`). composition-drm reports `caps.scaling = options.scaling`, which `drm_options` leaves `None` (`crates/composition-drm/src/lib.rs:548`). | Also none. On the Pi 5 this covers the device planes 239, 250 and 657 (section 3). | read from source (`lib.rs:548`, `real.rs:186`) |
| L-a: composition layer | Opt-in via the header directive. Without it `driver_real` uses `zbase = 0`, prints no `comp=` field, and `print_skipped` appends nothing; the commit states every output is byte-identical without the directive. | **None.** | read from source (`c/real/driver_real.c` diff of `dd9a75f4`); commit message of `dd9a75f4` |
| L-e (modeset option) | Not in this tree (item in review); opt-in, off in a plain run. | **None.** | inferred (not on the tip read) |

The planner arithmetic: with every plane `none` before and after, `advise`, `plan` and `Engine::validate` get the same capabilities on both boards as in the earlier runs. The kernel's `TEST_ONLY` answer stays the final word. inferred.

## 3. Expected `real` header `scaling=` line

| Board | Earlier header (observed) | Predicted header, fixed harness, same frame file | Tag |
|---|---|---|---|
| Pi 5 (BCM2712) | `options: profile=Generic scaling=none` (Pi5-rerun §1, observed 2026-12-03, pre-L-c build) | `options: profile=Generic scaling=48=none,67=none,83=none,95=none,107=none,118=none,129=none,140=none,151=none,162=none,173=none,184=none,195=none,206=none,217=none,228=none`: one entry per plane line of `rpi5-bcm2712.xcheck`, in file order, with the file's ids. The device-planes line is unchanged (`83,107,118,...,250,657`, 16 by `MAX_PLANES`). | read from source (`options_word`, the 16 plane ids of the file); the exact string is inferred until a run prints it |
| reTerminal (BCM2711) | `options: profile=Generic scaling=79=none,91=none,127=none,138=none,149=none,160=none,171=none,182=none,193=none,204=none,215=none,226=none,237=none,248=none,677=none,688=none` (RT §1, observed 2026-12-14) | **The same line**, if the frame file is again the probed topology of that page (16 plane lines whose ids are the device's). A new probe would rewrite the ids; the format stays per plane. | read from source (`options_word`); inferred (same file) |

Two points about these lines:

- The Pi 5 file keeps the topology of the 2026-11-28 observation, so its plane ids 48, 67 and 95 (other CRTCs' primaries) are not device planes of the run's CRTC, and the device's 239, 250 and 657 are not in the file. Entries match by id only, so 48, 67 and 95 are ignored and 239, 250 and 657 keep the device's none (section 2). The header lists the file's planes, not the device's. read from source (`PerPlane::new` and `capabilities`).
- RT's 2026-12-14 build already contained L-a, L-b and L-c: `git merge-base --is-ancestor` of each commit against `0d7aba9f` succeeded, and its header is the per-plane form. So RT is already a run with the three fixes in the plain mode; its rerun repeats it on a later tip. (The author date of `6901bda9` is 2026-12-15, later than the run date; the ancestry test is what was read.) read from source (git ancestry); inferred (conclusion).

## 4. Frames that can change class, and frames that cannot

Reference classes (observed): Pi5-rerun `same-split=30, liftoff-more-planes=4, not-compared=1` (frames 22, 23, 25, 28 are `liftoff-more-planes`; 29 is `skipped:unsupported-format`); RT `same-split=29, liftoff-more-planes=5, not-compared=1` (frames 22, 23, 25, 28 and 34; 29 skipped). Both observed on 35 frames.

| Board | Frames | Predicted under the fixed plain run | Why | Tag |
|---|---|---|---|---|
| Pi 5 | 0-21, 24, 26, 27, 30-34 (`same-split`) | **Cannot change class because of the harness.** | Capabilities are none before and after (section 2); `real` does not read `edge`; the C driver's plain path is unchanged. | read from source; inferred |
| Pi 5 | 22, 23, 28 (`liftoff-more-planes`) | **Cannot change.** Still `liftoff-more-planes`, the Rust side refusing on `SCALING` because the file says `scaling=none` and libliftoff asking the kernel. L-c makes the per-plane limits visible but does not give them a value: the file is not edited in a plain run. | The cause recorded in Pi5-rerun §5 (frame file input) is still present. | read from source (`real.rs`, file lines); observed (Pi5-rerun, 2026-12-03) for the old class |
| Pi 5 | 25 (`liftoff-more-planes`) | **Cannot change** in `real`. The edge rule of L-b is a fake-model rule (comparison note 2026-12-14 §7 says the same of the RK boards). Only a model replay of the file with `edge=accept` moves frames 25 and 26, and that is not this run. | `real` has no edge code. | read from source; inferred |
| Pi 5 | 29 | **Cannot change.** `driver_real` skips a buffer with an unknown format on the file's `HWLX` fourcc before any kernel call. | `buffer_unsupported` path of `run_frame`. | read from source (`driver_real.c`) |
| Pi 5 | 34 (14 layers, `same-split`) | Cannot change from the harness. The Rust side offers 14 of 16 device planes, libliftoff 14 of the planes the CRTC reaches. A change would need a kernel or board-state change. | MAX_PLANES cut as recorded; no harness code touched. | inferred |
| reTerminal | 0-21, 24, 26, 27, 29-33 | **Cannot change** from the harness; equal to RT. | As the Pi 5 `same-split` row; RT already carried the fixes. | read from source; inferred |
| reTerminal | 22, 23, 25, 28, 34 (`liftoff-more-planes`) | **Cannot change** from the harness. 22, 23, 28: `scaling=none` in the file, as RT §5 says. 25: no edge rule in `real`. 34: the `MAX_PLANES` cut, two active CRTCs, 16 layers against 18 reachable planes (RT §5, §6). | | read from source (file, `real.rs`); observed (RT, 2026-12-14) for the old class |
| reTerminal | 29 | **Cannot change** (unsupported fourcc skip). | | read from source |

What *can* change a class in either run, none of it from the harness fixes:

1. **Display state.** Both boards were run with the display on: `driver_real` skips a frame with `skipped:crtc-inactive` if the CRTC has no valid mode (`run_frame`, `active = crtc && crtc->mode_valid`). If a rerun finds HDMI off, every frame on that CRTC becomes `not-compared(liftoff-skipped)`. Only the opt-in modeset option (L-e, not part of a plain run) addresses this. inferred; read from source (skip path).
2. **Kernel or firmware.** The Pi 5 ran `6.18.50+rpt-rpi-2712` and RT `6.12.47+rpt-rpi-v8`. A different kernel could change a `TEST_ONLY` verdict at the margin (the TPZ ratio check of the 6.18 source does not bind: no frame scales past 2x, RT §6). inferred.
3. **Plane ids and DRM object ids after a different boot** change the `planes=` figures, not the class. The 2026-11-29 and 2026-12-03 Pi 5 runs agreed on the ids (Pi5-rerun §1, observed). inferred.
4. **A different frame file.** If the Pi 5 run is made with a file whose plane ids are the device's (as RT's probed file), the header would list those ids, and any plane line's explicit `scaling=` would now apply to that plane only. With all lines `none` the classes still would not move. inferred.

## 5. Per-board prediction table

| | Pi 5 (BCM2712) | reTerminal (BCM2711) |
|---|---|---|
| `real` header `scaling=` | per-plane list of the 16 file ids, all `none` (section 3) | unchanged from RT: 16 per-plane `none` entries |
| `device-planes` | unchanged, `83,107,...,250,657` (16) | unchanged, `79,91,127,...,248,677,688` (16) |
| Class counts | `same-split=30, liftoff-more-planes=4, not-compared=1` (as 2026-12-03) | `same-split=29, liftoff-more-planes=5, not-compared=1` (as 2026-12-14) |
| Frames that can change class from the harness | none | none |
| Frames that cannot | all 35 | all 35 |
| Residual risk to the counts | display state, kernel (section 4) | display state, kernel (section 4) |
| `liftoff` lines vs earlier run | no `comp=` field; `driver_real` plain output byte-identical (L-a commit) | same |
| Tags | read from source for the mechanism; inferred for the counts | same |

## 6. Limits of this note

- It reads `6901bda9`, `3dcb3ceb` and `dd9a75f4` at the tip `d1e77ce1`. It does not read the builds the boards will run; if the rerun is built from a later commit that changes `real.rs`, `driver_real.c` or the board frame files, section 2 must be re-read.
- The vc4 plane properties (`scaling not claimed`, zpos 1..17, alpha, blend) come from RT's probe files; no Pi 5 probe file exists in its rerun directory, so the Pi 5's properties are the observed topology lines of 2026-11-28 (via the frame file), and the plane count of 56 per the earlier source pages. The earlier vc4 prediction pages ([`liftoff-board-expect-bcm2712-source.md`](liftoff-board-expect-bcm2712-source.md), [`liftoff-board-expect-bcm2711-source.md`](liftoff-board-expect-bcm2711-source.md)) hold the kernel-side expectations and are not repeated.
- The comp-run predictions are separate items and are not cited as read.
- Prediction only. No board was touched, and no M1, M2 or M3 claim is made.
