# Generated sweep frames on the Forlinx OK3572-C (RK3572 / VOP2), TEST_ONLY, bounded run, 2026-12-16

This page is the board run of plan item "the generated frames on a board" (WP5-04) for the OK3572-C. It submits the 466 generated sweep frames of the `rk3572-ok3572-c` topology, in 12 chunk files, to the board with `TEST_ONLY` commits only. Two planners take part: the Rust planners of `liftoff-crosscheck real` and the C `driver_real` (libliftoff c4226a7). The opt-ins are those of the board's latest 35-frame page. It replaces an earlier run of the same item that hung and was cancelled. That run left no result. The date in the file name is the plan's date. The board session ran on **2026-12-17 (UTC)**, and every board claim carries that date.

It is **portability evidence** only. No M1, M2 or M3 claim is made, and no milestone is claimed. The page describes one device, one kernel and one boot. The two programs sent only `TEST_ONLY` commits (with `DRM_MODE_ATOMIC_ALLOW_MODESET` from `liftoff-modeset on`). Nothing was committed to the display. Weston's own stop and restart switched the CRTCs off and on again (§3).

Tags used on this page:
- **observed (ok3572-c, 2026-12-17)**: from the board in this session. Times are host UTC (`session-log.txt`, `header.txt`) or board `date -u`.
- **observed host (2026-12-17)**: produced by the tools on the host that day, with no board involved.
- **read from source**: the named file.
- **inferred**: reasoning from the two above.

Raw files: [`liftoff-board-sweep-ok3572-c-2026-12-16/`](liftoff-board-sweep-ok3572-c-2026-12-16/). They hold one directory per chunk (`fill.00/` … `zperm.00/`, each with the runner's `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`, `script-stdout.txt` and `script-stderr.txt`), the session log, the display-guard output, the DRM state, the session's kernel log, and the tool outputs quoted below. They contain no generated frame file.

## Headline

- **Every chunk ran.** 12 of 12 chunks ran, 466 of 466 frames. The whole run took 161 s of wall time: 77 s for `rand.00` (cause not measured, §3) and 7-8 s for every other chunk. No chunk came near the 600 s wall-clock limit, no chunk was killed and none was left unrun (observed (ok3572-c, 2026-12-17), `session-log.txt`).
- **Final verdicts.** Every chunk printed `restore: ok` and `run: ok` (observed (ok3572-c, 2026-12-17)).
- **libliftoff.** libliftoff (`driver_real`) ran 345 frames. It skipped 121 frames before any request (81 `skipped:unsupported-format`, 40 `skipped:unsupported-modifier`). It answered `accept` on all 345 frames it ran, and the kernel accepted every final request. This matches the host baseline's prediction of 345 runnable frames and 121 skipped frames (observed (ok3572-c, 2026-12-17); the prediction is in [the baseline](liftoff-sweep-baseline-rk-stm-2026-12-16.md) §7).
- **Rust planners.** The Rust planners (`advise`, `engine`) made a request on only **9 of 466 frames**, all of them single-layer `fmt` frames. On every other frame, `liftoff-crosscheck real` could not make one of the frame's buffers (`skipped=buffer-N-not-made`) and did not plan. The reason is read from source: `create_dumb_buffer` in `crates/composition-drm/src/lib.rs` makes dumb buffers only for RG16, XR24, AR24, XB24 and AB24, and only linear ones. The generator's common format on this topology is XR30, so every frame of `fill`, `tie`, `scale`, `alpha0` and `zperm` is skipped on the Rust side. **So the generated set gives almost no Rust-against-libliftoff comparison on this board.** The 9 compared frames are all `same-split`.
- **Kernel refusals.** No planner's final request was refused by the kernel (observed (ok3572-c, 2026-12-17)). The kernel log holds 2 322 `vop2_plane_atomic_check` error lines from intermediate tests: 1 788 `Invalid source … max input: 256x256 at Cursor0`, 489 `Unsupported linear rotation(17) format at Cluster0-win0 / Cluster1-win0`, and 45 `Invalid size … min size is …` (§5).
- **Timeouts.** The run used `--timeout-ns 100000000` (100 ms). No frame reached it. The largest libliftoff `apply_ns` was 14 683 410 ns (14.7 ms, `zperm.0108`), and the median was 1.0 ms (observed (ok3572-c, 2026-12-17)). `liftoff-timeout` frames: **0**.
- **Restore.** Weston was running before the session and is running again after it (pid 10292, DRM master, both CRTCs `active=1`). No leftover process or work directory remained (§10).

## 1. Restore first (step 0), observed (ok3572-c, 2026-12-17)

The cancelled earlier run might have left Weston stopped or a `driver_real`, `liftoff-crosscheck` or `real` process running. Before anything else, the board was read over ssh at 14:27Z (board local 22:27 CST):
- `ps -eo pid,etime,args` showed **no** `driver_real`, `liftoff-crosscheck` or `real` process, and `/tmp` held no `liftoff-board.*` or `display-guard.*` directory (`.rkaiq_3A dbus fontconfig lighttpd resolv.conf` only). Nothing was killed.
- Weston was **running**: `/usr/bin/weston` pid 8528 with `tee /var/log/weston.log`, `weston-keyboard` and `weston-desktop-shell`, `etime` 05:32:37. The process had therefore been started about 5.5 h earlier in a boot that was 1 day 7:42 old. Who restarted it is not recorded here.
- The display unit is `/etc/init.d/S49weston` under BusyBox init. The board has no `systemctl`, which is the same finding as the 35-frame page §1. So the runner's `--display-unit` (a `systemctl` path) was not used. Weston was stopped and restarted with `scripts/display-guard.sh` as on the 35-frame page (§3).

The board was released during the host build and leased again before the session. The re-read at 14:29:59Z ([`conditions-before.txt`](liftoff-board-sweep-ok3572-c-2026-12-16/conditions-before.txt)) showed the same state: weston pid 8528 with DRM master (`clients`: `weston 8528 … master y`), `crtc[94]` and `crtc[141]` `enable=1 active=1`, kernel `6.12.58`.

## 2. Setup (session of 2026-12-17)

| Item | Value |
| --- | --- |
| Repository commit | `ca922954236b`, the integration tip when the item started (read from source) |
| `driver_real` | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode: libliftoff `c4226a79b7a5`, libdrm-2.4.123 (`25dec5b9`), Ubuntu clang 18.1.3, GNU ld, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, static ([`driver-build-versions.txt`](liftoff-board-sweep-ok3572-c-2026-12-16/driver-build-versions.txt)) |
| `liftoff-crosscheck` | `aarch64-unknown-linux-musl`, release, static, linked by `rust-lld` (README "Building for a board") |
| sha256 | [`binaries.sha256.txt`](liftoff-board-sweep-ok3572-c-2026-12-16/binaries.sha256.txt) |
| Frames | `liftoff-crosscheck sweep topologies/rk3572-ok3572-c.xcheck --driver <fake driver> --out $TMPDIR/… --frame-budget-ms 1000`, written outside the repository. Generator line: `GEN_VERSION=1 seed=0x5eed11f70ffc4226 samples=200 edge=off`, `total 466`, `12 sets` (observed host (2026-12-17), [`host-sweep-report-lines.txt`](liftoff-board-sweep-ok3572-c-2026-12-16/host-sweep-report-lines.txt)) |
| Frame check | the sha256 and `grep -c '^frame '` of all 12 chunk files equal the table of [the baseline](liftoff-sweep-baseline-rk-stm-2026-12-16.md) §4 (observed host (2026-12-17); [`chunks.sha256.txt`](liftoff-board-sweep-ok3572-c-2026-12-16/chunks.sha256.txt)). No mismatch |
| Opt-ins | as the latest 35-frame page ([`liftoff-board-ok3572-c-2026-12-15-afbc-comp.md`](liftoff-board-ok3572-c-2026-12-15-afbc-comp.md), its linear control `modeset-comp-linear`): `liftoff-composition-layer on` and `liftoff-modeset on`. The CRTCs are inactive while weston is stopped (§3). They were inserted into a copy of each chunk with `scripts/liftoff-frame-variant.sh --comp --modeset`, after `origin` and before the first `frame`, each line once (checked: 2 directive lines per copy). There was no AFBC composition modifier: the item asks only for the two opt-ins |
| Runner | `scripts/liftoff-board-sweep.sh` once per chunk (each chunk in its own sweep directory), `--device /dev/dri/card0 --iterations 10 --timeout-ns 100000000`, no `--display-unit`, `BOARD_SSH=<board>` as root. One `--dry-run` was made first (exit 0) |
| Per-chunk limit | host `timeout -k 20 600` around each wrapper call. A watchdog would have read the board's work directory at 585 s and recorded the last frame reached. After every chunk the board was checked over ssh for leftover `driver_real` / `liftoff-crosscheck` processes and `liftoff-board.*` directories, to be killed or removed. The runner's own board command could not be wrapped in a board-side `timeout` without editing the script (a non-goal), so this host-side check stands in for it |
| Total cap | no new chunk after 5 400 s (90 min) of run time |
| Order | `fill`, `tie`, `scale`, `alpha0`, `fmt`, `rand.00`-`rand.05`, `zperm` (smallest first) |

**Why 100 ms and not 50 ms.** The largest libliftoff `apply_ns` on the 35-frame page's linear control run was 35 031 101 ns (35 ms) (observed (ok3572-c, 2026-12-15), `modeset-comp-linear/result.txt` of that page). The generated frames go up to 7 layers on 5 planes, a larger search than the hand-made frames. 50 ms would have left little margin, so the item's "unless the 35-frame page suggests otherwise" applied. The bound stays small: 345 runnable frames × 100 ms = 34.5 s of libliftoff time per sweep at most (inferred). In the event the largest `apply_ns` was 14.7 ms, so 50 ms would have given the same result (observed (ok3572-c, 2026-12-17)).

**Why `--iterations 10`.** It is the runner's default. The 35-frame page used 100. Timing is not a result of this page, and 10 keeps the run short.

## 3. Session, display guard and verdict lines (observed (ok3572-c, 2026-12-17))

Times (host UTC; [`session-log.txt`](liftoff-board-sweep-ok3572-c-2026-12-16/session-log.txt), [`display-stop.txt`](liftoff-board-sweep-ok3572-c-2026-12-16/display-stop.txt), [`display-restore.txt`](liftoff-board-sweep-ok3572-c-2026-12-16/display-restore.txt)):
- conditions before: 14:29:59Z
- weston stopped by the guard: 14:30:03Z (`DISPLAY-GUARD stopped init.d/S49weston`, `stop exit 0`, `weston: not running`; `crtc[94]` and `crtc[141]` then `enable=0 active=0`)
- sweep start 14:30:06Z, sweep end 14:32:47Z, `total=161s`
- DRM state after the runs: 14:34:06Z. Both CRTCs were still `enable=0 active=0`, so the `TEST_ONLY` modesets changed no state. No `driver_real` / `liftoff-crosscheck` process was left ([`drm-state-after-runs.txt`](liftoff-board-sweep-ok3572-c-2026-12-16/drm-state-after-runs.txt))
- weston restored: 14:34:07Z (`DISPLAY-GUARD restored init.d/S49weston active`, `restore exit 0`, `pidof weston: 10292`, `guard directory removed`; `crtc[94]` and `crtc[141]` `enable=1 active=1`; `clients`: `weston 10292 … master y`)

Per chunk (start, end, the wrapper's verdict line; `session-log.txt` and `<chunk>/script-stdout.txt`):

| chunk | frames | start-end (2026-12-17, UTC) | wrapper exit | verdict |
| --- | --- | --- | --- | --- |
| `fill.00` | 7 | 14:30:06-14:30:13 | 0 | `restore: ok run: ok` |
| `tie.00` | 12 | 14:30:14-14:30:21 | 0 | `restore: ok run: ok` |
| `scale.00` | 12 | 14:30:21-14:30:29 | 0 | `restore: ok run: ok` |
| `alpha0.00` | 21 | 14:30:29-14:30:36 | 0 | `restore: ok run: ok` |
| `fmt.00` | 78 | 14:30:37-14:30:44 | 0 | `restore: ok run: ok` |
| `rand.00` | 33 | 14:30:44-14:32:01 | 0 | `restore: ok run: ok` |
| `rand.01` | 35 | 14:32:02-14:32:09 | 0 | `restore: ok run: ok` |
| `rand.02` | 32 | 14:32:09-14:32:16 | 0 | `restore: ok run: ok` |
| `rand.03` | 40 | 14:32:16-14:32:23 | 0 | `restore: ok run: ok` |
| `rand.04` | 34 | 14:32:24-14:32:31 | 0 | `restore: ok run: ok` |
| `rand.05` | 26 | 14:32:31-14:32:39 | 0 | `restore: ok run: ok` |
| `zperm.00` | 136 | 14:32:39-14:32:47 | 0 | `restore: ok run: ok` |

`rand.00` took 77 s of wall time against 7-8 s for every other chunk. A read of the board at 14:31:48Z showed its `liftoff.out` complete (`done frames=33`), no `result.txt` yet and no `driver_real` or `liftoff-crosscheck` process running. So the delay fell between the two programs or in the copy steps of the runner. The cause is not measured. Every `script-stderr.txt` and `crosscheck.err` is empty. Every `summary.txt` has `STEP driver_real exit=0`, `STEP liftoff-crosscheck exit=0` and `CLEANUP: board work directory removed`. After each chunk the host check printed `leftover: none`.

Final lines of the last wrapper call (`zperm.00/script-stdout.txt`), which are the same for every chunk:

```
restore: ok
run: ok
```

## 4. Class counts per family and planner (observed (ok3572-c, 2026-12-17))

`python3 -I scripts/liftoff-real-table.py --summary --board ok3572-c <12 result.txt>` ([`real-table-summary.md`](liftoff-board-sweep-ok3572-c-2026-12-16/real-table-summary.md), "Summary of 12 file(s), 466 frames"). The class is the `real` agreement class, Rust `advise` against libliftoff on the device:

| family | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | liftoff-timeout | total |
|---|---|---|---|---|---|
| alpha0 | 21 | 0 | 0 | 0 | 21 |
| fill | 7 | 0 | 0 | 0 | 7 |
| fmt | 35 | 34 | 9 | 0 | 78 |
| rand | 113 | 87 | 0 | 0 | 200 |
| scale | 12 | 0 | 0 | 0 | 12 |
| tie | 12 | 0 | 0 | 0 | 12 |
| zperm | 136 | 0 | 0 | 0 | 136 |
| total | 336 | 121 | 9 | 0 | 466 |

`liftoff-timeout` counts frames with `liftoff_apply_ns >= 100000000`. The column was computed from the result files, because the table script has no such class (read from source, [the baseline](liftoff-sweep-baseline-rk-stm-2026-12-16.md) §6). No frame qualifies.

**Per planner.**

| planner | frames with a request | skipped before a request | accept | reject |
| --- | --- | --- | --- | --- |
| Rust `advise` | 9 (`fmt.0004-0007`, `0010`, `0016-0019`) | 457 (`skipped=buffer-N-not-made`) | 9 | 0 |
| Rust `engine` (plan/validate) | 9, the same frames | 457 | 9 | 0 |
| libliftoff (`driver_real`) | 345 | 121 (81 `skipped:unsupported-format`, 40 `skipped:unsupported-modifier`) | 345 | 0 |

**Why the Rust side skips** (observed (ok3572-c, 2026-12-17) for the notes, read from source for the cause). Each `result.txt` carries `# note: buffer N not made: <reason>` lines. Over all 12 files the buffers not made were of these kinds (the `(format, modifier)` taken from the chunk's `buffer` line): XR30 linear 134 notes, then RG24, AB15, YVYU, YU10, NV42, YU08, XR15, VU30, VU24, AR30, AB30, YUYV, VYUY, NV24, NV15, BG24, XB30, XB15, UYVY, BG16, AR15 linear, the `0x800000000000022` variants of XR30, XB30, AR30, AB30 (`unsupported dumb buffer format`), XR24 and AR24 with `0x800000000000022` (`dumb buffers are linear`), and NV20 and NV30 (`unknown fourcc`). `crates/composition-drm/src/lib.rs` `create_dumb_buffer` accepts only `Rgb565`, `Xrgb8888`, `Argb8888`, `Xbgr8888` and `Abgr8888`, linear (read from source). `src/real.rs` `add_buffer` routes the two-plane NV12/NV21/NV16/NV61 through an R8 dumb buffer and every other format through `create_dumb_buffer` (read from source). In a frame, one buffer that cannot be made skips the whole frame on the Rust side. The C driver makes more formats as dumb buffers (its list is in `c/real/PROTOCOL-real.md`), and so it ran 345 frames.

**libliftoff placements per family** (observed (ok3572-c, 2026-12-17); counted from `liftoff_placed=n/t` in the result files, where "all" is n = t, "partial" is 0 < n < t, and "none" is n = 0, which means every layer is in the composition layer):

| family | ran | accept, all on planes | accept, partial | accept, none on planes | reject | skipped (format / modifier) |
| --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 21 | 0 | 15 | 6 | 0 | 0 / 0 |
| fill | 7 | 4 | 3 | 0 | 0 | 0 / 0 |
| fmt | 44 | 41 | 0 | 3 | 0 | 22 / 12 |
| rand | 113 | 49 | 57 | 7 | 0 | 59 / 28 |
| scale | 12 | 10 | 0 | 2 | 0 | 0 / 0 |
| tie | 12 | 12 | 0 | 0 | 0 | 0 / 0 |
| zperm | 136 | 64 | 72 | 0 | 0 | 0 / 0 |
| total | 345 | 180 | 147 | 18 | 0 | 81 / 40 |

On `fill`, libliftoff placed at most 3 layers when a frame had 5-7 layers (`fill.0004`-`0006`: `placed=3/n` on planes 149, 167 and 184, the rest composed with `comp=59`). With 4 layers it placed all 4 (planes 59, 149, 167, 184). The cursor plane 77 was never used for a 1920x1080 `fill` layer. This agrees with the `Invalid source … at Cursor0` lines (§5), which is inferred.

## 5. Kernel refusals of each planner's final request (observed (ok3572-c, 2026-12-17))

`liftoff-real-table.py --summary`, sections "Kernel refusals of each planner's final request, per family" and "… per file": **"No planner's final request was refused."** That covers:
- the Rust planners (`real`: `advise` and `engine`), on their 9 final requests: all `accept`;
- libliftoff (`driver_real`), on its 345 final `TEST_ONLY` requests: all `verdict=accept`, with no `reject:EINVAL` or other errno in any `liftoff.out`.

Frames skipped before a request (Rust 457, libliftoff 121) made no final request, so they cannot have been refused.

**Kernel log of the session** ([`dmesg-session.txt`](liftoff-board-sweep-ok3572-c-2026-12-16/dmesg-session.txt), the lines from the session's start, 2 335 lines by `wc -l`; 2 322 of them match `grep -c vop2_plane_atomic_check`). They come from intermediate `TEST_ONLY` tests, not from final requests, since every final request was accepted. Counted with the sizes normalised:

| kernel line (`vop2_plane_atomic_check *ERROR*`) | count |
| --- | --- |
| `Invalid source: WxH. max input: 256x256 at Cursor0` | 1 788 |
| `Unsupported linear rotation(17) format at Cluster0-win0` | 276 |
| `Unsupported linear rotation(17) format at Cluster1-win0` | 213 |
| `Invalid size: … min size is … at Esmart0-win0` | 15 |
| `Invalid size: … min size is … at Msmart0-win0` | 12 |
| `Invalid size: … min size is … at Cluster1-win0` | 12 |
| `Invalid size: … min size is … at Cluster0-win0` | 6 |

The other 13 lines (`grep -v vop2_plane_atomic_check … | wc -l`) are weston's restart (VP0 HDMI and VP1 DSI enable, PLL and TMDS lines).

Reading (inferred): rotation value 17 is `DRM_MODE_ROTATE_0 | DRM_MODE_REFLECT_X` (`flip_h`) in the uapi bit layout. The kernel refuses it on the Cluster planes for a linear buffer. The probe-based topology lists `flip_h` for those planes (the baseline §7: 102 generated layers with `flip_h`), so the fake model takes them as possible. libliftoff then moves such layers to another plane or to the composition layer. Which planner would hit this on its final request cannot be said for the Rust side, because it ran no frame with a flip.

## 6. Timeouts and chunks not run (observed (ok3572-c, 2026-12-17))

- Chunks that hit the 600 s wall-clock limit: **none**. The watchdog never fired: every chunk ended before 585 s, and no `watchdog-*` file was written.
- Chunks not run because of the 90-minute cap: **none**. The sweep took 161 s.
- Frames with `apply_ns >= timeout_ns` (`liftoff-timeout`): **none**. libliftoff `apply_ns` over the 345 frames: median 1 025 880 ns (the 173rd of the 345 sorted values), p99 about 14.6 ms, max 14 683 410 ns (`zperm.0108`).

## 7. Fake-model prediction next to the board result

`python3 -I scripts/liftoff-sweep-vs-fake.py --model full --predicted <12 run outputs> --board <12 result.txt>` and the same with `--model structural` ([`sweep-vs-fake-full.md`](liftoff-board-sweep-ok3572-c-2026-12-16/sweep-vs-fake-full.md), [`sweep-vs-fake-structural.md`](liftoff-board-sweep-ok3572-c-2026-12-16/sweep-vs-fake-structural.md)). The predictions are `liftoff-crosscheck run <original chunk> --driver <fake driver>` on each original chunk file, without the opt-ins (observed host (2026-12-17)). Their `full` totals are both-accept 270, both-reject 174 and core-only 22, the baseline §5 figures. The tool joined all 466 frames. Because the Rust side planned only 9 frames, its group comparison is not informative: 457 frames differ in group only because the board class is `not-compared`.

A more useful view sets the fake model's class (setting `full`) beside **libliftoff's board answer**. I joined the two by frame name from the same files (observed (ok3572-c, 2026-12-17) for the columns, observed host (2026-12-17) for the rows):

| predicted (fake, full) | accept, all on planes | accept, partial | accept, none on planes | skipped:unsupported-format | skipped:unsupported-modifier | total |
|---|---|---|---|---|---|---|
| both-accept | 180 | 28 | 7 | 37 | 18 | 270 |
| both-reject | 0 | 112 | 7 | 38 | 17 | 174 |
| core-only | 0 | 7 | 4 | 6 | 5 | 22 |

Reading (inferred):
- **both-reject on the fake model becomes `accept` with some layers composed on the board.** These are mostly `zperm` and `rand` frames with more layers than planes. The fake driver sets no composition layer (the baseline §5), while the board run had `liftoff-composition-layer on`. The difference is the opt-in, not the kernel.
- **35 frames predicted both-accept** got fewer layers on planes on the board (28 partial, 7 none). On the fake model both planners accepted these frames. On the board some candidate placements were refused by the kernel (the §5 lines: cursor size limit, `flip_h` on linear Cluster buffers, minimum size), and libliftoff composed those layers instead. These are the frames where the probe-based topology is more permissive than the VOP2 driver (inferred).
- **No predicted class meets a kernel refusal of a final request**, because there was none.

## 8. Comparison with the board's 35-frame page

The board's latest 35-frame page is [`liftoff-board-ok3572-c-2026-12-15-afbc-comp.md`](liftoff-board-ok3572-c-2026-12-15-afbc-comp.md). The comparable run there is its linear control `modeset-comp-linear`, which used the same two opt-ins and no AFBC modifier.

| point | 35 hand-made frames, `modeset-comp-linear` (observed (ok3572-c, 2026-12-15)) | 466 generated frames, this page (observed (ok3572-c, 2026-12-17)) |
| --- | --- | --- |
| commit, libliftoff | `e8da06c7c326`, c4226a7 | `ca922954236b`, c4226a7 |
| opt-ins | composition layer, modeset | the same |
| iterations | 100 | 10 |
| classes | `advise-more-planes=1 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=32` | `not-compared(advise-skipped)=336 not-compared(liftoff-skipped)=121 same-split=9` |
| Rust planners ran (2026-12-15 / 2026-12-17) | 35 of 35 frames | 9 of 466 frames |
| libliftoff ran | 34 of 35 (frame 29 `skipped:unsupported-format`) | 345 of 466 |
| final requests refused by the kernel | none | none |
| kernel log | 66 `Invalid source … at Cursor0` lines over that page's four runs; no rotation line (counted in its `dmesg-session.txt`) | 1 788 `Invalid source … at Cursor0`, **489 `Unsupported linear rotation(17)` at Cluster0/1**, 45 `Invalid size … min size` |
| max libliftoff `apply_ns` (2026-12-15 / 2026-12-17) | 35 031 101 ns | 14 683 410 ns |
| `restore` / `run` | `ok` / `ok` | `ok` / `ok` on all 12 chunks |

What the generated set adds on this board (inferred from the two columns): it reaches two kernel refusals that the 35 hand-made frames never triggered, `flip_h` on linear buffers on the Cluster planes and the minimum source/destination size on four planes. It also confirms that no final request of libliftoff is refused over a much larger input. It does **not** add a Rust-against-libliftoff comparison: the hand-made frames use XR24/AR24 buffers that the Rust side can make, the generated ones mostly do not.

## 9. Host baseline check (observed host (2026-12-17) against read from source)

- Frame counts per family (alpha0 21, fill 7, fmt 78, rand 200, scale 12, tie 12, zperm 136; 466) equal the baseline §3/§4.
- The C driver's skips total 121 against the baseline §7 prediction of 121 (85 format + 36 modifier-only). The split differs: the board printed 81 `unsupported-format` and 40 `unsupported-modifier`, while the baseline counted the format first. The likely reason is that `driver_real` checks the modifier before the format for some buffers, which is inferred and not traced in `driver_real.c`. The set of skipped frames is not compared frame by frame here.

## 10. Final restore (step 4), observed (ok3572-c, 2026-12-17)

After the page's data had been fetched, the board was read once more over ssh (§3 for the guard output). Weston `/usr/bin/weston` runs again as pid 10292, started by `S49weston` through the guard, and holds DRM master. `crtc[94]` and `crtc[141]` are `enable=1 active=1`. `pidof driver_real liftoff-crosscheck` finds nothing. No `liftoff-board.*` or `display-guard.*` directory is left in `/tmp` ([`final-restore.txt`](liftoff-board-sweep-ok3572-c-2026-12-16/final-restore.txt), 14:37:24Z).

A later read-only check (observed (ok3572-c, 2026-12-17), 23:12Z, during the correction of this page) found the same state. Weston pid 10292 was running, with `etime` 08:38:34, and both CRTCs were `enable=1 active=1`. No `driver_real`, `liftoff-crosscheck` or `real` process and no `liftoff-board.*` or `display-guard.*` directory was left. Nothing was killed or restarted. No sweep was run again.

restore: ok

The board was not rebooted. Nothing was flashed. No boot configuration was changed, and the KVM power resource was not used.

## 11. Caveats

- One boot, one kernel (6.12.58) and one session. Timings use `--iterations 10` and are not a benchmark.
- The runner replaces the board login's host part with `<board>` in everything it fetches. Because that host part is also part of the topology name, the topology name appears as `rk3572-<board>` inside the `origin` lines of the raw `result.txt` files. This changes no value.
- The Rust side's buffer support (§4) limits what this sweep can compare. It is a limit of the harness on this topology, not a board result.
- This page stays portability evidence for WP5-04. No M1, M2 or M3 claim is made, and no milestone is claimed.

**Correction (2026-12-17).** An earlier draft of this page gave 2 336 both for the kernel log's error lines and for all its lines, with 14 other lines, and the libliftoff median `apply_ns` as 1 005 339 ns, which is the 172nd value and not the median. The counts above are recounted from the committed raw files with the commands named in §5 and §6. The XR30 and other note counts in §4 were checked against chunk files regenerated on the host. Their sha256 values equal those in `chunks.sha256.txt` (observed host (2026-12-17)).

Sources: `tools/liftoff-crosscheck/src/sweep.rs`, `src/real.rs`, `crates/composition-drm/src/lib.rs`, `tools/liftoff-crosscheck/notes/frame-generator.md` §11, `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`, `scripts/liftoff-board-run-README.md`, `scripts/liftoff-board-sweep-README.md`, [the baseline](liftoff-sweep-baseline-rk-stm-2026-12-16.md) and the 35-frame page linked in §8.
