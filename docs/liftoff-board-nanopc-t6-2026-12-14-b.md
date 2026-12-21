# libliftoff cross-check on a real kernel: NanoPC-T6 (RK3588 / VOP2), fixed-harness rerun, 2026-12-14 (session b)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page reruns the RK3588 cross-check of [`liftoff-board-nanopc-t6-2026-12-13.md`](liftoff-board-nanopc-t6-2026-12-13.md) ("the 2026-12-13 page") with the harness fixed for the three gaps found on the OK3572-C ([`liftoff-board-ok3572-c-2026-12-13.md`](liftoff-board-ok3572-c-2026-12-13.md) §L-a, §L-b, §L-c):
- **L-a**: an opt-in libliftoff composition layer in `driver_real` (`liftoff-composition-layer on`, [`tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`](../tools/liftoff-crosscheck/c/real/PROTOCOL-real.md), "Composition-layer opt-in");
- **L-b**: a per-topology edge rule in the fake model (`profile <name> edge=strict|clip|accept`, [`tools/liftoff-crosscheck/notes/model-rules.md`](../tools/liftoff-crosscheck/notes/model-rules.md) R7a);
- **L-c**: per-plane scaling limits in `liftoff-crosscheck real` (the `scaling=` header field is now `<plane-id>=<limits>,…`).

The OK3572-C L-a (composition layer) is not the same thing as the "lead L-a" of [`liftoff-board-nanopc-t6-2026-12-14.md`](liftoff-board-nanopc-t6-2026-12-14.md) ("the 2026-12-14 page", why libliftoff takes no Cluster plane); that lead's conclusion is used below in §5.

It ran on the same FriendlyElec NanoPC-T6, kernel and frame file, on 2026-12-14 from 18:16Z (UTC). A page dated 2026-12-14 already exists, so this one is `2026-12-14-b`. Two runner runs were made, `TEST_ONLY` only:
1. **plain**: `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck` unchanged;
2. **comp**: a copy that adds `liftoff-composition-layer on`, kept as `liftoff-board-nanopc-t6-2026-12-14-b/nanopc-t6-rk3588-comp.xcheck`.

The host fake replay of the same frame file was also rerun with `edge=strict` (the file as committed) and `edge=accept` (a copy) (§6).

**Both runs of `scripts/liftoff-board-run.sh` printed `restore: ok` and `run: ok`** (§3). Only `TEST_ONLY` commits were sent, and nothing was committed to the display. The board's read-only conditions after the session match those before it, apart from the clock and load (§3.3).

The result describes one device, one kernel and one boot. **It is non-milestone portability evidence and says nothing about M1, M2 or M3. It is never claimed for a milestone, and no hardware milestone is claimed.** No speed advantage of either planner is claimed.

Raw files are in `liftoff-board-nanopc-t6-2026-12-14-b/`:
- `run-plain/` and `run-comp/`: the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`), plus `script-stdout.txt`, `script-stderr.txt`, `script-exit.txt` and `before.txt` (load and CPU frequencies just before the run);
- `conditions-before.txt` and `conditions-after.txt`: read-only board state around the session;
- `nanopc-t6-rk3588-comp.xcheck`: the composition-layer copy of the frame file;
- `fake-replay/`: the edge-rule copy of the frame file and both host replay outputs;
- `compare-12-13-plain.md`, `compare-12-13-comp.md`, `compare-plain-comp.md`: `scripts/liftoff-real-compare.py` outputs;
- `timings.md` and `timings.py`: the timing table of §7 and the host script that made it;
- `session.sh`: the exact host-side session.

Every board output went through the runner's scrub and `scripts/redact-board-log.sh`. As on 2026-12-13, the ssh target's host word equals the board's product slug, so the fixture path in the `origin` header line of `result.txt` reads `fixtures/rk3588-<board>-2026-12-13.probe.txt` (i.e. `tools/liftoff-crosscheck/fixtures/rk3588-nanopc-t6-2026-12-13.probe.txt`). The host replay outputs had the build host's paths replaced by `<host build>` and `<home>`.

## 1. Versions and setup (2026-12-14)

| Item | Value |
| --- | --- |
| Board | FriendlyElec NanoPC-T6 (RK3588, VOP2), the same unit and Armbian image as on 2026-12-13 and in the 2026-12-14 page |
| Kernel | `6.18.55-current-rockchip64` (`conditions-before.txt`, runner `header.txt`), as before. The board had been up 8 h 17 min at 18:16Z, so it was rebooted after the 2026-12-14 page's session (up 18 h 15 min at 04:20Z); this is another boot (observed (nanopc-t6, 2026-12-14)). This session did not reboot it. |
| DRM driver | `rockchip` 1.0.0 on `/dev/dri/card0` (`driver.err`); blend enum from the device `opaque=2 premul=0 coverage=1`, as before |
| libliftoff | pin `c4226a7` (commit `c4226a79b7a5`); libdrm `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. Ubuntu clang 18.1.3, the bootstrapped GNU ld 2.44 (`binutils-aarch64-linux-gnu 2.44-3`), Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19`, all fetched by the script into the dependency cache; the script was not changed |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 (`20ddd0171` 2026-11-25), rust-lld |
| Repository commit | `244c36078083` (both binaries built from it). It holds the three fixes. Against the 2026-12-14 page's commit `a5dd97cf72c1`, `driver_real.c` changed only by the opt-in (parsing the directive, the `comp=` field and the composition layer, all behind the flag), and `crates/composition-drm/src/lib.rs` gained the Boolean-typed zpos reading, which does not apply to the VOP2 zpos range 0..7. The NanoPC-T6 frame file is unchanged. |
| Frame files | plain: `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck`, 35 frames, `output=81`; comp: the same plus `liftoff-composition-layer on` after `origin` (and two comment lines) |
| Runner options | login as root, so no `BOARD_SUDO`; `--device /dev/dri/card0`, `--iterations 100`, no `--display-unit`: no display unit was active (§3.1), as the earlier pages describe |
| `real` header | `options: profile=Generic scaling=33=up:0x40000/down:0x40000,39=…,45=…,51=up:0x40000/down:0x40000,57=up:0x80000/down:0x80000,63=…,69=…,75=up:0x80000/down:0x80000` (Cluster 4x, Esmart 8x, per plane from the frame file's `scaling=` lines, read from source in the topology); on 2026-12-13 it was the single `scaling=up:0x40000/down:0x40000` for every plane. `device-outputs: 81`; `device-planes: 33,45,51,57,63,69,75,39`, as before |
| Output | CRTC 81 (`video_port0`, HDMI-A-1), 1920x1080; HDMI-A-2 disconnected (observed (nanopc-t6, 2026-12-14)) |
| Timing conditions | governor `ondemand` on all three policies (policy0 408-1800 MHz, policy4 and policy6 408-2400 MHz), **not changed**, runs unpinned; load average 0.12 / 0.19 / 0.18 before, 0.22 / 0.21 / 0.18 after; no compositor, display manager or GL client, `fuser` lists no process on `/dev/dri/*` (observed (nanopc-t6, 2026-12-14)) |
| Session time | 2026-12-14 18:16:18Z to 18:16:43Z (board UTC, `conditions-*.txt`) |

## 2. Origin labels (2026-12-14)

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape** (frame file header), as on 2026-12-13 |
| Topology and scaling lines of the frame file | **observed 2026-12-13** (probe) for the planes; scaling and `max_source` **read from source** (frame file comments). `real` takes its capabilities from the device and, since L-c, the scaling of each plane from that plane's `scaling=` line |
| Assignments, verdicts, classes, `comp=` and times in `run-*/` | **observed (nanopc-t6, 2026-12-14)** |
| Board state before and after | **observed (nanopc-t6, 2026-12-14)**, read only (systemd, sysfs, debugfs `state`, `/proc`) |
| 2026-12-13 per-frame results | **observed (nanopc-t6, 2026-12-13)**, copied from that page's raw `result.txt` and `liftoff.out` |
| 2026-12-14 medians | **observed (nanopc-t6, 2026-12-14)**, from the 2026-12-14 page's `medians.md` (21 runner runs) |
| Fake replay classes | **host** run of the fake model (x86_64 build host, 2026-12-14), no hardware claim |
| Why libliftoff places nothing with the composition layer | **read from source** (libliftoff `c4226a7` `alloc.c`) and **inferred**; not checked on the board with `--verbose` |

## 3. Session, display state and verdict lines (2026-12-14)

### 3.1 Board as found (observed (nanopc-t6, 2026-12-14), 18:16:18Z, read only)

From `conditions-before.txt`:
- All sixteen display units `display-guard.sh` knows are `inactive`; `getty@tty1` is `active`; no display process (weston, Xorg, sway, cage, labwc, wayfire, kmscube, glmark2) runs; `fuser` lists no process on `/dev/dri/*`.
- `card0-HDMI-A-1` `connected`, first mode `1920x1080`; `card0-HDMI-A-2` `disconnected`.
- debugfs `state`: plane 33 (`Cluster0-win0`) on `video_port0` with fb 90 "allocated by [fbcon]"; CRTC 81 `enable=1 active=1`.
- governor `ondemand` on policy0, policy4, policy6; dmesg 1000 lines; `/tmp` 6 entries; no harness directory and no harness process.

No display unit was active, so no `--display-unit` was given and nothing was stopped. Unlike the earlier pages, `display-guard.sh` was not run around the session: with nothing to stop, the runner's own `display-guard.sh detect` (which printed no active unit) and the read-only state files cover it.

### 3.2 The runner's output (verbatim)

**plain** (`run-plain/script-stdout.txt`; runner exit 0, `script-exit.txt`):

```
SESSION start=2026-12-14 18:16Z (host UTC) kernel=6.18.55-current-rockchip64 device=/dev/dri/card0 iterations=100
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

**comp** (`run-comp/script-stdout.txt`; runner exit 0):

```
SESSION start=2026-12-14 18:16Z (host UTC) kernel=6.18.55-current-rockchip64 device=/dev/dri/card0 iterations=100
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

The verdict lines, as printed by `scripts/liftoff-board-run.sh` in both runs:

```
restore: ok
run: ok
```

Each `script-stderr.txt` holds one line, `bash: warning: setlocale: LC_ALL: cannot change locale (ja_JP.UTF-8)`, from the build host's shell locale, not from the board. `crosscheck.err` is empty in both runs; `driver.err` holds only the driver and blend-enum lines.

### 3.3 Board after the session (observed (nanopc-t6, 2026-12-14), 18:16:43Z, read only)

`diff conditions-before.txt conditions-after.txt` shows only the date, the uptime line and the load average (0.12 / 0.19 / 0.18 before, 0.22 / 0.21 / 0.18 after). Everything else is the same: the units, `getty@tty1`, no display process, no `/dev/dri` user, both connectors and the mode, plane 33 still on the fbcon fb 90, CRTC 81 `enable=1 active=1`, the governors and frequency limits, 1000 dmesg lines, 6 `/tmp` entries, no harness directory, no harness process.

**The board was left as found.** Nothing was installed. The board was not rebooted, no module was loaded, the governor was not changed, and no DRM, udev, seat or boot configuration was changed. The runner removed its work directory in both runs (`CLEANUP: board work directory removed`).

## 4. Summary (observed (nanopc-t6, 2026-12-14))

| Class (`advise` against libliftoff) | 2026-12-13 | plain | comp |
| --- | --- | --- | --- |
| `same-split` | 28 | 28 | 28 |
| `liftoff-more-planes` | 5 (14, 15, 16, 25, 34) | 5 (14, 15, 16, 25, 34) | 1 (25) |
| `advise-more-planes` | 1 (24) | 1 (24) | 5 (14, 15, 16, 24, 34) |
| `not-compared(liftoff-skipped)` | 1 (29) | 1 (29) | 1 (29) |

(2026-12-13 column: observed (nanopc-t6, 2026-12-13); the others observed (nanopc-t6, 2026-12-14).)

- **plain against 2026-12-13: no change.** Every non-timing field of every frame line of `result.txt` (verdicts, placed counts, assignments, composed layers, blockers, targets, refusals, stability, class) is identical, and `scripts/liftoff-real-compare.py` reports `same` 35, `changed` 0 (`compare-12-13-plain.md`).
- **comp against plain: 4 frames changed, all on libliftoff's side** (14 `combo-5-layers`, 15 `combo-6-layers`, 16 `combo-7-layers`, 34 `combo-8-layers-beyond-planes`). With the composition layer libliftoff placed **none** of the frame's layers (`placed=0/n`, every layer composed) and gave the composition layer no plane (`comp=-`), where without it it placed 4 of n. The class goes from `liftoff-more-planes` to `advise-more-planes`. `advise` and `Engine::plan+validate` fields are identical in both runs (`compare-plain-comp.md`: `same` 31, `changed` 4).
- **`comp=` is `-` on all 35 frames**: libliftoff never used the composition layer on this board, neither where it was not needed (frames that fit) nor where it was (frames 14-16, 34) (§5.2).
- **Per-plane scaling (L-c) changed no verdict** (§5.1).
- **Fake replay (L-b): with `edge=accept` the 4 `core-only` lines (frames 25 and 26, both model settings) become `both-accept`, and nothing else changes** (§6).

## 5. Frame-by-frame comparison with the 2026-12-13 run

`libliftoff` cells are libliftoff's verdict and placed count; classes are `advise` against libliftoff. "advise and engine fields" compares every non-timing `advise_*`, `plan` and `engine_*` field. The fake-replay columns give the class in both model settings (one value when both agree). 2026-12-13 cells: observed (nanopc-t6, 2026-12-13); plain and comp cells: observed (nanopc-t6, 2026-12-14); fake columns: host, 2026-12-14, no hardware claim.

| frame | name | 2026-12-13: libliftoff, class | plain: libliftoff, class | comp: libliftoff, class, `comp=` | advise and engine fields | fake, edge strict | fake, edge=accept | change |
|---|---|---|---|---|---|---|---|---|
| 0 | `two-planes` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 1 | `rotate` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 2 | `move-0` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 3 | `move-900` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 4 | `move-1800` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 5 | `move-2700` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 6 | `a-over-b` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 7 | `b-over-a` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 8 | `alpha-plane` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 9 | `alpha-pixel` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 10 | `combo-1-layer-full` | accept 1/1, `same-split` | accept 1/1, `same-split` | accept 1/1, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 11 | `combo-2-layers` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 12 | `combo-3-layers` | accept 3/3, `same-split` | accept 3/3, `same-split` | accept 3/3, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 13 | `combo-4-layers` | accept 4/4, `same-split` | accept 4/4, `same-split` | accept 4/4, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 14 | `combo-5-layers` | accept 4/5, `liftoff-more-planes` | accept 4/5, `liftoff-more-planes` | accept 0/5, `advise-more-planes`, `comp=-` | identical in all three | `both-reject` | `both-reject` | comp vs plain |
| 15 | `combo-6-layers` | accept 4/6, `liftoff-more-planes` | accept 4/6, `liftoff-more-planes` | accept 0/6, `advise-more-planes`, `comp=-` | identical in all three | `both-reject` | `both-reject` | comp vs plain |
| 16 | `combo-7-layers` | accept 4/7, `liftoff-more-planes` | accept 4/7, `liftoff-more-planes` | accept 0/7, `advise-more-planes`, `comp=-` | identical in all three | `both-reject` | `both-reject` | comp vs plain |
| 17 | `combo-1-layer-partial` | accept 1/1, `same-split` | accept 1/1, `same-split` | accept 1/1, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 18 | `combo-plane-alpha-50` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 19 | `combo-argb-opaque` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 20 | `combo-blend-premultiplied` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 21 | `combo-blend-coverage` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 22 | `combo-upscale-2x` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 23 | `combo-downscale-2x` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 24 | `combo-rotate-90` | accept 0/2, `advise-more-planes` | accept 0/2, `advise-more-planes` | accept 0/2, `advise-more-planes`, `comp=-` | identical in all three | `both-reject` | `both-reject` | none |
| 25 | `combo-off-screen` | accept 2/2, `liftoff-more-planes` | accept 2/2, `liftoff-more-planes` | accept 2/2, `liftoff-more-planes`, `comp=-` | identical in all three | `core-only` | `both-accept` | replay strict vs accept |
| 26 | `combo-partly-off-screen` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `core-only` | `both-accept` | replay strict vs accept |
| 27 | `combo-nv12` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 28 | `combo-nv12-upscale-2x` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 29 | `combo-unsupported-format-HWLX` | `skipped:unsupported-format`, `not-compared(liftoff-skipped)` | `skipped:unsupported-format`, `not-compared(liftoff-skipped)` | `skipped:unsupported-format`, `not-compared(liftoff-skipped)`, `comp=-` | identical in all three | `both-reject` | `both-reject` | none |
| 30 | `zpos-distinct-3` | accept 3/3, `same-split` | accept 3/3, `same-split` | accept 3/3, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 31 | `zpos-inverted-3` | accept 3/3, `same-split` | accept 3/3, `same-split` | accept 3/3, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 32 | `zpos-sparse-3` | accept 3/3, `same-split` | accept 3/3, `same-split` | accept 3/3, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 33 | `zpos-bg-on-top-2` | accept 2/2, `same-split` | accept 2/2, `same-split` | accept 2/2, `same-split`, `comp=-` | identical in all three | `both-accept` | `both-accept` | none |
| 34 | `combo-8-layers-beyond-planes` | accept 4/8, `liftoff-more-planes` | accept 4/8, `liftoff-more-planes` | accept 0/8, `advise-more-planes`, `comp=-` | identical in all three | `both-reject` | `both-reject` | comp vs plain |

Assignments (layer:plane) are the same in the plain run as on 2026-12-13 on every frame: Rust planners from the lowest Esmart (57, 63, …), libliftoff from the highest (75, 69, …), as described on the 2026-12-13 page §4. In the comp run they are the same as in the plain run on the 31 unchanged frames (`liftoff.out`, observed (nanopc-t6, 2026-12-14)).

### 5.1 Per-plane scaling (L-c): no verdict changed (2026-12-14)

- On 2026-12-13 `real` gave every plane the first plane's limits (Cluster 33's 4x, `up:0x40000/down:0x40000`); now each plane has its own: Cluster 33, 39, 45, 51 keep 4x and Esmart 57, 63, 69, 75 get 8x (`up:0x80000/down:0x80000`), from the frame file's `scaling=` lines (read from source, design note). The device reports no cursor plane among the 8 planes here, so the cursor case of the OK3572-C (§L-c, plane 77) has no counterpart on this board (observed (nanopc-t6, 2026-12-14), `device-planes`).
- The only scaled frames are 22 `combo-upscale-2x`, 23 `combo-downscale-2x` and 28 `combo-nv12-upscale-2x`, all at 2x, and every planner put the scaled layer on an Esmart plane in both runs (Rust: 63; libliftoff: 75), as on 2026-12-13. 2x is inside both the old 4x and the new 8x limit, so the change could not alter these frames, and it did not (observed (nanopc-t6, 2026-12-14)). The Esmart 4x-to-8x range is not exercised by this frame file (not measured).
- Consequence for comparison: the 2026-12-13 result was made under the old single-limit rule; on this board and frame file that rule gave the same verdicts as the per-plane rule, so the 2026-12-13 rows stay comparable (inferred from the identical results).

### 5.2 Composition layer (L-a) on the frames with more layers than usable planes (2026-12-14)

Observed (nanopc-t6, 2026-12-14), `run-comp/liftoff.out`:

```
frame 14 combo-5-layers liftoff verdict=accept placed=0/5 planes=0:-,1:-,2:-,3:-,4:- composed=0,1,2,3,4 apply_ns=2412284 test_ns=6708 comp=-
frame 15 combo-6-layers liftoff verdict=accept placed=0/6 planes=0:-,1:-,2:-,3:-,4:-,5:- composed=0,1,2,3,4,5 apply_ns=6314054 test_ns=6709 comp=-
frame 16 combo-7-layers liftoff verdict=accept placed=0/7 planes=0:-,1:-,2:-,3:-,4:-,5:-,6:- composed=0,1,2,3,4,5,6 apply_ns=14157258 test_ns=6708 comp=-
frame 34 combo-8-layers-beyond-planes liftoff verdict=accept placed=0/8 planes=0:-,1:-,2:-,3:-,4:-,5:-,6:-,7:- composed=0,1,2,3,4,5,6,7 apply_ns=237700 test_ns=6125 comp=-
```

`advise` in the same run (unchanged from plain and from 2026-12-13): accept with 3 layers on 63, 69, 75 and the lower layers composed into its target on Esmart 57 (`advise_target=57`, blockers `Combination`).

Why (read from source, libliftoff `c4226a7` `alloc.c`, and inferred):
- **Read from source:** `check_layer_plane_compatible` refuses the composition layer on any plane that is not `DRM_PLANE_TYPE_PRIMARY` ("cannot put composition layer on non-primary plane"). The only primary plane on CRTC 81 is 33 (`Cluster0-win0`).
- **Read from source:** `check_alloc_valid` refuses any allocation that leaves a frame layer without a plane unless the composition layer is placed ("Cannot skip composition: some layers are missing a plane"), and refuses using the composition layer when every layer has a plane.
- **Inferred, from the 2026-12-14 page §3.3:** libliftoff passes over the Cluster planes for a linear buffer before any `TEST_ONLY`, because their `IN_FORMATS` list XR24 only with AFBC modifiers (`plane_check_layer_fb` returns false). The composition framebuffer `driver_real` makes is XR24 linear (`PROTOCOL-real.md`), so it cannot go on primary 33 either.
- **Inferred:** so no allocation with the composition layer is valid, and no partial allocation without it is valid. libliftoff ends with no plane for any layer, every layer composed, `comp=-`; its last `TEST_ONLY` (with no frame layer on a plane) is accepted, so the driver prints `verdict=accept placed=0/n`. The shorter final `TEST_ONLY` (6.1-6.7 µs against 12.2-13.1 µs in the plain run, single samples, observed (nanopc-t6, 2026-12-14)) fits a request without planes; the request's content was not dumped (not checked).
- **What this means:** the plain run's 4-of-n placements (2026-12-13 §5.1) were libliftoff without a composition layer, where libliftoff accepts a partial allocation; a compositor that sets the composition layer, as libliftoff intends, gets "compose everything" on this board as long as its composition buffer is linear XR24. The comparison with `advise` is now like for like (both have a composition target), and on this board `advise` places more because core does not restrict its target to the primary plane (57 is an overlay). Whether libliftoff would place 4 layers plus the composition layer with an AFBC composition buffer on Cluster 33 is not measured: `driver_real` makes only dumb (linear) buffers (2026-12-13 page lead L-d).
- This is the composition path's first run on hardware (handoff of the opt-in): the driver made the composition framebuffer, set the layer and printed `comp=` on every line without error (`driver.err` has no error line, `STEP driver_real exit=0`, observed (nanopc-t6, 2026-12-14)).

Frames that fit in the 4 Esmart planes (0-13, 17-23, 25-28, 30-33): the composition layer was not needed (`check_alloc_valid` refuses it when all layers are placed, read from source), libliftoff placed the same layers on the same planes as in the plain run, `comp=-`. Frame 24 `combo-rotate-90`: libliftoff composed both layers in both runs (`placed=0/2`), and with the composition layer it could not place that either; class `advise-more-planes` in all three runs. Frame 29 is skipped in all three (`unknown fourcc`), with `comp=-` as the protocol says for skipped lines.

### 5.3 Frames 25 and 26 on the board (2026-12-14)

Unchanged on the board: frame 25 `combo-off-screen` stays `liftoff-more-planes` (libliftoff gives the wholly off-screen layer plane 75; `advise` and the engine drop it as invisible; the kernel accepts both), and frame 26 `combo-partly-off-screen` stays `same-split`, in both runs (observed (nanopc-t6, 2026-12-14)), as on 2026-12-13 (2026-12-13 page §5.1, prediction R9). The edge rule is a fake-model rule; `real` and `driver_real` do not read it (`notes/model-rules.md` R7a). Its effect is in §6.

## 6. Host fake replay with the edge rule (host, 2026-12-14)

`liftoff-crosscheck run` on the x86_64 build host, with the fake driver from `tools/liftoff-crosscheck/build-liftoff.sh` (libliftoff `c4226a7`). No hardware claim.
- `fake-replay/run-edge-strict.txt`: `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck` as committed (`profile generic`, so `edge=strict`).
- `fake-replay/run-edge-accept.txt`: `fake-replay/nanopc-t6-rk3588-edge-accept.xcheck`, the same file with `profile generic edge=accept` (the rule `topologies/rk3588-nanopc-t6.xcheck` sets, cited there to the 2026-12-13 run of this board). The committed board frame file was not edited.

| Class, per model setting | strict, structural | strict, full | edge=accept, structural | edge=accept, full |
| --- | --- | --- | --- | --- |
| `both-accept` | 27 | 27 | 29 | 29 |
| `both-reject` | 6 | 6 | 6 | 6 |
| `core-only` | 2 | 2 | 0 | 0 |

- **Changed: frames 25 and 26, both settings, `core-only` to `both-accept`.** Under `strict` the model refused the off-screen destination, so libliftoff composed it (frame 25 `placed=1/2`, frame 26 `placed=0/2`) while core's plan was accepted (core drops the invisible layer of frame 25; why its frame 26 request passed the strict model was not looked into here, not checked). Under `edge=accept` libliftoff places both layers of both frames on 69, 75 (`placed=2/2`, 2 tests), as it did on the board on 2026-12-13 and today, and core keeps 57 (frame 25) or 57, 63 (frame 26), as on the board.
- **Unchanged: every other frame.** The 6 `both-reject` are 14, 15, 16, 24, 29 and 34: the host counts libliftoff's partial placement as a rejection (`README.md`, "What is compared") and core rejects 5 or more linear layers on this topology (frame file caveat: no linear pair on the Cluster planes); frame 24 has no plane with ROTATE_90 for a linear buffer; frame 29 is the unknown format. These match the board's plain run in substance (libliftoff partial on 14-16, 34; both compose frame 24), not in class wording, because the board run's classes compare `advise`, which may compose, with libliftoff.
- The fake replay always runs with the composition layer off: `run` rewrites the file without the directive, and the fake model has no composition framebuffer (handoff of the opt-in). So §5.2 has no host counterpart (not measured).
- No calibration file was rerun or changed here; that is the lb-replays item.


## 7. Timings against the 2026-12-14 medians (observed (nanopc-t6, 2026-12-14))

This session has one runner run per frame file, so every figure of this session is one sample per frame (Rust: one median over 100 iterations; libliftoff: one `apply` and one final `TEST_ONLY` time). They are set beside the 2026-12-14 page's medians over 21 runner runs, not merged with them. Conditions as in §1: governor `ondemand`, unpinned, another boot than the 2026-12-14 page.

- **advise and Engine::plan+validate, plain run, frames 0-7** (2026-12-14 session b): 80.8-122.2 µs (`advise`) and 83.4-84.6 µs (engine), at or just above the top of the 2026-12-14 per-run ranges (e.g. frame 1: 14.6 µs median, per-run range 14.6-81.4 µs, observed (nanopc-t6, 2026-12-14)). From frame 8 on the 2-layer frames are back at 14.6-15.2 µs; frame 12 (3 layers) still took 26.8 µs (`advise`) against a 17.2 µs median, and libliftoff's `apply` stayed above the medians up to frame 13 (61.0-202.7 µs against 34.7-77.6 µs). The 2026-12-14 page saw such start-of-run spikes in some of its runs (its §4.3); the CPU frequencies just before the run (`run-plain/before.txt`: policy0 1800 MHz, policy4 408 MHz, policy6 600 MHz) fit a clock that had not ramped yet, but that is **inferred**, not checked.
- **comp run, frames 0-13** (2026-12-14 session b): at the 2026-12-14 medians: frame 0 22.2 µs (median 22.5 µs), the other 2-layer frames 14.3-14.9 µs, 17.2 µs for 3 layers and 20.1 µs for 4 (`advise`).
- **The 22-23 µs `advise` group** of the 2026-12-14 page (frames 0, 20, 21, 24, 26, 28) (slow in 21 of 21 runs there, its §4.4) did not recur as a group (2026-12-14 session b): frame 0 took 22.2 µs in the comp run; frames 24, 26 and 28 took 14.6-15.8 µs in both runs, below the 2026-12-14 per-run ranges; frame 20 took 23.3 µs (plain) and 14.6 µs (comp), frame 21 23.0 µs in both, and frames 17 and 19 of the comp run took 19.8 and 23.0 µs. So in this boot the slower frames are other frames; the cause stays open (the 2026-12-14 page §4.4), **not checked** here.
- **libliftoff `apply`, frames 14-16** (2026-12-14 session b): 6.05 / 6.29 / 10.94 ms (plain) and 2.41 / 6.31 / 14.16 ms (comp), single samples, against 2026-12-14 runner medians of 0.253 / 0.381 / 0.546 ms and an all-runs maximum of 1.297 / 1.967 / 2.926 ms; the 2026-12-13 single samples were 1.68 / 4.63 / 11.02 ms (observed (nanopc-t6, 2026-12-13)). The plain-run figures are outside the 2026-12-14 range although the driver's plain path did not change (§1). The cause is **not checked**; one sample per frame cannot separate it from scheduling and clock noise.
- **libliftoff `apply`, comp run, frames 0-3 and 18-22** (2026-12-14 session b): 161.9-219.9 µs, against 40.2-184.0 µs medians on 2026-12-14; the comp run's frames 4-9 are below the medians (45.5-51.3 µs against 77.9-104.4 µs). Single samples; no reading of them is made.
- No timing here is used for a claim about the composition layer's cost: the comp run's extra framebuffer and layer change libliftoff's work per frame, and one sample per frame is not a median.

The full table is `liftoff-board-nanopc-t6-2026-12-14-b/timings.md` (made by `timings.py`), copied here unchanged:

Times in us. `12-14`: median of the 21 runner-run medians and the range of those medians (advise, engine), or the median over the 21 runner runs (libliftoff), observed (nanopc-t6, 2026-12-14). `plain` / `comp`: this session's single runner run of each frame file, observed (nanopc-t6, 2026-12-14, session -b): advise and engine are medians over 100 iterations; libliftoff apply and test are single samples. `*`: outside the 2026-12-14 per-run range (advise, engine only).

| frame | name | advise 12-14 (range) | advise plain | advise comp | engine 12-14 (range) | engine plain | engine comp | apply 12-14 | apply plain | apply comp | test 12-14 | test plain | test comp |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | `two-planes` | 22.5 (22.2-121.9) | 122.2* | 22.2 | 15.2 (14.9-83.7) | 84.3* | 15.2 | 125.1 | 123.4 | 219.0 | 42.6 | 42.3 | 70.0 |
| 1 | `rotate` | 14.6 (14.6-81.4) | 81.4 | 14.6 | 15.2 (14.9-84.0) | 84.3* | 15.2 | 184.0 | 187.0 | 175.6 | 56.3 | 56.3 | 54.2 |
| 2 | `move-0` | 14.6 (14.3-80.2) | 80.8* | 14.6 | 14.9 (14.9-82.8) | 83.4* | 15.5 | 154.3 | 106.5 | 169.5 | 51.3 | 34.4 | 52.2 |
| 3 | `move-900` | 14.6 (14.3-80.2) | 80.8* | 14.9 | 14.9 (14.9-82.8) | 83.4* | 15.5 | 136.8 | 103.0 | 161.9 | 37.9 | 33.0 | 51.9 |
| 4 | `move-1800` | 14.6 (14.6-80.4) | 80.8* | 14.6 | 14.9 (14.9-82.2) | 83.4* | 15.2 | 104.4 | 100.3 | 48.4 | 33.5 | 32.7 | 9.3 |
| 5 | `move-2700` | 14.6 (14.3-79.9) | 80.8* | 14.6 | 14.9 (14.9-82.2) | 83.7* | 15.2 | 101.5 | 99.7 | 51.3 | 33.2 | 31.8 | 10.8 |
| 6 | `a-over-b` | 14.6 (14.6-80.5) | 81.4* | 14.6 | 15.2 (14.9-55.7) | 84.6* | 15.2 | 82.2 | 97.7 | 48.4 | 25.4 | 32.1 | 9.6 |
| 7 | `b-over-a` | 14.6 (14.6-53.7) | 81.1* | 14.6 | 14.9 (14.9-55.4) | 83.4* | 15.2 | 78.5 | 97.7 | 46.7 | 25.4 | 32.4 | 9.6 |
| 8 | `alpha-plane` | 14.6 (14.3-53.7) | 14.6 | 14.6 | 15.2 (14.9-56.0) | 15.2 | 15.2 | 78.5 | 94.8 | 45.5 | 25.1 | 31.8 | 9.3 |
| 9 | `alpha-pixel` | 14.6 (14.6-54.0) | 14.9 | 14.6 | 15.2 (14.9-55.7) | 15.2 | 15.2 | 77.9 | 96.5 | 46.7 | 24.2 | 31.8 | 9.3 |
| 10 | `combo-1-layer-full` | 11.7 (11.7-42.9) | 11.7 | 11.7 | 12.0 (11.7-43.7) | 12.0 | 12.0 | 34.7 | 61.0 | 35.3 | 8.2 | 28.0 | 8.2 |
| 11 | `combo-2-layers` | 14.6 (14.6-54.0) | 14.9 | 14.3* | 14.9 (14.9-55.1) | 14.9 | 15.2 | 42.0 | 98.0 | 47.5 | 9.3 | 31.8 | 9.6 |
| 12 | `combo-3-layers` | 17.2 (17.2-64.7) | 26.8 | 17.2 | 17.8 (17.8-66.2) | 27.1 | 18.4 | 56.6 | 164.8 | 61.0 | 12.2 | 40.8 | 12.0 |
| 13 | `combo-4-layers` | 20.1 (19.8-74.4) | 20.4 | 20.1 | 20.7 (20.7-76.4) | 21.3 | 21.3 | 77.6 | 202.7 | 85.5 | 12.8 | 45.8 | 12.8 |
| 14 | `combo-5-layers` | 58.8 (58.3-215.4) | 60.2 | 60.1 | 9.3 (9.3-34.7) | 9.6 | 9.6 | 252.9 | 6050.7 | 2412.3 | 12.8 | 45.2 | 6.7 |
| 15 | `combo-6-layers` | 94.8 (94.2-348.5) | 97.3 | 96.5 | 10.5 (10.5-10.5) | 10.8* | 10.8* | 380.6 | 6285.5 | 6314.1 | 12.5 | 12.5 | 6.7 |
| 16 | `combo-7-layers` | 140.0 (139.4-141.7) | 143.8* | 143.5* | 11.7 (11.7-11.7) | 12.0* | 12.2* | 546.3 | 10937.1 | 14157.3 | 12.5 | 12.2 | 6.7 |
| 17 | `combo-1-layer-partial` | 11.7 (11.7-12.0) | 11.7 | 19.8* | 12.0 (11.7-12.2) | 12.0 | 12.0 | 15.7 | 16.0 | 43.5 | 7.9 | 7.6 | 8.8 |
| 18 | `combo-plane-alpha-50` | 14.6 (14.3-14.6) | 14.6 | 14.6 | 14.9 (14.9-15.2) | 15.2 | 15.2 | 40.2 | 38.2 | 219.9 | 9.3 | 9.6 | 60.1 |
| 19 | `combo-argb-opaque` | 14.6 (14.6-14.9) | 14.6 | 23.0* | 15.2 (14.9-15.5) | 15.5 | 15.2 | 42.0 | 40.5 | 184.9 | 9.6 | 9.6 | 54.5 |
| 20 | `combo-blend-premultiplied` | 23.0 (22.7-23.9) | 23.3 | 14.6* | 23.3 (23.0-24.5) | 23.6 | 15.2* | 43.7 | 40.0 | 177.9 | 9.3 | 9.3 | 54.0 |
| 21 | `combo-blend-coverage` | 22.7 (22.7-23.9) | 23.0 | 23.0 | 23.3 (23.0-24.5) | 23.6 | 15.2* | 42.3 | 40.8 | 175.9 | 9.3 | 9.3 | 52.8 |
| 22 | `combo-upscale-2x` | 14.6 (14.3-14.9) | 14.6 | 14.6 | 15.2 (14.9-15.5) | 15.5 | 15.2 | 43.2 | 41.1 | 174.1 | 9.3 | 9.0 | 52.5 |
| 23 | `combo-downscale-2x` | 14.6 (14.6-14.9) | 14.9 | 14.6 | 15.2 (14.9-15.5) | 15.2 | 15.2 | 42.0 | 41.7 | 53.7 | 9.0 | 9.0 | 11.1 |
| 24 | `combo-rotate-90` | 22.3 (21.9-24.5) | 15.8* | 15.8* | 2.0 (2.0-2.0) | 2.3* | 2.3* | 14.0 | 13.4 | 18.4 | 18.4 | 18.4 | 22.2 |
| 25 | `combo-off-screen` | 11.7 (11.7-12.0) | 11.7 | 11.7 | 12.0 (12.0-12.2) | 12.0 | 12.0 | 42.9 | 41.4 | 53.7 | 9.3 | 9.0 | 10.5 |
| 26 | `combo-partly-off-screen` | 22.6 (22.5-23.5) | 14.6* | 14.6* | 14.9 (14.9-15.2) | 14.9 | 15.5* | 42.0 | 40.5 | 51.6 | 9.0 | 9.0 | 9.9 |
| 27 | `combo-nv12` | 14.3 (14.3-14.6) | 14.3 | 14.6 | 14.9 (14.9-15.2) | 14.9 | 15.2 | 43.7 | 40.8 | 53.1 | 9.3 | 9.0 | 9.9 |
| 28 | `combo-nv12-upscale-2x` | 22.7 (22.5-23.6) | 14.6* | 14.6* | 14.9 (14.9-82.2) | 14.9 | 14.9 | 42.6 | 40.2 | 53.7 | 9.3 | 9.0 | 9.9 |
| 29 | `combo-unsupported-format-HWLX` | skipped | - | - | - | - | - | - | - | - | - | - | - |
| 30 | `zpos-distinct-3` | 16.9 (16.9-94.2) | 17.2 | 17.2 | 17.8 (17.5-65.0) | 17.8 | 18.1 | 57.7 | 53.7 | 65.9 | 11.7 | 11.1 | 11.4 |
| 31 | `zpos-inverted-3` | 17.2 (17.2-63.9) | 17.2 | 17.2 | 17.8 (17.8-65.9) | 18.1 | 17.8 | 57.5 | 52.2 | 63.6 | 11.1 | 10.5 | 10.8 |
| 32 | `zpos-sparse-3` | 17.2 (17.2-63.6) | 17.2 | 17.2 | 17.8 (17.8-65.9) | 18.1 | 17.8 | 56.6 | 52.2 | 67.4 | 10.8 | 10.2 | 11.1 |
| 33 | `zpos-bg-on-top-2` | 14.3 (14.3-53.1) | 14.3 | 14.3 | 14.9 (14.6-54.5) | 14.9 | 14.9 | 43.5 | 40.8 | 53.4 | 9.3 | 9.3 | 9.9 |
| 34 | `combo-8-layers-beyond-planes` | 153.4 (152.8-566.4) | 159.0 | 158.4 | 5.8 (5.8-21.6) | 6.4 | 6.4 | 96.2 | 141.2 | 237.7 | 13.1 | 12.5 | 6.1 |

## 8. Verdict changes and why (2026-12-14)

| What | Frames | Change | Why |
| --- | --- | --- | --- |
| Per-plane scaling (L-c) | 22, 23, 28 (the scaled frames) | none (plain = 2026-12-13 on every field) | All scaling is 2x on Esmart planes, inside both the old shared 4x and the new per-plane 8x limit (§5.1, observed (nanopc-t6, 2026-12-14); limits read from source) |
| Composition layer (L-a), board | 14, 15, 16, 34 | libliftoff `placed=4/n` to `placed=0/n`, class `liftoff-more-planes` to `advise-more-planes` | libliftoff puts the composition layer only on a primary plane, and the only primary, Cluster 33, cannot take the linear XR24 composition buffer by its `IN_FORMATS`; with a composition layer set, a partial allocation without it is refused, so everything is composed (§5.2, read from source and inferred) |
| Composition layer (L-a), board | all other frames | none, `comp=-` | Not needed (every layer placed), or frame 24 / 29 as before (§5.2) |
| Edge rule (L-b), host replay | 25, 26 | `core-only` to `both-accept` in both model settings | `edge=accept` lets the fake model take the off-screen and partly off-screen destinations as the VOP2 kernel does (§6, host) |
| Edge rule (L-b), host replay | all other frames | none | No other frame has a destination outside the output (§6, host) |

Against the prediction page ([`liftoff-board-expect-rk3588-source.md`](liftoff-board-expect-rk3588-source.md)) and the 2026-12-13 page's triage: nothing in the plain run changes any row. The comp run adds one new observation (frames 14-16, 34: libliftoff with a linear composition buffer places nothing on this board), which no earlier row covered; its verdict here is **harness/model gap** for the comparison (the harness's composition buffer is linear only) and **open** for what libliftoff would do with an AFBC one (not measured).

## 9. Limits of this run (2026-12-14)

- One run of each frame file, on one boot of one board, another boot than the 2026-12-13 and 2026-12-14 sessions. Verdicts are observations of this kernel only; times are single samples per frame (§7).
- Every buffer, the composition buffer included, is linear (dumb). Nothing here is about AFBC, Cluster scaling or Cluster rotation.
- The composition-layer explanation in §5.2 rests on source reading and on the 2026-12-14 page's inference about `plane_check_layer_fb`; no `driver_real --verbose` run of the comp file was made in this session (not checked).
- The 4-plane ceiling (prediction B2 / R1) stays open: no planner sent a 5-plane request in either run.
- No picture was checked: a `TEST_ONLY` accept is not a picture, and nothing was committed.
- The fake replay is a host run of the fake model; its classes say nothing about hardware.

## 10. Method (2026-12-14)

The ssh destination is written `<board>`; it was taken from the lease environment and not written to any file.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh                         # -> liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml    # -> liftoff-crosscheck
# BIN: driver_real (= liftoff-real-driver), liftoff-crosscheck
R=docs/liftoff-board-nanopc-t6-2026-12-14-b
BOARD_SSH=<board> BIN=BIN bash $R/session.sh state $R/conditions-before.txt
BOARD_SSH=<board> BIN=BIN bash $R/session.sh plain     # scripts/liftoff-board-run.sh, unchanged frame file
BOARD_SSH=<board> BIN=BIN bash $R/session.sh comp      # the same with $R/nanopc-t6-rk3588-comp.xcheck
BOARD_SSH=<board> BIN=BIN bash $R/session.sh state $R/conditions-after.txt
# runner options in both runs: --device /dev/dri/card0 --iterations 100 (no --display-unit)
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-13 --new-label 2026-12-14-b-plain \
    docs/liftoff-board-nanopc-t6-2026-12-13/result.txt $R/run-plain/result.txt > $R/compare-12-13-plain.md
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-13 --new-label 2026-12-14-b-comp \
    docs/liftoff-board-nanopc-t6-2026-12-13/result.txt $R/run-comp/result.txt > $R/compare-12-13-comp.md
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-14-b-plain --new-label 2026-12-14-b-comp \
    $R/run-plain/result.txt $R/run-comp/result.txt > $R/compare-plain-comp.md
python3 -I $R/timings.py docs > $R/timings.md
# host fake replay (x86_64), from tools/liftoff-crosscheck/
bash build-liftoff.sh                                                           # -> liftoff-xcheck-driver
cargo build --release
target/release/liftoff-crosscheck run frames/board/nanopc-t6-rk3588.xcheck --driver <driver>
target/release/liftoff-crosscheck run ../../$R/fake-replay/nanopc-t6-rk3588-edge-accept.xcheck --driver <driver>
# host paths -> <host build>, <home>; every file through scripts/redact-board-log.sh
scripts/check-no-board-secrets.sh -- docs/liftoff-board-nanopc-t6-2026-12-14-b.md $R/* $R/*/*
scripts/liftoff-report-lint.sh docs/liftoff-board-nanopc-t6-2026-12-14-b.md
```

## 11. Leads for the planner (not done here, 2026-12-14)

- **Composition buffer format.** To compare libliftoff with a composition layer on RK3588 at all, `driver_real` would need a composition buffer the primary Cluster plane advertises (an AFBC XR24 or AB24 buffer), which dumb buffers cannot give (2026-12-13 page lead L-d). An alternative is an opt-in that marks an Esmart plane as primary for libliftoff, which would not match the kernel's plane types and is not proposed.
- **A `--verbose` run of the comp file** (frames 14 and 34 only) would print libliftoff's `cannot put composition layer on non-primary plane` and `Cannot skip composition` lines and confirm §5.2 directly.
- **The plain-run `apply` times of frames 14-16** (6-11 ms, single samples) are outside the 2026-12-14 range; repeated runs as on the 2026-12-14 page would tell whether this boot is slower or the samples were noise.
- **The committed board frame files keep `profile generic`** (edge strict); the board runs ignore the field, so adding `edge=accept` to `frames/board/nanopc-t6-rk3588.xcheck` would only change host replays. That decision belongs to the lb-replays item.
