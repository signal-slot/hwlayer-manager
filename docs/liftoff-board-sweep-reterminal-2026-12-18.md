# Generated sweep frames on the reTerminal CM4 (BCM2711, vc4) at the 1 s libliftoff bound, TEST_ONLY, plain and comp, 2026-12-18

This page reruns the generated sweep frames of the reTerminal topology (`tools/liftoff-crosscheck/topologies/bcm2711-reterminal.xcheck`, 852 frames in 22 chunk files) on the Seeed reTerminal (Compute Module 4, vc4 KMS), `TEST_ONLY` only, through the Rust planners (`liftoff-crosscheck real`) and the C `driver_real` (libliftoff c4226a7), with a **1 s** libliftoff per-frame bound. The 2026-12-16 reTerminal sweep page [`liftoff-board-sweep-reterminal-2026-12-16.md`](liftoff-board-sweep-reterminal-2026-12-16.md) used 50 ms, while the Pi 4 sweep page [`liftoff-board-sweep-rpi4-2026-12-16.md`](liftoff-board-sweep-rpi4-2026-12-16.md) (same BCM2711 vc4) used 1 s; this rerun puts the reTerminal at the Pi 4's bound so the two can be compared class for class. Everything else is as on the 50 ms page: the same frames, opt-ins, binaries (rebuilt at the same pins) and scripts. The board work ran on 2026-12-18 (UTC).

**It is portability evidence only, outside milestones M1-M3. No M1, M2 or M3 claim is made, and no hardware milestone is claimed.** Only `TEST_ONLY` commits were sent; nothing was committed to the display.

Tags: **observed (reterminal, 2026-12-18)** for board results; **observed host (2026-12-18)** for host steps of this page; **read from source** for what is read in a named file or page; **inferred** for an own conclusion.

**Verdict lines.** Both passes ended with `restore: ok` and `run: ok`; all 22 chunks of each pass printed `restore: ok` and `run: ok` with runner exit 0, no chunk reached the 15 min chunk cap and none was left unrun (§3, observed (reterminal, 2026-12-18)). Board restore: **`restore: ok`** (§2): the board was left as found, with no harness process and no work directory, and its display unit (`slint-launcher`) inactive and disabled as the board's owner left it.

Raw files are in [`liftoff-board-sweep-reterminal-2026-12-18/`](liftoff-board-sweep-reterminal-2026-12-18/):
- `run-plain/<chunk>/` and `run-comp/<chunk>/`: the runner's fetched files per chunk (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`), plus `sweep-stdout.txt`, `sweep-stderr.txt` and `sweep-exit.txt` of `scripts/liftoff-board-sweep.sh` per pass;
- `conditions-before.txt`, `conditions-after.txt`, `restore.txt`: read-only board state and the restore record (steps 0 and 4);
- `real-table-summary-plain.md`, `real-table-summary-comp.md`: `scripts/liftoff-real-table.py --summary`;
- `vs-fake-{full,structural}-{plain,comp}.md`: `scripts/liftoff-sweep-vs-fake.py`;
- `timeouts.py`, `timeouts.md`: the `liftoff-timeout` split of §4.2, the per-frame join with the 50 ms page (§8.1) and the per-family join with the Pi 4 (§8.3);
- `session.sh`: the exact host-side session, the bounds included.

No generated frame file is in the repository: the chunk files stayed in the task's scratch directory and are identified by their sha256 (§1). Every raw file went through `scripts/redact-board-log.sh`, which changed nothing, and `scripts/check-no-board-secrets.sh -- <every raw file>` reports `clean (files)` (observed host (2026-12-18)). The directory and chunk names carry the topology name `bcm2711-reterminal`, the board name used throughout the repository.

## 1. Frames, builds and options (2026-12-18)

| item | value |
|---|---|
| Repository commit | `b134a0029047` (the `main` tip this item started from; read from `git log`) |
| Generator | `liftoff-crosscheck sweep topologies/bcm2711-reterminal.xcheck --driver /bin/false --out $TMPDIR/sweep --frame-budget-ms 1000`, seed and samples at their defaults; `sweep` writes every chunk file before the comparison starts, which then stops at the first frame (`driver exited with status 1`), as on the Pi 4 page (observed host (2026-12-18); read from source per the Pi 4 page §2) |
| Check against the baseline | `sha256sum -c` of the 22 chunk files against [`liftoff-sweep-baseline-bcm-2026-12-16.md`](liftoff-sweep-baseline-bcm-2026-12-16.md) §3.3: **22 of 22 `OK`**; `grep -c '^frame '` total 852 (fill 16, zperm 500, fmt 64, scale 12, tie 12, alpha0 48, rand 200) (observed host (2026-12-18)). So these are the same frames as on the 50 ms page |
| plain pass | the chunk files unchanged |
| comp pass | copies with one line `liftoff-composition-layer on` right after `origin` and before the first `frame` (checked: exactly once per file, observed host (2026-12-18)) |
| Opt-ins | as on the 50 ms page and the latest 35-frame page [`liftoff-board-reterminal-2026-12-15.md`](liftoff-board-reterminal-2026-12-15.md): composition layer in the comp pass only; **no `liftoff-modeset`** (both CRTCs active, §2) |
| driver_real | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh` cross mode: libliftoff c4226a7, libdrm-2.4.123 (`25dec5b9`), Ubuntu clang 18.1.3, bootstrapped GNU ld, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, static aarch64 (the build's `versions` file, observed host (2026-12-18)) |
| liftoff-crosscheck | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static (observed host (2026-12-18)) |
| Runner | `scripts/liftoff-board-sweep.sh` over `scripts/liftoff-board-run.sh`, both unchanged: `--device /dev/dri/card0 --iterations 10 --timeout-ns 1000000000`, `BOARD_SUDO="sudo -n"`, no `--display-unit` (no display unit active) |
| Per-frame bound | `--timeout-ns 1000000000` (1 s) to `driver_real` (libliftoff's `apply` deadline; read from source: `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`). `header.txt`: `ITERATIONS 10` and `timeout_ns=1000000000` in all 44 chunk runs (observed (reterminal, 2026-12-18)) |
| Per-chunk bound | host: the runner under `timeout -k 20 900` (15 min); board: `driver_real` under `timeout -k 10 780` and `liftoff-crosscheck` under `timeout -k 10 150`, through self-extracting stand-ins (`session.sh`) |
| Total cap | no chunk is started after T0 + 145 min, T0 = 2026-12-18 15:42:55Z; plain may start chunks until T0 + 70 min, comp until T0 + 145 min, so the run ends before T0 + 160 min even if the last chunk runs its full 15 min. Used: plain 15:42Z to about 15:53Z, comp about 15:53Z to 16:05Z (`header.txt` and `SESSION` lines, observed (reterminal, 2026-12-18)) |
| Iterations | 10, as on the 50 ms page; the Pi 4 page used 1. Iterations repeat only the Rust planners' timing loop (`liftoff-crosscheck real --iterations`), not libliftoff's `apply` (read from source: `scripts/liftoff-board-run.sh` passes `--iterations` only to `liftoff-crosscheck real`), so the libliftoff bound and the classes do not depend on it; no time is compared on this page |
| `real` header | `driver vc4`, `kernel Linux 6.12.47+rpt-rpi-v8 aarch64`, `scaling=none` for all 16 planes, `device-outputs: 102,90`, `device-planes: 79,91,127,138,149,160,171,182,193,204,215,226,237,248,677,688` (`real-table-summary-*.md`, observed (reterminal, 2026-12-18)), the same as on the 50 ms page |

## 2. Restore first, and the board after (observed (reterminal, 2026-12-18))

- **Step 0 (15:40Z to 15:42Z)**: no `driver_real`, `liftoff-crosscheck` or `real` process. One runner work directory was left on the board, `/tmp/liftoff-board.<random>`, with file times from 08:20Z to 08:23Z of the same day: a `driver_real` stand-in and its unpacked binary, `frames.xcheck`, `display-guard.sh`, a partial `liftoff.out` and `driver.err`, no `result.txt`. It is the leftover of an earlier, interrupted runner session on this board (inferred from its contents). It was recorded (`conditions-before.txt`, `harness-dirs`) and removed; nothing else was changed. Display: `slint-launcher` `inactive`, `disabled`; no `weston` and no `display-manager` unit; `getty@tty1` `active`; no process on `/dev/dri/*`; DSI-1 and HDMI-A-1 `connected`, HDMI-A-2 `disconnected`. This is the state of the 50 ms page and the 35-frame pages; the launcher is stopped and disabled on purpose by the board's owner so that work can take DRM master, so it was **not** started: the state found is the state to restore.
- **During the run**: every chunk printed an empty `DISPLAY-ACTIVE-UNITS:` and `mode card0-DSI-1 720x1280;mode card0-HDMI-A-1 1920x1080;` (`sweep-stdout.txt`).
- **Step 4 (16:05Z)**: 0 harness processes, no work directory, `slint-launcher` `inactive` / `disabled`, `getty@tty1` `active`, no process on `/dev/dri/*`, the connectors as before. `diff conditions-before.txt conditions-after.txt` shows only the date, uptime, load average, current CPU frequency and the removed leftover directory.
- Display unit state after the run: **`slint-launcher` inactive (disabled), as found** (`conditions-after.txt`).

restore: ok

## 3. Verdict lines (observed (reterminal, 2026-12-18))

Each of the 22 chunks of each pass printed `STEP driver_real exit=0`, `STEP liftoff-crosscheck exit=0`, `restore: ok` and `run: ok` with runner exit 0. Host wall time per chunk: 7 to 259 s (plain, 660 s summed) and 7 to 238 s (comp, 678 s summed); the longest chunks are the two `zperm` chunks of 250 frames (`HOST-WALL` lines, observed (reterminal, 2026-12-18)). No `HOST-TIMEOUT` and no `NOT-RUN` line: **no chunk reached the 15 min chunk cap and every chunk was run**. `sweep-stderr.txt` is empty and `sweep-exit.txt` is `exit 0` in both passes; every `crosscheck.err` is empty; every `driver.err` holds only the driver's two information lines (driver name, blend mode values).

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

## 4. Class counts per family, planner and pass (observed (reterminal, 2026-12-18))

### 4.1 `real` classes as the tool prints them (2026-12-18)

From `scripts/liftoff-real-table.py --summary` (`real-table-summary-*.md`, "Agreement classes per family"). The class compares Rust `advise` with libliftoff on this kernel; `real.rs` `classify` does not read `apply_ns` (read from source, per the 50 ms page §4.2).

**plain**

| family | advise-more-planes | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|---|---|
| alpha0 | 16 | 0 | 0 | 0 | 32 | 48 |
| fill | 9 | 0 | 0 | 0 | 7 | 16 |
| fmt | 0 | 0 | 22 | 24 | 18 | 64 |
| rand | 1 | 24 | 31 | 139 | 5 | 200 |
| scale | 0 | 12 | 0 | 0 | 0 | 12 |
| tie | 0 | 0 | 0 | 0 | 12 | 12 |
| zperm | 403 | 0 | 0 | 0 | 97 | 500 |
| total | 429 | 36 | 53 | 163 | 171 | 852 |

**comp**

| family | advise-more-planes | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|---|---|
| alpha0 | 18 | 2 | 0 | 0 | 28 | 48 |
| fill | 9 | 2 | 0 | 0 | 5 | 16 |
| fmt | 0 | 0 | 22 | 24 | 18 | 64 |
| rand | 0 | 23 | 31 | 139 | 7 | 200 |
| scale | 0 | 12 | 0 | 0 | 0 | 12 |
| tie | 2 | 0 | 0 | 0 | 10 | 12 |
| zperm | 347 | 108 | 0 | 0 | 45 | 500 |
| total | 376 | 147 | 53 | 163 | 113 | 852 |

### 4.2 Class counts with the libliftoff timeouts apart (2026-12-18)

A frame whose `liftoff_apply_ns` is at least the run's `timeout_ns` (1000000000, from `header.txt`) is counted as **`liftoff-timeout`** and not as compared, with the same rule as the 50 ms page §4.2 (timeout first, whatever `real` printed): its libliftoff placement is the best allocation found at the deadline (read from source: `alloc.c`, per the baseline page §5). No margin was used: the largest apply time was 1000.29 ms (plain) and 1000.45 ms (comp), and the slowest frame below the bound took 784.85 ms (plain) and 928.87 ms (comp) (observed (reterminal, 2026-12-18)). From `timeouts.py` / `timeouts.md`:

| family | frames | plain: liftoff-timeout | plain: same-split | plain: liftoff-more-planes | plain: not-compared (skipped) | comp: liftoff-timeout | comp: same-split | comp: liftoff-more-planes | comp: not-compared (skipped) |
|---|---|---|---|---|---|---|---|---|---|
| alpha0 | 48 | 16 | 32 | 0 | 0 | 18 | 28 | 2 | 0 |
| fill | 16 | 9 | 7 | 0 | 0 | 9 | 5 | 2 | 0 |
| fmt | 64 | 0 | 18 | 0 | 46 | 0 | 18 | 0 | 46 |
| rand | 200 | 30 | 5 | 20 | 145 | 38 | 5 | 14 | 143 |
| scale | 12 | 0 | 0 | 12 | 0 | 0 | 0 | 12 | 0 |
| tie | 12 | 0 | 12 | 0 | 0 | 2 | 10 | 0 | 0 |
| zperm | 500 | 403 | 97 | 0 | 0 | 401 | 45 | 54 | 0 |
| total | 852 | 458 | 171 | 32 | 191 | 468 | 111 | 84 | 189 |

Readings (observed (reterminal, 2026-12-18) unless tagged):
- **Every `advise-more-planes` frame of both passes is a `liftoff-timeout` frame** (429 of 429 plain, 376 of 376 comp): as at 50 ms, libliftoff never placed fewer layers than `advise` in a search that finished, now with a 20 times larger bound.
- **Frames at the bound, by layer count.** Plain: none of 1 to 5 layers; from 6 layers on a growing share (6 layers 13 of 36, 8 layers 33 of 41, 10 layers 41 of 46, 16 layers 65 of 104). Comp: none of 1 to 3 layers; 4 layers 23 of 56, 5 layers 11 of 31, 7 layers 32 of 35, but **fewer at 15 and 16 layers than plain** (30 of 81 and 34 of 104 against 57 of 81 and 65 of 104).
- **Comp `zperm`, 15 and 16 layers: `liftoff-more-planes` 54 that finished.** On these frames `advise` places 13 layers and composes the rest (for example `advise_placed=13/16`), and the engine refuses statically with `IN_USE` (output 102 has 14 planes in `device-planes`). libliftoff, with the composition layer, finished on 54 of them (apply 0.31 s to 0.93 s) and placed every layer (`liftoff_placed=15/15` 26 frames, `16/16` 28 frames, `liftoff_composed=-`), using planes 259, 270, 281 and 292, which are **not** in the `device-planes` list `real` offers; the kernel accepted each of those `TEST_ONLY` requests (`liftoff=accept`). The other 54 frames of the same shape stopped at the bound with one layer composed (`14/15`, `15/16`). In the plain pass all 108 of these frames stopped at the bound (`liftoff_placed=5/..` or `7/..`). (`result.txt` lines, observed (reterminal, 2026-12-18).) The Pi 4 page reports libliftoff on overlays outside `device-planes` too (read from that page, §4.3).
- Not compared because a buffer could not be made: `fmt` 46 frames and `rand` 143 to 145 frames, the same set as at 50 ms (the Rust side makes no dumb buffer for 23 of the 33 `fmt` formats; libliftoff skips `unsupported-format` frames: 163 in both passes).
- `scale` 12 `liftoff-more-planes` in both passes, as at 50 ms (`scaling=none` on every plane for the Rust side).

## 5. Kernel refusals of each planner's final request (observed (reterminal, 2026-12-18))

The final request of each planner was checked for every frame of both passes (`real-table-summary-*.md`, section "Kernel refusals of each planner's final request"; `timeouts.md`):

| planner | plain: refused by the kernel | plain: static refusal | comp: refused by the kernel | comp: static refusal |
|---|---|---|---|---|
| `real` advise (Rust) | 0 | 0 | 0 | 0 |
| `real` engine plan/validate (Rust) | 0 | 149 | 0 | 149 |
| libliftoff (`driver_real`) | 0 | 0 (163 skipped, not submitted) | 0 | 0 (163 skipped) |

- **No planner's final `TEST_ONLY` request was refused by the kernel**, in either pass. `advise_refusals` and `engine_refusals` (refusals of intermediate `TEST_ONLY` requests) are `-` for every frame.
- The 149 engine rejections are `NoPlane{...}` with the same text in `plan=`: the engine found no plane before any kernel request (read from the result lines, as on the 50 ms page). Reasons: `OUTPUT|IN_USE` (zperm 108, alpha0 2, fill 2), `OUTPUT|SCALING` (scale 12 and rand), `OUTPUT|TRANSFORM` and `OUTPUT|SCALING|TRANSFORM` (rand). The table per refusal text and family is in `real-table-summary-plain.md` and `real-table-summary-comp.md`; the count 149 is the same as at 50 ms.
- The libliftoff verdict is `accept` for every frame it did not skip, in both passes; on timeout frames that is the accept of a partial allocation (§4.2).

## 6. Fake-model prediction next to the board (observed host (2026-12-18) and observed (reterminal, 2026-12-18))

The prediction is `liftoff-crosscheck run <chunk> --driver <fake driver> --frame-budget-ms 1000` per chunk file on the host (four in parallel for the small chunks, then the two `zperm` chunks one at a time), joined by frame name with the board's `result.txt` (`vs-fake-*.md`). All 852 board frames have a prediction. Predicted classes per family, model `full` (`vs-fake-full-plain.md`, the rows of each family):

| family | both-accept | both-reject | not-compared(timeout:liftoff) |
|---|---|---|---|
| alpha0 | 31 | 0 | 17 |
| fill | 7 | 0 | 9 |
| fmt | 64 | 0 | 0 |
| rand | 19 | 38 | 143 |
| scale | 0 | 12 | 0 |
| tie | 12 | 0 | 0 |
| zperm | 161 | 22 | 317 |

- The coarse groups (accept / reject / split) differ on 481 frames with `full` and 487 with `structural`, in both passes. As on the 50 ms page, most are frames the host model could not finish (`timeout:liftoff`) or `both-reject` frames that the board accepts with composition (inferred from the definitions in the `liftoff-sweep-vs-fake.py` README).
- **The host prediction is not stable from run to run**: this host run has 486 `timeout:liftoff` frames, the 50 ms page's host run had 354 (5 + 110 + 239, read from that page §6). The 1000 ms frame budget is host wall time, so the timeout set depends on the host machine and its load (read from the baseline page §7); this host also ran the board session while the prediction ran. The prediction therefore says nothing new about the board; it is kept for the join only.
- The fake model still does not know the dumb-buffer and `unsupported-format` limits of this board: `fmt` is `both-accept` 64 on the host, 46 not compared on the board.

## 7. Chunks that timed out or were not run (observed (reterminal, 2026-12-18))

**None.** All 22 chunks of both passes finished under the 900 s (15 min) host limit (the longest took 259 s), and both passes finished long before their start deadlines (both done at about T0 + 22 min of the 150 min cap). The per-frame bound of 1 s is what limited the libliftoff search: 458 (plain) and 468 (comp) frames reached it (§4.2).

## 8. Comparisons

### 8.1 Against the 50 ms reTerminal page (same board, same frames; 2026-12-17 against 2026-12-18)

The 50 ms page is [`liftoff-board-sweep-reterminal-2026-12-16.md`](liftoff-board-sweep-reterminal-2026-12-16.md) (board work observed (reterminal, 2026-12-17)). Both pages use the same timeout-first split. Per frame (`timeouts.md`, joined by frame name, all 852 frames in both):

| class at 50 ms | class at 1 s | plain | comp |
|---|---|---|---|
| same-split | same-split | 123 | 53 |
| liftoff-more-planes | liftoff-more-planes | 26 | 17 |
| not-compared (skipped) | same | 189 | 188 |
| liftoff-timeout | liftoff-timeout | 458 | 468 |
| liftoff-timeout | same-split | 48 | 58 |
| liftoff-timeout | liftoff-more-planes | 6 | 67 |
| liftoff-timeout | not-compared(advise-skipped) | 2 | 1 |
| total | | 852 | 852 |

- **No frame changed class in a way the larger bound did not explain**: every frame that finished at 50 ms has the same class at 1 s, and every class change is a frame that hit the 50 ms bound and finished within 1 s (observed (reterminal, 2026-12-17) and observed (reterminal, 2026-12-18)).
- The 1 s bound finished 56 more frames in plain (514 to 458 at the bound) and 126 more in comp (594 to 468). In plain they became `same-split` 48 and `liftoff-more-planes` 6 (`rand`); in comp `same-split` 58 and `liftoff-more-planes` 67, of which 54 are the comp `zperm` 15/16-layer frames of §4.2. None became `advise-more-planes`.
- Kernel refusals: 0 for every planner's final request on both pages; the 149 static engine refusals are the same.
- Verdict lines: `restore: ok`, `run: ok` for both passes on both pages.

### 8.2 Against the reTerminal 35-frame page (2026-12-15)

The 35-frame page is [`liftoff-board-reterminal-2026-12-15.md`](liftoff-board-reterminal-2026-12-15.md) (hand-made frames, same board, kernel `6.12.47+rpt-rpi-v8`, same 16 planes and `scaling=none`; the 35-frame column is read from the 50 ms page §8, which summarises that page and its comp-timeout follow-up).

| | 35 frames, plain (2026-12-15) | 35 frames, comp (2026-12-15) | 852 generated, plain (2026-12-18) | 852 generated, comp (2026-12-18) |
|---|---|---|---|---|
| libliftoff bound | 60 s (default) | 60 s (default) | 1 s | 1 s |
| same-split | 29 | 26 | 171 | 111 |
| liftoff-more-planes | 5 | 5 | 32 | 84 |
| advise-more-planes (finished) | 0 | 0 | 0 | 0 |
| liftoff-timeout | 0 | 2 (frames 15, 16) | 458 | 468 |
| not compared | 1 (unsupported format) | 1 | 191 | 189 |
| kernel refusal of a final request | none stated on that page | none stated | 0 | 0 |
| verdict lines | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` |

- The shapes of the 35-frame page hold at scale and at the larger bound: `liftoff-more-planes` from scaled layers on `scaling=none` planes (`scale` 12) and from `rand` frames with scaling or rotation; `advise-more-planes` only where libliftoff stopped at its bound (observed (reterminal, 2026-12-15) and observed (reterminal, 2026-12-18)).
- New at 1 s against the 35-frame set: with the composition layer, libliftoff placed all 15 or 16 layers of 54 `zperm` frames on planes outside the `device-planes` list (§4.2), where the 35-frame set had one 16-layer frame (frame 34) with the engine's `IN_USE` refusal (read from the 50 ms page §8).

### 8.3 Against the Pi 4 page (BCM2711, same 1 s bound; 2026-12-17 against 2026-12-18)

The Pi 4 page is [`liftoff-board-sweep-rpi4-2026-12-16.md`](liftoff-board-sweep-rpi4-2026-12-16.md) (board work observed (rpi4, 2026-12-17): its own topology `bcm2711-rpi4`, 852 frames, `--device /dev/dri/card1`, kernel `6.12.62+rpt-rpi-v8`, `--iterations 1`, `--timeout-ns 1000000000`; read from that page §1). The Pi 4 counts below are recomputed by `timeouts.py` from its committed `result.txt` files with this page's timeout-first rule; the Pi 4 page itself keeps already-not-compared frames in their class, so its own `liftoff-timeout` counts are smaller (435 / 440 there, read from that page §4.2). Per family, the frame names of the two topologies are generated by the same generator, but the frames are not the same (the topologies differ), so this comparison is per family, not per frame.

| class | reTerminal plain | Pi 4 plain | reTerminal comp | Pi 4 comp |
|---|---|---|---|---|
| same-split | 171 | 172 | 111 | 169 |
| liftoff-more-planes | 32 | 27 | 84 | 25 |
| liftoff-timeout | 458 | 455 | 468 | 468 |
| not-compared(advise-skipped) | 28 | 36 | 26 | 28 |
| not-compared(liftoff-skipped) | 163 | 162 | 163 | 162 |
| advise-more-planes (finished) | 0 | 0 | 0 | 0 |
| kernel refusal of a final request | 0 | 0 | 0 | 0 |

- **At equal bound the two BCM2711 boards agree closely in plain**: `alpha0`, `fill`, `fmt`, `scale`, `tie` and `zperm` have identical counts per class; only `rand` differs (reTerminal `liftoff-more-planes` 20 / Pi 4 15, `liftoff-timeout` 30 / 27, `advise-skipped` 6 / 14) (`timeouts.md`; observed (reterminal, 2026-12-18), Pi 4 from its committed results observed (rpi4, 2026-12-17)). The 50 ms bound was the main reason the 2026-12-16 pages looked different (inferred).
- **In comp they differ in `zperm`**: reTerminal `same-split` 45 and `liftoff-more-planes` 54, Pi 4 `same-split` 99 and `liftoff-more-planes` 0, with the same 401 timeouts. The reTerminal's 54 are the 15/16-layer frames of §4.2 where the Rust side has 14 planes on output 102; why the Pi 4 has no such frames is **not checked** here (its topology and plane list differ; inferred that this is the cause, not measured). Smaller comp differences: `alpha0` and `fill` 2 `liftoff-more-planes` each on the reTerminal, none on the Pi 4.
- Neither board shows a kernel refusal of any planner's final request; both show `advise-more-planes` only at the bound (the Pi 4 per its page §4.1, read from that page).

## 9. Limits (2026-12-18)

- One run per pass on one boot of one board (up 1 day 15 h at the start, not rebooted). Verdicts are observations of this kernel only.
- With the 1 s bound, 458 / 468 frames are still `liftoff-timeout` and are not compared; their libliftoff answer with a larger bound is **not measured**. Near the bound, which frames finish may not repeat from run to run (the Pi 4 page saw 130 frames change between its two passes, all at the deadline; read from that page §4.4).
- Every buffer is linear (dumb); no picture was checked, nothing was committed.
- The fake-model prediction is a per-chunk host run whose timeout set depends on host load (§6).
- No `--verbose` run was made; the readings in §4.2 and §5 are from the result lines.
- Portability evidence only: these results are non-milestone and say nothing about M1, M2 or M3; no milestone is claimed.
