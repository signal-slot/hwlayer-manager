# Generated sweep frames: host baseline for the Verdin AM62P and the Verdin i.MX95 (2026-12-17)

Host-only baseline for WP5-04's "generated frames on a board" (the open item in `docs/open-issues.md`) on the two topologies the 2026-12-16 baselines left out: `tools/liftoff-crosscheck/topologies/am62p-verdin.xcheck` and `tools/liftoff-crosscheck/topologies/imx95-observed.xcheck`. It is the companion of [`liftoff-sweep-baseline-rk-stm-2026-12-16.md`](liftoff-sweep-baseline-rk-stm-2026-12-16.md) and [`liftoff-sweep-baseline-bcm-2026-12-16.md`](liftoff-sweep-baseline-bcm-2026-12-16.md), and follows their section order.

**This page is portability evidence only. It makes no hardware claim and no M1, M2 or M3 claim. No device was used**: every figure here comes from the fake driver on a host. The generated frame files are scratch output under `$TMPDIR` and are not in the repository.

Origin tags: **observed host (2026-12-17)** = produced by the tools on the host that day; **read from source** = read in the named file; **inferred** = a conclusion from those two, not run.

## 1. How the files were made

| item | value |
|---|---|
| Repository commit | `9395546552acb9603c63422bff8c8e53d775917c` (observed host, 2026-12-17, `git rev-parse HEAD`; branch `connected/01a285de-fb60-71cd-9a51-2f8a9e9af4d9`, tree clean) |
| Build | `tools/liftoff-crosscheck/build-liftoff.sh`: libliftoff `c4226a79b7a52f59bb51789b1eda112658609125` (c4226a7) with the fake libdrm and the C fake driver `liftoff-xcheck-driver` (observed host, 2026-12-17) |
| Generator | `tools/liftoff-crosscheck/src/sweep.rs`: `GEN_VERSION = 1`, `DEFAULT_SEED = 0x5eed11f70ffc4226`, `DEFAULT_SAMPLES = 200`, `FAMILY_CAP = 500`, `FRAMES_PER_FILE = 250` (read from source) |
| Command, from `tools/liftoff-crosscheck/`, one per topology `T` | `cargo run --release -- sweep topologies/T.xcheck --driver <fake driver> --out $TMPDIR/sweep/T --frame-budget-ms 1000` |
| Flags **not** given | no `--seed`, no `--samples`, no `--edge` |
| Chunk files | written by `sweep` to `<out>/T/T/T.observed.<family>.<NN>.xcheck` before the comparison starts (read from `src/main.rs` `sweep_cmd`). Never committed (`scripts/check-no-sweep-frames.sh` clean, observed host, 2026-12-17) |

The exact command run for each topology (observed host, 2026-12-17), with `<drv>` the driver path `build-liftoff.sh` printed:

```
cargo run --release -- sweep topologies/am62p-verdin.xcheck  --driver <drv> --out $TMPDIR/sweep/am62p-verdin  --frame-budget-ms 1000
cargo run --release -- sweep topologies/imx95-observed.xcheck --driver <drv> --out $TMPDIR/sweep/imx95-observed --frame-budget-ms 1000
```

Generator header, printed by `sweep` and also in lines 2-3 of every chunk file (observed host, 2026-12-17, identical for both topologies):

```
generator: GEN_VERSION=1 seed=0x5eed11f70ffc4226 samples=200 edge=off (all layers inside the output)
```

The seed and the sample count are the defaults `DEFAULT_SEED` and `DEFAULT_SAMPLES` of `src/sweep.rs` (read from source). `edge=off` is the sweep's default, so every generated layer lies inside the output.

The files are a pure function of topology, name, seed, samples and `GEN_VERSION` (read from source: the `src/sweep.rs` module docs). **Checked, not only inferred** (observed host, 2026-12-17): both sweeps were run a second time into a second directory at the same commit, and every chunk file's sha256 was byte-identical between the two runs. A machine that regenerates at this commit with this command and unchanged topology files must therefore get the sha256 values of section 4; a different value means a different commit, topology file or generator.

The sha256 is of the file as written, which carries no host path: the header lines hold the topology name, not the output directory (inferred from the files; the `driver:` and `frame files:` path lines are in the sweep report only). Each chunk file embeds the whole topology (output, planes, formats), then its `buffer` and `frame` records (observed host, 2026-12-17).

## 2. Planes reaching the output, layer-count range

`P` is the number of planes whose `outputs` mask has bit 0 set for the first output (`topo()` in `src/sweep.rs`: `planes.filter(|p| p.outputs & 1 != 0)`; only the first `output` line of a topology is swept). Layer count is `1 ..= min(P+2, 16)` (`n_max()`; `MAX_LAYERS = 16` from `composition-core` limits, `notes/frame-generator.md` D1). `F` is the number of distinct `(fourcc, modifier)` pairs over the planes counted in `P`.

| topology | profile | first output (CRTC id, size) | planes counted in `P` (plane ids) | `P` | `F` | max layers `min(P+2,16)` |
|---|---|---|---|---|---|---|
| `am62p-verdin` | `generic` | 38, 1024x600 | 31 primary; 41 overlay (both `outputs=0x1`) | 2 | 29 | 4 |
| `imx95-observed` | `imx95dpu` | 39, 1280x800 | 31 primary; 51, 59, 67, 75, 83 overlay (`outputs=0x1`). 42 is a primary with `outputs=0x0` and is not counted | 6 | 13 | 8 |

(read from source: `src/sweep.rs` `topo()` and `n_max()`; the plane and format lines from `grep` of the two topology files. Observed host, 2026-12-17.)

Both topology files hold exactly one `output` line, so there is no second output to leave out (read from source). Every plane of both topologies lists its formats with modifier `0x0`, and all planes that count in `P` list the same format set, so `F` is that set's size: 29 for the AM62P, 13 for the i.MX95 (read from source; `MAX_FORMATS = 32`, so neither is truncated).

Observed layer counts in the generated files are in the tables of section 4 and match `1 ..= max` for each topology (observed host, 2026-12-17): the AM62P files reach 4 layers, the i.MX95 files 8.

## 3. Frames per family

Formulas read from `src/sweep.rs` (`n_max` as above, `F` as above):

- `fill`: `n_max` frames (one per layer count `1 ..= n_max`).
- `zperm`: `2 x sum over n = 2..n_max of |z_orders(n)|`; `|z_orders(n)|` is `n!` for n <= 4 and `2n` for n >= 5 (identity, reversed, n-1 rotations, n-1 adjacent swaps); times 2 for the disjoint and the overlapping slots.
- `fmt`: `2F` (each pair alone, then each after a common-format layer).
- `scale`: 12 (six factors, two plane roles).
- `tie`: 12 (`n` = 2..4, two z orders, disjoint and overlapping; 4 only when `n_max` >= 4, true on both).
- `alpha0`: for n = 2..`n_max`: `n+1` frames when n <= 4, 3 frames when n >= 5.
- `rand`: `samples` = 200.

`FAMILY_CAP` is 500 and applies to every family but `rand`. The largest family here is `zperm` with 168 frames (i.MX95) and 64 (AM62P), so **no family is thinned and no `thinned:` line was printed by either sweep** (observed host, 2026-12-17; `grep thinned` over both sweep reports found nothing). Files hold at most 250 frames and at most `MAX_BUFFERS` = 64 buffers (`FRAMES_PER_FILE`, `MAX_BUFFERS` in `src/sweep.rs`, read from source), which is why `rand` is split into several chunk files; neither topology's `zperm` reaches the 250-frame file bound, so each fits in one file.

| family | formula | AM62P (`n_max` 4, `F` 29) | i.MX95 (`n_max` 8, `F` 13) |
|---|---|---|---|
| fill | `n_max` | 4 | 8 |
| zperm | see above | 64 | 168 |
| fmt | `2F` | 58 (`F` = 29) | 26 (`F` = 13) |
| scale | 12 | 12 | 12 |
| tie | 12 | 12 | 12 |
| alpha0 | see above | 12 | 24 |
| rand | `samples` | 200 | 200 |
| **total** | | **362** | **450** |

The `zperm` sums are 2+6+24 = 32 (AM62P) and 2+6+24+10+12+14+16 = 84 (i.MX95), each times 2. The `alpha0` sums are 3+4+5 = 12 (AM62P) and 3+4+5+3+3+3+3 = 24 (i.MX95) (inferred from the formulas; the formulas reproduce every observed count, with the counts from the files).

**The family totals equal the `total` line of each sweep report** (observed host, 2026-12-17): 362 for `am62p-verdin` and 450 for `imx95-observed`, in both model settings of each report. They also equal the sums of the per-family class counts of section 5. The sweep prints `frame files: ... (10 sets)` and `(13 sets)`; that equals the chunk-file counts of section 4 (observed host, 2026-12-17).

Two features of these two topologies, read from source and visible in the files (observed host, 2026-12-17):

- **Transforms.** Neither topology offers a rotation or a flip (`transforms=normal` on the AM62P planes, `transforms=-` on the i.MX95 planes), so `topo()`'s transform list is empty and every generated layer is `transform=normal`. Neither the AM62P nor the i.MX95 generated set exercises rotation.
- **Blend.** The AM62P planes offer `premul,coverage` only, so `base_blend` is premultiplied and no generated layer is opaque: 911 `premul` and 47 `coverage` layers. The i.MX95 planes offer `opaque,premul,coverage`, and its files carry 2106 `premul`, 163 `opaque` and 77 `coverage` layers. This matters for the AM62P board leg: §5.2 of [`liftoff-board-verdin-am62p-2026-12-14.md`](liftoff-board-verdin-am62p-2026-12-14.md) records that tidss offers no `None` blend, that `driver_real` asks for value 2 for an opaque layer, and that libliftoff then placed nothing on 31 of the 34 frames it ran. The generated AM62P set has no opaque layer, so that particular refusal is not reproduced by it (inferred).

## 4. Chunk files, frames and sha256

Frames and layer range are counted from the files. sha256 is of the file as written. (observed host, 2026-12-17)

### 4.1 am62p-verdin (362 frames, 10 files)

| chunk file | family | frames | layers | sha256 |
|---|---|---|---|---|
| `am62p-verdin.observed.alpha0.00.xcheck` | alpha0 | 12 | 2-4 | `bfbbf7cf651944a64a2c35a6af1ebfe59ced4e795a384b91a0fce3c67aba4f1c` |
| `am62p-verdin.observed.fill.00.xcheck` | fill | 4 | 1-4 | `cfff9ba62639fdb29e37fef55f62680a440ffaa6db4a538c0a132dce8b762d76` |
| `am62p-verdin.observed.fmt.00.xcheck` | fmt | 58 | 1-2 | `976a031640166b6a46e8e3e75753f7f3d31fe6395ed1ec08051fc01f7187478b` |
| `am62p-verdin.observed.rand.00.xcheck` | rand | 72 | 1-4 | `e2d584efb255bd0191fcd1107da9d502f10aecb3168676d775c49cdfb5c2f1ee` |
| `am62p-verdin.observed.rand.01.xcheck` | rand | 48 | 1-4 | `33a3b4dd3f3bccdcb6c0939ed26eefb663162e1c47559933fbb68857523baeb2` |
| `am62p-verdin.observed.rand.02.xcheck` | rand | 55 | 1-4 | `f9b49d2b1fecf611b88178ef3c1f8517a98d1023d6a84ed062b3d1ed81717c58` |
| `am62p-verdin.observed.rand.03.xcheck` | rand | 25 | 1-4 | `95ebcb7487fae8384984e264998bf139ad390dff8680106dd5a57f78353a9899` |
| `am62p-verdin.observed.scale.00.xcheck` | scale | 12 | 1-2 | `11267988a64fe33d0c46bf05be3d4ccd338d29035f6b708c596a3f16fc5a4a85` |
| `am62p-verdin.observed.tie.00.xcheck` | tie | 12 | 2-4 | `35d9b9682e1b6e24428dcfae3f1c13ffd88bb281019d8607daa8259fa7acf359` |
| `am62p-verdin.observed.zperm.00.xcheck` | zperm | 64 | 2-4 | `8e70a68521805a7212e51839244eb6723c2a817d1a6419843f2940008ba2dc12` |
| total | | 362 | | |

family totals: alpha0 12, fill 4, fmt 58, rand 200, scale 12, tie 12, zperm 64 — 362.

### 4.2 imx95-observed (450 frames, 13 files)

| chunk file | family | frames | layers | sha256 |
|---|---|---|---|---|
| `imx95-observed.observed.alpha0.00.xcheck` | alpha0 | 24 | 2-8 | `80542f13b435f1cc7416a5a1626de5434e263b78480ad9471dd2ca445ae35ff4` |
| `imx95-observed.observed.fill.00.xcheck` | fill | 8 | 1-8 | `a9cfe19ae1d156075c2851c7da2867ae70a28e0e508397d4bd7e2f10b0149859` |
| `imx95-observed.observed.fmt.00.xcheck` | fmt | 26 | 1-2 | `6ad48fd5980dd2ad6d0af3a3d6c771a6beb98fd182fe31ac5eb081d42f2a86e3` |
| `imx95-observed.observed.rand.00.xcheck` | rand | 28 | 1-8 | `0d2071cc1b6ecc1c427c85825213f37156b7b3047c40b69727a27d228243ef03` |
| `imx95-observed.observed.rand.01.xcheck` | rand | 36 | 1-8 | `27ad411f0f7141e7e65c9b96f0d922ed020ee1c6bb57199cad098ef8a0a0d8bf` |
| `imx95-observed.observed.rand.02.xcheck` | rand | 36 | 1-8 | `35db3d17173d31da837a5a580e692bc2b38bfd7b70dd310f244c132437d626bb` |
| `imx95-observed.observed.rand.03.xcheck` | rand | 29 | 1-8 | `376f30533670cf97bdecdfd59806455c2f57d03230bac47ff0182b7ac45b04a2` |
| `imx95-observed.observed.rand.04.xcheck` | rand | 33 | 1-8 | `e5a78e97deb7588760b67ed935b03f5a38539d3f44d3e69cc7f4f1df2ef1861a` |
| `imx95-observed.observed.rand.05.xcheck` | rand | 32 | 1-8 | `611d71cbe03815de0c70b5403b2b70b0e7cf2d5aa0e857a848e3cf63e605b6f8` |
| `imx95-observed.observed.rand.06.xcheck` | rand | 6 | 2-8 | `d3053e6504845c938f73f06a0f46ed4760897a51aa1bcd9294dc3ce37407c2e3` |
| `imx95-observed.observed.scale.00.xcheck` | scale | 12 | 1-2 | `009286673677eed76ace74f67f7492010de852358449d4eee37335e1fa519d8b` |
| `imx95-observed.observed.tie.00.xcheck` | tie | 12 | 2-4 | `1c3e6be655f36eca226e972e9aa38b149f58cf93948f46ea7676546781592de7` |
| `imx95-observed.observed.zperm.00.xcheck` | zperm | 168 | 2-8 | `23e30942d6811d2d953a158361b02945ea51ff391676f0ce3f412fca459548a0` |
| total | | 450 | | |

family totals: alpha0 24, fill 8, fmt 26, rand 200, scale 12, tie 12, zperm 168 — 450.

The `family totals` lines match section 3 and the `total` line of each sweep report (observed host, 2026-12-17).

## 5. Fake model predictions

From the `sweep` reports: the Rust core against libliftoff c4226a7 on the fake libdrm, per frame with the 1000 ms budget of section 1 (observed host, 2026-12-17). `structural` is the accept-all check, `full` the model check. The classes are the sweep's `core` against `liftoff` comparison on the fake model, **not a board**.

**No frame was `not-compared(timeout:...)` and none was `skipped`**: every class table below has only the classes shown (observed host, 2026-12-17; `grep 'not-compared('` over both reports finds only the header line that explains the budget). The 1000 ms budget was therefore never used up on either topology.

Host wall time (observed host, 2026-12-17): the reports print `elapsed: 0.1 s` (AM62P) and `elapsed: 6.4 s` (i.MX95); a repeat run of each `cargo run` with the release build already cached took 0.10 s and 6.40 s wall on that host. The first AM62P `cargo run` also did the release build of the workspace and the crate downloads. Both topologies are far smaller than the BCM ones, whose sweeps took 1301 s and 1470 s (observed host, 2026-12-16, `liftoff-sweep-baseline-bcm-2026-12-16.md` §4), so neither ran into the memory limit that page §4.2 reports for Pi 4.

### 5.1 Totals per model setting

| topology | model setting | both-accept | both-reject | core-only | liftoff-only | total |
|---|---|---|---|---|---|---|
| AM62P | structural | 183 | 175 | 0 | 4 | 362 |
| AM62P | full | 171 | 179 | 12 | 0 | 362 |
| i.MX95 | structural | 70 | 207 | 156 | 17 | 450 |
| i.MX95 | full | 80 | 193 | 177 | 0 | 450 |

The core profile the reports name differs by topology (observed host, 2026-12-17): the AM62P report says `profile generic` in both settings, because that is the topology's own profile; the i.MX95 report says `profile generic` for the `structural` accept-all check and `profile imx95dpu` for the `full` model check, because `imx95-observed.xcheck` carries `profile imx95dpu` (read from source: the topology file and `src/xcheck.rs`).

Alpha-0 frames compared without their alpha-0 layers: 12 (AM62P), 24 (i.MX95) — the same report lines. Findings printed: 16 (AM62P), 350 (i.MX95).

### 5.2 Per family (a = both-accept, r = both-reject, c = core-only, l = liftoff-only)

AM62P, structural: alpha0 a8 r4; fill a2 r2; fmt a58; rand a97 r101 l2; scale a10 l2; tie a4 r8; zperm a4 r60.
AM62P, full: alpha0 a8 r4; fill a2 r2; fmt a58; rand a85 r103 c12; scale a10 r2; tie a4 r8; zperm a4 r60.

i.MX95, structural: alpha0 a12 r2 c10; fill a2 r2 c4; fmt a26; rand a22 r143 c30 l5; scale l12; tie a4 c8; zperm a4 r60 c104.
i.MX95, full: alpha0 a12 r2 c10; fill a2 r2 c4; fmt a26; rand a26 r123 c51; scale a6 r6; tie a4 c8; zperm a4 r60 c104.

Reading (inferred from the tables):

- **AM62P.** Only 2 planes, so the frames of 3 and 4 layers already exceed the plane count and `zperm` is mostly both-reject (a4 r60); the fake driver sets no composition layer. The two model settings differ in `scale` (structural `liftoff-only` 2, full `both-reject` 2) and in 12 `rand` frames that become core-only under the model check. Plane 31 has `scaling=none` and only plane 41 scales, so a scaled layer needs 41 (read from source: the topology file; the same zpos/pipe note as [`liftoff-board-verdin-am62p-2026-12-14.md`](liftoff-board-verdin-am62p-2026-12-14.md) §5.5 applies).
- **i.MX95.** With 6 planes and up to 8 layers, `zperm` splits a4 r60 c104: the core-only frames are where the core finds a placement libliftoff does not. `scale` is the one family where the two settings disagree outright (structural `liftoff-only` 12, full `both-accept` 6 and `both-reject` 6), and `rand` follows it. `profile imx95dpu` is what makes the difference: the structural setting uses the accept-all check under `profile generic` (read from source: the report headers).
- These classes predict nothing about a kernel. They are the baseline against which a board page counts its own classes.

## 6. The board legs, and how these counts relate to the 35-frame pages

- **AM62P: the chunks feed the board run of 2026-12-17.** The 10 chunk files of §4.1 are what `scripts/liftoff-board-sweep.sh` runs on the Verdin AM62P, `TEST_ONLY` only, on the A53 Linux side under Torizon, on the DSS video path to the LVDS-1 panel (1024x600, output 38) — the same path as [`liftoff-board-verdin-am62p-2026-12-14.md`](liftoff-board-verdin-am62p-2026-12-14.md). That board page regenerates the chunks on its own machine and must match the sha256 values of §4.1 before it submits anything; a mismatch is to be reported, not worked around. That report carries the per-class counts and any kernel refusals; this page carries no hardware figure.
- **i.MX95: no board leg.** `verdin-imx95` has been off since 2026-12-10, so the i.MX95 chunks of §4.2 exist as a host baseline only and were run on no device. M2 waits for the board and its SM configuration.
- **Scale against the 35-frame pages.** These generated sets are an order of magnitude larger than the hand-made frame files those pages used, and they cover different ground:
  - [`liftoff-board-verdin-am62p-2026-12-14.md`](liftoff-board-verdin-am62p-2026-12-14.md) ran `tools/liftoff-crosscheck/frames/board/verdin-am62p.xcheck`, **35 frames**, with the classes `advise-more-planes=34 not-compared(liftoff-skipped)=1` (observed verdin-am62p, 2026-12-14, as that page states). The generated AM62P set is **362 frames**, 2 to 4 layers on 2 planes.
  - [`liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md) ran `tools/liftoff-crosscheck/frames/board/imx95-m1.xcheck`, **34 frames**, with the classes `same-split=32 liftoff-more-planes=1 not-compared(liftoff-skipped)=1` (observed verdin-imx95, 2026-12-03, as that page states). The generated i.MX95 set is **450 frames**, 2 to 8 layers on 6 planes.
  - The 35-frame files carry at most a handful of layers and no `zperm`, `alpha0` or `fmt` sweep; the generated sets exist to cover exactly those axes. Conversely the generated sets carry neither an off-screen layer (`edge=off`) nor a rotation, so neither the off-screen cases the 35-frame pages found on other boards nor the rotation cases have a generated counterpart here (read from source: `src/sweep.rs`, `notes/frame-generator.md` D5 and D10).
  - The 35-frame AM62P page's headline result — libliftoff placed no `blend=opaque` layer because tidss offers no `None` blend — cannot recur in the generated AM62P set, which has no opaque layer (§3). Whether tidss refuses any generated frame for another reason is for the board page to say (inferred).
- **Timeouts.** The AM62P and i.MX95 sweeps used up none of the 1000 ms budget (§5). A board's `TEST_ONLY` is slower than the fake kernel's, so the board run may cut frames off. Section 6 of [`liftoff-sweep-baseline-rk-stm-2026-12-16.md`](liftoff-sweep-baseline-rk-stm-2026-12-16.md) reads the source for how a timed-out frame looks in `driver_real` and in `real.rs` `classify()` and gives the board-page recommendation; it is not repeated here.

## 7. Limits of this page

- Every count is for the fake kernel on one host. Class counts, `elapsed` times and the absence of timeouts vary with the host's speed and load (observed host, 2026-12-17).
- The frame files are not in the repository; the sha256 values of section 4 are the check.
- No device was used. Portability evidence only: no hardware claim, no M1, M2 or M3 claim.

Sources: `tools/liftoff-crosscheck/src/sweep.rs`, `src/main.rs`, `src/xcheck.rs`, `notes/frame-generator.md`, `topologies/am62p-verdin.xcheck`, `topologies/imx95-observed.xcheck`, `scripts/check-no-sweep-frames.sh`, and the pages named above.