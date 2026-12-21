# Generated sweep frames on the Raspberry Pi 5 (BCM2712 / HVS6, vc4) at the 1 s libliftoff bound, TEST_ONLY, plain and comp, bounded run, 2026-12-18

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page reruns the Pi 5 part of the WP5-04 item "the generated frames on a board" at a libliftoff per-frame bound of **1 s** (`--timeout-ns 1000000000`), the bound the Pi 4 and NanoPC-T6 sweeps used, so that the three boards can be read at an equal bound (plan item board-rpi5-bound1s). It submits the same 848 generated sweep frames of `tools/liftoff-crosscheck/topologies/bcm2712.xcheck` as [`liftoff-board-sweep-rpi5-2026-12-16.md`](liftoff-board-sweep-rpi5-2026-12-16.md) ("the 50 ms page", bound 50 ms), `TEST_ONLY` only, through the Rust planners (`liftoff-crosscheck real`) and the C `driver_real` (libliftoff `c4226a7`), once plain and once with libliftoff's composition layer (`comp`). Host baseline: [`liftoff-sweep-baseline-bcm-2026-12-16.md`](liftoff-sweep-baseline-bcm-2026-12-16.md) ("the baseline"). The board's 35-frame pages: [`liftoff-board-rpi5-2026-12-15.md`](liftoff-board-rpi5-2026-12-15.md) ("the 35-frame page") and [`liftoff-board-rpi5-comp-timeout-2026-12-15.md`](liftoff-board-rpi5-comp-timeout-2026-12-15.md) ("the comp-timeout page"). None of them is edited here.

**This is portability evidence only. It makes no M1, M2 or M3 claim, and no hardware milestone is claimed. It makes no timing claim and no speed claim for either planner**; libliftoff's own `apply_ns` is used only against the 1 s bound, to set frames aside as `liftoff-timeout`.

**Tags.** Board results: **observed (rpi5, 2026-12-18)** (board and host UTC, `header.txt` of every chunk). 50 ms page figures: **observed (rpi5, 2026-12-17)** (its board session date). 35-frame figures: **observed (rpi5, 2026-12-15)**, as quoted by the 50 ms page. Other tags: **read from source** (file named); **inferred** for own conclusions that were not run.

Raw files are in `liftoff-board-sweep-rpi5-2026-12-18/` (scrubbed per `docs/board-raw-log-hygiene.md`: the board login is replaced and the output passed through `scripts/redact-board-log.sh` by `session.sh`; no frame files):
- `run-plain/`, `run-comp/`: one directory per chunk with the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`); per pass `sweep-stdout.txt` / `sweep-stderr.txt` (20 wrapper calls, one `== chunk` header each), `chunks.txt` (exit and wall time per chunk; the session total is the last line of `run-plain/chunks.txt`) and `before.txt` (load and CPU frequency before the pass);
- step 0: `conditions-before.txt`, `leftovers-before.txt`, `display-guard.txt`; just before the runs: `conditions-start-runs.txt`; after: `conditions-after.txt`, `leftovers-after.txt`, `watchdog-check.txt`, `display-guard-final.txt`;
- `summary-plain.md`, `summary-comp.md` (from `summarize.py`, §4); `real-table-summary-{plain,comp}.md` (the summary part of `scripts/liftoff-real-table.py --summary`, §4.3 and §5); `compare-50ms-{plain,comp}.md` (from `compare-50ms.py`, §6);
- `sha256.txt`: sha256 and frame count of every chunk file and comp copy; `session.sh`: the exact host-side session.

`summarize.py`, `compare-50ms.py` and `session.sh` are records of how the run was made and counted, not repository tools.

## 1. Result in short (observed (rpi5, 2026-12-18) unless tagged)

- **Both passes ran all 20 chunks; every one of the 40 wrapper calls printed `restore: ok` and `run: ok`** (80 `restore: ok` and 80 `run: ok` lines over both `sweep-stdout.txt`, runner plus wrapper, no `FAILED`). No chunk hit its 900 s cap; the longest call took 254 s (plain `zperm.01`); the session took 1182 s against the 9000 s total cap. Only `TEST_ONLY` commits were sent.
- **Kernel refusals of any planner's final request: none**, in both passes, as at 50 ms. libliftoff's final `TEST_ONLY` was `accept` on all 735 frames it tested; `advise_refusals` and `engine_refusals` are `-` on every frame; the 40 `engine` rejects are static `NoPlane`, before any commit (§5).
- **`liftoff-timeout` (`liftoff_apply_ns >= 1000000000`): 449 of 848 frames plain, 476 comp**, against 522 and 619 at 50 ms. Counted apart (§4).
- **Compared frames, plain:** `same-split` 202, `liftoff-more-planes` 31; **comp:** `same-split` 190, `liftoff-more-planes` 27. **No `advise-more-planes` outside the timeout frames**, as at 50 ms.
- **The longer bound only moved frames out of `liftoff-timeout`**: every frame compared at both bounds has the same class and the same `liftoff_placed` (326 plain, 229 comp). Of the 50 ms timeout frames that finished within 1 s, plain 62 became `same-split`, 3 `liftoff-more-planes`, 8 `advise-skipped`; comp 127, 7 and 9 (§6).
- **The bound still decides most of `zperm`**: plain `zperm` frames with 9 or more layers and comp ones with 7 to 13 layers never finished within 1 s; every comp timeout frame, and only those, carries `comp=83`, as at 50 ms (§4.4, §7).

## 2. Setup (2026-12-18)

| Item | Value |
| --- | --- |
| Board, kernel | Raspberry Pi 5 Model B (BCM2712, HVS6, vc4), `6.18.50+rpt-rpi-2712`, up 2 days 4 h 12 min at the start (`conditions-before.txt`); the 50 ms session found 1 day 7 h 44 min at 14:19Z on 2026-12-17, which adds up to the same boot (inferred from the two uptimes) |
| DRM device | `/dev/dri/card1`, driver `vc4` 0.0.0 (`driver.err`); blend enum from the device `opaque=2 premul=0 coverage=1` |
| Repository commit | `8898503d85f5` (`main` tip at the start; both binaries built from it) |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64: libliftoff `c4226a79b7a5` (`c4226a7`), libdrm `libdrm-2.4.123` (`25dec5b9`), Ubuntu clang 18.1.3, GNU ld 2.44 from the bootstrapped toolchain, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19` (the script's `versions` file), fetched by the script into the dependency cache; the script was not changed. The same pins as the 50 ms page |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 |
| Frames | `liftoff-crosscheck sweep topologies/bcm2712.xcheck --driver <fake driver> --out $TMPDIR/sweep --frame-budget-ms 1000` (the baseline's §1 command, default seed and samples), stopped once the 20 chunk files were written. **All 20 sha256 and `grep -c '^frame '` counts equal the baseline's §3.1** (checked with `diff`), and the 40 lines of `sha256.txt` (plain and comp) equal the 50 ms page's `sha256.txt` (checked with `diff`). 848 frames: fill 15, zperm 500, fmt 64, scale 12, tie 12, alpha0 45, rand 200 |
| Comp copies | `scripts/liftoff-frame-variant.sh --comp` on each chunk file; checked: exactly one `liftoff-composition-layer on` line in each of the 20 copies |
| Opt-ins | as on the 50 ms page and the 35-frame page: no display unit installed or active, CRTC 94 active, so **no `liftoff-modeset`** and no `--display-unit`; pass 1 plain, pass 2 `liftoff-composition-layer on` |
| Runner | `scripts/liftoff-board-sweep.sh` over `scripts/liftoff-board-run.sh`, one wrapper call per chunk (each chunk in its own `--sweep-dir`), `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card1`, `--iterations 1`, **`--timeout-ns 1000000000` (1 s)**; all 40 `header.txt` end `timeout_ns=1000000000` |
| Bounds | host: `timeout 900` around each wrapper call (about 15 min per chunk); board: a watchdog per chunk (`sleep 910`, then `pkill -KILL` of `driver_real` and `liftoff-crosscheck`), killed after each chunk together with its `sleep` (the 50 ms session left its `sleep` processes behind; this one checked `watchdog-sleeps 0` afterwards); total cap: no new chunk after 9000 s (150 min) from the first chunk. Plain pass first, comp second |
| Pass times | plain from 10:50:24Z, chunk wall sum 564 s; comp from 10:59:50Z, chunk wall sum 617 s; session 1182 s (host UTC, 2026-12-18; `chunks.txt`, `sweep-stdout.txt`) |
| CPU | `ondemand`, unpinned, 2400 MHz before each pass (`run-*/before.txt`) |

## 3. Restore first, session and verdict lines (observed (rpi5, 2026-12-18))

### 3.1 Step 0: board as found (10:47Z to 10:50Z)

- **Leftovers**: no `driver_real`, `liftoff-crosscheck` or `real` process, but **one harness directory `/tmp/liftoff-board.<x>` (2.9 MB in `/tmp`) left by an earlier run**; it was removed (`leftovers-before.txt`: `leftover-dir removed`). Which run left it was not checked.
- **Display unit**: none of the sixteen units `display-guard.sh` knows is installed on this board (`systemctl list-unit-files` has none of weston, display-manager, gdm, lightdm, cage, sway, kiosk, labwc, wayfire; default target `multi-user.target`), all `inactive`, `getty@tty1` `active`, no display process, no user of `/dev/dri/*` (`conditions-before.txt`). `display-guard.sh detect` printed nothing, `stop` and `restore` printed `DISPLAY-GUARD none` (`display-guard.txt`). **No previous run had left a display unit stopped**; nothing was stopped, so nothing had to be started. The board's display path is the `getty@tty1` console on HDMI-A-1.
- `card1-HDMI-A-1` connected, first mode 1920x1080; HDMI-A-2 disconnected. CRTC state (debugfs): `crtc[59]`, `crtc[78]`, `crtc[106]` `enable=0 active=0`, `crtc[94]` `enable=1 active=1`. Just before the runs (`conditions-start-runs.txt`): the same, no harness directory.

### 3.2 Verdict lines (verbatim from `run-*/sweep-stdout.txt`)

Each pass has 20 wrapper verdict blocks; `grep -c '^restore: ok'` and `grep -c '^run: ok'` are 40 per pass (20 runner lines plus 20 wrapper lines), no `FAILED` line, every wrapper exited 0 (`chunks.txt`). The last block of each pass:

Plain:

```
== verdicts
chunk bcm2712.observed.zperm.01: restore: ok run: ok exit: 0
restore: ok
run: ok
```

Comp:

```
== verdicts
chunk bcm2712.observed.zperm.01: restore: ok run: ok exit: 0
restore: ok
run: ok
```

### 3.3 Timed-out and unrun chunks (observed (rpi5, 2026-12-18))

None. Longest chunk calls: plain `zperm.01` 254 s, `zperm.00` 142 s; comp `zperm.01` 228 s, `zperm.00` 204 s; all others 4 to 22 s (`chunks.txt`). No host `timeout 900` fired, so no `timeout-cleanup.txt` was written; the 9000 s cap was not reached.

### 3.4 Board after (11:10Z)

- `conditions-after.txt` (11:10:43Z): all display units inactive (none installed), `getty@tty1` active, no display process, no `/dev/dri` user, `/tmp` 0 % used, no harness directory or process; connectors and CRTC state unchanged (`diff` against `conditions-before.txt` differs only in clock, uptime, load, CPU frequency and the removed leftover directory).
- `leftovers-after.txt`: no leftover process or directory; `watchdog-check.txt`: `watchdog-sleeps 0`.
- `display-guard-final.txt`: `DISPLAY-GUARD none` again; `getty@tty1` `active`, `systemctl is-system-running` `running` (checked on the board at the end).

restore: ok (board as found: no harness process, directory or watchdog left, no display unit installed or stopped, `getty@tty1` active on HDMI-A-1, CRTC 94 active; observed (rpi5, 2026-12-18))

## 4. Class counts per family, planner pair and pass (observed (rpi5, 2026-12-18))

The classes compare Rust `advise` with libliftoff (`real`'s `class`). `liftoff-timeout` is taken out first: a frame with `liftoff_apply_ns >= 1000000000` is counted there whatever `real` printed (the baseline's §5 recommendation, as on the 50 ms page). No margin was used. Largest `apply_ns` below the bound: plain 581 ms, comp 988 ms (one comp frame between 0.9 s and 1 s, compared normally); a deadline that fired and ended just under the bound would not be seen (read from source per the baseline's §5).

### 4.1 Plain pass, class table (2026-12-18)

| family | `same-split` | `liftoff-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
| --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 33 | | | | 12 | 45 |
| fill | 8 | | | | 7 | 15 |
| fmt | 18 | | 30 | 16 | | 64 |
| rand | 5 | 19 | 23 | 97 | 56 | 200 |
| scale | | 12 | | | | 12 |
| tie | 12 | | | | | 12 |
| zperm | 126 | | | | 374 | 500 |
| total | 202 | 31 | 53 | 113 | 449 | 848 |

### 4.2 Comp pass, class table (2026-12-18)

| family | `same-split` | `liftoff-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
| --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 31 | | | | 14 | 45 |
| fill | 8 | | | | 7 | 15 |
| fmt | 18 | | 30 | 16 | | 64 |
| rand | 4 | 15 | 12 | 97 | 72 | 200 |
| scale | | 12 | | | | 12 |
| tie | 10 | | | | 2 | 12 |
| zperm | 119 | | | | 381 | 500 |
| total | 190 | 27 | 42 | 113 | 476 | 848 |

### 4.3 `real`'s own classes (2026-12-18)

`scripts/liftoff-real-table.py --summary` over the 20 `result.txt` of each pass (`real-table-summary-*.md`), which knows no timeout class:

| pass | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | total |
| --- | --- | --- | --- | --- | --- | --- |
| plain | 202 | 38 | 395 | 100 | 113 | 848 |
| comp | 192 | 38 | 405 | 100 | 113 | 848 |

The `real` class of the timeout frames, kept as a note only (their libliftoff result is a cut-off search): plain `advise-more-planes` 395, `liftoff-more-planes` 7, `not-compared(advise-skipped)` 47; comp `advise-more-planes` 405, `liftoff-more-planes` 11, `not-compared(advise-skipped)` 58, `same-split` 2. **Every `advise-more-planes` frame of either pass is a timeout frame.** On the comp timeout frames advise placed exactly one layer more than the cut-off libliftoff result on 405 frames (`summary-comp.md`); on plain ones 1 to 10 more on 395 frames and 3 to 6 fewer on 7.

### 4.4 Where the bound starts (2026-12-18)

Smallest layer count of a timeout frame: plain `zperm` 6, `rand` 6, `fill` 9, `alpha0` 10; comp `zperm` 4, `rand` 4, `tie` 4, `fill` 7, `alpha0` 8 (50 ms page: plain 5/5/6/7, comp 3/3/3/4/5). Per layer count in `zperm`:

| `zperm` layers (2026-12-18) | 2-3 | 4 | 5 | 6 | 7 | 8 | 9-13 | 14 | 15 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| plain: timeout / finished | 0 / 16 | 0 / 48 | 0 / 20 | 12 / 12 | 14 / 14 | 16 / 16 | 218 / 0 | 56 / 0 | 58 / 0 |
| comp: timeout / finished | 0 / 16 | 24 / 24 | 10 / 10 | 12 / 12 | 28 / 0 | 32 / 0 | 218 / 0 | 28 / 28 | 29 / 29 |

Plain: from 9 layers no `zperm` frame finished within 1 s; at 6 to 8 layers exactly half did. Comp: from 4 to 6 layers half finished, at 7 to 13 none, and at 14 and 15 layers half finished again. Which property splits these halves was not checked (lead, §9).

### 4.5 Skipped frames (2026-12-18)

- `not-compared(liftoff-skipped)` 113 in both passes: `driver_real` printed `skipped:unsupported-format` (16 `fmt`, 97 `rand`), the same frames as at 50 ms.
- `not-compared(advise-skipped)`: `real` printed `skipped=buffer-<n>-not-made`; 100 frames in `real`'s own count in both passes, as at 50 ms; 47 (plain) and 58 (comp) of them are timeout frames and counted there. In `fmt` the 30 are the same frames in both passes.

## 5. Final requests and kernel refusals per planner (observed (rpi5, 2026-12-18); identical counts in both passes)

| planner | final verdicts over 848 frames | kernel refusals of the final request |
| --- | --- | --- |
| libliftoff (`driver_real`) | `accept` 735, `skipped:unsupported-format` 113 | **none** (no `reject:<ERRNO>`) |
| `advise` (Rust, `real`) | `accept` 635, skipped (buffer not made) 213 | **none** (`advise_refusals=-` on all frames) |
| `engine` (Rust, `real`) | `accept` 595, `reject:NoPlane(SCALING)` 25, `reject:NoPlane(TRANSFORM)` 13, `reject:NoPlane(SCALING\|TRANSFORM)` 2, skipped 213 | **none** (`engine_refusals=-` on all frames); the 40 rejects are static, before any commit |

`scripts/liftoff-real-table.py --summary` lists the 40 `engine` rejects in its "Kernel refusals of each planner's final request" table (`scale` 12 SCALING; `rand` 13 SCALING, 13 TRANSFORM, 2 SCALING|TRANSFORM, at different layer indices); they are `NoPlane` results of the static planner, not kernel answers. These final verdicts are the same counts as on the 50 ms page. On a timeout frame libliftoff returns its best allocation so far and `driver_real` tests it (read from source, `tools/liftoff-crosscheck/c/real/driver_real.c` and libliftoff `alloc.c`, as the baseline's §5 says); the kernel accepted every such partial request too.

## 6. Against the 50 ms page (50 ms: observed (rpi5, 2026-12-17); 1 s: observed (rpi5, 2026-12-18))

Per-frame join by chunk and frame name (`compare-50ms.py`, `compare-50ms-*.md`), each run's `liftoff-timeout` taken at its own bound:

| 50 ms class | 1 s class | plain | comp |
| --- | --- | --- | --- |
| `same-split` | `same-split` | 140 | 63 |
| `liftoff-more-planes` | `liftoff-more-planes` | 28 | 20 |
| `not-compared(advise-skipped)` | same | 45 | 33 |
| `not-compared(liftoff-skipped)` | same | 113 | 113 |
| `liftoff-timeout` | `same-split` | 62 | 127 |
| `liftoff-timeout` | `liftoff-more-planes` | 3 | 7 |
| `liftoff-timeout` | `not-compared(advise-skipped)` | 8 | 9 |
| `liftoff-timeout` | `liftoff-timeout` | 449 | 476 |
| total | | 848 | 848 |

Readings:
- **No frame changed class except out of `liftoff-timeout`.** On the 326 (plain) and 229 (comp) frames compared at both bounds, class and `liftoff_placed` are identical (observed on both dates).
- **The timeout frames that finished at 1 s mostly agree**: 62 of 73 (plain) and 127 of 143 (comp) became `same-split`; none became `advise-more-planes`. On the 50 ms page those frames were mostly `advise-more-planes` in `real`'s own count; that was the cut-off search, not a planner difference (inferred from the join).
- **Re-bucketing this run at 50 ms from its own `apply_ns` gives the 50 ms page's counts** exactly in plain (140/28/45/113/522) and within 2 frames in comp (`liftoff-timeout` 617 against 619, `advise-skipped` 35 against 33): two comp frames finished just under 50 ms this time (observed). So the counts are reproducible across the two sessions, and `scripts/liftoff-sweep-at-bound.py` style re-bucketing of the 1 s run is a fair stand-in for a 50 ms run on this board (inferred).
- Against the fake model the 50 ms page's §6 found every board `same-split` frame a fake `both-accept`; this run adds 62 (plain) and 127 (comp) `same-split` frames that were not joined with the fake model here (§8).

## 7. Against the 35-frame pages of 2026-12-15

| | 35-frame plain (observed (rpi5, 2026-12-15)) | 35-frame comp, 60 s bound (observed (rpi5, 2026-12-15)) | sweep plain, 1 s bound (observed (rpi5, 2026-12-18)) | sweep comp, 1 s bound (observed (rpi5, 2026-12-18)) |
| --- | --- | --- | --- | --- |
| frames | 35 | 35 | 848 | 848 |
| `same-split` | 30 | 28 | 202 | 190 |
| `liftoff-more-planes` | 4 (22, 23, 25, 28) | 4 | 31 | 27 |
| `advise-more-planes` | 0 | 2 (16: timeout; 24) | 0 outside timeouts | 0 outside timeouts |
| `not-compared(liftoff-skipped)` | 1 (frame 29) | 1 | 113 | 113 |
| `not-compared(advise-skipped)` | 0 | 0 | 53 | 42 |
| `liftoff-timeout` | 0 | 1 (frame 16) | 449 | 476 |
| kernel refusal of a final request | none | none | none | none |

(35-frame figures as quoted on the 50 ms page's §7.)

- **Same shapes** (observed on both dates): scaled layers give `liftoff-more-planes`; unsupported formats give `liftoff-skipped`; no kernel refusal of a final request; CRTC 94 active and no modeset.
- **Layer count and the bound.** On the 35-frame page (plain, 60 s bound) libliftoff took 8.4 ms for frame 13 (4 layers), 92 ms for frame 14 (5 layers), 1.36 s for frame 15 (6 layers) and 19.1 s for frame 16 (7 layers) (observed (rpi5, 2026-12-15), as quoted on the 50 ms page). The first plain sweep timeouts at 6 layers with a 1 s bound fit that growth (inferred), as the 50 ms page's first timeouts at 5 layers did.
- **The frame-16 lesson.** On the comp-timeout page frame 16 in comp stopped at 60 s with `comp=83` and `advise-more-planes`, and with an 1800 s bound finished as `same-split` with `comp=-` (observed (rpi5, 2026-12-15)). Here, as at 50 ms, **every comp timeout frame, and only those, has `comp=83`** (476; the other 372 frames have `comp=-`), and 405 of them show advise exactly one layer ahead. 127 of the 50 ms comp timeout frames finished within 1 s and became `same-split` (§6), which fits that lesson (inferred); the 476 left are not measured.

## 8. Limits (2026-12-18)

- One board, one kernel, one boot; synthetic generated frames on the 2026-11-28 topology record; `--iterations 1`.
- 449 (plain) and 476 (comp) frames are not compared because of the 1 s bound; nothing is said about libliftoff's answer for them.
- 166 (plain) and 155 (comp) frames are not compared because a side skipped them (format, buffer).
- No per-frame fake join was made for this run (not in this item's scope); the 50 ms page's join covers its 326 / 229 compared frames, which are unchanged here.
- No timing claim: `apply_ns` is used only against the bound; the board ran unpinned on `ondemand`. The chunk wall times above are for the bounded-run budget only.
- No `--verbose`, no display output, nothing committed to the display, no modeset.
- No M1, M2 or M3 claim; no milestone is claimed.

## 9. Leads (not done here, 2026-12-18)

- The halves of `zperm` (plain 6 to 8 layers, comp 4 to 6 and 14 to 15 layers) where exactly half the frames finish within 1 s: find which frame property splits them (for example whether the permutation puts an alpha or a scaled layer first).
- A per-frame fake join of the 1 s results (`scripts/liftoff-sweep-vs-fake.py`) for the 62 / 127 frames newly compared.
- The `rand` `TRANSFORM` lead and the dumb-buffer formats of the 50 ms page's §9 are unchanged by the bound.
