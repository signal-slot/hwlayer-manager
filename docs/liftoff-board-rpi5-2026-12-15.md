# libliftoff cross-check rerun with the fixed harness: Raspberry Pi 5 (BCM2712 / HVS6, vc4), 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page is the first fixed-harness rerun on the Raspberry Pi 5. It reruns the cross-check of [`liftoff-board-rpi5-2026-11-29.md`](liftoff-board-rpi5-2026-11-29.md) and [`liftoff-board-rpi5-rerun-2026-12-03.md`](liftoff-board-rpi5-rerun-2026-12-03.md) (cited as "the 2026-12-03 page"; neither is edited here) on the same board model, kernel and frame file, with the harness fixed for the three gaps of [`liftoff-board-ok3572-c-2026-12-13.md`](liftoff-board-ok3572-c-2026-12-13.md): the opt-in composition layer in `driver_real` (L-a), the per-topology edge rule in the fake model (L-b) and per-plane scaling limits in `real` (L-c). The method is that of [`liftoff-board-ok3572-c-2026-12-14.md`](liftoff-board-ok3572-c-2026-12-14.md) and [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md).

Two runner runs were made through `scripts/liftoff-board-run.sh`, `TEST_ONLY` only, `--iterations 100`:
1. **plain**: `tools/liftoff-crosscheck/frames/board/rpi5-bcm2712.xcheck` unchanged;
2. **comp**: a copy that adds `liftoff-composition-layer on` after the `origin` line, kept as `liftoff-board-rpi5-2026-12-15/rpi5-bcm2712-comp.xcheck`.

**Both runs printed `restore: ok` and `run: ok`** (§3). Only `TEST_ONLY` commits were sent and nothing was committed to the display. **libliftoff was not skipped for `crtc-inactive` on this board**: the CRTC was active (fbcon, §3.1), so libliftoff answered 34 of 35 frames in both runs; frame 29 is `skipped:unsupported-format`, as on 2026-11-29 and 2026-12-03. The `liftoff-modeset` directive is not in `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md` of the tip used here and was not needed, so no third run was made.

Result in one line each (§4): **plain is identical to the 2026-12-03 page on all 35 frames** (class counts `same-split` 30, `liftoff-more-planes` 4, `not-compared(liftoff-skipped)` 1). **comp changes two frames** (16 and 24) from `same-split` to `advise-more-planes`; the other 33 are unchanged. In comp, libliftoff's allocation call is far slower on 33 frames, and on frame 16 it ran into the driver's 60 s timeout (§6).

The result describes one device, one kernel and one boot. **It is non-milestone portability evidence and says nothing about M1, M2 or M3. It is never claimed for a milestone, and no hardware milestone is claimed.** No speed advantage of either planner is claimed.

Raw files are in `liftoff-board-rpi5-2026-12-15/`:
- `run-plain/`, `run-comp/`: the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`) plus `script-stdout.txt`, `script-stderr.txt` (only a locale warning of the host shell), `script-exit.txt` and `before.txt` (load and CPU frequency just before the run);
- `conditions-before.txt`, `conditions-after.txt`: read-only board state around the session; `display-guard.txt`: the `display-guard.sh` detect/stop/restore output;
- `rpi5-bcm2712-comp.xcheck`: the composition-layer copy of the frame file;
- `fake-replay/`: the edge-accept copy of the frame file and both host replay outputs;
- `compare-12-03-plain.md`, `compare-12-03-comp.md`, `compare-plain-comp.md`, `compare-11-29-plain.md`: `scripts/liftoff-real-compare.py` outputs;
- `timings.md`: the per-frame timing table of §6;
- `session.sh`: the exact host-side session.

Every board output went through the runner's scrub and `scripts/redact-board-log.sh`. The host replay outputs had the build host's driver path replaced by `<host build>`.

## 1. Versions and setup (2026-12-15)

| Item | Value |
| --- | --- |
| Board | Raspberry Pi 5 Model B (BCM2712, HVS6, vc4), Raspberry Pi OS Lite arm64 |
| Kernel | `6.18.50+rpt-rpi-2712` (`conditions-before.txt`, `header.txt`), as on 2026-12-03. The board had been up 13 min when the session began; this session did not reboot it (observed (rpi5, 2026-12-15)). |
| DRM driver | `vc4` 0.0.0 on `/dev/dri/card1` (`driver.err`); blend enum from the device `opaque=2 premul=0 coverage=1` |
| libliftoff | pin `c4226a7` (commit `c4226a79b7a5`); libdrm `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. Ubuntu clang 18.1.3, GNU ld 2.44 (`binutils-aarch64-linux-gnu 2.44-3`), Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19`, fetched by the script into the dependency cache; the script was not changed |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static |
| Repository commit | `940ecbfa9ef8` (both binaries built from it; it contains `244c36078083`, which holds the three fixes) |
| Frame files | plain: `frames/board/rpi5-bcm2712.xcheck`, 35 frames, `output=94`, 1920x1080; comp: the same plus `liftoff-composition-layer on` after `origin` |
| Runner options | `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card1`, `--iterations 100`, no `--display-unit` (no display unit was active, §3.1), as on 2026-11-29 and 2026-12-03 |
| `real` header | `options: profile=Generic scaling=48=none,67=none,83=none,…,228=none` (per plane, L-c; on 2026-12-03 the single `scaling=none`); `device-outputs: 94`; `device-planes: 83,107,118,129,140,151,162,173,184,195,206,217,228,239,250,657`, identical to 2026-12-03 |
| Timing conditions | governor `ondemand` on policy0 (cpus 0-3, 1500-2400 MHz), not changed, runs unpinned; load average 0.20 (plain) and 0.49 (comp) at the 1-minute figure just before the runs, 0.90 / 0.66 / 0.51 after; CPU at 1600 MHz before plain and 2400 MHz before comp (`run-*/before.txt`) (observed (rpi5, 2026-12-15)) |
| Session time | 2026-12-15 03:58Z to 04:01Z (board UTC) |

## 2. Origin labels (2026-12-15)

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape** (frame file header) |
| Topology and constraints in the frame file | **observed 2026-11-28** (recorded topology), constraints **read from source**; `real` takes its capabilities from the device |
| Assignments, verdicts, classes, `comp=` and times in `run-*/` | **observed (rpi5, 2026-12-15)** |
| Board state before and after | **observed (rpi5, 2026-12-15)**, read only |
| 2026-12-03 per-frame results | **observed (rpi5, 2026-12-03)**, from that page's raw `result.txt` |
| Fake replay classes | **host** run of the fake model (x86_64 build host, 2026-12-15), no hardware claim |
| The 60 s timeout of `driver_real` | **read from source** (`c/real/driver_real.c`, default `timeout_ns` 60000000000) |
| Why comp is slower or changes frames 16 and 24 | **inferred**; not checked on the board with `--verbose`, not read from libliftoff source in this session |

## 3. Session, display state and verdict lines (2026-12-15)

### 3.1 Board as found (observed (rpi5, 2026-12-15), 03:58Z, read only)

From `conditions-before.txt` and `display-guard.txt`:
- All sixteen display units `display-guard.sh` knows are `inactive`; `getty@tty1` is `active`; no display process runs; `fuser` lists no process on `/dev/dri/*`.
- `card1-HDMI-A-1` `connected`, first mode `1920x1080`; HDMI-A-2 `disconnected`.
- debugfs `state`: CRTC 94 `enable=1 active=1` (the others `enable=0`). This is why libliftoff was not skipped: its CRTC was active.
- `display-guard.sh detect` printed nothing; `stop` printed `DISPLAY-GUARD none` (exit 0); `restore` printed `DISPLAY-GUARD none` (exit 0); its work directory was removed.

Nothing was stopped, so nothing had to be restored. The runner's own `display-guard.sh detect` also listed no unit (`DISPLAY-ACTIVE-UNITS:` empty).

### 3.2 The runner's output (verbatim)

**plain** (`run-plain/script-stdout.txt`; runner exit 0):

```
SESSION start=2026-12-15 03:58Z (host UTC) kernel=6.18.50+rpt-rpi-2712 device=/dev/dri/card1 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card1-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver vc4, result in result.txt
classes: liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=30
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

**comp** (`run-comp/script-stdout.txt`; runner exit 0):

```
SESSION start=2026-12-15 03:59Z (host UTC) kernel=6.18.50+rpt-rpi-2712 device=/dev/dri/card1 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card1-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver vc4, result in result.txt
classes: advise-more-planes=2 liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=28
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

### 3.3 Board after (observed (rpi5, 2026-12-15), 04:01Z)

`conditions-after.txt`: the same units inactive, `getty@tty1` active, no display process, no `/dev/dri` user, CRTC 94 still `enable=1 active=1`, `/tmp` 6 entries, no harness directory or process; only the clock, uptime and load differ (load 0.90 / 0.66 / 0.51). The display was left as found.

## 4. Class counts and per-frame changes (observed (rpi5, 2026-12-15))

| Class | 2026-12-03 page | plain 2026-12-15 | comp 2026-12-15 |
| --- | --- | --- | --- |
| `same-split` | 30 | 30 | 28 |
| `liftoff-more-planes` | 4 (frames 22, 23, 25, 28) | 4 (same frames) | 4 (same frames) |
| `advise-more-planes` | 0 | 0 | 2 (frames 16, 24) |
| `not-compared(liftoff-skipped)` | 1 (frame 29) | 1 (frame 29) | 1 (frame 29) |

libliftoff's verdict is `accept` on all 34 answered frames in all three files.

**plain against the 2026-12-03 page** (`compare-12-03-plain.md`): same 35, changed 0. Every assignment, `placed` count and class is the same. Plain against the 2026-11-29 page (`compare-11-29-plain.md`): same 35, changed 0.

**comp against plain** (`compare-plain-comp.md`): same 33, changed 2.

| Frame | plain | comp |
| --- | --- | --- |
| 16 `combo-7-layers` | `placed=7/7`, planes `0:83,1:228,2:239,3:250,4:261,5:272,6:657`, class `same-split` (Rust planners 7/7 on planes 83 to 162) | `placed=6/7`, `0:-,1:228,…,6:657`, layer 0 composed (`composed=0`, `comp=83`), class `advise-more-planes` |
| 24 `combo-rotate-90` | `placed=1/2`, `0:83,1:-`, layer 1 composed, class `same-split` (the Rust planners also compose layer 1, blocker `Static(TRANSFORM)`) | `placed=0/2`, both layers composed (`composed=0,1`, `comp=83`), class `advise-more-planes` |

`comp=83` appears on exactly these two frames; on the other 33 frames `comp=-`, and the planes libliftoff chose are the same as in plain (a `diff` of the two `liftoff.out` files without the timing fields shows only frames 16 and 24).

The four `liftoff-more-planes` frames (22, 23, 25, 28) are unchanged in plain and in comp and against the 2026-12-03 page; their explanation is in §5.2 of the 2026-11-29 page and is not reopened here.

## 5. Host fake replay (host, 2026-12-15)

`liftoff-crosscheck run` on the x86_64 build host with the fake driver from `tools/liftoff-crosscheck/build-liftoff.sh` (libliftoff `c4226a7`). No hardware claim. `fake-replay/run-edge-strict.txt`: the file as committed (`profile generic`, `edge=strict`); `fake-replay/run-edge-accept.txt`: `rpi5-bcm2712-edge-accept.xcheck`, the same file with `profile generic edge=accept`.

| Class | strict, structural | strict, full | edge=accept, structural | edge=accept, full |
| --- | --- | --- | --- | --- |
| `both-accept` | 27 | 27 | 29 | 29 |
| `both-reject` | 3 | 6 | 3 | 6 |
| `core-only` | 2 | 2 | 0 | 0 |
| `liftoff-only` | 3 | 0 | 3 | 0 |

Frames 25 and 26 move from `core-only` to `both-accept` under `edge=accept`; the three structural `liftoff-only` frames (22, 23, 28) are unchanged. The strict and edge-accept outputs equal those of `docs/liftoff-fake-replay-edge-rule-2026-12-14/` (`control/` and `edge-accept/` for `rpi5-bcm2712`) except for the input and driver path lines. On the board, libliftoff placed frames 25 and 26 `2/2` in both runs (observed (rpi5, 2026-12-15); the same on 2026-12-03), so the strict model's refusal of them is a property of the fake model, as §5.2 of the 2026-11-29 page said. The committed frame file was not edited.

## 6. Timings (observed (rpi5, 2026-12-15); one board, one boot, no speed claim)

`timings.md` has every frame. The Rust planners' median wall time is the same in plain and comp for every frame to within 1.5 % (for example frame 0 16056 ns and 16074 ns, frame 16 31149 ns and 31481 ns), since the option changes only the C driver. The figure that differs is `liftoff_apply_ns`, libliftoff's single allocation call (not repeated, not a median):

| Frame | `liftoff_apply_ns` plain | comp | 2026-12-03 page |
| --- | --- | --- | --- |
| 0 `two-planes` | 134815 | 4671456 | 138944 |
| 11 `combo-2-layers` | 86648 | 4002250 | 92703 |
| 13 `combo-4-layers` | 8448770 | 427204937 | 8671506 |
| 14 `combo-5-layers` | 92460248 | 5027512736 | 107630566 |
| 15 `combo-6-layers` | 1358814488 | 57809303289 | 1391687021 |
| 16 `combo-7-layers` | 19058752803 | 60000047168 | 19431190713 |
| 34 `combo-14-layers-beyond-planes` | 4022695460 | 754514182 | 4102489083 |

- Plain is within a few percent of the 2026-12-03 figures on every frame shown. The cost grows steeply with the layer count: frame 16 with seven layers took 19.1 s in plain and 19.4 s on 2026-12-03 (observed).
- With the composition layer on, the allocation took 13 to 92 times as long on 30 of the 34 answered frames (4.7 ms against 0.13 ms for frame 0; 57.8 s against 1.36 s for frame 15); frame 16 is 3.1 times (timeout, next point), frame 24 1.8 times and frame 34 0.2 times (observed). On frame 16 it took 60.000047 s, which is the driver's default timeout of 60 s (read from source), and libliftoff returned 6/7 with layer 0 composed; so the frame 16 change is a timeout result, **inferred** from the equality with the limit, not confirmed with `--verbose`. A run with a longer `--timeout-ns` was not made.
- Frame 34 went the other way: 0.75 s with comp against 4.0 s plain, with the same 14/14 assignment. Not investigated.
- `liftoff_test_ns` (the one `TEST_ONLY` commit) is 17 to 45 us on every frame in both runs, with no large difference between them.
- The allocation calls of the comp run add up to about 125 s, which is why that run took about two minutes. The 100-iteration timings of the Rust planners are not affected.

These are single calls on an unpinned `ondemand` board (CPU frequency 1600 MHz before plain and 2400 MHz before comp), so the ratios are indicative of an order of magnitude only. Not measured: repeated libliftoff calls, a pinned governor, other loads.

## 7. Limits (2026-12-15)

- One board, one kernel, one boot; the frame shapes are synthetic; the topology is the 2026-11-28 record.
- The composition layer is libliftoff's own opt-in layer (`PROTOCOL-real.md`, "Composition-layer opt-in"); it is not the Rust planners' composition engine.
- libliftoff was not run with `--verbose`, so why frames 16 and 24 change in comp is inferred.
- No `liftoff-modeset` run: not needed (the CRTC was active) and the directive is not on the tip used.
- The fake replay of §5 says nothing about the C real driver, the composition layer or per-plane scaling.
- Not measured: `edge=clip`, any other kernel or boot, display output (nothing was committed or shown).
- This page makes no M1, M2 or M3 claim.
