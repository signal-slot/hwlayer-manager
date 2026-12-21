# libliftoff cross-check on a real kernel: NanoPC-T6 (RK3588 / VOP2), repeated fixed-harness runs, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page follows up the leads of [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md) §11 ("the T6-c page"):
- **apply times of frames 14-16**: the T6-c plain run took 6.05 / 6.29 / 10.94 ms in libliftoff's `apply` (single samples), outside the range of the 21 runner runs of [`liftoff-board-nanopc-t6-2026-12-14.md`](liftoff-board-nanopc-t6-2026-12-14.md) ("the 2026-12-14 page"). This session repeats the plain run **8 times in one boot** to tell a slow boot from noise (§4);
- **composition layer**: one comp run as on the T6-c page (§3), plus one `driver_real --verbose` run of the comp copy restricted to frames 14 and 34, to check T6-c §5.2 against libliftoff's own debug log (§5).

It ran on the same FriendlyElec NanoPC-T6, kernel and frame file, on 2026-12-15 from 06:31:07Z to 06:32:51Z (board UTC), all in one boot. Ten DRM sessions ran, all `TEST_ONLY` only: eight runner runs of the unchanged frame file `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck` (`run-plain-1` … `run-plain-8`), one runner run of its composition-layer copy (`run-comp`) and one direct `--verbose` run of `driver_real` (`verbose-comp`). Nothing was committed to the display.

**All nine runs of `scripts/liftoff-board-run.sh` printed `restore: ok` and `run: ok` and exited 0** (§2.2). The board's read-only conditions after the session match those before it apart from the clock and load, and the boot is the same before and after (§2.3).

The result describes one device, one kernel and one boot. **It is portability evidence only and says nothing about M1, M2 or M3. No milestone claim is made, and no hardware milestone is claimed.** No speed advantage of either planner is claimed; the timings below compare libliftoff with itself across boots and runs.

Raw files are in `liftoff-board-nanopc-t6-2026-12-15/`:
- `run-plain-1/` … `run-plain-8/`, `run-comp/`: the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`), plus `script-stdout.txt`, `script-stderr.txt` (empty), `script-exit.txt` and `before.txt` (board UTC time, load and CPU frequencies just before the run);
- `verbose-comp/`: `nanopc-t6-rk3588-comp-f14-f34.xcheck` (the trimmed comp file), `liftoff.out`, `driver.err` (the libliftoff debug log, 2543 lines) and `session.txt`;
- `conditions-before.txt`, `conditions-after.txt`: read-only board state around the session; `display-stop.txt`, `display-restore.txt`: `scripts/display-guard.sh` around the session;
- `nanopc-t6-rk3588-comp.xcheck`: the composition-layer copy of the frame file (`scripts/liftoff-frame-variant.sh --comp`);
- `compare/`: `scripts/liftoff-real-compare.py` outputs (§3);
- `timings.md` and `timings.py`: the timing tables of §4 and the host script that made them;
- `session.sh`: the exact host-side session.

Every board output went through the session's scrub (ssh target words to `<board>`) and `scripts/redact-board-log.sh`; every file of the directory was then passed through `scripts/redact-board-log.sh` again and came out unchanged, and `scripts/check-no-board-secrets.sh` reports it clean. As on the earlier pages, the fixture path in the `origin` header line of `result.txt` reads `fixtures/rk3588-<board>-2026-12-13.probe.txt` (the scrub replaces the ssh host word, which equals the board's product slug). The verbose log's `Layer 0x…` values are libliftoff's heap pointers of its layer objects in the `driver_real` process, not addresses of the board on any network.

## 1. Versions and setup (2026-12-15)

| Item | Value |
| --- | --- |
| Board | FriendlyElec NanoPC-T6 (RK3588, VOP2), the same unit and Armbian image as on the earlier NanoPC-T6 pages |
| Kernel | `6.18.55-current-rockchip64` (`conditions-before.txt`, runner `header.txt`), as before |
| Boot | btime 2026-12-15 01:54:09Z, up 4 h 36 min at the start; this is another boot than the T6-c session (up 8 h 17 min at 2026-12-14 18:16Z). The boot id is identified in the raw files by a 12-digit sha256 prefix, `eb15071d9da4`, the same before and after (§2.3). This session did not reboot the board, and the console, KVM and power leases were not used. Observed (nanopc-t6, 2026-12-15) |
| DRM driver | `rockchip` 1.0.0 on `/dev/dri/card0` (`driver.err`); blend enum from the device `opaque=2 premul=0 coverage=1`, as before |
| libliftoff | pin `c4226a7` (commit `c4226a79b7a5`); libdrm `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| Driver build | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64: Ubuntu clang 18.1.3, GNU ld from the bootstrapped `binutils-aarch64-linux-gnu 2.44-3`, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19`, all fetched by the script into the dependency cache (a fresh cache on this build host); the script was not changed |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 (`20ddd0171` 2026-11-25) |
| Repository commit | `cd0ec411a73d` (both binaries built from it). No file under `tools/liftoff-crosscheck/` was changed for this page |
| Frame files | plain: `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck` (unchanged, 35 frames, `output=81`, `profile generic`); comp: `nanopc-t6-rk3588-comp.xcheck`, the same plus `liftoff-composition-layer on` and one variant comment after `origin`; verbose: `verbose-comp/nanopc-t6-rk3588-comp-f14-f34.xcheck`, lines 1-305 of the comp copy (header, `liftoff-composition-layer on`, topology, buffers), one comment, then frames `combo-5-layers` (frame 14 of the full file, frame 0 in this file) and `combo-8-layers-beyond-planes` (frame 34, frame 1 here) unchanged |
| Runner options | login as root, so no `BOARD_SUDO`; `--device /dev/dri/card0`, `--iterations 100`; no `--display-unit`, because no display unit was active (§2.1) |
| Output | CRTC 81 (`video_port0`, HDMI-A-1), 1920x1080; HDMI-A-2 disconnected (observed (nanopc-t6, 2026-12-15)) |
| Timing conditions | governor `ondemand` on all three policies (policy0 408-1800 MHz, policy4 and policy6 408-2400 MHz), **not changed**, runs unpinned; load average 0.17 / 0.22 / 0.19 before the session, 0.23 to 0.57 (1-minute) just before each runner run, 0.44 / 0.32 / 0.22 after; no compositor, display manager or GL client, `fuser` lists no process on `/dev/dri/*` (observed (nanopc-t6, 2026-12-15)) |

## 2. Session, display state and verdict lines (2026-12-15)

### 2.1 Board as found (observed (nanopc-t6, 2026-12-15), 06:31:07Z, read only)

From `conditions-before.txt`: all sixteen display units `display-guard.sh` knows are `inactive`; `getty@tty1` is `active`; no display process (weston, Xorg, sway, cage, labwc, wayfire, kmscube, glmark2); `fuser` lists no process on `/dev/dri/*`; `card0-HDMI-A-1` `connected`, first mode `1920x1080`; `card0-HDMI-A-2` `disconnected`; debugfs `state`: plane 33 (`Cluster0-win0`) on `video_port0` with fb 90 "allocated by [fbcon]", CRTC 81 `enable=1 active=1`; governor `ondemand` on policy0, policy4, policy6 (policy0 at 1800 MHz, policy4 and policy6 at 408 MHz); dmesg 1239 lines; `/tmp` 6 entries; no harness directory and no harness process.

**Display guard around the whole session**, as on the 2026-12-14 page: `scripts/display-guard.sh` was copied to its own `mktemp -d /tmp/lg.XXXXXX` directory on the board and run before the first and after the last DRM program. `display-stop.txt` (06:31:12Z): `detect exit 0`, `DISPLAY-GUARD none`, `stop exit 0`, `state file bytes: 0`. Nothing was active, so nothing was stopped and `--display-unit` was not given to the runner. `display-restore.txt` (06:32:50Z), verbatim:

```
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive
after: gdm inactive
after: lightdm inactive
after: sddm inactive
after: greetd inactive
after: weston inactive
getty tty1: active
exact-name harness processes: 0 0
guard directory removed
```

### 2.2 The runner's output (verbatim)

`run-plain-1/script-stdout.txt` (runner exit 0, `script-exit.txt`):

```
SESSION start=2026-12-15 06:31Z (host UTC) kernel=6.18.55-current-rockchip64 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver rockchip, result in result.txt
classes: advise-more-planes=1 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=28
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

`run-plain-2` … `run-plain-8` printed the same lines apart from the `SESSION` minute (06:31Z or 06:32Z), each with the same `classes:` line and runner exit 0. `run-comp/script-stdout.txt` (runner exit 0):

```
SESSION start=2026-12-15 06:32Z (host UTC) kernel=6.18.55-current-rockchip64 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver rockchip, result in result.txt
classes: advise-more-planes=5 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=28
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

The verdict lines, one per runner run as printed by `scripts/liftoff-board-run.sh` (the session's summary line per run: the last two lines of `script-stdout.txt` and `script-exit.txt`):

```
run-plain-1: restore: ok run: ok runner exit 0
run-plain-2: restore: ok run: ok runner exit 0
run-plain-3: restore: ok run: ok runner exit 0
run-plain-4: restore: ok run: ok runner exit 0
run-plain-5: restore: ok run: ok runner exit 0
run-plain-6: restore: ok run: ok runner exit 0
run-plain-7: restore: ok run: ok runner exit 0
run-plain-8: restore: ok run: ok runner exit 0
run-comp: restore: ok run: ok runner exit 0
```

Every `script-stderr.txt` and `crosscheck.err` is empty; every `driver.err` of the runner runs holds only the driver and blend-enum lines. The verbose run (`verbose-comp/session.txt`, 06:32:48Z to 06:32:49Z host UTC) printed `driver_real exit 0` and `work directory removed`; the runner does not forward `--verbose` (`scripts/liftoff-board-run-README.md`), so it ran `driver_real` directly over ssh in its own `mktemp -d /tmp/lv.XXXXXX` directory, inside the same display guard.

### 2.3 Board after the session (observed (nanopc-t6, 2026-12-15), 06:32:51Z, read only)

`diff conditions-before.txt conditions-after.txt` shows only the date, the uptime line and the load average (0.17 / 0.22 / 0.19 before, 0.44 / 0.32 / 0.22 after). **Same boot:** `btime 1797299649 (2026-12-15 01:54:09Z)` and `boot-id-sha256-12 eb15071d9da4` are identical in both files, and the uptime went from 4:36 to 4:38. Everything else is the same: the units, `getty@tty1`, no display process, no `/dev/dri` user, both connectors and the mode, plane 33 still on the fbcon fb 90, CRTC 81 `enable=1 active=1`, the governors and frequency limits, 1239 dmesg lines (no kernel message during the session), 6 `/tmp` entries, no harness directory, no harness process.

**The board was left as found.** Nothing was installed. The board was not rebooted, no module was loaded, the governor was not changed, and no DRM, udev, seat or boot configuration was changed.

## 3. Verdicts and classes (observed (nanopc-t6, 2026-12-15))

| Class (`advise` against libliftoff) | 2026-12-13 | T6-c plain | 2026-12-15 plain, each of 8 runs | T6-c comp | 2026-12-15 comp |
| --- | --- | --- | --- | --- | --- |
| `same-split` | 28 | 28 | 28 | 28 | 28 |
| `liftoff-more-planes` | 5 (14, 15, 16, 25, 34) | 5 | 5 (14, 15, 16, 25, 34) | 1 (25) | 1 (25) |
| `advise-more-planes` | 1 (24) | 1 | 1 (24) | 5 (14, 15, 16, 24, 34) | 5 (14, 15, 16, 24, 34) |
| `not-compared(liftoff-skipped)` | 1 (29) | 1 | 1 (29) | 1 (29) | 1 (29) |

(2026-12-13 column observed (nanopc-t6, 2026-12-13); T6-c columns observed (nanopc-t6, 2026-12-14); the others observed (nanopc-t6, 2026-12-15).)

`scripts/liftoff-real-compare.py` (run unchanged; outputs in `compare/`), which compares every non-timing field:

| Comparison | same | changed | Files |
| --- | --- | --- | --- |
| 2026-12-13 → each 2026-12-15 plain run (8 comparisons) | 35 | 0 | `compare-12-13-plain-1.md` … `-8.md` |
| T6-c plain → each 2026-12-15 plain run (8 comparisons) | 35 | 0 | `compare-12-14-b-plain-1.md` … `-8.md` |
| T6-c comp → 2026-12-15 comp | 35 | 0 | `compare-12-14-b-comp.md` |
| 2026-12-13 → 2026-12-15 comp | 31 | 4 (14, 15, 16, 34) | `compare-12-13-comp.md` |
| 2026-12-15 plain-1 → 2026-12-15 comp | 31 | 4 (14, 15, 16, 34) | `compare-plain-1-comp.md` |

- **No verdict, placement, assignment or class changed** between the eight plain runs, the 2026-12-13 run and the T6-c plain run, nor between the two comp runs (observed (nanopc-t6, 2026-12-15)).
- The comp run repeats T6-c §5.2: on frames 14, 15, 16 and 34 libliftoff places **none** of the layers (`placed=0/n`, every layer composed) and gives the composition layer no plane (`comp=-`); `comp=-` on all 35 frames (`run-comp/liftoff.out`, e.g. `frame 14 combo-5-layers liftoff verdict=accept placed=0/5 planes=0:-,1:-,2:-,3:-,4:- composed=0,1,2,3,4 apply_ns=2329448 test_ns=6708 comp=-`).

## 4. libliftoff apply times of frames 14-16 (observed (nanopc-t6, 2026-12-15))

### 4.1 Per-run table (2026-12-15)

libliftoff `apply` in ms, one sample per frame and runner run. `p1`…`p8`: the plain runs of this session in run order; `med`, `min`, `max` over these 8 runs (n=8); `comp`: this session's comp run (n=1). Beside them: the T6-c single samples (`12-14-b plain`, `12-14-b comp`, observed (nanopc-t6, 2026-12-14)), the 2026-12-13 single sample (observed (nanopc-t6, 2026-12-13)), and the 2026-12-14 page's runner median (n=21) and all-runs min-max (n=121) (observed (nanopc-t6, 2026-12-14), its `medians.md`). Frame 34 is added for reference.

| frame | name | p1 | p2 | p3 | p4 | p5 | p6 | p7 | p8 | med | min | max | comp | 12-14-b plain | 12-14-b comp | 12-13 | 12-14 med | 12-14 range |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 14 | `combo-5-layers` | 6.118 | 1.663 | 1.730 | 1.641 | 4.628 | 1.662 | 1.646 | 1.734 | 1.697 | 1.641 | 6.118 | 2.329 | 6.051 | 2.412 | 1.680 | 252.9 us | 240.6 us - 1.297 ms |
| 15 | `combo-6-layers` | 4.596 | 4.641 | 4.854 | 4.622 | 21.675 | 4.597 | 4.599 | 4.840 | 4.631 | 4.596 | 21.675 | 6.045 | 6.285 | 6.314 | 4.630 | 380.6 us | 363.7 us - 1.967 ms |
| 16 | `combo-7-layers` | 10.924 | 60.514 | 11.329 | 10.966 | 60.818 | 10.887 | 10.987 | 11.466 | 11.158 | 10.887 | 60.818 | 13.819 | 10.937 | 14.157 | 11.018 | 546.3 us | 534.3 us - 2.926 ms |
| 34 | `combo-8-layers-beyond-planes` | 0.140 | 0.156 | 0.142 | 0.141 | 0.149 | 0.142 | 0.140 | 0.151 | 0.142 | 0.140 | 0.156 | 0.240 | 0.141 | 0.238 | 0.141 | 96.2 us | 88.4 us - 490.0 us |

libliftoff final `TEST_ONLY` in us, same columns (`12-14 med`: runner test median, n=21):

| frame | name | p1 | p2 | p3 | p4 | p5 | p6 | p7 | p8 | med | min | max | comp | 12-14-b plain | 12-14-b comp | 12-13 | 12-14 med |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 14 | `combo-5-layers` | 45.2 | 12.5 | 12.5 | 12.2 | 34.4 | 12.2 | 12.2 | 12.8 | 12.5 | 12.2 | 45.2 | 6.7 | 45.2 | 6.7 | 12.2 | 12.8 us |
| 15 | `combo-6-layers` | 11.7 | 12.2 | 12.5 | 12.0 | 70.0 | 12.0 | 12.0 | 12.5 | 12.1 | 11.7 | 70.0 | 5.8 | 12.5 | 6.7 | 12.0 | 12.5 us |
| 16 | `combo-7-layers` | 12.0 | 68.8 | 12.5 | 12.2 | 67.7 | 12.0 | 12.2 | 12.8 | 12.4 | 12.0 | 68.8 | 6.1 | 12.2 | 6.7 | 12.2 | 12.5 us |
| 34 | `combo-8-layers-beyond-planes` | 12.5 | 12.8 | 12.8 | 12.5 | 12.8 | 12.5 | 12.5 | 12.5 | 12.5 | 12.5 | 12.8 | 6.1 | 12.5 | 6.1 | 12.2 | 13.1 us |

CPU frequencies just before each run (`run-*/before.txt`, observed (nanopc-t6, 2026-12-15)): policy0 1800 MHz before every run; policy4 408 MHz before runs 1, 2, 4-7 and comp, 600 MHz before run 3, 816 MHz before run 8; policy6 600 MHz before runs 1, 3 and 4, 408 MHz before the others.

### 4.2 Conclusion (2026-12-15)

- **This boot is slow throughout for frames 14-16, not only in its first run.** All 8 plain runs (n=8) took 1.641-6.118 / 4.596-21.675 / 10.887-60.818 ms, medians 1.697 / 4.631 / 11.158 ms. Every one of the 24 samples is above the 2026-12-14 all-runs maximum (1.297 / 1.967 / 2.926 ms, n=121); the medians are about 7x, 12x and 20x the 2026-12-14 runner medians (0.253 / 0.381 / 0.546 ms). Observed (nanopc-t6, 2026-12-15).
- **The plain-run medians of this boot equal the 2026-12-13 single samples** (1.68 / 4.63 / 11.02 ms) within 1-2 %, and the fastest runs (4, 6, 7) sit at 1.64-1.66 / 4.60-4.62 / 10.89-10.99 ms. So two boots (2026-12-13 and this one) show the same slow level for these frames, and the 2026-12-14 boot showed a fast one (observed on the respective dates; the T6-c boot is a fourth one, below).
- **The T6-c samples are not noise against this level, they are the same level plus a first-run excess on frame 14.** T6-c frame 16 (10.94 ms) is inside this boot's range; frame 14 (6.05 ms) matches this boot's first run (6.12 ms, also with the elevated final `TEST_ONLY` of 45.2 µs that T6-c had); frame 15 (6.29 ms) is 1.7 ms above this boot's typical 4.6 ms. In this boot frame 14 was slow in run 1 (6.12 ms) and again in run 5 (4.63 ms), so the excess is not tied to the first run alone (n=8, one boot). The `before.txt` frequencies do not separate run 1 from the others (policy0 at 1800 MHz before every run, the big clusters at 408-816 MHz before every run), so a clock ramp is **not shown** by these readings; it was not checked further.
- **Outliers inside the boot:** runs 2 and 5 took about 60.5-60.8 ms on frame 16 (5.5x the median), run 5 also 21.7 ms on frame 15; in exactly these cases the final `TEST_ONLY` took 67.7-70.0 µs instead of about 12 µs. Single samples, n=2 of 8; their cause is **not checked**.
- **Frames 14-16 only.** Every other frame of the plain runs is near the 2026-12-14 runner medians in `apply`: the 8-run median is 0.72x to 1.41x of it on frames 0-13 and 0.91x to 1.12x on frames 17-33 (e.g. frame 13: 76.9 µs against 77.6 µs), and frame 34 is 1.5x (0.142 against 0.096 ms) (`timings.md` table 3, observed (nanopc-t6, 2026-12-15)). The Rust planners' medians are at the 2026-12-14 levels too, apart from frame 12 (`advise` 26.2 µs median over 8 runs against 17.2 µs; it was also 26.8 µs in the T6-c plain run, and 17.2 µs in both comp runs) (observed (nanopc-t6, 2026-12-15)).
- **Comp run:** 2.33 / 6.04 / 13.82 ms, n=1, close to the T6-c comp samples (2.41 / 6.31 / 14.16 ms). No cost of the composition layer is derived from it.
- **Why the 2026-12-14 boot was fast and this one is slow is not checked.** The frames that differ are the ones where libliftoff searches for a partial allocation over more layers than usable planes; whether the number of `TEST_ONLY` commits per search or the time per commit differs between boots was not measured (the plain runs do not log the search; see Leads). The driver binary differs between the 2026-12-14 page (commit `a5dd97cf72c1`) and this page (`cd0ec411a73d`), but T6-c §1 states that its plain path did not change, and the 2026-12-13 page with yet another build shows this boot's level; that does not exclude a build effect (not checked).

The full per-frame table (advise, engine, apply and test medians over the 8 plain runs against the 2026-12-14 medians) is `liftoff-board-nanopc-t6-2026-12-15/timings.md` table 3 (`timings.py`).

## 5. Composition layer: the `--verbose` run of frames 14 and 34 (2026-12-15)

### 5.1 What printed (observed (nanopc-t6, 2026-12-15), `verbose-comp/`)

`verbose-comp/liftoff.out`, verbatim (frame numbers are those of the trimmed file: 0 is frame 14, 1 is frame 34 of the full file):

```
frame 0 combo-5-layers liftoff verdict=accept placed=0/5 planes=0:-,1:-,2:-,3:-,4:- composed=0,1,2,3,4 apply_ns=33800195 test_ns=35874 comp=-
frame 1 combo-8-layers-beyond-planes liftoff verdict=accept placed=0/8 planes=0:-,1:-,2:-,3:-,4:-,5:-,6:-,7:- composed=0,1,2,3,4,5,6,7 apply_ns=6465701 test_ns=35582 comp=-
done frames=2
```

The same result as in the comp runs: no layer placed, `comp=-`. (These `apply_ns` include writing the debug log and are not timing samples.)

**`Cannot skip composition` printed, 225 times** (209 for frame 14, 16 for frame 34), verbatim, e.g. `verbose-comp/driver.err` line 117:

```
libliftoff:         Cannot skip composition: some layers are missing a plane
```

**`cannot put composition layer on non-primary plane` did not print** (0 lines in 2543). What printed instead, for the composition layer on every non-primary plane, is `has composited layer on top`, e.g. lines 100-118 (the start of frame 14's search, composition layer `0x15d0c700`):

```
libliftoff: Performing allocation for plane 33 (1/7)
libliftoff: Performing allocation for plane 75 (2/7)
libliftoff:  Layer 0x15d0c700 -> plane 75: has composited layer on top
libliftoff:  Layer 0x15d0c290 -> plane 75: success
libliftoff:   Performing allocation for plane 69 (3/7)
libliftoff:    Layer 0x15d0c700 -> plane 69: has composited layer on top
libliftoff:    Layer 0x15d0be20 -> plane 69: success
libliftoff:     Performing allocation for plane 63 (4/7)
libliftoff:      Layer 0x15d0c700 -> plane 63: has composited layer on top
libliftoff:      Layer 0x15d0b9b0 -> plane 63: success
libliftoff:       Performing allocation for plane 57 (5/7)
libliftoff:        Layer 0x15d0c700 -> plane 57: has composited layer on top
libliftoff:        Layer 0x15d0b570 -> plane 57: success
libliftoff:         Performing allocation for plane 51 (6/7)
libliftoff:          Layer 0x15d0c700 -> plane 51: has composited layer on top
libliftoff:         Performing allocation for plane 45 (7/7)
libliftoff:          Layer 0x15d0c700 -> plane 45: has composited layer on top
libliftoff:         Cannot skip composition: some layers are missing a plane
```

and each search ends with (lines 2024-2025 for frame 14, 2542-2543 for frame 34):

```
libliftoff: Found plane allocation for output 81 (score: -1, candidate planes: 7, tests: 208):
libliftoff:   (No layer has a plane)
libliftoff: Found plane allocation for output 81 (score: -1, candidate planes: 7, tests: 15):
libliftoff:   (No layer has a plane)
```

Counts over the log (observed (nanopc-t6, 2026-12-15)): the composition layer of frame 14 was refused with `has composited layer on top` 565 times (plane 45: 225, 51: 225, 57: 81, 63: 25, 69: 7, 75: 2), that of frame 34 (`0x15d0d1f0`) 47 times; `success` (a frame layer accepted on an Esmart plane by a `TEST_ONLY`) 208 and 15 times; `Performing allocation for plane 33 (1/7)` printed once per frame, and **no line names plane 33 with any layer** (no `success`, no `incompatible properties`, no `test-only commit failed`, no zpos line). No `test-only commit failed`, `incompatible properties`, `Refusing to use composition`, `Deadline` or `Early-exit` line printed at all. The search visits the planes in the order 33, 75, 69, 63, 57, 51, 45 ("7 candidate planes"; 39 is not among them, as before).

### 5.2 Against T6-c §5.2 (2026-12-15)

- **Confirmed: the outcome and the `Cannot skip composition` rule.** libliftoff found every partial allocation (up to 4 layers on 75, 69, 63, 57) and refused each one because the composition layer had no plane, then settled on "no layer has a plane" (observed (nanopc-t6, 2026-12-15)). This is T6-c §5.2's second bullet, now seen in libliftoff's own log.
- **Refuted in its detail: the composition layer is not refused by the "non-primary plane" check.** That line never printed. In libliftoff `c4226a7` `alloc.c` `check_layer_plane_compatible` (read from source), the test `plane->type != DRM_PLANE_TYPE_PRIMARY && has_composited_layer_over(...)` comes before the composition-layer test and returns first. `has_composited_layer_over` is true when a not-yet-allocated layer with a higher zpos intersects the layer (read from source). The composition layer is full-screen with zpos 0 (`verbose-comp/driver.err`, `CRTC_W = 1920`, `CRTC_H = 1080`, `zpos = 0`), and a partial allocation always leaves some frame layer above it unallocated, so on every non-primary plane the earlier check refuses it (inferred from the source and the log counts). The conclusion of T6-c §5.2 (the composition layer can only go on a primary plane) still holds, by a different line.
- **Plane 33 (the only primary): no layer was tried, silently.** For a primary plane `check_layer_plane_compatible` passes (read from source; no zpos line printed). The next steps in `output_choose_layers` log every outcome (`incompatible properties`, `success`, `test-only commit failed`) except one: `if (layer->force_composition || !plane_check_layer_fb(plane, layer))` resets the request and continues without a log line (read from source). `driver_real` never calls `liftoff_layer_set_fb_composited` (read from source, `tools/liftoff-crosscheck/c/real/driver_real.c`), so `force_composition` is false, and the silent skip of every layer, the composition layer included, on plane 33 matches `plane_check_layer_fb` returning false (inferred). That agrees with the 2026-12-14 page §3.3 and T6-c §5.2's third bullet (Cluster planes list XR24 only with AFBC modifiers in `IN_FORMATS`; every buffer of `driver_real`, the composition buffer included, is linear XR24). `plane_check_layer_fb` returns true when the framebuffer carries no `DRM_MODE_FB_MODIFIERS` flag (read from source, `plane.c`); `driver_real` calls `drmModeAddFB2` without the flag, so the flag must come from the kernel's `GETFB2` reply that libliftoff reads (`layer_cache_fb_info`); that step was **not checked** here.
- **The shorter final `TEST_ONLY`** in the comp runs (5.8-6.7 µs against about 12 µs plain, observed (nanopc-t6, 2026-12-15) and 2026-12-14) fits the final request with no frame layer on a plane (`(No layer has a plane)`, observed); the request's content was not dumped (not checked).

## 6. Limits of this run (2026-12-15)

- One boot of one board; 8 plain runs and one comp run. Each `apply` / `test` figure is one sample per frame and run; medians are over n=8 runs and say nothing about other boots.
- Unpinned, governor `ondemand`, as on the earlier pages; the CPU each run used was not recorded (not measured).
- Every buffer, the composition buffer included, is linear (dumb). Nothing here is about AFBC.
- The verbose run covers frames 14 and 34 of the comp copy only; frames 15 and 16 were not logged (not checked), and no plain run was logged, so the number of `TEST_ONLY` commits of a plain search is not known (not measured).
- No picture was checked: a `TEST_ONLY` accept is not a picture, and nothing was committed.

## 7. Method (2026-12-15)

The ssh destination is written `<board>`; it was taken from the lease environment and not written to any file.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh                         # -> liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml    # -> liftoff-crosscheck
# BIN: driver_real (= liftoff-real-driver), liftoff-crosscheck
R=docs/liftoff-board-nanopc-t6-2026-12-15
scripts/liftoff-frame-variant.sh --comp tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck $R/nanopc-t6-rk3588-comp.xcheck
# trimmed verbose file: lines 1-305 of the comp copy, one comment, frames combo-5-layers and
# combo-8-layers-beyond-planes (with their comment lines) -> $R/verbose-comp/nanopc-t6-rk3588-comp-f14-f34.xcheck
BOARD_SSH=<board> BIN=BIN bash $R/session.sh state $R/conditions-before.txt
BOARD_SSH=<board> BIN=BIN bash $R/session.sh guard-stop     # display-guard detect + stop (none active)
BOARD_SSH=<board> BIN=BIN bash $R/session.sh plain 1 8     # scripts/liftoff-board-run.sh x8, unchanged frame file
BOARD_SSH=<board> BIN=BIN bash $R/session.sh comp          # the same with the comp copy
BOARD_SSH=<board> BIN=BIN bash $R/session.sh verbose       # driver_real --device /dev/dri/card0 --verbose, trimmed file
BOARD_SSH=<board> BIN=BIN bash $R/session.sh guard-restore  # display-guard restore, remove the guard directory
BOARD_SSH=<board> BIN=BIN bash $R/session.sh state $R/conditions-after.txt
# runner options in all runs: --device /dev/dri/card0 --iterations 100 (no --display-unit)
for i in 1 2 3 4 5 6 7 8; do
  python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-13 --new-label 2026-12-15-plain-$i \
      docs/liftoff-board-nanopc-t6-2026-12-13/result.txt $R/run-plain-$i/result.txt > $R/compare/compare-12-13-plain-$i.md
  python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-14-b-plain --new-label 2026-12-15-plain-$i \
      docs/liftoff-board-nanopc-t6-2026-12-14-b/run-plain/result.txt $R/run-plain-$i/result.txt > $R/compare/compare-12-14-b-plain-$i.md
done
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-13 --new-label 2026-12-15-comp \
    docs/liftoff-board-nanopc-t6-2026-12-13/result.txt $R/run-comp/result.txt > $R/compare/compare-12-13-comp.md
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-14-b-comp --new-label 2026-12-15-comp \
    docs/liftoff-board-nanopc-t6-2026-12-14-b/run-comp/result.txt $R/run-comp/result.txt > $R/compare/compare-12-14-b-comp.md
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-15-plain-1 --new-label 2026-12-15-comp \
    $R/run-plain-1/result.txt $R/run-comp/result.txt > $R/compare/compare-plain-1-comp.md
python3 -I $R/timings.py docs > $R/timings.md
# every file through scripts/redact-board-log.sh (no file changed), then
scripts/check-no-board-secrets.sh -- docs/liftoff-board-nanopc-t6-2026-12-15.md $(find $R -type f)
scripts/liftoff-report-lint.sh docs/liftoff-board-nanopc-t6-2026-12-15.md
```

## 8. Leads for the planner (not done here, 2026-12-15)

- **L-d, AFBC composition buffer.** §5.2 now shows from libliftoff's own log that the composition layer can only go on primary Cluster 33 and that libliftoff skips plane 33 for the linear buffers `driver_real` makes. A comparison with a usable composition layer on RK3588 needs an opt-in AFBC (XR24 or AB24 with an ARM AFBC modifier) composition buffer in `driver_real`, which dumb buffers cannot give. A small side check for the same item: confirm that `GETFB2` reports `DRM_MODE_FB_MODIFIERS` with modifier 0 for a `drmModeAddFB2` framebuffer on this kernel (the step §5.2 infers).
- **L-e, `liftoff-modeset` on this board.** Only CRTC 81 (`video_port0`, HDMI-A-1) is active on this board (debugfs `state`, §2.1; whether the other video ports have CRTC objects without a mode was not looked at here). A run of the L-e opt-in (`scripts/liftoff-frame-variant.sh --modeset`, an inactive CRTC tested with a `TEST_ONLY` modeset) is the next board step of plan #454.
- **Frames 14-16, boot-dependent `apply` level.** Two boots (2026-12-13, 2026-12-15) show 1.7 / 4.6 / 11 ms and one (2026-12-14) 0.25 / 0.38 / 0.55 ms. A `--verbose` plain run of frames 14-16 on a slow boot would give the `tests: N` count of the search; if it matches the count on a fast boot, the difference is time per `TEST_ONLY`, otherwise the search itself differs. Recording the board's uptime and the build commit beside each run would let later pages group runs by boot.
- **Frame 12 `advise` at about 26 µs** in every plain run of this boot and in T6-c plain, against 17.2 µs on 2026-12-14 and in both comp runs; not looked into.
