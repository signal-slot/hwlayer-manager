# Why Raspberry Pi 5 frame 34 is faster in the comp run: analysis from recorded output and source, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page takes up the open lead of `liftoff-board-comparison-2026-12-15.md` §9 and of `liftoff-board-rpi5-2026-12-15.md` §6 ("Not investigated"): the Raspberry Pi 5 frame 34 `combo-14-layers-beyond-planes` took 4.02 s in libliftoff's `liftoff_output_apply` in the plain run and 0.75 s in the comp run, while 30 of the other 33 answered frames took 13 to 92 times **longer** in comp.

**No board was used.** The page reads the recorded raw files of the Pi 5 page, the frame file, `driver_real.c` and the libliftoff pin `c4226a7`, and the vc4 driver of the kernel family named on that page. It is **portability evidence only**. It makes no M1, M2 or M3 claim and no speed claim for any planner. Neither the Pi 5 page nor the comparison notes are edited.

Tags: **observed (rpi5, 2026-12-15, from the recorded output)**, **read from source**, **inferred**. A cause that nothing recorded can decide is marked **not measured**.

## 1. Sources used

| Source | What | Tag basis |
| --- | --- | --- |
| `docs/liftoff-board-rpi5-2026-12-15/run-plain/`, `run-comp/` | `liftoff.out`, `result.txt`, `driver.err`, `before.txt`; `timings.md` | observed (rpi5, 2026-12-15) |
| `tools/liftoff-crosscheck/frames/board/rpi5-bcm2712.xcheck` | frame 34 | read from source |
| `tools/liftoff-crosscheck/c/real/driver_real.c` (repository tip, commit `594cd8b8`) | composition-layer path, `liftoff_output_apply` call, timeout | read from source |
| libliftoff `alloc.c`, `device.c`, `plane.c` at pin `c4226a79b7a5`, fetched to `$TMPDIR` | allocation search | read from source |
| `drivers/gpu/drm/vc4/vc4_kms.c`, `vc4_plane.c`, branch `rpi-6.18.y` of the Raspberry Pi kernel tree, fetched to `$TMPDIR` | atomic check | read from source. The page's kernel is `6.18.50+rpt-rpi-2712`; the branch head fetched is **not** that exact point release, so a difference in detail is **not measured** |

## 2. What was recorded for frame 34

Observed (rpi5, 2026-12-15, from the recorded output):

| | plain | comp |
| --- | --- | --- |
| `liftoff_apply_ns` | 4022695460 | 754514182 |
| `liftoff_test_ns` (one TEST_ONLY commit of the result) | 44648 | 44667 |
| verdict, placed | `accept`, 14/14 | `accept`, 14/14 |
| planes | `0:83,1:151,2:162,3:173,4:184,5:195,6:206,7:217,8:228,9:239,10:250,11:261,12:272,13:657` | identical |
| composed | `-` | `-`, and `comp=-` (the composition layer got no plane) |
| Rust planners' median (`engine`) | 53408 ns | 53445 ns |
| CPU frequency just before the run (`before.txt`) | 1600 MHz (`ondemand`) | 2400 MHz |

- The same frame took 4102489083 ns on the 2026-12-03 page (observed (rpi5, 2026-12-03), quoted from the Pi 5 page §6). The plain figure is therefore repeatable across two sessions; the comp figure is **one** sample (observed).
- The two runs differ in the `liftoff.out` of frames 16 and 24 only (placements); frame 34 gives the same placement in both (observed).
- `driver.err` of both runs holds only the driver and blend-mode lines, no libliftoff log, because `--verbose` was off (observed). **The number of TEST_ONLY commits libliftoff tried is therefore not in any recorded file, in either run: not measured.** `driver_real` does not print it (read from source); libliftoff keeps it in `device->test_commit_counter` and logs it only at debug level in the line "Found plane allocation ... tests: N" (read from source, `alloc.c`).
- Frame 34 took 0.75 s, far below the driver's 60 s default timeout, so frame 34 is not a timeout case in either run (observed, with the default read from source, `driver_real.c`, `timeout_ns` 60000000000).
- The final assignment names planes 261 and 272, which the `device-planes:` header line of both `result.txt` files does not list (observed). The cause was not looked at here: not measured. It does not change the comparison below.

## 3. Frame 34 and the comp path (read from source)

- Frame 34: 14 layers, z 0 to 13. Layer 0 is a 1920x1080 full-output layer; layers 1 to 13 are 240x135 layers on a diagonal at 128-pixel steps, all `alpha=65535 blend=opaque transform=normal`, buffers 6 to 11 reused. No rotation, no scaling (read from source, frame file).
- `driver_real` in comp mode: the frame layers get zpos `1 + rank`; one extra libliftoff layer is created last, `zpos 0`, a full-mode XR24 linear buffer, and set with `liftoff_output_set_composition_layer` (`driver_real.c`). Without comp the frame layers get zpos `rank` and no extra layer (read from source). The same single `liftoff_output_apply` call, timed with `now_ns()` around it, is used in both modes; a fresh `liftoff_device` is made per frame, so libliftoff's reuse of a previous allocation cannot apply (`reuse_previous_alloc` has nothing to reuse; read from source).
- The apply time includes libliftoff's whole search, which is a depth-first search over planes. For each plane in turn it tries each visible, compatible, unallocated layer with a TEST_ONLY atomic commit, recurses on success, and finally tries leaving the plane unused (`output_choose_layers`, `alloc.c`; read from source).
- Pruning, read from source: (a) before trying a layer the search returns if `best_score >= best_possible_score`, with `best_possible_score = score + min(remaining scoring layers, remaining compatible planes)`; (b) `best_score` starts at -1, so nothing is pruned until some complete allocation has been found; (c) the composition layer is excluded from the score and can only go on a primary plane; (d) a complete allocation is accepted as a new best only if `check_alloc_valid` passes: **with a composition layer, an allocation that uses composition and places all non-composition layers is refused ("Refusing to use composition: all layers have been put in a plane"), and one that does not use composition must place all of them** (`alloc.c`; read from source).
- Order: the layer list is insertion-sorted by priority, and the composition layer always sorts first (`layer_is_higher_priority`, `alloc.c`). The plane list puts the primary plane first (`plane.c`). So on the primary plane the search tries the composition layer before any frame layer (read from source; the sorted order of the frame layers among themselves depends on zpos and intersection and was not worked out here).
- Counting: the composition layer is not scored, so frame 34 has 14 scoring layers in both modes (`count_scoring_layers`; read from source).

## 4. What libliftoff's search does differently in comp

The extra work in comp is a whole additional subtree: with the composition layer on the primary plane, every deeper plane choice is explored again with `composited = true`, and a result that places all 14 layers is refused there. That subtree is only cut short once `best_score` has been raised (read from source). This matches the recorded direction on 33 frames: in comp, 30 frames took 13 to 92 times as long (observed, Pi 5 page §6) and the planes chosen were the same as in plain (observed). It is **inferred** (not counted) that the extra subtree is the cause of the slowdown there.

For frame 34 the same rules can explain the opposite sign. This is **inferred** from the source; the recorded output cannot test it:

## 5. Candidate causes for "comp is faster on frame 34"

| # | Candidate | What the source says | Tag |
| --- | --- | --- | --- |
| C1 | **Fewer TEST_ONLY commits in comp, because the composed subtree sets `best_score` early.** In plain `best_score` is -1 until the first complete 14/14 allocation, and the depth-first order reaches it only after exploring dead ends (the result leaves planes 107 to 140 unused and takes 151 to 272 and 657, so earlier choices on 107 to 140 are discarded; observed and inferred). In comp the first subtree is the composed one on the primary plane; it can reach a 13-layer allocation that is accepted as a best (a 14-layer composed one is refused), after which rule (a) prunes every branch whose best possible score is 13 or less, including those dead ends. The non-composed branch then only needs the one 14/14 path. | rules (a), (b), (d) of §3 | inferred; not measured (no commit count) |
| C2 | **The cost of one TEST_ONLY commit differs between the two runs, with the same count.** The kernel check runs `vc4_plane_atomic_check` on every plane in the request and the `vc4_load_tracker_atomic_check` sums (`vc4_kms.c`, `vc4_plane.c`); libliftoff puts all planes of the device in every request (it disables all planes up front, `liftoff_output_apply`), so the per-commit work should be of similar size in both runs. The single recorded commit of the result is 44.6 us in both runs (observed), which also does not point to a different per-commit cost. | `alloc.c`, `vc4_kms.c`, `vc4_plane.c` | inferred; the per-commit cost during the search is not measured |
| C3 | **CPU frequency and load differ.** The CPU was at 1600 MHz before plain and 2400 MHz before comp, governor `ondemand`, unpinned (observed). That is a factor of at most 1.5. The recorded ratio is 5.3 (4.02 s to 0.75 s). So frequency alone does not account for it, unless the comp run was also not frequency-limited while plain was, and no evidence of that exists. Plain frame 34 was 4.10 s on 2026-12-03 and 4.02 s on 2026-12-15 (observed), which makes a noisy plain figure unlikely. | `before.txt`, `timings.md` | observed (frequencies); a partial contribution is **not measured** |
| C4 | **A different search path through the vc4 test failures.** Which test commits fail depends on what the kernel rejects (zpos ordering, `-ENOSPC` from the load tracker, `vc4_plane_atomic_check` returning an error). A failure with the composition layer present can cut a branch earlier. Which of these were hit is not in the output. | `vc4_kms.c` (`-ENOSPC` when the summed membus load exceeds 1.5 GiB/s or the HVS load exceeds 240 M cycles), `alloc.c` (`-EINVAL`, `-ERANGE`, `-ENOSPC` are treated as "does not fit") | not measured; which check refuses is unknown |
| C5 | **Timing artefact: allocation of the composition buffer, cache state or first-call effects.** The comp buffer is made before the timed call and freed after it (`driver_real.c`), so it is outside `apply_ns`. A cold-start effect would raise comp, not lower it, and the frame follows 33 other frames in the same process in both runs. | `driver_real.c` | inferred; not a plausible cause for a 5x reduction |
| C6 | **A timeout or early abort.** Excluded for frame 34 by the recorded time (0.75 s) and by the recorded result (14/14, same as plain, verdict `accept`). | §2 | observed |

C1 is the only candidate that, from the source, predicts both the 13 to 92 times slowdown on small frames (an extra subtree) and a speed-up where the extra subtree finds a good bound early. It is a reading of the source, not a result: a cause that depends on the order of layers and planes after the priority sort and on which commits the kernel rejects cannot be settled by reading. **Not claimed.**

The recorded numbers fit C1 as a rough scale only: if every commit of the search cost about the 44.6 us of the final test, 4.02 s would be about 90 thousand commits in plain and 0.75 s about 17 thousand in comp. That arithmetic is **inferred** and assumes a constant per-commit cost, which was not measured (and the per-commit cost with fewer enabled planes is probably lower, so the real counts may be higher).

## 6. Proposed check (not run)

A short board session, read-only apart from TEST_ONLY commits, through `scripts/liftoff-board-run.sh` and with `scripts/display-guard.sh` around the DRM-master session as for the other Pi 5 runs. **Not run here; no board was touched.**

1. Make two one-frame files from `rpi5-bcm2712.xcheck`: frame 34 alone, and the same with `liftoff-composition-layer on`. Use only `driver_real` (the Rust side is not needed).
2. Run each file with `--verbose` and `--timeout-ns` left at the default. From the stderr, read for each run: the "Found plane allocation ... (score, candidate planes, tests: N)" line (the commit count N), the number of "Found a better allocation with score=" lines and the order of their scores, the number of "Early-exit because ... is the best possible score" lines, and the number of "test-only commit failed" lines per plane id. All of these are libliftoff debug output (read from source, `alloc.c`). Keep the stderr; `driver_real` prints it through its log handler.
3. Repeat each run at least five times, alternating plain and comp, with the governor pinned to one frequency (as in the other pages' "not measured" list) and the board otherwise idle, and record `apply_ns` and N each time.
4. Decide:
   - **C1** if N(comp) is much smaller than N(plain) and the comp log shows a `best_score` of 13 (or similar) found before the first 14/14 allocation, with early-exit lines after it; `apply_ns / N` is similar in both.
   - **C2** if N is about equal and `apply_ns / N` differs by the observed 5x.
   - **C3** if both counts and time per commit match across runs once the frequency is pinned, and the 4.0 s and 0.75 s both repeat at one frequency only for one run order.
   - **C4** if the failure counts per plane differ between runs (the failing plane ids, and with `-ENOSPC` against `-EINVAL` if the log distinguishes them), at equal depth; confirm which check refuses with the kernel's atomic debug log if the board allows it (kernel debug level not changed without a decision).
5. Optionally a third file with the composition layer on and frame 34's 14 layers reduced to 13, to see whether the speed-up needs the case "layers exceed the usable planes by the composition layer"; this separates C1 from a per-frame effect.

If C1 is confirmed, the same log would also say whether the comp slowdown on frames 0 to 33 is the extra composed subtree (a high N in comp with `best_score` raised late), which the Pi 5 page §6 marks "inferred".

## 7. Limits

- No board access in this item. Every statement about what the kernel and libliftoff did on 2026-12-15 is from the recorded output or the source, never from a new run.
- The libliftoff source is the pin of the page; the vc4 source is the Raspberry Pi tree branch for the same series, not the booted point release.
- The sorted layer order inside libliftoff and the exact failing plane/layer combinations were not traced; a trace would need either a run with the debug log or a host replay with the fake driver (which has no vc4 limits).
- One board, one boot, one sample of the comp figure. This is portability evidence only and makes no M1, M2 or M3 claim.
