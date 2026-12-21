# Generated sweep frames on the reTerminal CM4 (BCM2711 / HVS5, vc4) at the 1 s libliftoff bound, TEST_ONLY, plain and comp, bounded run, 2026-12-18

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page reruns the reTerminal part of the WP5-04 item "the generated frames on a board" at a libliftoff per-frame bound of **1 s** (`--timeout-ns 1000000000`), the bound the Pi 4 and NanoPC-T6 sweeps used, so that reTerminal can be read at an equal bound with them and with the Pi 5 rerun (plan item board-reterminal-bound1s-b). It submits the same 852 generated sweep frames of `tools/liftoff-crosscheck/topologies/bcm2711-reterminal.xcheck` as [`liftoff-board-sweep-reterminal-2026-12-16.md`](liftoff-board-sweep-reterminal-2026-12-16.md) ("the 50 ms page", bound 50 ms), `TEST_ONLY` only, through the Rust planners (`liftoff-crosscheck real`) and the C `driver_real` (libliftoff `c4226a7`), once plain and once with libliftoff's composition layer (`comp`). Host baseline: [`liftoff-sweep-baseline-bcm-2026-12-16.md`](liftoff-sweep-baseline-bcm-2026-12-16.md) ("the baseline"). The board's 35-frame pages: [`liftoff-board-reterminal-2026-12-15.md`](liftoff-board-reterminal-2026-12-15.md) ("the 35-frame page") and [`liftoff-board-reterminal-comp-timeout-2026-12-15.md`](liftoff-board-reterminal-comp-timeout-2026-12-15.md) ("the comp-timeout page"). None of them is edited here.

**This is portability evidence only. It makes no M1, M2 or M3 claim, and no hardware milestone is claimed. It makes no timing claim and no speed claim for either planner**; libliftoff's own `apply_ns` is used only against the 1 s bound, to set frames aside as `liftoff-timeout`.

**Tags.** Board results: **observed (reterminal, 2026-12-18)** (board and host UTC, `header.txt` of every chunk; the page name carries the plan date and the 2026-12-16 page's note that its board work ran one day later does not apply here — this session ran on 2026-12-18). 50 ms page figures: **observed (reterminal, 2026-12-17)**, as that page tags them. 35-frame figures: **observed (reterminal, 2026-12-15)**, as quoted by the 50 ms page. Other tags: **read from source** (file named); **inferred** for own conclusions that were not run.

Raw files are in `liftoff-board-sweep-reterminal-2026-12-18/` (scrubbed per `docs/board-raw-log-hygiene.md`: the board login is replaced and the output passed through `scripts/redact-board-log.sh` by the runner and by `session.sh`; no frame files):
- `run-plain/`, `run-comp/`: one directory per chunk with the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`); per pass `sweep-stdout.txt` / `sweep-stderr.txt` (22 wrapper calls, one `== chunk` header each), `chunks.txt` (exit and wall time per chunk; the session total is the last line of `run-plain/chunks.txt`) and `before.txt` (load and CPU frequency before the pass);
- step 0: `conditions-before.txt`, `leftovers-before.txt`, `display-guard.txt`; after: `conditions-after.txt`, `leftovers-after.txt`, `watchdog-check.txt`, `display-guard-final.txt`, `restore.txt`, `restore-confirm-final.txt` (end-of-item re-confirmation over ssh, §3.4);
- `summary-plain.md`, `summary-comp.md` (from `summarize.py`, §4); `real-table-summary-{plain,comp}.md` (the summary part of `scripts/liftoff-real-table.py --summary`, §4.3 and §5); `compare-50ms-{plain,comp}.md` (from `compare-50ms.py`, §6);
- `sha256.txt`: sha256 and frame count of every chunk file and comp copy; `session.sh`: the exact host-side session.

`summarize.py`, `compare-50ms.py` and `session.sh` are records of how the run was made and counted, not repository tools. The page name of the directory and the chunk names carry the topology name `bcm2711-reterminal`, the board name used throughout the repository.

## 1. Result in short (observed (reterminal, 2026-12-18) unless tagged)

- **Both passes ran all 22 chunks; every one of the 44 wrapper calls printed `restore: ok` and `run: ok`** (88 `restore: ok` and 88 `run: ok` lines over both `sweep-stdout.txt`, runner plus wrapper, no `FAILED` line, both wrappers exit 0). No chunk hit its 900 s host cap (longest call 258 s); the session took 1337 s against the 6000 s total cap. Only `TEST_ONLY` commits were sent; nothing was committed to the display. **No chunk timed out and no chunk was left unrun.**
- **Kernel refusals of any planner's final request: none**, in both passes, as at 50 ms and on the 35-frame page. libliftoff's final `TEST_ONLY` was `accept` on all 689 frames it tested; `advise_refusals` and `engine_refusals` are `-` on every frame; the 149 `engine` rejects are static `NoPlane`, before any commit (§5).
- **`liftoff-timeout` (`liftoff_apply_ns >= 1000000000`): 458 of 852 frames plain, 468 comp**, against 514 and 594 at 50 ms. Counted apart (§4).
- **Compared frames, plain:** `same-split` 171, `liftoff-more-planes` 32; **comp:** `same-split` 111, `liftoff-more-planes` 84. **No `advise-more-planes` outside the timeout frames**, as at 50 ms and as on Pi 4 and Pi 5 at this bound.
- **The longer bound only moved frames out of `liftoff-timeout`**: every frame compared at both bounds has the same class and the same `liftoff_placed` (338 plain, 258 comp). Of the 50 ms timeout frames that finished within 1 s, plain 48 became `same-split`, 6 `liftoff-more-planes`, 2 `not-compared(advise-skipped)`; comp 58, 67 and 1 (§6). In the comp pass the finished `zperm` frames turn out `liftoff-more-planes` 54 times — libliftoff's finished search places more layers than `advise` there (§6).
- **Restore: the board is as found.** Its display unit (`slint-launcher.service`) was found `inactive`, `disabled` — the owner's state for this board, no unit was stopped, none had to be started — and `restore: ok` (§3).

## 2. Setup (2026-12-18)

| Item | Value |
| --- | --- |
| Board, kernel | Seeed reTerminal (Compute Module 4, BCM2711 / HVS5, vc4), `6.12.47+rpt-rpi-v8` (the same kernel as the 50 ms page; a later boot — 1 day 17:14 up at step 0, `conditions-before.txt`), up 14 h at the 50 ms session |
| DRM device | `/dev/dri/card0`, driver `vc4` (the 50 ms page's device); `card1` on this board is the v3d render node and was not used |
| CRTC state | debugfs `state` at step 0: `crtc[90]` (pixelvalve-1) and `crtc[102]` (pixelvalve-2) `enable=1 active=1`, the others `enable=0` (`conditions-before.txt`); the sweep's output is 102 (baseline §2, read from source), active, so **no `liftoff-modeset`** was needed (the 50 ms and 35-frame pages likewise used none) |
| Repository commit | `dbe4fe29ff93` (`main` tip at the start; both binaries and the generator built from it) |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64: libliftoff `c4226a79b7a5` (`c4226a7`), libdrm `libdrm-2.4.123` (`25dec5b9`), Ubuntu clang 18.1.3, GNU ld 2.44 from the bootstrapped toolchain, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19` (the build's `versions` file), fetched into the dependency cache; the script was not changed. The same pins as the 50 ms page |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 |
| Frames | `liftoff-crosscheck sweep topologies/bcm2711-reterminal.xcheck --driver /bin/false --out $TMPDIR/sweep --frame-budget-ms 1000` (the baseline's §1 command, default seed and samples; chunk headers `GEN_VERSION=1`, `seed=0x5eed11f70ffc4226`, `samples=200`, read from the chunk files), stopped once the 22 chunk files were written. **All 22 sha256 and `grep -c '^frame '` counts equal the baseline's §3.3** (checked with `sha256sum -c`: 22 of 22 `OK`), observed host (2026-12-18). 852 frames: fill 16, zperm 500, fmt 64, scale 12, tie 12, alpha0 48, rand 200. The 44 lines of `sha256.txt` (22 plain, 22 comp) are the record |
| Comp copies | `scripts/liftoff-frame-variant.sh --comp` on each chunk file; checked: exactly one `liftoff-composition-layer on` line in each of the 22 copies (plus the script's comment line) |
| Opt-ins | as on the 50 ms page: composition layer in the comp pass only; no modeset (both used CRTCs active); no `--display-unit` (no display unit active, §3.1) |
| Runner | `scripts/liftoff-board-sweep.sh` over `scripts/liftoff-board-run.sh`, one wrapper call per chunk (each chunk in its own `--sweep-dir`), `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card0`, `--iterations 1`, **`--timeout-ns 1000000000` (1 s)**; all 44 `header.txt` read `ITERATIONS 1` and end `timeout_ns=1000000000` |
| Iterations | 1, as on the Pi 4 and Pi 5 runs at this bound (the 50 ms page used 10): the classes are a deterministic function of the frame (read from source, `real.rs` `classify` does not read the timing), no timing claim is made, and it keeps the session inside its budget |
| Bounds | host: `timeout 900` around each wrapper call (15 min per chunk); board: a watchdog per chunk (`sleep 910`, then `pkill -KILL` of `driver_real` and `liftoff-crosscheck`), killed after each chunk together with its `sleep` (`watchdog-check.txt`: `watchdog-sleeps 0` after the session); total cap: no new chunk once 6000 s (100 min) from the first chunk. Plain pass first (priority), comp second |
| Pass times | plain from 17:50:41Z, chunk wall sum 643 s; comp from 18:01:25Z, chunk wall sum 691 s; session 1337 s (host UTC, 2026-12-18; `chunks.txt`, `sweep-stdout.txt`). Longest chunk call 258 s (`zperm.01` plain), against a 23 s maximum at 50 ms; all others 8 to 238 s (`chunks.txt`) |
| CPU | `ondemand`, unpinned, 800 MHz before the plain pass, idle 600 to 1500 MHz (`run-*/before.txt`, `conditions-before.txt`) |

## 3. Restore first, session and verdict lines (observed (reterminal, 2026-12-18))

### 3.1 Step 0: board as found (17:25Z, 2026-12-18)

- **Leftovers of the cancelled earlier attempt: none to kill.** No `driver_real`, `liftoff-crosscheck` or `real` process, no `/tmp/liftoff-board.*` directory, no harness watchdog (`leftovers-before.txt`: all counters `leftover ... 0`, `leftovers-checked`).
- **Display unit**: this board has **no `weston` unit**; its display unit is `slint-launcher.service`, found `inactive`, `disabled` — the state the board's owner configured so that work can take DRM master, as the 50 ms page §2 and the board's lease record state. `display-guard.sh detect` printed nothing; `stop` and `restore` printed `DISPLAY-GUARD none` (`display-guard.txt`): **no previous run had left a display unit stopped; nothing was stopped, so nothing had to be started.** `getty@tty1` `active`, default target `multi-user.target`, no display process, no user of `/dev/dri/*`.
- Connectors: `card0-DSI-1` connected 720x1280, `card0-HDMI-A-1` connected 1920x1080, `card0-HDMI-A-2` disconnected; CRTCs 90 and 102 active (`conditions-before.txt`).

### 3.2 Verdict lines (verbatim from `run-*/sweep-stdout.txt`)

Each pass has 22 wrapper verdict blocks; `grep -c '^restore: ok'` and `grep -c '^run: ok'` are 44 per pass (22 runner lines plus 22 wrapper lines), no `FAILED` line, every wrapper exited 0 (`chunks.txt`); both `sweep-stderr.txt` are empty. The last block of each pass:

Plain:

```
== verdicts
chunk bcm2711-reterminal.observed.zperm.01: restore: ok run: ok exit: 0
restore: ok
run: ok
```

Comp:

```
== verdicts
chunk bcm2711-reterminal.observed.zperm.01: restore: ok run: ok exit: 0
restore: ok
run: ok
```

### 3.3 Timed-out and unrun chunks (observed (reterminal, 2026-12-18))

**None.** All 22 chunks of each pass ran and finished under the 900 s host cap (longest 258 s), and the session ended after 1337 s against the 6000 s cap, so no chunk was skipped, no `timeout-cleanup.txt` was written and `chunks.txt` carries no `TIMEOUT` or `not-run` line. The list of chunks that did not run is **empty in both passes**.

### 3.4 Board after (18:38Z)

- `conditions-after.txt`: all display units inactive, `slint-launcher` `inactive` / `disabled` (as found), `getty@tty1` active, no display process, no `/dev/dri` user, no harness directory or process; connectors and CRTC state unchanged (`diff` against `conditions-before.txt` differs only in clock, uptime, load average and current CPU frequency).
- `leftovers-after.txt`: 0 harness processes, no leftover directory; `watchdog-check.txt`: `watchdog-sleeps 0`; `display-guard-final.txt`: `DISPLAY-GUARD none` again.
- **End-of-item re-confirmation over ssh (observed (reterminal, 2026-12-18), 23:45Z, `restore-confirm-final.txt`):** after the lease was given back and re-taken for this check,
  the board still shows all display units `inactive` — `slint-launcher` `inactive` / `disabled` as the owner configured it, no display process, no harness process or directory, no `/dev/dri` user, `getty@tty1` `active`, DRM nodes `card0` / `card1` / `renderD128` present. This board has no unit that is *active* at the end: the run stopped no unit, so its restore state is the owner's `inactive` / `disabled` configuration (as the 2026-12-16 page §2 records), and it held until the end of the item. `restore: ok` stands at the end.
- The full record is `restore.txt`.

restore: ok (board as found: no harness process, directory or watchdog left, display unit `slint-launcher` inactive and disabled as the owner configured it — nothing was stopped, so nothing was started; `getty@tty1` active; observed (reterminal, 2026-12-18))

## 4. Class counts per family, planner pair and pass (observed (reterminal, 2026-12-18))

The classes compare Rust `advise` with libliftoff (`real`'s `class`). `liftoff-timeout` is taken out first: a frame with `liftoff_apply_ns >= 1000000000` is counted there whatever `real` printed (the baseline's §5 recommendation, as on the 50 ms page). No margin was used: the largest `apply_ns` below the bound is 775.8 ms (plain) and 933.3 ms (comp), no plain frame and 29 comp frames lie between 0.9 s and the bound (observed (reterminal, 2026-12-18)).

### 4.1 Plain pass, class table (2026-12-18)

| family | `same-split` | `liftoff-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
| --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 32 | | | | 16 | 48 |
| fill | 7 | | | | 9 | 16 |
| fmt | 18 | | 22 | 24 | | 64 |
| rand | 5 | 20 | 6 | 139 | 30 | 200 |
| scale | | 12 | | | | 12 |
| tie | 12 | | | | | 12 |
| zperm | 97 | | | | 403 | 500 |
| total | 171 | 32 | 28 | 163 | 458 | 852 |

### 4.2 Comp pass, class table (2026-12-18)

| family | `same-split` | `liftoff-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
| --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 28 | 2 | | | 18 | 48 |
| fill | 5 | 2 | | | 9 | 16 |
| fmt | 18 | | 22 | 24 | | 64 |
| rand | 5 | 14 | 4 | 139 | 38 | 200 |
| scale | | 12 | | | | 12 |
| tie | 10 | | | | 2 | 12 |
| zperm | 45 | 54 | | | 401 | 500 |
| total | 111 | 84 | 26 | 163 | 468 | 852 |

### 4.3 `real`'s own classes (2026-12-18)

`scripts/liftoff-real-table.py --summary` over the 22 `result.txt` of each pass (`real-table-summary-*.md`), which knows no timeout class:

| pass | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | total |
| --- | --- | --- | --- | --- | --- | --- |
| plain | 171 | 36 | 429 | 53 | 163 | 852 |
| comp | 113 | 147 | 376 | 53 | 163 | 852 |

The `real` class of the timeout frames, kept as a note only (their libliftoff result is a cut-off search): plain `advise-more-planes` 429, `liftoff-more-planes` 4, `not-compared(advise-skipped)` 25; comp `advise-more-planes` 376, `liftoff-more-planes` 63, `same-split` 2, `not-compared(advise-skipped)` 27. **Every `advise-more-planes` frame of either pass is a timeout frame** — as at 50 ms, on Pi 4 and on Pi 5: no frame where libliftoff finished its search inside the deadline came out with fewer planes than `advise`. On the plain timeout frames advise placed 1 to 9 layers more than the cut-off result (most often 6, on 103 frames); on comp ones 376 frames show advise exactly one layer ahead and 59 frames show libliftoff's partial result one to eight layers ahead. In the comp pass the driver's line carries `comp=91` on **all 468 timeout frames and on no other frame** (`comp=-` on the other 384); plane 91 is a device plane of output 102. This is the shape the Pi 5 page reports as `comp=83` there (read from that page): the cut-off comp searches are the frames where libliftoff wanted the composition layer, and — as §6 shows — many of them finish as `same-split` or `liftoff-more-planes` inside 1 s.

### 4.4 Where the bound starts (2026-12-18)

Smallest layer count of a timeout frame: plain `zperm` 6, `rand` 6, `fill` 8, `alpha0` 9; comp `tie` 4, `zperm` 4, `rand` 5, `fill` 6, `alpha0` 7 (50 ms page: plain 5, comp 3; the 1 s bound lets the thinnest frames finish). Per layer count in `zperm` (timeout / finished):

| `zperm` layers | 2-3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| plain | 0 / 16 | 0 / 42 | 0 / 16 | 11 / 11 | 12 / 12 | 28 / 0 | 32 / 0 | 36 / 0 | 38 / 0 | 42 / 0 | 46 / 0 | 50 / 0 | 52 / 0 | 56 / 0 |
| comp | 0 / 16 | 21 / 21 | 8 / 8 | 22 / 0 | 24 / 0 | 28 / 0 | 32 / 0 | 36 / 0 | 38 / 0 | 42 / 0 | 46 / 0 | 50 / 0 | 26 / 26 | 28 / 28 |

Plain: from 8 layers no `zperm` frame finished within 1 s; at 6 and 7 layers exactly half did. Comp: from 6 to 14 layers none finished, while at 4, 5, 15 and 16 layers exactly half did. The split within those halves was not checked (same lead the Pi 5 page records, read from that page; on this board it is a different set of frames — here also the `fill` family times out at 8 and more layers, on Pi 5 first at 9 plain / 7 comp, read from that page).

### 4.5 Skipped frames (2026-12-18)

- `not-compared(liftoff-skipped)` 163 in both passes: `driver_real` printed `skipped:unsupported-format`, the same frames as at 50 ms (50 ms page §4.2: 163 in both passes; the 35-frame set had one such frame).
- `not-compared(advise-skipped)`: `real` printed `buffer-<n>-not-made`; 53 frames in `real`'s own count in both passes, as at 50 ms; 25 (plain) and 27 (comp) of them are timeout frames and counted there. The split of `fmt` into 22 (advise-skipped) + 24 (liftoff-skipped) + 18 compared is identical to 50 ms (50 ms page §4.2).

## 5. Final requests and kernel refusals per planner (observed (reterminal, 2026-12-18); identical counts in both passes)

| planner | final verdicts over 852 frames | kernel refusals of the final request |
| --- | --- | --- |
| libliftoff (`driver_real`) | `accept` 689, `skipped:unsupported-format` 163 | **none** (no `reject:<ERRNO>`) |
| `advise` (Rust, `real`) | `accept` 636, skipped (buffer not made) 216 | **none** (`advise_refusals=-` on all frames) |
| `engine` (Rust, `real`) | `accept` 487, `reject:NoPlane` 149, skipped 216 | **none** (`engine_refusals=-` on all frames); the 149 rejects are static, before any commit |

The 149 `engine` rejects are the same static `NoPlane` results as at 50 ms and on the 35-frame pages (read from those pages): `OUTPUT|IN_USE` 112 (more layers than the 14 planes of output 102: `zperm` 108, `alpha0` 2, `fill` 2), `OUTPUT|SCALING` 20 (`scale` 12, `rand` 8), `OUTPUT|TRANSFORM` 12 (`rand`) and `OUTPUT|SCALING|TRANSFORM` 5 (`rand`) — identical family splits in both passes (`summary-plain.md`, `summary-comp.md`; per refusal text in `real-table-summary-*.md`). They are the engine's own planning result, not a kernel answer (read from source, the `plan=` / `engine=` pairing, as the 50 ms page §5 says). **No planner's final `TEST_ONLY` request was refused by the kernel**, in either pass; on a timeout frame libliftoff returns its best allocation so far and `driver_real` tests it (read from source, `tools/liftoff-crosscheck/c/real/driver_real.c` and libliftoff `alloc.c`, as the baseline's §5 says), and the kernel accepted every such partial request too: `accept` covers all 689 tested frames including the 458 / 468 timeout ones.

## 6. Against the 50 ms page (50 ms: observed (reterminal, 2026-12-17); 1 s: observed (reterminal, 2026-12-18))

Per-frame join by chunk and frame name (`compare-50ms.py`, `compare-50ms-*.md`), each run's `liftoff-timeout` taken at its own bound:

| 50 ms class | 1 s class | plain | comp |
| --- | --- | --- | --- |
| `same-split` | `same-split` | 123 | 53 |
| `liftoff-more-planes` | `liftoff-more-planes` | 26 | 17 |
| `not-compared(advise-skipped)` | same | 26 | 25 |
| `not-compared(liftoff-skipped)` | same | 163 | 163 |
| `liftoff-timeout` | `same-split` | 48 | 58 |
| `liftoff-timeout` | `liftoff-more-planes` | 6 | 67 |
| `liftoff-timeout` | `not-compared(advise-skipped)` | 2 | 1 |
| `liftoff-timeout` | `liftoff-timeout` | 458 | 468 |
| total | | 852 | 852 |

Readings:
- **No frame changed class except out of `liftoff-timeout`.** On the 338 (plain) and 258 (comp) frames compared at both bounds, class and `liftoff_placed` are identical (observed on both dates).
- **Re-bucketing this run at 50 ms from its own `apply_ns` gives the 50 ms page's counts exactly** in both passes (plain `same-split` 123, `liftoff-more-planes` 26, `advise-skipped` 26, `liftoff-skipped` 163, `liftoff-timeout` 514; comp 53 / 17 / 25 / 163 / 594). The 50 ms page's per-frame outcomes are therefore fully reproduced by this session's own timing data, and re-bucketing a 1 s run at 50 ms is a fair stand-in for a 50 ms run on this board (inferred from the join; the Pi 5 page found the same, within 2 frames, read from that page).
- **The timeout frames that finished at 1 s mostly agree with `advise`**: plain 48 of 56 became `same-split`; comp 58 of 126. **No finished frame became `advise-more-planes`** — where the 50 ms page saw a cut-off search behind almost every `advise-more-planes`, the finished answer is the same split or better for libliftoff (inferred from the join).
- **Comp is where the bound matters most**: 67 frames that were cut off at 50 ms finished and came out `liftoff-more-planes` (54 of them `zperm`), i.e. libliftoff's finished comp search places *more* layers than `advise`. The comp-timeout page's frame-16 lesson points the same way (its frame stopped at 60 s with the composition layer and finished `same-split` at 1800 s, observed (reterminal, 2026-12-15), as quoted by the 50 ms page); on Pi 5 the same newly-finished comp frames came out `same-split` instead (read from that page). The 468 remaining comp timeout frames are not measured.

## 7. Against the 35-frame pages of 2026-12-15, and the boards at the same bound

| | 35 frames plain, 60 s (observed (reterminal, 2026-12-15)) | 35 frames comp, 60 s (observed (reterminal, 2026-12-15)) | sweep plain, 1 s (observed (reterminal, 2026-12-18)) | sweep comp, 1 s (observed (reterminal, 2026-12-18)) |
| --- | --- | --- | --- | --- |
| frames | 35 | 35 | 852 | 852 |
| `same-split` | 29 | 26 | 171 | 111 |
| `liftoff-more-planes` | 5 (22, 23, 25, 28, 34) | 5 | 32 | 84 |
| `advise-more-planes` outside timeouts | 0 | 0 | 0 | 0 |
| `not-compared` (skipped) | 1 | 1 | 191 | 189 |
| `liftoff-timeout` | 0 | 2 (frames 15, 16) | 458 | 468 |
| kernel refusal of a final request | none | none | none | none |
| verdict lines | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` |

(35-frame figures as quoted on the 50 ms page's §8; its `advise-more-planes` 3 for the comp run are its frames 15 and 16 at the 60 s bound plus frame 24, there counted as `advise-more-planes` with libliftoff finished — the 50 ms page's §8 note.)

- **Same shapes on both frame sets** (observed on both dates): scaled layers give `liftoff-more-planes`; unsupported formats give `not-compared(liftoff-skipped)`; no kernel refusal of a final request; both CRTCs active, no modeset; `restore: ok` / `run: ok` on every run.
- **The 1 s bound on the generated set is the first reTerminal reading where most thin frames finish**: the 35-frame set (≤ 16 layers, mostly ≤ 7) ran entirely inside 60 s at 2026-12-15; on the generated set, frames of 6 and more layers still need more than 1 s in bulk (§4.4), and that is what the timeout column counts.

**At the equal 1 s bound** (read from the 2026-12-16 / 2026-12-18 pages of the other boards; not re-run here): Raspberry Pi 4 (BCM2711, `6.12.62+rpt-rpi-v8`, the same SoC family) gave plain 172 `same-split` / 27 `liftoff-more-planes` / 435 `liftoff-timeout` / 56 / 162 and comp 169 / 25 / 440 / 56 / 162 of 852 frames; this reTerminal run gives 171 / 32 / 458 / 28 / 163 and 111 / 84 / 468 / 26 / 163. The two BCM2711 boards agree closely; reTerminal times out on about 5 % more frames (its 4× Cortex-A72 at 1.5 GHz max, `conditions-before.txt`) and its `advise-skipped` / `liftoff-skipped` split differs by 3 and 1 frames (the dumb-buffer and unsupported-format leads the 50 ms page and the Pi 4 page both record). Pi 5 (BCM2712) gives 202 / 31 / 449 and 190 / 27 / 476 of 848 (different frame count; read from its 2026-12-18 page). The NanoPC-T6 (RK3588) at the same bound reports 0 `liftoff-timeout` frames (read from its page); it submitted a different, much smaller compared set (570 frames, 554 skipped by formats and modifiers), so its timeout count is not comparable frame for frame (read from that page; inferred comparison).

## 8. Limits (2026-12-18)

- One board, one kernel, one boot; synthetic generated frames on the 2026-11-28 topology record; `--iterations 1` (the 50 ms page used 10; no time is compared).
- 458 (plain) and 468 (comp) frames are not compared because of the 1 s bound; nothing is said about libliftoff's answer for them.
- 191 (plain) and 189 (comp) frames are not compared because a side skipped them (dumb buffer / unsupported format).
- No per-frame fake-model join was made for this run (not in this item's scope); the 50 ms page's §6 join covers its compared frames, whose classes are unchanged here (§6). The join of the 1 s results against the fake model is a named follow-up item (fake-join-reterminal).
- No timing claim: `apply_ns` is used only against the bound; the board ran unpinned on `ondemand`. The chunk wall times above are for the bounded-run budget only.
- No `--verbose`, no display output, nothing committed to the display, no modeset; only `TEST_ONLY` requests.
- No M1, M2 or M3 claim; no hardware milestone is claimed.

## 9. Leads (not done here, 2026-12-18)

- The comp `zperm` halves at 4, 5, 15 and 16 layers (and the plain halves at 6 and 7) where exactly half of the frames finish within 1 s: find the frame property that splits them (the Pi 5 page records the same lead for its shape, read from that page).
- The per-frame fake join of the 1 s results for the 114 (plain) / 185 (comp) newly compared frames (fake-join-reterminal).
- The dumb-buffer format split (the `advise-skipped` 3-frame difference against Pi 4) is the format lead both the 50 ms page (its §4.2) and the Pi 4 page record (lead L-2 there, read from that page).
