# libliftoff cross-check on a real kernel: Seeed reTerminal (CM4, BCM2711 / HVS5), fixed-harness rerun, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page reruns the cross-check of [`liftoff-board-reterminal-2026-12-14.md`](liftoff-board-reterminal-2026-12-14.md) ("the 2026-12-14 page", plain mode only, before the harness fixes) with the harness fixed for the three gaps found on the OK3572-C ([`liftoff-board-ok3572-c-2026-12-13.md`](liftoff-board-ok3572-c-2026-12-13.md) §L-a, §L-b, §L-c), the way [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md) and [`liftoff-board-ok3572-c-2026-12-14.md`](liftoff-board-ok3572-c-2026-12-14.md) did for the RK3588 and RK3572:
- **L-a**: an opt-in libliftoff composition layer in `driver_real` (`liftoff-composition-layer on`, [`tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`](../tools/liftoff-crosscheck/c/real/PROTOCOL-real.md));
- **L-b**: a per-topology edge rule in the fake model (`edge=strict|clip|accept`); it only affects host replays, so it has no effect on a board run (§6);
- **L-c**: per-plane scaling limits in `liftoff-crosscheck real` (the `scaling=` header field).

It ran on the same Seeed reTerminal (Compute Module 4, vc4 KMS) on 2026-12-15 from 04:34Z (UTC), the first fixed-harness run on this board. Two runner runs were made, `TEST_ONLY` only, 100 iterations each:
1. **plain**: `tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck` unchanged;
2. **comp**: a copy that adds `liftoff-composition-layer on` after `origin`, kept as `liftoff-board-reterminal-2026-12-15/reterminal-cm4-comp.xcheck`.

A page dated 2026-12-14 already exists and is not changed; this page is dated 2026-12-15, so no `-b` suffix is needed. A first attempt at 04:30Z was discarded and rerun at 04:34Z: the ssh target `<user>@<host>` handed to the runner made its scrub replace the two-letter user word inside the data (it turned `alpha-pixel` into `alpha-<board>xel` and `rpi` in the kernel string), so the session now passes `-o User=<user> <host>` (see `session.sh`). Nothing from the attempt is kept; it ran the same binaries and frame files.

The result describes one device, one kernel and one boot. **It is portability evidence only, outside milestones M1-M3. It is never claimed for a milestone. No M1, M2 or M3 claim is made, and no hardware milestone is claimed.** Only `TEST_ONLY` commits were sent; nothing was committed to the display, and no display unit was stopped because none was active.

**The runner's verdict lines, in both runs, were `restore: ok` and `run: ok`** (§3).

Raw files are in `liftoff-board-reterminal-2026-12-15/`:
- `run-plain/` and `run-comp/`: the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`), plus `script-stdout.txt`, `script-stderr.txt`, `script-exit.txt` and `before.txt` (load and CPU frequency just before the run);
- `display-stop.txt` and `display-restore.txt`: the `display-guard.sh` stop and restore around both runs;
- `conditions-before.txt`, `conditions-after.txt` and `crtc-state-after.txt`: read-only board state around the session;
- `reterminal-cm4-comp.xcheck`: the composition-layer copy of the frame file;
- `compare-12-14-plain.md`, `compare-12-14-comp.md`, `compare-plain-comp.md`: `scripts/liftoff-real-compare.py` outputs;
- `timings.md` and `timings.py`: the timing table of §7 and the host script that made it;
- `session.sh`: the exact host-side session.

Every board output went through the runner's scrub and `scripts/redact-board-log.sh`. The guard's work directory name contains the board's host word, which the scrub turned into `<board>` in `display-restore.txt`.

## 1. Versions and setup (2026-12-15)

| Item | Value |
| --- | --- |
| Board | Seeed reTerminal, Compute Module 4 Rev 1.0 (BCM2711, HVS5), Raspberry Pi OS arm64 (Debian 13 trixie); the same unit as on 2026-12-14 (observed (reterminal, 2026-12-15)) |
| Kernel | `6.12.47+rpt-rpi-v8`, as on 2026-12-14 (`header.txt`, `conditions-before.txt`). Up 9 min at 04:34Z, so another boot than the 2026-12-14 page's; this session did not reboot it. |
| DRM driver | `vc4` 0.0.0 on `/dev/dri/card0` (`driver.err`); blend enum from the device `opaque=2 premul=0 coverage=1`, as before |
| libliftoff | pin `c4226a7` (v0.5.0, commit `c4226a79b7a5`); libdrm `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. Ubuntu clang 18.1.3, GNU ld from `binutils-aarch64-linux-gnu 2.44-3`, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19`, fetched by the script into the dependency cache; the script was not changed |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 (`20ddd0171` 2026-11-25) |
| Repository commit | `e14aa5d1` (the integration tip this work started from; the three fixes are in it since `244c36078083`, an ancestor). Both binaries were built from it. The reTerminal frame file is unchanged since the 2026-12-14 page. |
| Frame files | plain: `tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck`, 35 frames, all on `output=102`; comp: the same plus `liftoff-composition-layer on` after `origin` (and two comment lines) |
| Runner options | `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card0`, `--iterations 100`, no `--display-unit` (no display unit was active, §3). Plain run: no opt-in. Comp run: the one directive above. |
| `real` header | `options: profile=Generic scaling=79=none,91=none,…,688=none` (every plane `none`, as on 2026-12-14); `device-outputs: 102,90`; `device-planes: 79,91,127,138,149,160,171,182,193,204,215,226,237,248,677,688` (16) |
| Output | CRTC 102 (`pixelvalve-2`, HDMI-A-1, 1920x1080) and CRTC 90 (`pixelvalve-1`, DSI-1, 720x1280) both `enable=1 active=1` after the session (`crtc-state-after.txt`); both connectors `connected` before and after (observed (reterminal, 2026-12-15)). The state before the session was **not measured** (debugfs was read only afterwards). |
| Timing conditions | 4 cores; governor `ondemand` (600 MHz min, 1.5 GHz max), **not changed**, runs unpinned; load average 0.64 / 0.62 / 0.35 before the plain run, 0.91 / 0.71 / 0.40 before the comp run, 0.92 / 0.82 / 0.50 after; policy0 at 1.5 GHz before both runs; no compositor, display manager or GL client, no process on `/dev/dri/*` (observed (reterminal, 2026-12-15)) |
| Session time | 2026-12-15 04:34:36Z (`conditions-before.txt`) to 04:38:26Z (`conditions-after.txt`) |

## 2. Origin labels (2026-12-15)

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape** (frame file header), as on 2026-12-14 |
| Topology and plane list | **observed 2026-12-14** (probe) with transforms and `max_source` **read from source** (frame file `origin` line); `real` takes its capabilities from the device |
| Assignments, verdicts, classes, `comp=` and times in `run-*/` | **observed (reterminal, 2026-12-15)** |
| Board state before and after | **observed (reterminal, 2026-12-15)**, read only (systemd, sysfs, debugfs `state`, `/proc`) |
| 2026-12-14 per-frame results | **observed (reterminal, 2026-12-14)**, from that page's raw `result.txt` |
| Why the 60 s `apply` times are 60.000 s | **read from source** (`driver_real.c` default `--timeout-ns` 60 s, `libliftoff` `alloc.c` deadline check); that the search stopped on the deadline is **inferred**, not checked with `--verbose` |
| Why the composition layer changes frames 15, 16 and 24 | **inferred** from the placements and `comp=`; not checked with `--verbose` |
| Host fake replay of this frame file | **not measured**: the 2026-12-14 page had no replay, so there is none to repeat (§6) |

## 3. Session, display state and verdict lines (2026-12-15)

### 3.1 Board as found (observed (reterminal, 2026-12-15), 04:34:36Z, read only)

From `conditions-before.txt`:
- All display units `display-guard.sh` knows are `inactive`, including the Slint launcher unit; `getty@tty1` is `active`; no display process runs; no process on `/dev/dri/*`.
- `card0-DSI-1` `connected` 720x1280; `card0-HDMI-A-1` `connected` 1920x1080; `card0-HDMI-A-2` `disconnected`.
- governor `ondemand`; 662 dmesg lines; 9 `/tmp` entries; no harness directory and no harness process.

### 3.2 display-guard around both runs

`scripts/display-guard.sh` was copied to a work directory under `/tmp` on the board and run with `sudo -n` before the first run and after the second:
- `display-stop.txt`: `detect exit 0`, `DISPLAY-GUARD none`, `stop exit 0`, state file 0 bytes: nothing was active, nothing was stopped;
- `display-restore.txt`: `DISPLAY-GUARD none`, `restore exit 0`; the guard's directory was then removed and checked to be gone.

### 3.3 The runner's output (verbatim)

**plain** (`run-plain/script-stdout.txt`; runner exit 0, `script-exit.txt`):

```
SESSION start=2026-12-15 04:34Z (host UTC) kernel=6.12.47+rpt-rpi-v8 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-DSI-1 720x1280;mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver vc4, result in result.txt
classes: liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=29
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

**comp** (`run-comp/script-stdout.txt`; runner exit 0):

```
SESSION start=2026-12-15 04:36Z (host UTC) kernel=6.12.47+rpt-rpi-v8 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-DSI-1 720x1280;mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver vc4, result in result.txt
classes: advise-more-planes=3 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=26
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

The verdict lines, as printed by `scripts/liftoff-board-run.sh` in both runs:

```
restore: ok
run: ok
```

`script-stderr.txt` is empty in both runs and `crosscheck.err` is empty; `driver.err` holds only the two driver and blend-enum lines.

### 3.4 Board after the session (observed (reterminal, 2026-12-15), 04:38:26Z, read only)

`diff conditions-before.txt conditions-after.txt` shows only the date, the uptime line and the load average. Units, `getty@tty1`, connectors and modes, governor, 662 dmesg lines, 9 `/tmp` entries, no harness directory and no harness process are the same. **The board was left as found**: nothing installed, no reboot, no module loaded, governor not changed, no DRM, udev, seat or boot configuration changed. The runner removed its work directory in both runs.

## 4. Summary (observed (reterminal, 2026-12-15))

| Run | same-split | liftoff-more-planes | advise-more-planes | not-compared(liftoff-skipped) |
| --- | --- | --- | --- | --- |
| 2026-12-14 (pre-fix, plain) | 29 | 5 | 0 | 1 |
| 2026-12-15 plain | 29 | 5 | 0 | 1 |
| 2026-12-15 comp | 26 | 5 | 3 | 1 |

- **Plain against 2026-12-14: 35 of 35 frames the same** (`compare-12-14-plain.md`: same 35, changed 0): every libliftoff verdict, placement and class is as before. The fixes change nothing in a plain run on this board, as expected: its topology has no edge rule in play for a board run, and every plane is `scaling=none`.
- **Comp against plain: 32 of 35 the same, 3 changed** (frames 15, 16, 24, §5.1); the five `liftoff-more-planes` frames (22, 23, 25, 28, 34) and the skipped frame 29 are unchanged.
- libliftoff is skipped once in both runs: frame 29 (`combo-unsupported-format-HWLX`), `skipped:unsupported-format`, as on 2026-12-14. No frame is skipped for `crtc-inactive` here (both CRTCs were active), so the `liftoff-modeset` directive was not needed and no third run was made.
- The `liftoff-modeset on` directive of plan item le-modeset-option is **not** in `PROTOCOL-real.md` on the tip this work started from (checked), which would also have ruled out a third run.

## 5. Frame-by-frame (2026-12-15)

### 5.1 Comp against plain: the three changed frames (observed (reterminal, 2026-12-15))

| Frame | Layers | plain: libliftoff placed | comp: libliftoff placed | comp layer plane | class (plain → comp) |
| --- | --- | --- | --- | --- | --- |
| 15 `combo-6-layers` | 6 | 6/6 on 91, 259, 270, 281, 292, 688 | 5/6: layer 0 composed, 259, 270, 281, 292, 688 | 91 (primary) | same-split → advise-more-planes |
| 16 `combo-7-layers` | 7 | 7/7 on 91, 248, 259, 270, 281, 292, 688 | 6/7: layer 0 composed, 248-292, 688 | 91 | same-split → advise-more-planes |
| 24 `combo-rotate-90` | 2 | 1/2 on 91, layer 1 composed | 0/2: both layers composed | 91 | same-split → advise-more-planes |

- In all three, libliftoff with the composition layer put the layer on primary 91 and left that plane for the composition buffer, so fewer layers were placed directly than in the plain run. `advise` placed 6/6, 7/7 and 1/2 as in the plain run, so it counts as placing more. The verdict stays `accept` in both runs (observed (reterminal, 2026-12-15)). That this is the composition layer taking the primary is **inferred** from `comp=91`; no `--verbose` run was made.
- Frame 24 in the plain run had libliftoff compose the rotated layer itself (`composed=1`), and in the comp run it composed both. No rotation support was measured: `combo-rotate-90` is a plane with `transforms` read from source.
- Frame 34 (`combo-16-layers-beyond-planes`): both runs `16/16` placed (`comp=-`, no composition needed), `advise` composed three layers (13/16): the existing `liftoff-more-planes` class, unchanged from 2026-12-14.
- Frames 22, 23, 25 and 28 (`liftoff-more-planes`) have `comp=-` in the comp run: unchanged.

### 5.2 Plain against 2026-12-14 (observed (reterminal, 2026-12-14 and 2026-12-15))

No per-frame change, so there is nothing to list. `compare-12-14-plain.md` has all 35 rows, every one `same`. The per-frame placements of frames 14-16 and 34, for instance, are identical to the earlier page (e.g. frame 16: 7/7 on 91, 248, 259, 270, 281, 292, 688).

### 5.3 Comp against 2026-12-14

`compare-12-14-comp.md` is the same three frames as §5.1 (same 32, changed 3).

## 6. Host fake replay (2026-12-15)

**Not measured.** The 2026-12-14 page ran no host fake replay of this frame file ("not measured", its §2 and §9), so there is no earlier replay to rerun with `edge=strict` against `edge=accept` in this item. The edge rule has no effect on a board run, so it changes none of the results above. A replay is the job of a separate item.

## 7. Timings (observed (reterminal, 2026-12-15); no speed claim)

One runner run per column; `advise` and engine are medians over 100 iterations, libliftoff `apply` and `test` are single samples per frame. Conditions as in §1: governor `ondemand` at 1.5 GHz, unpinned, a different boot from 2026-12-14. The full table is `liftoff-board-reterminal-2026-12-15/timings.md` (made by `timings.py`), with the 2026-12-14 run beside it.

- **Rust planners** (plain run, 2026-12-15): `advise` 47.0-81.3 µs for 2-7 layers (459.6 µs for 16), the engine 47.8-111.9 µs. They match the 2026-12-14 medians frame for frame within 1-2 µs (e.g. frame 16: 80.1 µs → 81.3 µs `advise`, 110.3 µs → 111.9 µs engine). The comp run's Rust medians are the same, except a few 2-layer frames at about 70 µs (frames 1, 2 `advise` 70.8 / 70.3 µs); the 2026-12-14 page already had such a group at 71-75 µs (cause not investigated).
- **libliftoff `apply`, plain run, 2026-12-15**: 0.23-0.28 ms for 2 layers, 1.21 ms for 3, 16.6 ms for 4, 263 ms for 5, 3.95 s for 6, 54.4 s for 7 and 11.48 s for 16. The 2026-12-14 run measured 0.25-0.27 ms, 1.22 ms, 17.26 ms, 269 ms, 4.05 s, 55.60 s and 11.71 s (single samples each). The shape (7 layers slower than 16) is as on 2026-12-14; the reading that the search ends early once every layer is placed stays **inferred**.
- **libliftoff `apply`, comp run, 2026-12-15**: 8.7-8.9 ms for 2 layers, 97.8 ms for 3, 1.18 s for 4, 14.39 s for 5, **60.000 s for frames 15 and 16** and 0.30 s for frame 34. Frames 15 and 16 stopped at the driver's 60 s timeout (`--timeout-ns` default, read from source), which is why those two frames place fewer layers (§5.1); frame 34 took 0.30 s against 11.48 s in the plain run, with `comp=-` in both. These are single samples, and no reading of the difference between the runs is made.
- The last `TEST_ONLY` alone took 58-84 µs in the comp run and 62-89 µs in the plain run for frames 0-16 (2026-12-15).
- No timing here is used for a claim about the composition layer's cost or about a speed comparison with any board; a median over repeated libliftoff runs is **not measured**.

## 8. Verdict changes and why (2026-12-15)

- **Plain against 2026-12-14: none** (35 of 35 the same).
- **Comp against plain: frames 15, 16, 24** (§5.1): libliftoff places fewer layers directly with the composition layer, class `advise-more-planes`. For frames 15 and 16 the `apply` time hit the 60 s limit (read from source), so the fewer placements may be a timeout result and not a verdict about the kernel: **inferred**, not checked.
- No frame changed from `accept` to a refusal in either run.

## 9. Limits of this run (2026-12-15)

- One run of each frame file, on one boot of one board, another boot than the 2026-12-14 page's. Verdicts are observations of this kernel only; times are single samples per frame (§7).
- Every buffer, the composition buffer included, is linear (dumb); nothing here is about AFBC-like formats or rotation hardware.
- No picture was checked: a `TEST_ONLY` accept is not a picture, and nothing was committed.
- The frame file's CRTC activity before the session was not read (§1); both CRTCs were active afterwards and the plain results match 2026-12-14, which had two active CRTCs.
- No `--verbose` run was made, so the explanations in §5.1 and §7 are inferred or read from source, not observed.
- The host fake replay was not rerun (§6).

## 10. Method (2026-12-15)

The ssh destination is written `<board>`; it was taken from the lease environment and not written to any file.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh --build-dir <build>     # -> liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml    # -> liftoff-crosscheck
# BIN: driver_real (= liftoff-real-driver), liftoff-crosscheck
R=docs/liftoff-board-reterminal-2026-12-15
export BOARD_SSH="-o User=<user> <host>" BOARD_SUDO="sudo -n" BIN=<dir>
bash $R/session.sh state $R/conditions-before.txt
bash $R/session.sh guard-stop                    # display-guard.sh detect + stop
bash $R/session.sh plain                         # scripts/liftoff-board-run.sh, unchanged frame file
bash $R/session.sh comp                          # the same with $R/reterminal-cm4-comp.xcheck
bash $R/session.sh guard-restore                 # display-guard.sh restore
bash $R/session.sh state $R/conditions-after.txt
# runner options in both runs: --device /dev/dri/card0 --iterations 100 (no --display-unit)
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-14 --new-label 2026-12-15-plain \
    docs/liftoff-board-reterminal-2026-12-14/result.txt $R/run-plain/result.txt > $R/compare-12-14-plain.md
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-14 --new-label 2026-12-15-comp \
    docs/liftoff-board-reterminal-2026-12-14/result.txt $R/run-comp/result.txt > $R/compare-12-14-comp.md
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-15-plain --new-label 2026-12-15-comp \
    $R/run-plain/result.txt $R/run-comp/result.txt > $R/compare-plain-comp.md
python3 -I $R/timings.py > $R/timings.md
scripts/check-no-board-secrets.sh -- docs/liftoff-board-reterminal-2026-12-15.md $R/* $R/*/*
scripts/liftoff-report-lint.sh docs/liftoff-board-reterminal-2026-12-15.md
```

`liftoff-real-compare.py` prints the frame name as `alpha-pixel` in all three comparison files, as in the runs.

## 11. Leads for the planner (not done here, 2026-12-15)

- **A `--verbose` run of frames 15, 16 and 24 with the comp file** would show whether libliftoff stopped on the deadline and what it did with the composition layer; a larger `--timeout-ns` would show whether the 60 s limit decides frames 15 and 16.
- **The `liftoff-modeset` directive** is not needed on this board (no `crtc-inactive` skip); it matters for boards whose output CRTC is off.
- **A host fake replay** of `reterminal-cm4.xcheck`, strict against `edge=accept`, was not part of the 2026-12-14 page and is covered by a separate item.
