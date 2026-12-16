# Generated sweep frames: host baseline, RK3588 NanoPC-T6, RK3572 OK3572-C, STM32MP257F-DK (2026-12-16)

Host-only baseline for the board runs of plan item "the generated frames on a board" (WP5-04). It is portability evidence only: **no hardware claim and no M1, M2 or M3 claim**. No device was used. Tags: **observed host (2026-12-16)** = produced by the tools on the host that day; **read from source** = read in the named file; **inferred** = reasoning from those two. The generated frame files are scratch output and are not in the repository.

## 1. How the files were made

- Repository commit: `3f665e8a8c839cd3b1516cd5ec1c792b797b7890` (observed host, 2026-12-16).
- Driver: `tools/liftoff-crosscheck/build-liftoff.sh` built libliftoff `c4226a79b7a52f59bb51789b1eda112658609125` (c4226a7) with the fake libdrm and the C fake driver `liftoff-xcheck-driver` (observed host, 2026-12-16).
- Command, from `tools/liftoff-crosscheck/`, per topology `T` in `rk3588-nanopc-t6`, `rk3572-ok3572-c`, `stm32mp257f-dk`:

```
cargo run --release -- sweep topologies/T.xcheck --driver <fake driver> --out <dir>/T --frame-budget-ms 1000
```

- Generator header, printed by `sweep` and also in line 2-3 of every chunk file (observed host, 2026-12-16): `GEN_VERSION=1 seed=0x5eed11f70ffc4226 samples=200 edge=off (all layers inside the output)`. The seed and samples are the defaults: `DEFAULT_SEED` and `DEFAULT_SAMPLES` in `src/sweep.rs` (read from source). No `--seed`, `--samples` or `--edge` was given.
- The files are a pure function of topology, name, seed, samples and `GEN_VERSION` (read from source: `src/sweep.rs` module docs). A board machine that regenerates with the same commit and command must get the sha256 values of section 4; a different value means a different commit, topology file or generator.
- The files were written below `$TMPDIR` on the host, in a directory named after the topology (`<out>/T/T/*.xcheck`). The sha256 is of the file, which carries no host path (inferred from the header lines: they hold the topology name, not the output directory; the `driver:` and `frame files:` path lines are in the sweep report only).
- Each chunk file embeds the whole topology (output, planes, formats), then its `buffer` and `frame` records (observed host, 2026-12-16).

## 2. Planes reaching the output, layer-count range (read from source)

`P` is the number of planes whose `outputs` mask has bit 0 set for the first output (`topo()` in `src/sweep.rs`, `planes.filter(|p| p.outputs & 1 != 0)`; the first `output` line of the topology is the only output swept). Layer count is `1 ..= min(P+2, 16)` (`n_max()`, `MAX_LAYERS = 16` from `composition-core` limits; `notes/frame-generator.md` D1).

| topology | first output (CRTC id, size) | planes counted in P (plane ids) | P | max layers `min(P+2,16)` |
|---|---|---|---|---|
| `rk3588-nanopc-t6` | 81, 1920x1080 | 33 primary; 45, 51, 57, 63, 69, 75 overlay (39 is a primary of the other output, mask 0x0) | 7 | 9 |
| `rk3572-ok3572-c` | 94, 1920x1080 | 59 primary; 149, 167, 184 overlay; 77 cursor (mask 0x1). The second output (141, 1024x600) is not swept | 5 | 7 |
| `stm32mp257f-dk` | 41, 1920x1080 | 34 primary; 42, 49 overlay | 3 | 5 |

The cursor plane 77 counts in P on the OK3572-C because the generator does not filter by plane kind (inferred from `topo()`; `notes/frame-generator.md` says cursor planes are not generated as layers). Observed layer counts in the files are in the tables of section 4 and match `1 ..= max` (observed host, 2026-12-16).

## 3. Frames per family (read from source, checked against the files)

Formulas read from `src/sweep.rs` (`n_max` = max layers above; `F` = number of distinct (fourcc, modifier) pairs over the planes counted in P):

- `fill`: `n_max` frames (one per layer count 1 ..= `n_max`).
- `zperm`: `2 x sum over n = 2..n_max of |z_orders(n)|`; `|z_orders(n)|` is `n!` for n <= 4 and `2n` for n >= 5 (identity, reversed, n-1 rotations, n-1 adjacent swaps); times 2 for disjoint and overlapping slots.
- `fmt`: `2F` (each pair alone, then each after a common-format layer).
- `scale`: 12 (six factors, two plane roles).
- `tie`: 12 (`n` = 2..4, two z orders, disjoint and overlapping; 4 only when `n_max` >= 4, true on all three).
- `alpha0`: for n = 2..`n_max`: `n+1` frames when n <= 4, 3 frames when n >= 5.
- `rand`: `samples` = 200.

`FAMILY_CAP` is 500 and applies to every family but `rand`; the largest family here is `zperm` with 204 frames (RK3588), so no family is thinned. No `thinned:` line was printed by any of the three sweeps (observed host, 2026-12-16; `grep thinned` over the three reports found nothing). Files hold at most 250 frames and at most `MAX_BUFFERS` = 64 buffers (`FRAMES_PER_FILE`, `MAX_BUFFERS` in `src/sweep.rs`, read from source), which is why `rand` is split into several chunk files of fewer than 250 frames.

| family | formula | RK3588 (n_max 9) | RK3572 (n_max 7) | STM32MP257 (n_max 5) |
|---|---|---|---|---|
| fill | n_max | 9 | 7 | 5 |
| zperm | see above | 204 | 136 | 84 |
| fmt | 2F | 106 (F = 53) | 78 (F = 39) | 48 (F = 24) |
| scale | 12 | 12 | 12 | 12 |
| tie | 12 | 12 | 12 | 12 |
| alpha0 | see above | 27 | 21 | 15 |
| rand | samples | 200 | 200 | 200 |
| **total** | | **570** | **466** | **376** |

The totals equal the `total` line of the sweep report for each model setting (observed host, 2026-12-16: 570, 466, 376), and the sums of the per-family class counts in section 5. The formulas reproduce every observed count (inferred: formula from source, counts from the files). The sweep prints `frame files: ... (14 sets)`, `(12 sets)`, `(11 sets)` (observed host, 2026-12-16); this equals the chunk-file counts in section 4.

## 4. Chunk files, frames and sha256 (observed host, 2026-12-16)

Frames and layer range are counted from the files. sha256 is of the file as written.

### rk3588-nanopc-t6 (570 frames, 14 files)

| chunk file | family | frames | layers | sha256 |
|---|---|---|---|---|
| `rk3588-nanopc-t6.observed.alpha0.00.xcheck` | alpha0 | 27 | 2-9 | `2435ef7f5a36c33a0915d8130cb6e0d9fdaf48317f100ad2b877a513f0489318` |
| `rk3588-nanopc-t6.observed.fill.00.xcheck` | fill | 9 | 1-9 | `00fdd58f4f3d49062bf4c6e275c7dd9e3536e714477b2cc3a2b241ca92d48b73` |
| `rk3588-nanopc-t6.observed.fmt.00.xcheck` | fmt | 106 | 1-2 | `6068753f2ebebadf9d775524f6fb4c381289f16f50275dddad24fcc9ce24a98c` |
| `rk3588-nanopc-t6.observed.rand.00.xcheck` | rand | 27 | 2-9 | `5157663a52c63344b82f8dd9bc0ec871b958480143285532b00d516d56622568` |
| `rk3588-nanopc-t6.observed.rand.01.xcheck` | rand | 29 | 1-9 | `2d4863ca98ee4171dd78fa592fa9343207e934b87e4934cc7526690fbb859f69` |
| `rk3588-nanopc-t6.observed.rand.02.xcheck` | rand | 19 | 2-9 | `cbfea812332751c025d48268645c3afa1cc9b6ebc4de77e8160f6b22acdcd7c7` |
| `rk3588-nanopc-t6.observed.rand.03.xcheck` | rand | 27 | 1-9 | `cbee663de81056b65f61c5a44043181ee041d3cf9c0912e8830501259ccd3c3f` |
| `rk3588-nanopc-t6.observed.rand.04.xcheck` | rand | 21 | 1-9 | `08331e6084fc3bb5e37032ca2f1e8df5d7cb267a4bcea4acf8b878a83536c7f8` |
| `rk3588-nanopc-t6.observed.rand.05.xcheck` | rand | 20 | 2-9 | `1676013ab7cbcd64e674f3de9e2ba690485193c3a26d4cb4c170d71059ae908c` |
| `rk3588-nanopc-t6.observed.rand.06.xcheck` | rand | 29 | 1-9 | `39f80759ef50fc60aabc8f5b837dc2ecf4df69da3f6c53822eeff2d25ec20d04` |
| `rk3588-nanopc-t6.observed.rand.07.xcheck` | rand | 28 | 1-9 | `ea2173b65454ffc6d041c4b86f0bfcda6580f6175dc79e9c1a70873752dacd00` |
| `rk3588-nanopc-t6.observed.scale.00.xcheck` | scale | 12 | 1-2 | `3a6e7bef02d068668b3474a4d4751ee723c14a4484fa7a041df6ad679a646668` |
| `rk3588-nanopc-t6.observed.tie.00.xcheck` | tie | 12 | 2-4 | `9e0122d8246fe339fb658b3ff5000ec88a6995066d5a7317ecd295f1de8377cb` |
| `rk3588-nanopc-t6.observed.zperm.00.xcheck` | zperm | 204 | 2-9 | `b125ae423d08db02a52ed8eb2d66607e86dc3b07bf8f4b721236aa9948b3639e` |
family totals: {'alpha0': 27, 'fill': 9, 'fmt': 106, 'rand': 200, 'scale': 12, 'tie': 12, 'zperm': 204} 570

### rk3572-ok3572-c (466 frames, 12 files)

| chunk file | family | frames | layers | sha256 |
|---|---|---|---|---|
| `rk3572-ok3572-c.observed.alpha0.00.xcheck` | alpha0 | 21 | 2-7 | `8198e714c799ffda4c5ffb13e0019ba284aaba4f26a48fee0515554635f1b9fc` |
| `rk3572-ok3572-c.observed.fill.00.xcheck` | fill | 7 | 1-7 | `a796fa4ed8b4690a9b152819a4b57a81b804131047f362c251d5e5fbc0cd9aaa` |
| `rk3572-ok3572-c.observed.fmt.00.xcheck` | fmt | 78 | 1-2 | `9538952ea60236ac879868197d17e32910cf1bcd5f3ecbbaac9589fc9e6e3dee` |
| `rk3572-ok3572-c.observed.rand.00.xcheck` | rand | 33 | 1-7 | `496786c0c94dd437dcecc80b91aac3df328c35165e0808b4ecc7ad0935c625ce` |
| `rk3572-ok3572-c.observed.rand.01.xcheck` | rand | 35 | 1-7 | `52986032a70da6476a5dbbaad70daa9737aff95824a3fd74466de18cb8d4de81` |
| `rk3572-ok3572-c.observed.rand.02.xcheck` | rand | 32 | 1-7 | `2c1542af15d0869be6ac2e5623cb03408cb3fe51f046309a4ee01ae9d5356b52` |
| `rk3572-ok3572-c.observed.rand.03.xcheck` | rand | 40 | 1-7 | `3685983933a76f937c40f3fec8e28dd0f38e56b8fb68108e1fe2fbf63ce39eec` |
| `rk3572-ok3572-c.observed.rand.04.xcheck` | rand | 34 | 1-7 | `3bad25a7c5999bfa6a3f2747a2401e2d33a2c65d459864acd0b8923185098b0d` |
| `rk3572-ok3572-c.observed.rand.05.xcheck` | rand | 26 | 1-7 | `06a4c4938dea26bc06739065bef8b01d303aa435903115e81f51ebcc41c36d71` |
| `rk3572-ok3572-c.observed.scale.00.xcheck` | scale | 12 | 1-2 | `2b173251f03a66956c585d5aae30e7261bb184b949a591a8f569b41ef1398faf` |
| `rk3572-ok3572-c.observed.tie.00.xcheck` | tie | 12 | 2-4 | `210536b670d00a1fabd609cbfb3fbf76e4e50b389e0aad78d3a1ecb446a920de` |
| `rk3572-ok3572-c.observed.zperm.00.xcheck` | zperm | 136 | 2-7 | `3269b3ddeac9a59f813d871a5db88d560e06d1209853cdd9d2dc54e0e7d8f95f` |
family totals: {'alpha0': 21, 'fill': 7, 'fmt': 78, 'rand': 200, 'scale': 12, 'tie': 12, 'zperm': 136} 466

### stm32mp257f-dk (376 frames, 11 files)

| chunk file | family | frames | layers | sha256 |
|---|---|---|---|---|
| `stm32mp257f-dk.observed.alpha0.00.xcheck` | alpha0 | 15 | 2-5 | `b155366397b4e6a4c8f084c7371e5cecd2c2f543365b250d6caa093b008ea247` |
| `stm32mp257f-dk.observed.fill.00.xcheck` | fill | 5 | 1-5 | `f872164abd292e802710904f04dc890583762f88b2ec4e66c07328efb490200c` |
| `stm32mp257f-dk.observed.fmt.00.xcheck` | fmt | 48 | 1-2 | `cf7b1864eacca15c4a7b66227046e64da6396ffd88ce1a2b2b24136e8c0c57ef` |
| `stm32mp257f-dk.observed.rand.00.xcheck` | rand | 51 | 1-5 | `e65fd3e760bb15bde1e5424f8e608a9e2ee5cae6d44e3df9a217cb973db0d172` |
| `stm32mp257f-dk.observed.rand.01.xcheck` | rand | 46 | 1-5 | `00a9a87cb7277c355d3632c841eba345a157b5f811ab001009074b14dd5280b8` |
| `stm32mp257f-dk.observed.rand.02.xcheck` | rand | 47 | 1-5 | `e4fadb08de43518296bcde4e635eebb457e47a37787012cdc6262d64b8bbf23b` |
| `stm32mp257f-dk.observed.rand.03.xcheck` | rand | 47 | 1-5 | `1a9f8c2bbed882b0db18ef210a0e052aff0dfbcb609a291f4d962920aef00873` |
| `stm32mp257f-dk.observed.rand.04.xcheck` | rand | 9 | 1-5 | `01e63dd1cd2836371c63e8bfa046e24226732aea8207c021044248bebd0ba6a3` |
| `stm32mp257f-dk.observed.scale.00.xcheck` | scale | 12 | 1-2 | `ccd42d810e37631025603c3a0b0961ba022ebf803a2c2290eb0eb69012ebe80b` |
| `stm32mp257f-dk.observed.tie.00.xcheck` | tie | 12 | 2-4 | `ea808049aa8d268a8af351925981ecf8aca996565eea504a3d54e5a54052cdaf` |
| `stm32mp257f-dk.observed.zperm.00.xcheck` | zperm | 84 | 2-5 | `bc2e3a118d1967382a4b13283be5cbf795f0202d4ef566ac7e60772c3a84d702` |
family totals: {'alpha0': 15, 'fill': 5, 'fmt': 48, 'rand': 200, 'scale': 12, 'tie': 12, 'zperm': 84} 376

The `family totals` lines above match section 3.

## 5. Fake model predictions (observed host, 2026-12-16)

From the `sweep` reports, fake driver (libliftoff c4226a7 on the fake libdrm), `profile generic`, `--frame-budget-ms 1000`. Classes are the sweep's `core` against `liftoff` comparison on the fake model, not a board; `structural` is the accept-all check, `full` the model check. **No frame was `not-compared(timeout:...)` and none was `skipped`**: every class table has only the four classes shown (observed host, 2026-12-16). The 1000 ms budget was therefore never used up on these topologies.

Host wall time (observed host, 2026-12-16): the sweep reports print `elapsed: 0.8 s` (RK3588), `0.8 s` (RK3572), `0.3 s` (STM32MP257); the whole `cargo run` took about 9 s each, three runs in parallel including the Cargo start-up.

### Totals per model setting

| topology | model | both-accept | both-reject | core-only | liftoff-only | total |
|---|---|---|---|---|---|---|
| RK3588 | structural | 213 | 348 | 5 | 4 | 570 |
| RK3588 | full | 213 | 352 | 5 | 0 | 570 |
| RK3572 | structural | 277 | 145 | 15 | 29 | 466 |
| RK3572 | full | 270 | 174 | 22 | 0 | 466 |
| STM32MP257 | structural | 160 | 191 | 5 | 20 | 376 |
| STM32MP257 | full | 160 | 211 | 5 | 0 | 376 |

Alpha-0 frames compared without their alpha-0 layers: 27 (RK3588), 21 (RK3572), 15 (STM32MP257) (same report lines).

### Per family (a = both-accept, r = both-reject, c = core-only, l = liftoff-only)

RK3588, structural: alpha0 a17 r10; fill a3 r6; fmt a106; rand a55 r140 c5; scale a8 l4; tie a8 r4; zperm a16 r188. RK3588, full: the same except scale a8 r4 (the four liftoff-only frames become both-reject).

RK3572, structural: alpha0 a17 r2 l2; fill a4 r2 l1; fmt a75 c3; rand a95 r89 c12 l4; scale a10 l2; tie a12; zperm a64 r52 l20. RK3572, full: alpha0 a17 r4; fill a4 r3; fmt a75 c3; rand a88 r93 c19; scale a10 r2; tie a12; zperm a64 r72.

STM32MP257, structural: alpha0 a13 r2; fill a3 r2; fmt a48; rand a66 r115 c5 l14; scale a6 l6; tie a8 r4; zperm a16 r68. STM32MP257, full: alpha0 a13 r2; fill a3 r2; fmt a48; rand a66 r129 c5; scale a6 r6; tie a8 r4; zperm a16 r68.

Reading (inferred from the tables): on the fake model most `zperm` frames are both-reject because they have more layers than planes and no composition layer is set (the fake driver sets none), and the model-vs-liftoff differences concentrate in `scale` and `rand` (scaling, transform limits the structural check ignores) and in `core-only` frames where libliftoff stops with a partial placement. These classes predict nothing about a kernel. They are the baseline against which a board page counts its own classes.

## 6. How `real` and the table script class a frame that hit `--timeout-ns` (read from source)

- libliftoff (`alloc.c` of c4226a7, read from source): when the deadline passes, the search `break`s and keeps the best allocation found so far. `liftoff_output_apply` still returns 0 and applies that partial result (`apply_current`). With `timeout_ns` 0 libliftoff uses 1 ms (a default, not measured here); `driver_real` defaults to 60 s (`PROTOCOL-real.md`, `--timeout-ns`).
- `driver_real.c` (read from source): after `liftoff_output_apply` it prints `apply_ns` (wall time of the call) and runs one `TEST_ONLY` commit of the partial request. It prints `verdict=accept` or `reject:<ERRNO>` from that commit. **It prints no timeout marker.** A timed-out frame therefore looks like any other frame with fewer `placed` layers.
- `src/real.rs` `classify()` (read from source) has no timeout case. Its classes are `same-split`, `advise-more-planes`, `liftoff-more-planes`, `both-reject`, `verdict-disagree` and `not-compared(<reason>)` with the reasons `no-liftoff`, `liftoff-skipped`, `advise-skipped`. A partial placement is compared by placed count like a complete one, so a timed-out frame will usually show up as `advise-more-planes` or `verdict-disagree` and look like a planner difference. `scripts/liftoff-real-table.py` has no `timeout` handling either (`grep -i timeout` finds nothing); it prints the class the result file carries and the times.
- **Recommendation for a board page** (inferred): count a frame as `liftoff-timeout` when the C driver's `apply_ns` is at least the `--timeout-ns` value used for the run (`apply_ns >= timeout`), and take it out of every class count: it is never compared, and no `same-split` or `advise-*` count includes it. Report the number of such frames per run and per family next to the class table, list their names, and give the Rust verdict separately. The test is exact enough because `check_deadline` is evaluated per candidate step, so an apply that stopped on the deadline took at least the timeout; a run that finishes just under it is counted as complete (inferred).
- **Expected maximum libliftoff time per run at `--timeout-ns 1000000000`** (inferred, upper bound = frames the C driver actually runs x 1 s, plus the final `TEST_ONLY` commit and the buffer set-up per frame, not measured): the counts of frames the C driver will not skip are in section 7. With every runnable frame timing out the bound is 16 s (RK3588), 345 s (RK3572) and 353 s (STM32MP257) of `liftoff_output_apply`; counting all frames in the file it would be 570 s, 466 s and 376 s. The fake sweep used up none of its 1000 ms budget (section 5), and the largest search here is 9 layers on 7 planes (RK3588), so a timeout is unlikely but not excluded on a real device where each candidate test is a kernel call (inferred; not measured on a board).

## 7. Generated features against what the 35-frame board pages showed (inferred from the pages and the protocol)

Pages read: `docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md`, `docs/liftoff-board-ok3572-c-2026-12-15-afbc-comp.md`, `docs/liftoff-board-stm32mp257f-dk-premul-2026-12-15.md`. On all three the 35 hand-made frames gave one skipped frame (frame 29, `skipped:unsupported-format`, a format not in the driver's list) and no `reject:*` (observed on each board, 2026-12-15, as the pages state). The C driver's skip rules are read from `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`: only the listed fourcc values can be made as dumb buffers (anything else is `skipped:unsupported-format`), and only modifier 0 (linear) and `DRM_FORMAT_MOD_INVALID` for frame layers (anything else is `skipped:unsupported-modifier`). The generator draws every layer's (fourcc, modifier) from the topology's plane format lists, which include the AFBC and other modifiers and formats outside that list. I counted frames with a buffer that breaks one of the two rules with a script over the generated files (observed host, 2026-12-16; format is checked first, so a frame that breaks both is in the format column):

| topology | frames | runs on the C driver (inferred) | `unsupported-format` | `unsupported-modifier` only |
|---|---|---|---|---|
| RK3588 | 570 | 16 (all in `fmt`) | 83 (`fmt` 22, `rand` 61) | 471 |
| RK3572 | 466 | 345 | 85 (`fmt` 22, `rand` 63) | 36 |
| STM32MP257 | 376 | 353 | 23 (`fmt` 4, `rand` 19) | 0 |

(RK3588: 77 of the 83 format frames also carry a non-linear modifier. RK3572: 8 of the 85.)

- **RK3588**: the plane format lists carry AFBC modifiers (`0x800000000000001`, `...41`, `...11`) for most RGB formats, and the generator's `common` format for `fill`, `zperm`, `tie`, `alpha0`, `scale` is XR30 with `0x800000000000001`. So every frame of those families, 471 of 570, is `skipped:unsupported-modifier` on the C driver, and only 16 `fmt` frames whose formats are linear and in the driver's list can run. This is the roadmap item "AFBC frame-layer buffers" (L-c): the 35-frame page used linear frame layers and an AFBC *composition* buffer only. The Rust `real` side makes buffers in `src/real.rs` (`add_buffer`: non-linear modifiers are refused for the two-plane YUV formats; other modifiers were not traced), so the Rust side's skip set for these frames is **not read here**; the board item must take it from its own run.
- **RK3572**: the planes list linear plus the `0x800000000000022` family only for some formats; 36 frames use that modifier and are skipped on the C driver. The generated transforms include `flip_h` (102 layers) and `flip_v` (98 layers) that the planes accept. The 35-frame page showed no `EINVAL` anywhere and 13 `Invalid source ... at Cursor0` kernel lines (observed ok3572-c, 2026-12-15, as that page states); the cursor plane 77 is in P, so generated frames of 5 layers may meet that refusal again (inferred).
- **STM32MP257**: all modifiers are linear; the 23 format-skipped frames use formats outside the driver's list (`YV12` and `YU12`, three-plane YUV, from the buffer lines of the files; `RA24`, `RX24`, `BA24`, `BX24`, `AR12` and `XR12` are in the driver's list). `rot90`, `rot180`, `rot270` and flips appear in 130 layers; the 35-frame page showed the kernel refusing rotation and scaling as composed layers on frames 23, 24, 28 (observed stm32mp257f-dk, 2026-12-15, as the page states), so rotation-bearing generated frames are expected to show composed layers (inferred).
- **Off-screen**: none. `edge=off` keeps every layer inside the output (observed in the header, 2026-12-16), so the off-screen frames 25 and 26 of the 35-frame pages have no generated counterpart. The 35-frame pages showed libliftoff keeping an off-screen layer on a plane on the STM32MP257 and the OK3572-C (frame 25, `accept 2/2`); that case is not exercised by the generated set.
- **Scaling**: `scale` and `rand` frames include 2x, 4x, 16x and width-only scaling, and source buffers up to 7680x4320 (RK3588: 11 buffers, above `max_source` 4096x7680 width; the fake model counts those). The 35-frame pages do not show whether a kernel refuses them; the board runs will.
- **Zero-alpha**: the `alpha0` frames are compared without their alpha-0 layers on the fake model; whether libliftoff and the Rust planners drop them the same way on a board is open (inferred).

## 8. For the board items

1. Regenerate on the board's machine with the command of section 1 at the commit above (or a later one with the same `GEN_VERSION` and unchanged topology files), then compare `sha256sum` of every chunk file with section 4 before submitting anything. A mismatch is to be reported, not worked around.
2. The 570/466/376 totals, the family counts and the layer ranges are the expected sizes. A board page should state how many frames each planner skipped, using the section 7 counts as the C-driver prediction (RK3588 especially: 554 of 570 frames cannot run on `driver_real` as it is).
3. Count `liftoff-timeout` frames separately as in section 6; use a `--timeout-ns` value and state it.
4. Do not copy the generated files into the repository, and keep addresses, host names and serial paths out of the pages.

Sources: `tools/liftoff-crosscheck/src/sweep.rs`, `src/real.rs`, `notes/frame-generator.md`, `c/real/PROTOCOL-real.md`, `c/real/driver_real.c`, libliftoff c4226a7 `alloc.c`, `scripts/liftoff-real-table.py`, and the three board pages named in section 7.
