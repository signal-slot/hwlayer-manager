# libliftoff board check: NanoPC-T6 (RK3588), Cluster scaling with AFBC frame-layer buffers and a linear control, 2026-12-18

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Board `nanopc-t6` (FriendlyElec NanoPC-T6, RK3588 / VOP2), Armbian kernel `6.18.55-current-rockchip64`, DRM device `/dev/dri/card0` (driver `rockchip` 1.0.0). All runs are TEST_ONLY, as in the earlier liftoff board pages (`docs/liftoff-board-nanopc-t6-2026-12-14.md`): libliftoff's trial commits and driver_real's final commit carry `DRM_MODE_ATOMIC_TEST_ONLY`, nothing was shown on the display and no modeset was made. The procedure follows `docs/liftoff-board-timing-method.md` (governor handling, page layout) and the layout of the NanoPC-T6 timing page of 2026-12-18. This page is about which plane libliftoff gives a scaled layer and what the kernel answers (leads L-c and L-d of `docs/liftoff-harness-leads-status.md`). No cross-board speed claim, no advantage claim and no M1-M3 claim is made.

Raw files: `liftoff-board-nanopc-t6-cluster-afbc-2026-12-18/`. Tag used: **observed (nanopc-t6, 2026-12-18)** = seen on the board in this session (board UTC 23:37:56Z to 23:38:57Z). Readings of kernel or libliftoff source are tagged *read from source*; conclusions drawn from the outputs are tagged *inferred*.

## 1. Result (observed (nanopc-t6, 2026-12-18))

- **AFBC layers reached a Cluster plane.** With `liftoff-afbc-layers on`, every one of the ten AFBC frames (AR24 up 1x, 2x, 4x, 5x, 8x; AR24 down 2x, 4x, 5x, 8x; XR24 up 4x) was placed by libliftoff on **plane 33 (`Cluster0-win0`)** and accepted by the kernel at the first `TEST_ONLY` trial (`tests: 1`, `33 success`), in all 3 runner runs and all 3 `--verbose` runs.
- **The kernel refused at no factor up to 8x.** No `test-only commit failed` or `incompatible properties` line in any of the six verbose logs; 5x and 8x up and down on Cluster0 were accepted like 2x and 4x. The 4x Cluster figure of the topology (read from source: hardware table) is therefore **not enforced by the kernel at `TEST_ONLY`** on this kernel. This fits the source reading that `vop2_plane_atomic_check` passes `min_scale = 1/8`, `max_scale = 8` to `drm_atomic_helper_check_plane_state` for every window class (`docs/rk3588-vop2-limits-source.md`, `docs/rk3588-vop2-scale-source.md`; read from source, 2026-11-28) — *inferred* match, the kernel path of the accept was not traced. Factors above 8x were not in the frame file and were not run on a Cluster plane.
- **Linear control**: the same frames with linear buffers (directive removed) went to **plane 75 (`Esmart3-win0`)** in every run (all 11 frames, up to 8x up and 8x down, accepted at the first trial). In the linear verbose logs plane 33 is reached as candidate 1/7 and skipped with no test line (`Performing allocation for plane 33 (1/7)` directly followed by plane 75), as on 2026-12-15: libliftoff offers a linear layer to no Cluster plane (*inferred* from the logs and the GETFB2 reading of the 2026-12-15 leads page §4).
- In the AFBC file, frame 10 `linear-up-x4` (linear control frame inside the AFBC file) went to plane 75 as well.
- **What a TEST_ONLY accept does not show**: no picture was made (zero-filled AFBC headers, never committed), so whether Cluster0 actually scans out a 5x or 8x layer correctly is not checked. Only Cluster0 was tested: libliftoff's first candidate succeeded each time, so Cluster2 (45) and Cluster3 (51) got no trial; Cluster1 (39) is not a candidate on CRTC 81 (`outputs=0x0` in the topology, `device-planes` 7 candidates).

## 2. Session, build and runs (observed (nanopc-t6, 2026-12-18))

- **Build**: both binaries from repository commit `a30d85d3c513` (the afbc-layers result this item started from). `driver_real`: `tools/liftoff-crosscheck/build-liftoff-aarch64.sh` (static aarch64, libliftoff `c4226a7`, libdrm 2.4.123, clang 18.1.3, Debian arm64 glibc sysroot). `liftoff-crosscheck`: `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml` (static aarch64 musl).
- **Boot**: one boot, boot id sha256 prefix `eb15071d9da4` (the same boot as the 2026-12-15 leads page and the 2026-12-18 timing page), uptime 3 days 21:43 to 21:44 (`state-*.txt`, `*/before.txt`).
- **Frame files**: `nanopc-t6-rk3588-cluster-scaling.xcheck` = `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588-cluster-scaling.xcheck` unchanged (11 frames, `liftoff-afbc-layers on`, modifier `0x0800000000000041` on buffers 100-103). Linear control: `nanopc-t6-rk3588-cluster-scaling-linear.xcheck` = the same file with the directive line removed and buffers 100-103 set to modifier `0x0` (sed in `session.sh`), so the same 11 frames with linear buffers; the frame names keep their `afbc-` prefix.
- **Runner**: `scripts/liftoff-board-run.sh --device /dev/dri/card0 --iterations 100`, no `--display-unit` (no compositor ran, nothing was stopped). After each runner run, `driver_real --device /dev/dri/card0 --verbose` on the same file directly over ssh (`*/verbose/`).
- **Runs**: 3 AFBC runs (`afbc-run-01..03`) then 3 linear runs (`linear-run-01..03`), all with the governor pinned to performance, 23:38:04Z to 23:38:52Z. Every runner run ended `restore: ok`, `run: ok`, runner exit 0, and every verbose `driver_real` exited 0. The libliftoff verdicts and planes of all 6 outputs of each kind are identical (`liftoff.out` without the time fields).
- **Rust leg**: AFBC runs `classes: not-compared(advise-skipped)=10 same-split=1` (the ten AFBC frames are skipped, `buffer-<id>-not-made`, because `src/real.rs` makes linear buffers only, as `PROTOCOL-real.md` says; `linear-up-x4` is `same-split`). Linear runs `classes: same-split=11` (advise placed every frame on plane 57, libliftoff on plane 75).

## 3. CPU governor: before, pinned, after (observed (nanopc-t6, 2026-12-18))

Governor lines from `scripts/cpu-governor-pin.sh record` and `scripts/cpu-clock-context.sh` (raw: `context-*.txt`, `pin-start.txt`, `pin.txt`). These lines are run context, not metrics.

- **Before (as found)**, 23:37:57Z (`context-before.txt`): governor `ondemand` on policy0 (cpus 0-3, 408000-1800000 kHz), policy4 (cpus 4-5, 408000-2400000 kHz) and policy6 (cpus 6-7, 408000-2400000 kHz); `performance` offered on all three. SoC temperature 51.8 °C.
- **Pinned** for all six runs, 23:38:01Z, with `cpu-governor-pin.sh run --governor performance --state $W/gov.state -- <wait for a release file, at most 3600 s>` in the background, so the restore runs from the script's own trap:
  ```
  PIN ok policy0=performance
  PIN ok policy4=performance
  PIN ok policy6=performance
  ```
  Read back before the first run (`context-pinned.txt`, 23:38:04Z) and after the last (`context-pinned-end.txt`, 23:38:52Z): `performance` on all three, cur 1800000 / 2400000 / 2400000 kHz.
- **After (restored)**, 23:38:56Z, when the release file was set (`pin.txt`):
  ```
  RESTORE ok
  ```
  No `NOTE` line. State file: `policy0|ondemand|408000|1800000`, `policy4|ondemand|408000|2400000`, `policy6|ondemand|408000|2400000`. `record` after (`context-after.txt`): `ondemand` on all three policies with the same min and max as found; the `GOVERNOR` lines of `context-before.txt` and `context-after.txt` are identical except the date and `cur_freq` lines. The governor is restored as found, read back over ssh.

## 4. Per frame (observed (nanopc-t6, 2026-12-18))

Made by `frames_table.py` in the raw directory (`frames-table.md`). "TEST_ONLY lines" are the `-> plane N: <result>` lines of libliftoff's debug log in the three verbose runs; the last column is driver_real's own `test_ns` (the final `TEST_ONLY` commit after the search) over the three runner runs, run context only — not a scaling cost, not compared with anything.

### 4.1 AFBC frame-layer buffers (`liftoff-afbc-layers on`), 3 runner + 3 verbose runs, observed (nanopc-t6, 2026-12-18)

| frame | name | factor | libliftoff verdict, plane (all 6 outputs) | TEST_ONLY lines (verbose) | `tests:` | Rust advise (runner) | final TEST_ONLY test_ns (us) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | afbc-up-x1 | 1x | accept 1/1, 33 Cluster0 | 33 success | 1 | skipped (buffer 100 not made) | 27.4 - 28.6 |
| 1 | afbc-up-x2 | up 2x | accept 1/1, 33 Cluster0 | 33 success | 1 | skipped (buffer 100 not made) | 27.4 - 28.6 |
| 2 | afbc-up-x4 | up 4x | accept 1/1, 33 Cluster0 | 33 success | 1 | skipped (buffer 100 not made) | 27.7 - 29.5 |
| 3 | afbc-up-x5 | up 5x | accept 1/1, 33 Cluster0 | 33 success | 1 | skipped (buffer 100 not made) | 26.5 - 28.6 |
| 4 | afbc-up-x8 | up 8x | accept 1/1, 33 Cluster0 | 33 success | 1 | skipped (buffer 100 not made) | 27.7 - 28.9 |
| 5 | afbc-down-x2 | down 2x | accept 1/1, 33 Cluster0 | 33 success | 1 | skipped (buffer 102 not made) | 28.0 - 29.2 |
| 6 | afbc-down-x4 | down 4x | accept 1/1, 33 Cluster0 | 33 success | 1 | skipped (buffer 102 not made) | 27.7 - 29.2 |
| 7 | afbc-down-x5 | down 5x | accept 1/1, 33 Cluster0 | 33 success | 1 | skipped (buffer 103 not made) | 9.3 - 28.6 |
| 8 | afbc-down-x8 | down 8x | accept 1/1, 33 Cluster0 | 33 success | 1 | skipped (buffer 102 not made) | 7.3 - 29.2 |
| 9 | afbc-xr24-up-x4 | up 4x (XR24) | accept 1/1, 33 Cluster0 | 33 success | 1 | skipped (buffer 101 not made) | 7.0 - 28.6 |
| 10 | linear-up-x4 | up 4x (linear) | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 7.9 - 30.0 |

### 4.2 Linear control (same frames, modifier 0x0, no directive), 3 runner + 3 verbose runs, observed (nanopc-t6, 2026-12-18)

| frame | name | factor | libliftoff verdict, plane (all 6 outputs) | TEST_ONLY lines (verbose) | `tests:` | Rust advise (runner) | final TEST_ONLY test_ns (us) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | afbc-up-x1 | 1x | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 28.9 - 29.2 |
| 1 | afbc-up-x2 | up 2x | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 28.6 - 29.2 |
| 2 | afbc-up-x4 | up 4x | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 28.9 - 29.2 |
| 3 | afbc-up-x5 | up 5x | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 29.2 - 29.2 |
| 4 | afbc-up-x8 | up 8x | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 28.0 - 29.2 |
| 5 | afbc-down-x2 | down 2x | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 29.2 - 29.5 |
| 6 | afbc-down-x4 | down 4x | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 9.3 - 31.5 |
| 7 | afbc-down-x5 | down 5x | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 7.9 - 9.9 |
| 8 | afbc-down-x8 | down 8x | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 7.3 - 8.2 |
| 9 | afbc-xr24-up-x4 | up 4x (XR24) | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 7.0 - 7.3 |
| 10 | linear-up-x4 | up 4x | accept 1/1, 75 Esmart3 | 75 success | 1 | plane 57 | 7.0 - 7.3 |

(Plane names from debugfs `state` in `state-before.txt`: 33/39/45/51 `Cluster0`-`3-win0`, 57/63/69/75 `Esmart0`-`3-win0`.)

## 5. Reading for leads L-c and L-d (inferred, from the observations of 2026-12-18 above)

- **L-d (AFBC frame-layer buffers)**: a dumb-backed, zero-filled AFBC framebuffer with modifier `0x0800000000000041` as a frame layer passed ADDFB2 (no `afbc-layer-fb:` line in any `driver.err`) and `TEST_ONLY` on Cluster0, up to 8x up and down. The `PROTOCOL-real.md` sentence "for frame-layer buffers it is not yet observed on any board" now has a NanoPC-T6 observation (this page; the protocol file is not changed by this item).
- **L-c (Cluster 4x)**: the Cluster 4x limit of the topology was **not** observed as a kernel refusal: the kernel accepted 5x and 8x on Cluster0 at `TEST_ONLY`. The Rust topology's Cluster `0x40000` is the tighter hardware-table figure (read from source), stricter than what the kernel check refuses (inferred, consistent with `docs/rk3588-vop2-limits-source.md` line "the kernel will not refuse more than 4x"). Whether the hardware shows a correct picture beyond 4x is not checked (no real commit).
- The CRTC layer budget of four planes (`docs/liftoff-vop2-afbc-five-plane-source.md`, read from source) played no part: every frame has one layer.

## 6. Display unit and board at the end (observed (nanopc-t6, 2026-12-18))

- Before (`state-before.txt`, 23:37:56Z, taken right after the work directory was made): `weston` and the other display units `inactive`, no display process, no process holding `/dev/dri/*`, HDMI-A-1 connected (1920x1080), HDMI-A-2 disconnected, CRTC 81 active, CRTC 82 inactive; plane 33 on `video_port0` with fb 90 (XR24, modifier 0x0), the other seven planes off. `harness-dirs` listed only this session's own work directory.
- After (`state-after.txt`, 23:38:57Z), read back over ssh: the same — Weston and the display units `inactive` as found (nothing was stopped or started; `DISPLAY-ACTIVE-UNITS:` empty in every runner run), no display process, no `/dev/dri` user, the same connectors, CRTC states and plane states (`state-before.txt` and `state-after.txt` differ only in the date, uptime, load average and `harness-dirs`), `harness-dirs []`, work directory removed (`teardown.txt`).
- Governor at the end: `ondemand` on policy0, policy4, policy6 with min/max as found (§3, `RESTORE ok`). Board left as found.

## 7. Limits (2026-12-18)

- One board, one boot, one kernel, one build; 3 + 3 runs within one minute, all with the governor pinned (no unpinned run: the governor does not bear on which plane is chosen; the timing figures here are run context only).
- `TEST_ONLY` only: an accept is not a picture. Zero-filled AFBC headers were never committed.
- One layer per frame, one source size per factor, square scaling only, dst at 0,0; only Cluster0 was tried (§1). No factor above 8x on a Cluster plane.
- Not measured: compositor workload (none ran), CPU load, memory, power.

## 8. Method (2026-12-18)

The ssh destination is written `<board>`; it was taken from the lease environment and is not written to any file.

```
# host, at a30d85d3c513
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh --build-dir $TMPDIR/build-aarch64   # -> driver_real
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml                # -> liftoff-crosscheck
R=docs/liftoff-board-nanopc-t6-cluster-afbc-2026-12-18
S="bash $R/session.sh"   # with BOARD_SSH=<board> BIN=<bin dir> BUILD_COMMIT=a30d85d3c513
$S setup; $S state state-before; $S context context-before
$S pin-start; $S context context-pinned
$S runs afbc 1 3; $S runs linear 1 3; $S context context-pinned-end
$S pin-stop; $S context context-after
$S teardown; $S state state-after
# runner options in all runs: --device /dev/dri/card0 --iterations 100 (no --display-unit, no --timeout-ns)
(cd $R && python3 -I frames_table.py > frames-table.md)
bash scripts/check-liftoff-timing-page.sh docs/liftoff-board-nanopc-t6-cluster-afbc-2026-12-18.md
sh scripts/check-no-board-secrets.sh docs/liftoff-board-nanopc-t6-cluster-afbc-2026-12-18.md $(find $R -type f)
```
