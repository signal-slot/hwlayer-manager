# libliftoff cross-check on a real kernel, rerun: Raspberry Pi 5 (BCM2712 / HVS6), 2026-12-03

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Dated addendum to [`liftoff-board-rpi5-2026-11-29.md`](liftoff-board-rpi5-2026-11-29.md), which is not changed.
That run needed a hand-repeat of the session runner's steps because of harness defect H1
(the Rust join refused the C driver's `liftoff verdict=skipped:<reason>` line, so `scripts/liftoff-board-run.sh` printed `run: FAILED`).
After the H1 fix (the `h1-join` item, `tools/liftoff-crosscheck/src/real.rs`), the runner was run once more,
unchanged, on the same board, with the same frame file and the same options.
This time **the script itself printed `restore: ok` and `run: ok`** (§2).
Only `TEST_ONLY` commits were sent; nothing was committed to the display.
The result describes one device, kernel and boot. **No hardware milestone is claimed.**

Raw files are in `liftoff-board-rpi5-rerun-2026-12-03/`, as the runner fetched them:
`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`,
plus `script-stdout.txt` (everything the runner printed on stdout) and `script-stderr.txt` (empty).
Every file was passed through `scripts/redact-board-log.sh`; it changed nothing.
`scripts/check-no-board-secrets.sh` on the directory reports `clean`.

## 1. Versions and setup (2026-12-03)

| Item | Value |
| --- | --- |
| Board | Raspberry Pi 5 Model B Rev 1.1 (BCM2712, HVS6), Raspberry Pi OS Lite arm64 (Debian 13 trixie) |
| Kernel | `6.18.50+rpt-rpi-2712` (package `linux-image-rpi-2712 1:6.18.50-1+rpt1`), the same as on 2026-11-29 |
| DRM driver | `vc4` 0.0.0, `/dev/dri/card1` (`driver.err`) |
| Firmware | `vcgencmd version`: 2025/06/13, version `5855b10b` (release, embedded); package `raspi-firmware 1:1.20260915-1`, the same as on 2026-11-29 |
| libdrm in the driver | `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver. The board's own `libdrm2 2.4.134-3~bpo13+1+rpt1` is installed but not used. |
| libliftoff | pin `c4226a7` (v0.5.0, commit `c4226a79b7a5`), `docs/libliftoff-tests-source.md` |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, Ubuntu clang 18.1.3 + ld.lld 18.1.3 (2026-11-29: clang 23.1.6), Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`; static aarch64 |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static |
| Repository commit | `447a7918e30a` (integration tip with the H1 fix; the run was built from it) |
| Frame file | `tools/liftoff-crosscheck/frames/board/rpi5-bcm2712.xcheck`, 35 frames, as on 2026-11-29 |
| Runner options | `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card1`, `--iterations 100`, no `--display-unit` (as on 2026-11-29) |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` (`driver.err`), as on 2026-11-29 |
| `real` header | `options: profile=Generic scaling=none`; `device-outputs: 94`; `device-planes: 83,107-250 (14 overlays),657` (16, `MAX_PLANES`), as on 2026-11-29 |

Origin labels: frame shapes are **synthetic shape** (frames/board/README.md); the topology lines of the frame file are **observed 2026-11-28** and are not used by `real`, except `scaling=` and `profile`;
assignments, verdicts, refusals and times in `result.txt` are **observed (rpi5, 2026-12-03)**; the display state before and after is **observed (rpi5, 2026-12-03)**, read only.

## 2. Session and the runner's verdict lines (2026-12-03)

**Display as found** (2026-12-03, before the run, observed (rpi5, 2026-12-03), read only):
- No compositor or display manager unit is active; the default target is `multi-user.target`.
- `getty@tty1.service` is active. Nothing holds `/dev/dri/card1` (`fuser` lists no process).
- debugfs `state`: plane 83 on CRTC 94 shows an fb "allocated by [fbcon]".
- Mode: `card1-HDMI-A-1 1920x1080`, connector `connected`.
- KVM screenshot (HDMI capture): the tty1 login prompt at 1920x1080. Not committed (it shows the board's address).

So, as on 2026-11-29, no `--display-unit` was given and nothing was stopped.

**The runner's own output** (`script-stdout.txt`, verbatim; exit status 0; stderr empty):

```
SESSION start=2026-12-03 21:43Z (host UTC) kernel=6.18.50+rpt-rpi-2712 device=/dev/dri/card1 iterations=100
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

The verdict lines, as printed by `scripts/liftoff-board-run.sh`:

```
restore: ok
run: ok
```

The driver printed frame 29 as `frame 29 combo-unsupported-format-HWLX liftoff verdict=skipped:unsupported-format placed=0/2 ...` (`liftoff.out` line 30),
the line that made the 2026-11-29 script run fail. The join took it unchanged; `result.txt` has `liftoff=skipped:unsupported-format class=not-compared(liftoff-skipped)` for it.
H1 is fixed as far as this run shows; no hand-repeat and no `liftoff.join.out` were needed.

**Post-run state** (2026-12-03 21:43Z, observed (rpi5, 2026-12-03), read only):
- `systemctl is-active getty@tty1.service`: `active`. No other display unit existed before or after.
- `/tmp` on the board holds no `liftoff-board.*` directory.
- Mode `card1-HDMI-A-1 1920x1080`. CRTC 94 `enable=1 active=1`.
- Plane 83 still shows the fbcon fb (RG16); plane 657 has `crtc=(null) fb=0`.
- The kernel log has no new lines since boot-time network messages (none from the run).
- KVM screenshot: the same tty1 login prompt at 1920x1080, same text as before the run.

The display is restored as found; it was never changed. Nothing was installed on the board; the only files put there were the runner's own, under its `/tmp` work directory, which it removed.

## 3. Comparison with the 2026-11-29 table

Each frame line of `result.txt` was compared field by field with
`liftoff-board-rpi5-2026-11-29/result.txt` (verdicts, `placed`, plane assignments, composed layers, blockers, refusals, `*_stable`, `plan`, `skipped`, class).

**No frame differs in verdict or assignment.** All 35 frames have the same values for every one of these fields as on 2026-11-29.
The class counts are the same: `same-split` 30, `liftoff-more-planes` 4 (frames 22, 23, 25, 28), `not-compared(liftoff-skipped)` 1 (frame 29).
So the triage of 2026-11-29 (§5 of that report: frames 22, 23, 28 scaling input `scaling=none`; 25 off-screen layer accounting; 24 partial agreement on rotate-90; 29 harness frame; plane order policy) applies unchanged, and there is no new disagreement to triage.
The header lines differ only in `date` and the `timing` date.

**Timings** (observed (rpi5, 2026-12-03) against observed (rpi5, 2026-11-29); single runs, no statistics across runs):
- `advise` medians: 12.2-29.7 µs for 1-7 layers, 57.8 µs for 14 layers (2026-12-03); on 2026-11-29 11.8-29.1 µs and 57.8 µs.
- `Engine::plan+validate` medians: 12.5-31.6 µs for 1-7 layers, 60.7 µs for 14 layers (2026-12-03); on 2026-11-29 12.2-30.9 µs and 61.7 µs.
- Static refusals with no `TEST_ONLY` (frames 22, 23, 24, 28): 3.4-4.1 µs (2026-12-03); on 2026-11-29 3.4-3.9 µs.
- Frames 0-7: `advise` medians were 15.0-15.6 µs on 2026-12-03 against 23.7-24.2 µs on 2026-11-29; the engine's 15.5-16.2 µs against 24.7-25.4 µs. For frames 8 onward the medians are at most 7 % above those of 2026-11-29. The cause was not investigated (first frames of a run, CPU clock or cache state are candidates, **not checked**).
- libliftoff, one run per frame (the driver's own figure): apply 31.2 µs-0.61 ms for 1-3 layers, 8.7 ms for 4, 107.6 ms for 5, 1.39 s for 6, 19.43 s for 7, 4.10 s for 14 layers (2026-12-03); on 2026-11-29 the same frames took 30 µs-0.56 ms, 8.3 ms, 91.4 ms, 1.35 s, 18.87 s and 4.00 s. Its last `TEST_ONLY` alone: 18.4-45.4 µs (2026-12-03).
- A median over repeated libliftoff runs is not measured.

## 4. Limits (2026-12-03)

- One run on one boot, the same kernel and firmware as 2026-11-29. Agreement with 2026-11-29 shows the result repeats on this kernel; it does not extend to other kernels or boards.
- The limits listed in §6 of the 2026-11-29 report still hold (`scaling=none` input, overlays 261 and 272 not offered by `real` because of `MAX_PLANES`, synthetic frame shapes).
- The driver was built with a different clang (18.1.3 instead of 23.1.6); the libliftoff and libdrm sources are the same pins.

## 5. Per-frame tables (observed 2026-12-03)

Made with `python3 -I scripts/liftoff-real-table.py --board rpi5 docs/liftoff-board-rpi5-rerun-2026-12-03/result.txt`, unchanged except that its first heading (`## result.txt`) is left out.


### Versions and run

| key | value |
|---|---|
| format | liftoff-crosscheck real 1 |
| date | 2026-12-03 |
| kernel | Linux 6.18.50+rpt-rpi-2712 aarch64 |
| driver | vc4 |
| device | /dev/dri/card1 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck |
| origin | observed 2026-11-28 docs/platform-capabilities.md at commit eab4162; constraints read from hvs-backend-design.md |
| options | profile=Generic scaling=none |
| compose-target | XR24 linear opaque, the size of the output |
| device-outputs | 94 |
| device-planes | 83,107,118,129,140,151,162,173,184,195,206,217,228,239,250,657 |
| iterations | 100 |
| board label | rpi5 |

Timing: observed 2026-12-03; wall time (std::time::Instant) around one call with its TEST_ONLY checks, median and p99 over 100 iterations, release build; liftoff_apply_ns and liftoff_test_ns are the C driver's own figures

Claim: one device, kernel and boot; TEST_ONLY only, nothing committed; no hardware milestone is claimed

Note: buffer 14 not made: unknown fourcc

### Frame 0 `two-planes`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.6 us observed (rpi5, 2026-12-03) | 20.3 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 16.2 us observed (rpi5, 2026-12-03) | 16.9 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 32.7 us observed (rpi5, 2026-12-03) (single sample) | apply 138.9 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 1 `rotate`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.5 us observed (rpi5, 2026-12-03) | 15.8 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 16.0 us observed (rpi5, 2026-12-03) | 18.7 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 31.9 us observed (rpi5, 2026-12-03) (single sample) | apply 126.4 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 2 `move-0`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.5 us observed (rpi5, 2026-12-03) | 15.7 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 16.1 us observed (rpi5, 2026-12-03) | 16.9 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 30.9 us observed (rpi5, 2026-12-03) (single sample) | apply 100.0 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 3 `move-900`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.5 us observed (rpi5, 2026-12-03) | 15.7 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 16.1 us observed (rpi5, 2026-12-03) | 16.2 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 30.5 us observed (rpi5, 2026-12-03) (single sample) | apply 94.6 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 4 `move-1800`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.5 us observed (rpi5, 2026-12-03) | 16.2 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 16.0 us observed (rpi5, 2026-12-03) | 16.2 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 30.3 us observed (rpi5, 2026-12-03) (single sample) | apply 90.3 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 5 `move-2700`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.6 us observed (rpi5, 2026-12-03) | 17.6 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 16.1 us observed (rpi5, 2026-12-03) | 16.3 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 30.0 us observed (rpi5, 2026-12-03) (single sample) | apply 90.1 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 6 `a-over-b`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:107 1:83 | - | - | 15.1 us observed (rpi5, 2026-12-03) | 15.6 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:107 1:83 | - | - | 15.7 us observed (rpi5, 2026-12-03) | 16.6 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:657 1:83 | - | - | test 29.6 us observed (rpi5, 2026-12-03) (single sample) | apply 87.6 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 7 `b-over-a`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.0 us observed (rpi5, 2026-12-03) | 15.4 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 15.5 us observed (rpi5, 2026-12-03) | 16.6 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 29.2 us observed (rpi5, 2026-12-03) (single sample) | apply 87.1 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 8 `alpha-plane`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:107 1:83 | - | - | 15.0 us observed (rpi5, 2026-12-03) | 15.2 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:107 1:83 | - | - | 15.5 us observed (rpi5, 2026-12-03) | 15.6 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:657 1:83 | - | - | test 29.5 us observed (rpi5, 2026-12-03) (single sample) | apply 91.2 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 9 `alpha-pixel`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:107 1:83 | - | - | 15.1 us observed (rpi5, 2026-12-03) | 16.7 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:107 1:83 | - | - | 15.6 us observed (rpi5, 2026-12-03) | 15.9 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:657 1:83 | - | - | test 29.4 us observed (rpi5, 2026-12-03) (single sample) | apply 86.9 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 10 `combo-1-layer-full`

layers=1 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:83 | - | - | 12.2 us observed (rpi5, 2026-12-03) | 13.3 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 | - | - | 12.6 us observed (rpi5, 2026-12-03) | 12.7 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 1/1 | 0:83 | - | - | test 27.6 us observed (rpi5, 2026-12-03) (single sample) | apply 35.5 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 11 `combo-2-layers`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.5 us observed (rpi5, 2026-12-03) | 15.9 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 16.1 us observed (rpi5, 2026-12-03) | 17.3 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 30.1 us observed (rpi5, 2026-12-03) (single sample) | apply 92.7 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 12 `combo-3-layers`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:83 1:107 2:118 | - | - | 19.0 us observed (rpi5, 2026-12-03) | 20.7 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 2:118 | - | - | 19.9 us observed (rpi5, 2026-12-03) | 20.9 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 3/3 | 0:83 1:272 2:657 | - | - | test 35.4 us observed (rpi5, 2026-12-03) (single sample) | apply 605.1 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 13 `combo-4-layers`

layers=4 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 4/4 | 0:83 1:107 2:118 3:129 | - | - | 21.8 us observed (rpi5, 2026-12-03) | 22.9 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 2:118 3:129 | - | - | 22.9 us observed (rpi5, 2026-12-03) | 23.6 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 4/4 | 0:83 1:261 2:272 3:657 | - | - | test 38.6 us observed (rpi5, 2026-12-03) (single sample) | apply 8.672 ms observed (rpi5, 2026-12-03) (single sample) |

### Frame 14 `combo-5-layers`

layers=5 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 5/5 | 0:83 1:107 2:118 3:129 4:140 | - | - | 24.3 us observed (rpi5, 2026-12-03) | 25.7 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 2:118 3:129 4:140 | - | - | 25.7 us observed (rpi5, 2026-12-03) | 26.3 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 5/5 | 0:83 1:250 2:261 3:272 4:657 | - | - | test 27.6 us observed (rpi5, 2026-12-03) (single sample) | apply 107.631 ms observed (rpi5, 2026-12-03) (single sample) |

### Frame 15 `combo-6-layers`

layers=6 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 6/6 | 0:83 1:107 2:118 3:129 4:140 5:151 | - | - | 27.0 us observed (rpi5, 2026-12-03) | 28.9 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 2:118 3:129 4:140 5:151 | - | - | 28.5 us observed (rpi5, 2026-12-03) | 29.3 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 6/6 | 0:83 1:239 2:250 3:261 4:272 5:657 | - | - | test 30.0 us observed (rpi5, 2026-12-03) (single sample) | apply 1391.687 ms observed (rpi5, 2026-12-03) (single sample) |

### Frame 16 `combo-7-layers`

layers=7 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 7/7 | 0:83 1:107 2:118 3:129 4:140 5:151 6:162 | - | - | 29.7 us observed (rpi5, 2026-12-03) | 31.8 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 2:118 3:129 4:140 5:151 6:162 | - | - | 31.6 us observed (rpi5, 2026-12-03) | 32.3 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 7/7 | 0:83 1:228 2:239 3:250 4:261 5:272 6:657 | - | - | test 32.0 us observed (rpi5, 2026-12-03) (single sample) | apply 19431.191 ms observed (rpi5, 2026-12-03) (single sample) |

### Frame 17 `combo-1-layer-partial`

layers=1 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:83 | - | - | 12.2 us observed (rpi5, 2026-12-03) | 13.1 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 | - | - | 12.5 us observed (rpi5, 2026-12-03) | 13.1 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 1/1 | 0:83 | - | - | test 19.5 us observed (rpi5, 2026-12-03) (single sample) | apply 31.2 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 18 `combo-plane-alpha-50`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.6 us observed (rpi5, 2026-12-03) | 16.4 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 16.1 us observed (rpi5, 2026-12-03) | 16.8 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 21.0 us observed (rpi5, 2026-12-03) (single sample) | apply 74.9 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 19 `combo-argb-opaque`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.7 us observed (rpi5, 2026-12-03) | 16.1 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 16.1 us observed (rpi5, 2026-12-03) | 16.4 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 20.8 us observed (rpi5, 2026-12-03) (single sample) | apply 62.5 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 20 `combo-blend-premultiplied`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.5 us observed (rpi5, 2026-12-03) | 16.0 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 16.0 us observed (rpi5, 2026-12-03) | 16.1 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 20.4 us observed (rpi5, 2026-12-03) (single sample) | apply 63.1 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 21 `combo-blend-coverage`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.4 us observed (rpi5, 2026-12-03) | 16.0 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 15.9 us observed (rpi5, 2026-12-03) | 16.1 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 20.3 us observed (rpi5, 2026-12-03) (single sample) | apply 61.8 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 22 `combo-upscale-2x`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:83 1:- | 1 | - | 16.5 us observed (rpi5, 2026-12-03) | 17.4 us observed (rpi5, 2026-12-03) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:SCALING} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:SCALING} | - | none | - | - | 3.5 us observed (rpi5, 2026-12-03) | 4.4 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 20.8 us observed (rpi5, 2026-12-03) (single sample) | apply 65.4 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 23 `combo-downscale-2x`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:83 1:- | 1 | - | 16.8 us observed (rpi5, 2026-12-03) | 17.1 us observed (rpi5, 2026-12-03) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:SCALING} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:SCALING} | - | none | - | - | 3.5 us observed (rpi5, 2026-12-03) | 3.5 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 20.6 us observed (rpi5, 2026-12-03) (single sample) | apply 64.3 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 24 `combo-rotate-90`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:83 1:- | 1 | - | 16.6 us observed (rpi5, 2026-12-03) | 17.6 us observed (rpi5, 2026-12-03) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:TRANSFORM} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:TRANSFORM} | - | none | - | - | 3.4 us observed (rpi5, 2026-12-03) | 3.5 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 1/2 | 0:83 1:- | 1 | - | test 18.4 us observed (rpi5, 2026-12-03) (single sample) | apply 39.7 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 25 `combo-off-screen`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:83 | - | - | 12.2 us observed (rpi5, 2026-12-03) | 12.7 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 | - | - | 12.6 us observed (rpi5, 2026-12-03) | 12.8 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 19.8 us observed (rpi5, 2026-12-03) (single sample) | apply 59.7 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 26 `combo-partly-off-screen`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 15.5 us observed (rpi5, 2026-12-03) | 16.4 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 16.0 us observed (rpi5, 2026-12-03) | 16.2 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 20.0 us observed (rpi5, 2026-12-03) (single sample) | apply 59.1 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 27 `combo-nv12`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:83 1:107 | - | - | 16.8 us observed (rpi5, 2026-12-03) | 18.7 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 | - | - | 17.6 us observed (rpi5, 2026-12-03) | 17.9 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 21.1 us observed (rpi5, 2026-12-03) (single sample) | apply 63.2 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 28 `combo-nv12-upscale-2x`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:83 1:- | 1 | - | 17.2 us observed (rpi5, 2026-12-03) | 18.8 us observed (rpi5, 2026-12-03) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:SCALING} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:SCALING} | - | none | - | - | 4.1 us observed (rpi5, 2026-12-03) | 4.2 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:83 1:657 | - | - | test 20.9 us observed (rpi5, 2026-12-03) (single sample) | apply 62.8 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 29 `combo-unsupported-format-HWLX`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)` skipped=`buffer-14-not-made`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| libliftoff | skipped:unsupported-format | - | - | - | - | not measured | not measured |

### Frame 30 `zpos-distinct-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:83 1:107 2:118 | - | - | 18.8 us observed (rpi5, 2026-12-03) | 19.9 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 2:118 | - | - | 19.6 us observed (rpi5, 2026-12-03) | 20.7 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 3/3 | 0:83 1:272 2:657 | - | - | test 23.2 us observed (rpi5, 2026-12-03) (single sample) | apply 392.3 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 31 `zpos-inverted-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:118 1:107 2:83 | - | - | 18.7 us observed (rpi5, 2026-12-03) | 19.1 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:118 1:107 2:83 | - | - | 19.5 us observed (rpi5, 2026-12-03) | 19.9 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 3/3 | 0:657 1:272 2:83 | - | - | test 22.8 us observed (rpi5, 2026-12-03) (single sample) | apply 397.2 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 32 `zpos-sparse-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:83 1:107 2:118 | - | - | 18.7 us observed (rpi5, 2026-12-03) | 18.9 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 2:118 | - | - | 19.5 us observed (rpi5, 2026-12-03) | 20.0 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 3/3 | 0:83 1:272 2:657 | - | - | test 22.6 us observed (rpi5, 2026-12-03) (single sample) | apply 388.2 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 33 `zpos-bg-on-top-2`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:107 1:83 | - | - | 15.2 us observed (rpi5, 2026-12-03) | 15.9 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:107 1:83 | - | - | 15.9 us observed (rpi5, 2026-12-03) | 16.1 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 2/2 | 0:657 1:83 | - | - | test 20.1 us observed (rpi5, 2026-12-03) (single sample) | apply 68.6 us observed (rpi5, 2026-12-03) (single sample) |

### Frame 34 `combo-14-layers-beyond-planes`

layers=14 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 14/14 | 0:83 1:107 2:118 3:129 4:140 5:151 6:162 7:173 8:184 9:195 10:206 11:217 12:228 13:239 | - | - | 57.8 us observed (rpi5, 2026-12-03) | 75.4 us observed (rpi5, 2026-12-03) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:83 1:107 2:118 3:129 4:140 5:151 6:162 7:173 8:184 9:195 10:206 11:217 12:228 13:239 | - | - | 60.7 us observed (rpi5, 2026-12-03) | 67.9 us observed (rpi5, 2026-12-03) |
| libliftoff | accept | 14/14 | 0:83 1:151 2:162 3:173 4:184 5:195 6:206 7:217 8:228 9:239 10:250 11:261 12:272 13:657 | - | - | test 45.4 us observed (rpi5, 2026-12-03) (single sample) | apply 4102.489 ms observed (rpi5, 2026-12-03) (single sample) |

### Summary

| class | frames |
|---|---|
| liftoff-more-planes | 4 |
| not-compared(liftoff-skipped) | 1 |
| same-split | 30 |
| total | 35 |

