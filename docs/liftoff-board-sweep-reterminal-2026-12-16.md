# Generated sweep frames on the reTerminal CM4 (BCM2711, vc4), TEST_ONLY, plain and comp, 2026-12-16

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page submits the generated sweep frames of the reTerminal topology (`tools/liftoff-crosscheck/topologies/bcm2711-reterminal.xcheck`, 852 frames in 22 chunk files) to the Seeed reTerminal (Compute Module 4, vc4 KMS), `TEST_ONLY` only, through the Rust planners (`liftoff-crosscheck real`) and the C `driver_real` (libliftoff c4226a7). It is the reTerminal item of WP5-04 "the generated frames on a board" (`docs/open-issues.md`) and replaces an earlier attempt on this board that never finished. The page name carries the plan's date 2026-12-16; the board work ran on **2026-12-17** (UTC), so every board observation is tagged `observed (reterminal, 2026-12-17)`.

**It is portability evidence only, outside milestones M1-M3. No M1, M2 or M3 claim is made, and no hardware milestone is claimed.** Only `TEST_ONLY` commits were sent; nothing was committed to the display.

Tags: **observed (reterminal, 2026-12-17)** for board results; **observed host (2026-12-17)** for host runs of this page; **read from source** for what is read in a named file; **inferred** for an own conclusion.

**Verdict lines.** Both passes ended with `restore: ok` and `run: ok` (§3); no chunk hit the wall-clock limit and none was left unrun. **`restore: ok`**: the board was found and left with no harness process, no work directory and its display unit (`slint-launcher`) inactive and disabled, as the 35-frame page found it (§2).

Raw files are in `liftoff-board-sweep-reterminal-2026-12-16/`:
- `run-plain/<chunk>/` and `run-comp/<chunk>/`: the runner's fetched files per chunk (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`), plus `sweep-stdout.txt`, `sweep-stderr.txt` and `sweep-exit.txt` of `scripts/liftoff-board-sweep.sh` per pass;
- `conditions-before.txt`, `conditions-after.txt`, `restore.txt`: read-only board state and the restore record (steps 0 and 4);
- `real-table-summary-plain.md`, `real-table-summary-comp.md`: `scripts/liftoff-real-table.py --summary`;
- `vs-fake-{full,structural}-{plain,comp}.md`: `scripts/liftoff-sweep-vs-fake.py`;
- `timeouts.py`, `timeouts.md`: the `liftoff-timeout` split of §4;
- `session.sh`: the exact host-side session, the bounds included.

No generated frame file is in the repository: the chunk files stayed in the task's scratch directory and are identified by their sha256 (§1). Board outputs went through the runner's scrub and `scripts/redact-board-log.sh`; the directory and chunk names carry the topology name `bcm2711-reterminal`, the board name used throughout the repository.

## 1. Frames, builds and options (2026-12-17)

| item | value |
|---|---|
| Repository commit | `ca922954236b` (the integration tip this item started from; read from `git log`) |
| Generator | `liftoff-crosscheck sweep topologies/bcm2711-reterminal.xcheck --driver <fake driver> --out $TMPDIR/sweep --frame-budget-ms 1000`, seed and samples at their defaults (`GEN_VERSION=1`, `seed=0x5eed11f70ffc4226 samples=200`, read from the chunk headers); stopped once the chunk files were written (they are written before the comparison, read from `src/main.rs` per the baseline page) |
| Check against the baseline | all 22 chunk files match the sha256 and the `grep -c '^frame '` counts of [`liftoff-sweep-baseline-bcm-2026-12-16.md`](liftoff-sweep-baseline-bcm-2026-12-16.md) §3.3, same topology name `bcm2711-reterminal`: fill 16, zperm 500, fmt 64, scale 12, tie 12, alpha0 48, rand 200, total 852 (observed host (2026-12-17)) |
| plain pass | the chunk files unchanged (copies with the same sha256) |
| comp pass | copies with one line `liftoff-composition-layer on` right after `origin` and before the first `frame` (checked: exactly once per file) |
| Opt-ins | as on the latest reTerminal 35-frame page [`liftoff-board-reterminal-2026-12-15.md`](liftoff-board-reterminal-2026-12-15.md): composition layer in the comp pass only; **no `liftoff-modeset`** (that page did not use it; both CRTCs were active then and now, §2) |
| driver_real | `build-liftoff-aarch64.sh` cross mode, libliftoff c4226a7, libdrm-2.4.123 (`25dec5b9`), static aarch64 (observed host (2026-12-17)) |
| liftoff-crosscheck | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static |
| Runner | `scripts/liftoff-board-sweep.sh` over `scripts/liftoff-board-run.sh`, both unchanged: `--device /dev/dri/card0 --iterations 10 --timeout-ns 50000000`, `BOARD_SUDO="sudo -n"`, no `--display-unit` (no unit active) |
| Per-frame bound | `--timeout-ns 50000000` (50 ms) to `driver_real` (libliftoff's `apply` deadline; read from `PROTOCOL-real.md`) |
| Per-chunk bound | host: the runner under `timeout -k 20 600`; board: the two binaries run under `timeout -k 10 400` (driver_real) and `timeout -k 10 150` (liftoff-crosscheck) through self-extracting stand-ins (`session.sh`) |
| Total cap | no chunk is started after T0 + 90 min, T0 = 14:20:34Z; split: plain may start chunks until T0 + 45 min, comp until T0 + 90 min. Used: plain 14:20Z to 14:24Z, comp 14:26Z to 14:31Z (`header.txt`, observed (reterminal, 2026-12-17)) |
| Iterations | 10 (the runner default), not the 100 of the 35-frame page: no timing claim is made here, and the bound was on run time |
| `real` header | `driver vc4`, `kernel Linux 6.12.47+rpt-rpi-v8 aarch64`, `scaling=` `none` for all 16 planes, `device-outputs: 102,90`, `device-planes: 79,91,127,138,149,160,171,182,193,204,215,226,237,248,677,688` (observed (reterminal, 2026-12-17)), the same plane list and scaling as on the 35-frame page |

## 2. Restore first, and the board after (observed (reterminal, 2026-12-17))

- **Step 0 (14:17Z to 14:20Z)**: no `driver_real`, `liftoff-crosscheck` or `real` process and no `/tmp/liftoff-board.*` directory was left by the cancelled earlier attempt; nothing had to be killed. The 35-frame page found no display unit active (its §3.1: all units `inactive`, the Slint launcher included). Found the same now: `slint-launcher` `inactive`, `disabled`; no `weston` unit; `display-manager` `inactive`; `getty@tty1` `active`; no process on `/dev/dri/*`. The launcher is stopped and disabled on purpose by the board's owner so that work can take DRM master, so it was **not** started; the state found is the state to restore.
- **Step 4 (14:31Z)**: the same: 0 harness processes, no work directory, `slint-launcher` `inactive` / `disabled`, `getty@tty1` `active`, DSI-1 and HDMI-A-1 `connected`, HDMI-A-2 `disconnected`. `diff conditions-before.txt conditions-after.txt` shows only the date, uptime, load average and current CPU frequency.
- Display unit state after the run: **`slint-launcher` inactive (disabled), as found** (`conditions-after.txt`).

restore: ok

## 3. Verdict lines (observed (reterminal, 2026-12-17))

Each of the 22 chunks of each pass printed `restore: ok` and `run: ok` with runner exit 0; host wall time per chunk 8 to 22 s (plain) and up to 23 s (comp), 268 s and 221 s summed (observed (reterminal, 2026-12-17), `HOST-WALL` lines). No `HOST-TIMEOUT` and no `NOT-RUN` line: **no chunk timed out and every chunk was run**. `sweep-stderr.txt` is empty in both passes.

Final lines of `scripts/liftoff-board-sweep.sh`, **plain** (`run-plain/sweep-stdout.txt`, `exit 0`):

```
restore: ok
run: ok
```

**comp** (`run-comp/sweep-stdout.txt`, `exit 0`):

```
restore: ok
run: ok
```

## 4. Class counts per family, planner and pass (observed (reterminal, 2026-12-17))

### 4.1 `real` classes as the tool prints them (2026-12-17)

From `scripts/liftoff-real-table.py --summary` (`real-table-summary-*.md`). The class compares Rust `advise` with libliftoff on this kernel.

**plain**

| family | advise-more-planes | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|---|---|
| alpha0 | 22 | 0 | 0 | 0 | 26 | 48 |
| fill | 12 | 0 | 0 | 0 | 4 | 16 |
| fmt | 0 | 0 | 22 | 24 | 18 | 64 |
| rand | 2 | 23 | 31 | 139 | 5 | 200 |
| scale | 0 | 12 | 0 | 0 | 0 | 12 |
| tie | 0 | 0 | 0 | 0 | 12 | 12 |
| zperm | 442 | 0 | 0 | 0 | 58 | 500 |
| total | 478 | 35 | 53 | 163 | 123 | 852 |

**comp**

| family | advise-more-planes | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|---|---|
| alpha0 | 26 | 2 | 0 | 0 | 20 | 48 |
| fill | 12 | 2 | 0 | 0 | 2 | 16 |
| fmt | 0 | 0 | 22 | 24 | 18 | 64 |
| rand | 0 | 17 | 31 | 139 | 13 | 200 |
| scale | 0 | 12 | 0 | 0 | 0 | 12 |
| tie | 8 | 0 | 0 | 0 | 4 | 12 |
| zperm | 388 | 108 | 0 | 0 | 4 | 500 |
| total | 434 | 141 | 53 | 163 | 61 | 852 |

### 4.2 With the libliftoff timeouts counted apart (2026-12-17)

A frame whose `liftoff_apply_ns` is at least the run's `timeout_ns` (50000000, from `header.txt`) is counted as **`liftoff-timeout`** and not as compared, as the baseline page §5 recommends: its libliftoff placement is a cut-off search (read from source: `alloc.c` keeps the best allocation found at the deadline; `real.rs` `classify` does not read `apply_ns`). No margin was used: the largest apply time was 50.30 ms (plain) and 50.67 ms (comp), and the slowest frame below the bound took 17.98 ms (plain) and 18.62 ms (comp), far from it (observed (reterminal, 2026-12-17)). From `timeouts.py` / `timeouts.md`:

| family | frames | plain: liftoff-timeout | plain: same-split | plain: liftoff-more-planes | plain: not-compared (skipped) | comp: liftoff-timeout | comp: same-split | comp: liftoff-more-planes | comp: not-compared (skipped) |
|---|---|---|---|---|---|---|---|---|---|
| alpha0 | 48 | 22 | 26 | 0 | 0 | 28 | 20 | 0 | 0 |
| fill | 16 | 12 | 4 | 0 | 0 | 14 | 2 | 0 | 0 |
| fmt | 64 | 0 | 18 | 0 | 46 | 0 | 18 | 0 | 46 |
| rand | 200 | 38 | 5 | 14 | 143 | 48 | 5 | 5 | 142 |
| scale | 12 | 0 | 0 | 12 | 0 | 0 | 0 | 12 | 0 |
| tie | 12 | 0 | 12 | 0 | 0 | 8 | 4 | 0 | 0 |
| zperm | 500 | 442 | 58 | 0 | 0 | 496 | 4 | 0 | 0 |
| total | 852 | 514 | 123 | 26 | 189 | 594 | 53 | 17 | 188 |

Readings (observed (reterminal, 2026-12-17) unless tagged):
- **Every `advise-more-planes` frame of both passes is a `liftoff-timeout` frame**; no compared frame has `advise-more-planes`. So on this board, with a 50 ms bound, libliftoff never placed fewer layers than `advise` in a search that finished.
- By layer count (plain): every frame of 1 to 4 layers finished under 50 ms; from 5 layers on most frames hit the bound (5 layers: 20 of 31; 16 layers: 65 of 104). In the comp pass the bound is reached from 3 layers on (3 layers: 26 of 32; 4 layers: 52 of 56). The 35-frame page saw the same growth with a 60 s bound: libliftoff `apply` 263 ms for 5 layers plain, 1.18 s for 4 layers comp (observed (reterminal, 2026-12-15)).
- The compared frames are all `same-split` or `liftoff-more-planes`. `liftoff-more-planes` that finished: the 12 `scale` frames in both passes (every plane is `scaling=none` for the Rust side, libliftoff places the scaled layer) and 14 / 5 `rand` frames (scaling or rotation in the frame, per the engine's `SCALING` and `TRANSFORM` reasons in §5).
- Not compared because a buffer could not be made: `fmt` 46 and `rand` 142 / 143 frames. The Rust side makes no dumb buffer for 23 of the 33 `fmt` formats (`buffer N not made: unsupported dumb buffer format`; for example BG16, AR15, XR15, RG24, BG24, the YUV formats except NV12/NV21/NV16/NV61, and the 10-bit and 12-bit RGB formats), and libliftoff skips frames with `skipped:unsupported-format` (163 frames in both passes). A `rand` frame with any such buffer is not compared; that is why 139 of 200 `rand` frames are `not-compared(liftoff-skipped)`.

## 5. Kernel refusals of each planner's final request (observed (reterminal, 2026-12-17))

The final request of each planner was checked for every frame of both passes (`real-table-summary-*.md`, section "Kernel refusals of each planner's final request"; `timeouts.md`):

| planner | plain: refused by the kernel | plain: static refusal | comp: refused by the kernel | comp: static refusal |
|---|---|---|---|---|
| `real` advise (Rust) | 0 | 0 | 0 | 0 |
| `real` engine plan/validate (Rust) | 0 | 149 | 0 | 149 |
| libliftoff (`driver_real`) | 0 | 0 (163 skipped, not submitted) | 0 | 0 (163 skipped) |

- **No planner's final `TEST_ONLY` request was refused by the kernel**, in either pass. `advise_refusals` and `engine_refusals` (refusals of intermediate `TEST_ONLY` requests) are `-` for every frame.
- The 149 engine rejections are `NoPlane{...}` with the same text in `plan=`: the engine found no plane before any kernel request (read from the result lines; that `NoPlane` is a planning result and not an errno is read from the `plan=` / `engine=` pairing). Reasons: `OUTPUT|IN_USE` (more layers than the 14 planes of output 102: zperm 108, alpha0 2, fill 2 in both passes), `OUTPUT|SCALING` (scale 12, rand 8), `OUTPUT|TRANSFORM` (rand 12) and `OUTPUT|SCALING|TRANSFORM` (rand 5). The full table per refusal text and family is in `real-table-summary-plain.md` and `real-table-summary-comp.md` (identical in both passes).
- The libliftoff verdict is `accept` for every frame it did not skip, in both passes; on timeout frames that is the accept of a partial allocation (§4.2).

## 6. Fake-model prediction next to the board (observed host (2026-12-17) and observed (reterminal, 2026-12-17))

The prediction is `liftoff-crosscheck run <chunk> --driver <fake driver> --frame-budget-ms 1000` per chunk file on the host (the input `scripts/liftoff-sweep-vs-fake.py` needs; read from its README), joined by frame name with the board's `result.txt`. All 852 board frames have a prediction. Model setting `full`, board plain pass (`vs-fake-full-plain.md`):

| family | predicted | board: same-split | board: advise-more-planes | board: liftoff-more-planes | board: not-compared (skipped) |
|---|---|---|---|---|---|
| alpha0 | both-accept 41 | 26 | 15 | 0 | 0 |
| alpha0 | both-reject 2 | 0 | 2 | 0 | 0 |
| alpha0 | timeout:liftoff 5 | 0 | 5 | 0 | 0 |
| fill | both-accept 14 | 4 | 10 | 0 | 0 |
| fill | both-reject 2 | 0 | 2 | 0 | 0 |
| fmt | both-accept 64 | 18 | 0 | 0 | 46 |
| rand | both-accept 22 | 5 | 1 | 3 | 13 |
| rand | both-reject 68 | 0 | 0 | 18 | 50 |
| rand | timeout:liftoff 110 | 0 | 1 | 2 | 107 |
| scale | both-reject 12 | 0 | 0 | 12 | 0 |
| tie | both-accept 12 | 12 | 0 | 0 | 0 |
| zperm | both-accept 241 | 58 | 183 | 0 | 0 |
| zperm | both-reject 20 | 0 | 20 | 0 | 0 |
| zperm | timeout:liftoff 239 | 0 | 239 | 0 | 0 |

- The coarse groups (accept / reject / split) differ on 410 frames with the `full` setting and 390 with `structural`, in both passes (`vs-fake-*.md`). Most of them are frames the model could not compare (`not-compared(timeout:liftoff)` on the host) or frames the model rejects (`both-reject`) that the board accepts with composition: Rust `advise` composes the layers it cannot place, so its final request is accepted, and the model's `both-reject` describes the uncomposed request (inferred from the definitions in the `liftoff-sweep-vs-fake.py` README).
- The fake model does not know that the Rust side cannot make dumb buffers in 23 formats, nor libliftoff's `unsupported-format` skip on this kernel: `fmt` is `both-accept` 64 on the host, 46 not compared on the board.
- `scale`: model `full` says `both-reject` 12, `structural` says `liftoff-only` 12 (baseline page §4.3, read from that page); the board says `liftoff-more-planes` 12 (libliftoff places the scaled layer, the Rust planners refuse it on `scaling=none`), the shape the baseline page §6 predicted (read from that page).
- The per-chunk host counts are not the baseline's sweep counts: `full` zperm here is accept 241, reject 20, timeout 239 against 241, 54, 205 in the baseline's single `sweep` (observed host (2026-12-16) there). The 1000 ms budget is wall time on the host, so the timeout set depends on host speed and load (read from the baseline page §7); the prediction files of this page were made with four `run` processes in parallel for the small chunks and one at a time for zperm.

## 7. Chunks that timed out or were not run (observed (reterminal, 2026-12-17))

**None.** All 22 chunks of both passes finished under the 600 s host limit (the longest took 23 s), and both passes finished long before their start deadlines (plain at about T0 + 4 min, comp at about T0 + 11 min), so no chunk was left unrun. The per-frame bound of 50 ms is what limited the libliftoff search: 514 (plain) and 594 (comp) frames reached it (§4.2).

## 8. Comparison with the reTerminal 35-frame page (2026-12-15 against 2026-12-17)

The 35-frame page is [`liftoff-board-reterminal-2026-12-15.md`](liftoff-board-reterminal-2026-12-15.md) (hand-made frames, same board, kernel `6.12.47+rpt-rpi-v8`, same 16 planes and `scaling=none`; the comp-timeout follow-up is [`liftoff-board-reterminal-comp-timeout-2026-12-15.md`](liftoff-board-reterminal-comp-timeout-2026-12-15.md)).

| | 35 frames, plain (2026-12-15) | 35 frames, comp (2026-12-15) | 852 generated, plain (2026-12-17) | 852 generated, comp (2026-12-17) |
|---|---|---|---|---|
| libliftoff bound | 60 s (default) | 60 s (default) | 50 ms | 50 ms |
| same-split | 29 | 26 | 123 | 61 (53 without timeouts) |
| liftoff-more-planes | 5 | 5 | 35 (26 without timeouts) | 141 (17 without timeouts) |
| advise-more-planes | 0 | 3 | 478 (all timeouts) | 434 (all timeouts) |
| not compared | 1 (unsupported format) | 1 | 216 | 216 |
| libliftoff at its bound | 0 | 2 (frames 15, 16) | 514 | 594 |
| kernel refusal of a final request | none stated on that page | none stated | 0 | 0 |
| verdict lines | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` |

- **The same shapes, at scale**: `liftoff-more-planes` comes from scaled layers on `scaling=none` planes (35 frames: frames 22, 23, 25, 28 and 34; here all 12 `scale` frames), and `advise-more-planes` appears only where libliftoff stopped at its bound (35 frames: frames 15 and 16 at 60 s in the comp run; here every such frame). Nothing on the generated set contradicts the 35-frame page (observed (reterminal, 2026-12-15) and observed (reterminal, 2026-12-17)).
- **New on the generated set**: (a) frames with up to 16 layers on 14 planes of output 102 make the Rust engine refuse statically with `IN_USE` (112 frames), which the 35-frame set showed once (frame 34, 16 layers, `NoPlane{layer:14;reasons:OUTPUT|IN_USE}`, observed (reterminal, 2026-12-15)); (b) 23 of 33 `fmt` formats cannot be made as dumb buffers by the Rust side and libliftoff skips `unsupported-format` frames, so 216 frames are not compared (the 35-frame set had one such frame, 29); (c) with a 50 ms bound the libliftoff search is cut off on most frames of 5 or more layers (plain) and 3 or more (comp), so this page says nothing about libliftoff's finished answer for those frames.
- The 35-frame page used 100 iterations; this page used 10, and no time is compared.

## 9. Limits (2026-12-17)

- One run per pass on one boot of one board (up 14 h at the start, not rebooted). Verdicts are observations of this kernel only.
- The 50 ms per-frame bound was chosen so the run is bounded; with it, 514 / 594 frames are `liftoff-timeout` and are not compared. Their libliftoff answer with a larger bound is **not measured**.
- Every buffer is linear (dumb); no picture was checked, nothing was committed.
- The fake-model prediction is a per-chunk host run whose timeout set depends on host load (§6).
- No `--verbose` run was made; the readings in §4.2 and §5 are from the result lines.
- Portability evidence only: these results are non-milestone and say nothing about M1, M2 or M3; no milestone is claimed.
