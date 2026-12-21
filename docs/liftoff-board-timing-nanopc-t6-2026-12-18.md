# libliftoff board timing: NanoPC-T6 (RK3588), repeated 35-frame runs with `apply` medians, governor as found and pinned, frames 14-16, 2026-12-18

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Board `nanopc-t6` (FriendlyElec NanoPC-T6, RK3588 / VOP2), Armbian kernel `6.18.55-current-rockchip64`, DRM device `/dev/dri/card0` (driver `rockchip` 1.0.0). All runs are TEST_ONLY, as in the earlier liftoff board pages (`docs/liftoff-board-nanopc-t6-2026-12-14.md`): libliftoff's trial commits and driver_real's final commit carry `DRM_MODE_ATOMIC_TEST_ONLY`, nothing was shown on the display. The procedure is `docs/liftoff-board-timing-method.md`. No cross-board speed claim and no advantage claim is made, and no libliftoff-vs-Rust ratio is given: the libliftoff `apply` times and the Rust medians are different quantities set side by side.

Raw files: `liftoff-board-timing-nanopc-t6-2026-12-18/`. Tag used: **observed (nanopc-t6, 2026-12-18)** = seen on the board in this session (board UTC 21:03Z to 21:25Z). Inferences are tagged *inferred*.

## 1. Session, build and runs (observed (nanopc-t6, 2026-12-18))

- **Build**: both binaries from repository commit `9be72636cb5d` (the `main` tip this item started from). `driver_real`: `tools/liftoff-crosscheck/build-liftoff-aarch64.sh` (static aarch64, libliftoff `c4226a7`, libdrm 2.4.123, clang 18.1.3). `liftoff-crosscheck`: `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml` (static aarch64 musl).
- **Boot**: one boot for every run, boot id sha256 prefix `eb15071d9da4` (the same boot as `docs/liftoff-board-nanopc-t6-2026-12-15-leads.md`), uptime 3 days 19:24 to 19:30 over the runs (`*/before.txt`).
- **Frame file**: `nanopc-t6-rk3588-apply-repeat-50.xcheck` = `scripts/liftoff-frame-variant.sh --apply-repeat 50` of `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck` (two added lines: the variant comment and `liftoff-apply-repeat 50`). 35 frames, N = 50 libliftoff `apply` repeats per frame, Rust `--iterations 100`, no `--timeout-ns` (driver default).
- **Runner**: `scripts/liftoff-board-run.sh --device /dev/dri/card0 --iterations 100`, no `--display-unit`: no compositor ran and no process held `/dev/dri/*` (`state-before.txt`), so nothing was stopped.
- **Runs**: block A 6 runs (governor ondemand as found, 21:18-21:20Z), block B 6 runs (governor pinned to performance, 21:21-21:23Z), block C 3 runs (ondemand again, after the restore, 21:23-21:24Z). Every one of the 15 runs ended `restore: ok`, `run: ok`, runner exit 0.
- **Verdicts**: all 15 runs gave identical driver_real verdicts, placements and composed sets, identical to `docs/liftoff-board-nanopc-t6-2026-12-15-leads/run-plain-1/liftoff.out`, and the same class counts: `advise-more-planes=1 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=28`. Frame 29 (`combo-unsupported-format-HWLX`) is `skipped:unsupported-format` and has no time. Every frame has `apply_n=50`: no repeat failed.
- Beside each runner run: a background sampler of `scaling_cur_freq` (all three policies) and `/proc/uptime` on the board, about one sample per 12 ms (`*/freq.log`, windows in `*/sampler.txt`), and right after it a `--verbose` plain run of frames 14-16 (`*/verbose-f14-f16/`).

## 2. CPU governor: before, pinned, after (observed (nanopc-t6, 2026-12-18))

Governor lines from `scripts/cpu-governor-pin.sh record` and `scripts/cpu-clock-context.sh` (raw: `context-*.txt`, `pin-start.txt`, `pin.txt`). These lines are run context, not metrics.

- **Before (as found)**, 21:03Z (`context-before.txt`): governor `ondemand` on policy0 (cpus 0-3, 408000-1800000 kHz), policy4 (cpus 4-5, 408000-2400000 kHz) and policy6 (cpus 6-7, 408000-2400000 kHz); `performance` is offered on all three and `scaling_governor` is root-writable. No daemon changed the governor during the session.
- **Pinned** for block B, 21:21:04Z, with `cpu-governor-pin.sh run --governor performance --state $W/gov.state -- <wait for a release file, at most 3600 s>` in the background, so the restore runs from the script's own trap:
  ```
  PIN ok policy0=performance
  PIN ok policy4=performance
  PIN ok policy6=performance
  ```
  Read back during block B (`context-B-pinned.txt`, `context-B-end.txt`): `performance` on all three, cur 1800000 / 2400000 / 2400000 kHz; the sampler saw only the maximum on all three policies throughout block B.
- **After (restored)**, 21:23Z, when the release file was set (`pin.txt`):
  ```
  RESTORE ok
  ```
  State file: `policy0|ondemand|408000|1800000`, `policy4|ondemand|408000|2400000`, `policy6|ondemand|408000|2400000`. `record` after (`context-after.txt`) and at the end (`context-end.txt`, 21:24Z): `ondemand` on all three policies, the same min and max as found. The governor is restored as found.
- SoC temperature (single samples, `thermal.package-thermal`): 51.8 °C before, 52.7 °C during and after block B, 51.8 °C at the end.

## 3. Per-frame libliftoff `apply` and Rust medians by block (observed (nanopc-t6, 2026-12-18))

Per frame: the median over runs of the per-run `apply` median (N = 50 repeats each), the range of those run medians, the median over runs of the per-run p10 and p90, and beside them the median over runs of the Rust `advise` and `Engine::plan+validate` medians (100 iterations each). Made by `block_table.py` in the raw directory (`block-tables.md`); per-run tables from `python3 -I scripts/liftoff-apply-timing.py --board nanopc-t6 --date 2026-12-18 <block run dirs>` are `apply-timing-A.md`, `apply-timing-B.md`, `apply-timing-C.md`. The `apply` times are wall times of `liftoff_output_apply` of the repeats only (a new liftoff device each, so each repeat runs the full search, `PROTOCOL-real.md` "Apply-repeat opt-in"); the Rust medians run without the kernel. Different quantities, not compared.

### 3.1 Block A: governor ondemand as found, 6 runs, observed (nanopc-t6, 2026-12-18)

libliftoff `apply`: N = 50 repeats per frame and run; Rust: 100 iterations per frame and run.

| frame | name | apply median of run medians (ms) | range of run medians (ms) | median p10 - p90 (ms) | Rust advise median (us) | Rust plan+validate median (us) | runs |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | two-planes | 0.073 | 0.072 - 0.108 | 0.072 - 0.086 | 22.7 | 15.5 | 6 |
| 1 | rotate | 0.072 | 0.054 - 0.072 | 0.071 - 0.074 | 14.6 | 15.5 | 6 |
| 2 | move-0 | 0.072 | 0.054 - 0.072 | 0.072 - 0.074 | 14.6 | 15.2 | 6 |
| 3 | move-900 | 0.037 | 0.020 - 0.073 | 0.037 - 0.064 | 14.6 | 15.2 | 6 |
| 4 | move-1800 | 0.020 | 0.020 - 0.055 | 0.020 - 0.020 | 14.6 | 15.2 | 6 |
| 5 | move-2700 | 0.020 | 0.020 - 0.056 | 0.020 - 0.020 | 14.6 | 15.2 | 6 |
| 6 | a-over-b | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.5 | 6 |
| 7 | b-over-a | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 6 |
| 8 | alpha-plane | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.5 | 6 |
| 9 | alpha-pixel | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.9 | 15.5 | 6 |
| 10 | combo-1-layer-full | 0.010 | 0.010 - 0.055 | 0.010 - 0.010 | 11.7 | 12.0 | 6 |
| 11 | combo-2-layers | 0.020 | 0.020 - 0.108 | 0.020 - 0.020 | 14.7 | 15.2 | 6 |
| 12 | combo-3-layers | 0.032 | 0.032 - 0.032 | 0.032 - 0.033 | 26.2 | 26.5 | 6 |
| 13 | combo-4-layers | 0.046 | 0.046 - 0.253 | 0.045 - 0.047 | 20.1 | 21.0 | 6 |
| 14 | combo-5-layers | 0.215 | 0.214 - 1.183 | 0.214 - 0.221 | 59.6 | 9.9 | 6 |
| 15 | combo-6-layers | 0.339 | 0.337 - 0.342 | 0.338 - 0.343 | 96.2 | 11.1 | 6 |
| 16 | combo-7-layers | 0.508 | 0.507 - 0.516 | 0.507 - 0.513 | 142.8 | 12.2 | 6 |
| 17 | combo-1-layer-partial | 0.010 | 0.010 - 0.010 | 0.010 - 0.010 | 11.7 | 12.0 | 6 |
| 18 | combo-plane-alpha-50 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 6 |
| 19 | combo-argb-opaque | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.7 | 15.5 | 6 |
| 20 | combo-blend-premultiplied | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 23.5 | 23.9 | 6 |
| 21 | combo-blend-coverage | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 23.3 | 23.6 | 6 |
| 22 | combo-upscale-2x | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.5 | 6 |
| 23 | combo-downscale-2x | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.7 | 15.5 | 6 |
| 24 | combo-rotate-90 | 0.007 | 0.007 - 0.024 | 0.007 - 0.007 | 16.0 | 2.3 | 6 |
| 25 | combo-off-screen | 0.020 | 0.020 - 0.073 | 0.020 - 0.020 | 11.7 | 12.0 | 6 |
| 26 | combo-partly-off-screen | 0.020 | 0.020 - 0.073 | 0.020 - 0.020 | 14.4 | 14.9 | 6 |
| 27 | combo-nv12 | 0.020 | 0.020 - 0.073 | 0.020 - 0.020 | 14.3 | 15.2 | 6 |
| 28 | combo-nv12-upscale-2x | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.3 | 15.2 | 6 |
| 29 | combo-unsupported-format-HWLX | - | - | - | - | - | 0 |
| 30 | zpos-distinct-3 | 0.032 | 0.032 - 0.033 | 0.032 - 0.033 | 17.2 | 18.1 | 6 |
| 31 | zpos-inverted-3 | 0.032 | 0.032 - 0.033 | 0.032 - 0.033 | 17.5 | 18.1 | 6 |
| 32 | zpos-sparse-3 | 0.032 | 0.032 - 0.033 | 0.032 - 0.033 | 17.2 | 18.1 | 6 |
| 33 | zpos-bg-on-top-2 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.3 | 14.9 | 6 |
| 34 | combo-8-layers-beyond-planes | 0.065 | 0.065 - 0.241 | 0.065 - 0.067 | 156.9 | 6.4 | 6 |

### 3.2 Block B: governor performance (pinned), 6 runs, observed (nanopc-t6, 2026-12-18)

libliftoff `apply`: N = 50 repeats per frame and run; Rust: 100 iterations per frame and run.

| frame | name | apply median of run medians (ms) | range of run medians (ms) | median p10 - p90 (ms) | Rust advise median (us) | Rust plan+validate median (us) | runs |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | two-planes | 0.020 | 0.020 - 0.083 | 0.020 - 0.082 | 22.7 | 15.5 | 6 |
| 1 | rotate | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.4 | 6 |
| 2 | move-0 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 6 |
| 3 | move-900 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 6 |
| 4 | move-1800 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 6 |
| 5 | move-2700 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 6 |
| 6 | a-over-b | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.9 | 15.5 | 6 |
| 7 | b-over-a | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 6 |
| 8 | alpha-plane | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.5 | 6 |
| 9 | alpha-pixel | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.9 | 15.5 | 6 |
| 10 | combo-1-layer-full | 0.010 | 0.010 - 0.010 | 0.010 - 0.010 | 11.7 | 12.0 | 6 |
| 11 | combo-2-layers | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.9 | 15.2 | 6 |
| 12 | combo-3-layers | 0.032 | 0.032 - 0.032 | 0.032 - 0.033 | 26.2 | 26.5 | 6 |
| 13 | combo-4-layers | 0.046 | 0.045 - 0.046 | 0.045 - 0.046 | 20.1 | 21.0 | 6 |
| 14 | combo-5-layers | 0.214 | 0.213 - 0.216 | 0.214 - 0.217 | 59.5 | 9.9 | 6 |
| 15 | combo-6-layers | 0.338 | 0.337 - 0.339 | 0.337 - 0.342 | 96.0 | 11.1 | 6 |
| 16 | combo-7-layers | 0.507 | 0.507 - 0.508 | 0.505 - 0.511 | 142.2 | 12.2 | 6 |
| 17 | combo-1-layer-partial | 0.010 | 0.010 - 0.010 | 0.010 - 0.010 | 11.7 | 12.0 | 6 |
| 18 | combo-plane-alpha-50 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.4 | 15.2 | 6 |
| 19 | combo-argb-opaque | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.5 | 6 |
| 20 | combo-blend-premultiplied | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 23.3 | 23.6 | 6 |
| 21 | combo-blend-coverage | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 23.3 | 23.6 | 6 |
| 22 | combo-upscale-2x | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.5 | 6 |
| 23 | combo-downscale-2x | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.3 | 6 |
| 24 | combo-rotate-90 | 0.007 | 0.007 - 0.007 | 0.006 - 0.007 | 15.9 | 2.3 | 6 |
| 25 | combo-off-screen | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 11.7 | 12.1 | 6 |
| 26 | combo-partly-off-screen | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.3 | 15.0 | 6 |
| 27 | combo-nv12 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.3 | 15.0 | 6 |
| 28 | combo-nv12-upscale-2x | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.3 | 15.2 | 6 |
| 29 | combo-unsupported-format-HWLX | - | - | - | - | - | 0 |
| 30 | zpos-distinct-3 | 0.032 | 0.032 - 0.033 | 0.032 - 0.033 | 17.2 | 17.9 | 6 |
| 31 | zpos-inverted-3 | 0.032 | 0.032 - 0.033 | 0.032 - 0.033 | 17.2 | 18.1 | 6 |
| 32 | zpos-sparse-3 | 0.032 | 0.032 - 0.033 | 0.032 - 0.033 | 17.2 | 18.1 | 6 |
| 33 | zpos-bg-on-top-2 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.3 | 14.9 | 6 |
| 34 | combo-8-layers-beyond-planes | 0.065 | 0.065 - 0.066 | 0.065 - 0.066 | 157.1 | 6.4 | 6 |

### 3.3 Block C: governor ondemand, restored after block B, 3 runs, observed (nanopc-t6, 2026-12-18)

libliftoff `apply`: N = 50 repeats per frame and run; Rust: 100 iterations per frame and run.

| frame | name | apply median of run medians (ms) | range of run medians (ms) | median p10 - p90 (ms) | Rust advise median (us) | Rust plan+validate median (us) | runs |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | two-planes | 0.072 | 0.020 - 0.082 | 0.025 - 0.111 | 27.1 | 17.8 | 3 |
| 1 | rotate | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 16.9 | 17.5 | 3 |
| 2 | move-0 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 3 |
| 3 | move-900 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 3 |
| 4 | move-1800 | 0.020 | 0.020 - 0.021 | 0.020 - 0.020 | 14.6 | 15.2 | 3 |
| 5 | move-2700 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 3 |
| 6 | a-over-b | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.9 | 15.5 | 3 |
| 7 | b-over-a | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 3 |
| 8 | alpha-plane | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.5 | 3 |
| 9 | alpha-pixel | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.9 | 15.5 | 3 |
| 10 | combo-1-layer-full | 0.010 | 0.010 - 0.010 | 0.010 - 0.010 | 11.7 | 12.2 | 3 |
| 11 | combo-2-layers | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.7 | 15.2 | 3 |
| 12 | combo-3-layers | 0.032 | 0.032 - 0.033 | 0.032 - 0.033 | 26.5 | 27.1 | 3 |
| 13 | combo-4-layers | 0.046 | 0.046 - 0.061 | 0.046 - 0.047 | 20.1 | 21.3 | 3 |
| 14 | combo-5-layers | 0.217 | 0.216 - 0.219 | 0.216 - 0.220 | 61.0 | 9.9 | 3 |
| 15 | combo-6-layers | 0.341 | 0.340 - 0.343 | 0.339 - 0.347 | 97.1 | 11.1 | 3 |
| 16 | combo-7-layers | 0.518 | 0.512 - 0.519 | 0.510 - 0.525 | 145.0 | 12.2 | 3 |
| 17 | combo-1-layer-partial | 0.010 | 0.010 - 0.010 | 0.010 - 0.010 | 12.0 | 12.2 | 3 |
| 18 | combo-plane-alpha-50 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.2 | 3 |
| 19 | combo-argb-opaque | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.9 | 15.5 | 3 |
| 20 | combo-blend-premultiplied | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 23.9 | 24.5 | 3 |
| 21 | combo-blend-coverage | 0.020 | 0.020 - 0.021 | 0.020 - 0.020 | 24.2 | 24.5 | 3 |
| 22 | combo-upscale-2x | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.6 | 15.5 | 3 |
| 23 | combo-downscale-2x | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.9 | 15.5 | 3 |
| 24 | combo-rotate-90 | 0.007 | 0.007 - 0.007 | 0.007 - 0.007 | 16.0 | 2.3 | 3 |
| 25 | combo-off-screen | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 11.7 | 12.0 | 3 |
| 26 | combo-partly-off-screen | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.4 | 14.9 | 3 |
| 27 | combo-nv12 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.3 | 14.9 | 3 |
| 28 | combo-nv12-upscale-2x | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.3 | 15.2 | 3 |
| 29 | combo-unsupported-format-HWLX | - | - | - | - | - | 0 |
| 30 | zpos-distinct-3 | 0.033 | 0.032 - 0.033 | 0.032 - 0.033 | 17.2 | 18.1 | 3 |
| 31 | zpos-inverted-3 | 0.032 | 0.032 - 0.033 | 0.032 - 0.033 | 17.5 | 18.4 | 3 |
| 32 | zpos-sparse-3 | 0.033 | 0.033 - 0.033 | 0.032 - 0.034 | 17.2 | 18.1 | 3 |
| 33 | zpos-bg-on-top-2 | 0.020 | 0.020 - 0.020 | 0.020 - 0.020 | 14.3 | 14.9 | 3 |
| 34 | combo-8-layers-beyond-planes | 0.066 | 0.066 - 0.066 | 0.065 - 0.067 | 156.9 | 6.4 | 3 |

Reading of the tables (observed (nanopc-t6, 2026-12-18)):

- Block B (pinned): every frame's six run medians lie within 0.003 ms of each other, except frame 0 (0.020 - 0.083 ms).
- Blocks A and C (ondemand): the same per-frame medians as block B to within 0.01 ms on frames 14-16 (A 0.215 / 0.339 / 0.508 ms, C 0.217 / 0.341 / 0.518 ms, B 0.214 / 0.338 / 0.507 ms), but a wider range of run medians on several frames: in some runs whole groups of frames sat at a raised level for all 50 repeats (A-run-01 frame 14 at 1.183 ms, p10 1.175 ms; frames 1-3 at 0.054-0.073 ms against 0.020 ms in other runs; `apply-timing-A.md`).
- Single repeats far above the run median occur in all blocks (for example A-run-01 frame 15 max 15.066 ms with median 0.342 ms; B-run-02 frame 16 max 10.455 ms with median 0.508 ms); they move the max and sometimes the p90, not the median.

## 4. Frames 14-16 (observed (nanopc-t6, 2026-12-18))

The 2026-12-15 runs had a slow level of 1.70 / 4.63 / 11.16 ms (medians, n=8, observed (nanopc-t6, 2026-12-15), the 2026-12-15 leads page §5.2) against a fast level of 0.24 / 0.36 / 0.53 ms in the same boot.
Source: `docs/liftoff-board-nanopc-t6-2026-12-15-leads.md` §5.2 and §5.3. This session checked it with the in-run frequency and the trial count; the full per-run tables are `freq-summary.md` (made by `freq_summary.py`).

### 4.1 Runner runs: frames 14-16 and in-run frequency (observed (nanopc-t6, 2026-12-18))

Frequency columns: the range of sampled `scaling_cur_freq` during the runner window and the share of samples at the policy maximum. The window covers the whole runner run (copy, driver_real, then 100 Rust iterations per frame); the samples are not aligned to single frames, and which CPU ran driver_real was not recorded.

| run | governor | policy0 | policy4 | policy6 | f14 / f15 / f16 apply median (ms) | f14 / f15 / f16 final TEST_ONLY (us) |
| --- | --- | --- | --- | --- | --- | --- |
| A-run-01 | ondemand as found | 600-1800 MHz, 92% at max | 408-2400 MHz, 16% at max | 408-2400 MHz, 16% at max | 1.183 / 0.342 / 0.512 | 94.8 / 70.0 / 12.8 |
| A-run-02 | ondemand as found | 600-1800 MHz, 86% at max | 408-2400 MHz, 18% at max | 408-2400 MHz, 36% at max | 0.217 / 0.342 / 0.516 | 13.1 / 13.1 / 12.8 |
| A-run-03 | ondemand as found | 600-1800 MHz, 84% at max | 408-2400 MHz, 17% at max | 408-2400 MHz, 17% at max | 0.214 / 0.337 / 0.507 | 69.7 / 12.5 / 12.5 |
| A-run-04 | ondemand as found | 600-1800 MHz, 92% at max | 408-2400 MHz, 16% at max | 408-2400 MHz, 16% at max | 0.215 / 0.339 / 0.509 | 12.8 / 12.8 / 12.5 |
| A-run-05 | ondemand as found | 600-1800 MHz, 91% at max | 408-2400 MHz, 17% at max | 408-2400 MHz, 17% at max | 0.214 / 0.338 / 0.507 | 12.8 / 12.5 / 12.8 |
| A-run-06 | ondemand as found | 600-1800 MHz, 92% at max | 408-2400 MHz, 16% at max | 408-2400 MHz, 16% at max | 0.215 / 0.338 / 0.507 | 12.5 / 12.8 / 12.8 |
| B-run-01 | performance (pinned) | 1800-1800 MHz, 100% at max | 2400-2400 MHz, 100% at max | 2400-2400 MHz, 100% at max | 0.215 / 0.338 / 0.507 | 12.8 / 12.8 / 12.5 |
| B-run-02 | performance (pinned) | 1800-1800 MHz, 100% at max | 2400-2400 MHz, 100% at max | 2400-2400 MHz, 100% at max | 0.215 / 0.338 / 0.508 | 12.8 / 12.5 / 12.5 |
| B-run-03 | performance (pinned) | 1800-1800 MHz, 100% at max | 2400-2400 MHz, 100% at max | 2400-2400 MHz, 100% at max | 0.216 / 0.339 / 0.507 | 12.5 / 12.8 / 12.8 |
| B-run-04 | performance (pinned) | 1800-1800 MHz, 100% at max | 2400-2400 MHz, 100% at max | 2400-2400 MHz, 100% at max | 0.213 / 0.337 / 0.507 | 12.5 / 12.5 / 12.5 |
| B-run-05 | performance (pinned) | 1800-1800 MHz, 100% at max | 2400-2400 MHz, 100% at max | 2400-2400 MHz, 100% at max | 0.213 / 0.337 / 0.507 | 12.5 / 12.5 / 12.5 |
| B-run-06 | performance (pinned) | 1800-1800 MHz, 100% at max | 2400-2400 MHz, 100% at max | 2400-2400 MHz, 100% at max | 0.214 / 0.337 / 0.507 | 12.8 / 12.8 / 12.8 |
| C-run-01 | ondemand, restored | 408-1800 MHz, 7% at max | 408-2400 MHz, 3% at max | 408-2400 MHz, 4% at max | 0.217 / 0.341 / 0.518 | 12.8 / 12.8 / 12.5 |
| C-run-02 | ondemand, restored | 408-1800 MHz, 8% at max | 408-2400 MHz, 5% at max | 408-2400 MHz, 2% at max | 0.219 / 0.343 / 0.519 | 12.8 / 12.5 / 12.5 |
| C-run-03 | ondemand, restored | 408-1800 MHz, 9% at max | 408-2400 MHz, 5% at max | 408-2400 MHz, 1% at max | 0.216 / 0.340 / 0.512 | 12.8 / 12.8 / 12.8 |

- The slow level of 2026-12-15 (1.70 / 4.63 / 11.16 ms) did **not** appear in any of the 15 timed runs: frames 14-16 run medians were 0.213-0.219 / 0.337-0.343 / 0.507-0.519 ms in every run except one.
- The one exception is A-run-01 (governor ondemand, the first run): frame 14 at 1.183 ms for all 50 repeats (p10 1.175, p90 1.201 ms), with the first apply's final `TEST_ONLY` at 94.8 us instead of about 12.5 us; frames 15 and 16 of the same run were at the common level. A-run-03 frame 14 had a raised final `TEST_ONLY` (69.7 us) with a common-level median (0.214 ms). Block B and block C never showed a raised final `TEST_ONLY` in the runner runs.
- In-run frequency: in block A policy0 sat at 1800 MHz for 84-92 % of the samples and policies 4/6 at 2400 MHz for 16-36 %; in block C (ondemand after the restore) 7-9 % and 1-5 %; in block B 100 % at the maximum on all three. The frames 14-16 run medians of block C equal those of block B within 0.012 ms.

### 4.2 `--verbose` plain runs of frames 14-16 (observed (nanopc-t6, 2026-12-18))

`nanopc-t6-rk3588-f14-f16.xcheck` is the file of the 2026-12-15 leads page §5.1 (lines 1-304 and 376-402 of the board frame file, no opt-in, no repeat), run with `driver_real --device /dev/dri/card0 --verbose` directly over ssh after each runner run (15 runs: 6 ondemand as found, 6 pinned, 3 ondemand restored). `apply_ns` here includes writing libliftoff's debug log and is not a timing sample; the final `TEST_ONLY` is made after the search and is outside the log.

| run | governor | `tests:` 14 / 15 / 16 | apply_ns with log 14 / 15 / 16 (ms) | final TEST_ONLY 14 / 15 / 16 (us) | policy0 / policy4 / policy6 during the run (MHz) |
| --- | --- | --- | --- | --- | --- |
| A-run-01 | ondemand as found | 22 / 32 / 44 | 2.407 / 3.559 / 4.826 | 49.6 / 50.7 / 48.7 | 1800-1800 MHz / 408-408 MHz / 600-600 MHz |
| A-run-02 | ondemand as found | 22 / 32 / 44 | 0.715 / 0.974 / 1.341 | 13.4 / 13.1 / 13.1 | 1800-1800 MHz / 2400-2400 MHz / 408-408 MHz |
| A-run-03 | ondemand as found | 22 / 32 / 44 | 2.362 / 7.359 / 3.655 | 48.4 / 76.7 / 36.2 | 1800-1800 MHz / 408-600 MHz / 408-816 MHz |
| A-run-04 | ondemand as found | 22 / 32 / 44 | 2.345 / 5.363 / 7.374 | 48.4 / 74.4 / 74.1 | 1800-1800 MHz / 408-816 MHz / 600-600 MHz |
| A-run-05 | ondemand as found | 22 / 32 / 44 | 2.387 / 3.559 / 4.821 | 49.0 / 49.3 / 48.1 | 1800-1800 MHz / 600-600 MHz / 408-408 MHz |
| A-run-06 | ondemand as found | 22 / 32 / 44 | 2.385 / 5.322 / 7.238 | 48.7 / 75.0 / 72.6 | 1800-1800 MHz / 408-600 MHz / 408-408 MHz |
| B-run-01 | performance (pinned) | 22 / 32 / 44 | 0.712 / 0.977 / 1.333 | 13.4 / 13.1 / 13.1 | 1800-1800 MHz / 2400-2400 MHz / 2400-2400 MHz |
| B-run-02 | performance (pinned) | 22 / 32 / 44 | 2.381 / 0.982 / 1.328 | 48.7 / 13.4 / 13.1 | 1800-1800 MHz / 2400-2400 MHz / 2400-2400 MHz |
| B-run-03 | performance (pinned) | 22 / 32 / 44 | 2.368 / 1.194 / 1.334 | 48.7 / 13.1 / 13.1 | 1800-1800 MHz / 2400-2400 MHz / 2400-2400 MHz |
| B-run-04 | performance (pinned) | 22 / 32 / 44 | 2.362 / 0.985 / 1.331 | 72.3 / 13.4 / 12.8 | 1800-1800 MHz / 2400-2400 MHz / 2400-2400 MHz |
| B-run-05 | performance (pinned) | 22 / 32 / 44 | 2.348 / 0.999 / 1.333 | 49.0 / 13.1 / 12.8 | 1800-1800 MHz / 2400-2400 MHz / 2400-2400 MHz |
| B-run-06 | performance (pinned) | 22 / 32 / 44 | 2.345 / 0.983 / 1.326 | 48.7 / 13.7 / 13.1 | 1800-1800 MHz / 2400-2400 MHz / 2400-2400 MHz |
| C-run-01 | ondemand, restored | 22 / 32 / 44 | 2.344 / 3.347 / 1.349 | 48.4 / 185.2 / 13.7 | 816-1800 MHz / 408-2400 MHz / 408-600 MHz |
| C-run-02 | ondemand, restored | 22 / 32 / 44 | 1.369 / 1.046 / 1.409 | 25.7 / 13.1 / 13.4 | 600-1200 MHz / 408-600 MHz / 408-2400 MHz |
| C-run-03 | ondemand, restored | 22 / 32 / 44 | 2.718 / 4.533 / 3.717 | 48.7 / 13.7 / 14.6 | 408-1800 MHz / 408-600 MHz / 408-2400 MHz |

- `tests:` was **22 / 32 / 44 in all 15 verbose runs**, in every governor state, and every run had 98 successful trial commits and 0 failed ones: the trial count of the 2026-12-15 fast occasion (leads page §5.1).
- The verbose runs fall into two levels with the same trial count: final `TEST_ONLY` about 13 us with `apply_ns` 0.71 / 0.97-1.19 / 1.33-1.41 ms, and final `TEST_ONLY` about 48-77 us (once 185 us) with `apply_ns` 2.34-2.72 / 3.35-7.36 / 3.66-7.37 ms. The raised level appeared in all three governor states, including block B with all three policies at their maximum frequency (B-run-02 to B-run-06, frame 14: 2.35-2.38 ms with log, final `TEST_ONLY` 48.7-72.3 us, `tests: 22`). Once an intermediate value: C-run-02 frame 14, 1.369 ms with log, final `TEST_ONLY` 25.7 us.
- In block A the raised verbose level came with policies 4 and 6 at 408-816 MHz during the run, and the one fast block-A verbose run (A-run-02) had policy4 at 2400 MHz; in block B the raised level came with every policy at its maximum. The verbose runs last about 80 ms, so only 3-10 samples fall in each.

### 4.3 Decision (inferred, from the observations of 2026-12-18 above)

Rule set before the session: slow with a normal final `test_ns` and a larger `tests:` → search path; slow with normal `tests:` and a raised per-trial / final `test_ns` together with low `cur_freq` → CPU frequency; slow with the governor pinned → neither; slow level never seen → say so, the cause stays unchecked.

- **The 1.70 / 4.63 / 11.16 ms slow level itself was not seen** in any timed run of this session (15 runs, n=50 repeats per frame each). For that exact level the cause stays **unchecked**.
- **The raised level that was seen** (A-run-01 frame 14 timed at 1.183 ms; the verbose runs at 2.3-7.4 ms with log) came each time with an unchanged trial count (22/32/44 in every verbose run) and a raised final `TEST_ONLY` (48-185 us against about 13 us), so the time per trial commit rose, not the number of trials: *inferred*, **not the search path**. The same raised per-commit level appeared with the governor pinned to performance and every policy at its maximum (block B verbose runs): *inferred*, **not the CPU frequency** either. By the rule this is **neither**.
- A-run-01's timed frame-14 level (1.183 ms over 22 trials, about 54 us per trial) and its final `TEST_ONLY` (94.8 us) fit the same per-commit pattern; its `tests:` count was not taken in that run itself (the verbose run right after it counted 22) — *inferred*, not measured.
- What raises the time of a `TEST_ONLY` commit (kernel side, other clients, interrupts) was not looked at. Not checked.

## 5. Display unit and board at the end (observed (nanopc-t6, 2026-12-18))

- Before (`state-before.txt`, 21:03Z): `weston` and the other display units `inactive`, no display process, no process holding `/dev/dri/*`, HDMI-A-1 connected (1920x1080), HDMI-A-2 disconnected, CRTC 81 active, CRTC 82 inactive.
- After (`state-after.txt`, 21:24:58Z): the same: Weston and the display unit `inactive` as found (nothing was stopped or started by the runner, `DISPLAY-ACTIVE-UNITS:` empty in every run), no display process, no `/dev/dri` user, the same connectors and CRTC states. No harness directory left in `/tmp` (`harness-dirs []`), the work directory removed (`teardown.txt`).
- Governor at the end: `ondemand` on policy0, policy4, policy6 with the min/max as found (§2, `RESTORE ok`). Board left as found.

## 6. Limits (2026-12-18)

- One board, one boot, one kernel, one build, one evening (22 minutes of runs). 6 + 6 + 3 runs; block C is shorter because it was added as a check of the restored state.
- The frequency sampler is a shell loop on the board (one `sleep` fork per sample) and ran during the timed runs; its own load was not measured. Its samples cover the whole runner window, not single frames. The CPU that ran driver_real was not recorded and not pinned (no `taskset`).
- Not measured: compositor workload (none ran), CPU load, memory, power. Governor and frequency lines are run context. The cause of the raised per-commit level is not checked (§4.3).
- Before A-run-01, a first attempt hung on the sampler start (a backgrounded `&&` list kept the ssh channel open); the sampler ran alone for about 15 minutes, was stopped and removed, no runner ran in that attempt and nothing of it is kept. `session.sh` is the fixed version that made all runs here.
- No picture was checked: a `TEST_ONLY` accept is not a picture, and nothing was committed to the display.

## 7. Method (2026-12-18)

The ssh destination is written `<board>`; it was taken from the lease environment and is not written to any file. Procedure: `docs/liftoff-board-timing-method.md`.

```
# host, at 9be72636cb5d
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh                              # -> driver_real
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml          # -> liftoff-crosscheck
R=docs/liftoff-board-timing-nanopc-t6-2026-12-18
F=tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
scripts/liftoff-frame-variant.sh --apply-repeat 50 $F $R/nanopc-t6-rk3588-apply-repeat-50.xcheck
cp docs/liftoff-board-nanopc-t6-2026-12-15-leads/verbose-plain-f14-f16/nanopc-t6-rk3588-f14-f16.xcheck $R/
S="bash $R/session.sh"   # with BOARD_SSH=<board> BIN=<bin dir> BUILD_COMMIT=9be72636cb5d
$S setup; $S state state-before; $S context context-before
$S runs A 1 6; $S context context-A-end
$S pin-start                     # cpu-governor-pin.sh run --governor performance --state $W/gov.state -- <wait>
$S context context-B-pinned; $S runs B 1 6; $S context context-B-end
$S pin-stop                      # release -> RESTORE ok (pin.txt)
$S context context-after; $S runs C 1 3; $S context context-end
$S teardown; $S state state-after
# runner options in all runs: --device /dev/dri/card0 --iterations 100 (no --display-unit, no --timeout-ns)
python3 -I scripts/liftoff-apply-timing.py --board nanopc-t6 --date 2026-12-18 $R/A-run-0* > $R/apply-timing-A.md   # and B, C
python3 -I $R/block_table.py > $R/block-tables.md
python3 -I $R/freq_summary.py > $R/freq-summary.md
bash scripts/check-liftoff-timing-page.sh docs/liftoff-board-timing-nanopc-t6-2026-12-18.md
scripts/check-no-board-secrets.sh -- docs/liftoff-board-timing-nanopc-t6-2026-12-18.md $(find $R -type f)
```
