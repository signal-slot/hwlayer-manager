# Rerun of the libliftoff cross-check on the integration tip: 2026-11-29

Rerun of the harness in [`tools/liftoff-crosscheck/`](../tools/liftoff-crosscheck/README.md) on the integration tip, compared with [the report of 2026-11-28](liftoff-crosscheck-report.md) (WP5-04). It checks that the evidence the SoW §4.1 "why not reuse libliftoff" argument draws from that report still holds for today's `composition_core` planner.

## What this is, and what it is not

- **A host run.** It ran on one Linux build host, with libliftoff linked against a fake libdrm whose `TEST_ONLY` commits are answered by the Rust model of the harness.
- **It shows nothing about hardware.** Every input is a recorded probe dump, a hand-written topology or a synthetic stream. A result says how the two planners treat that input under the harness's test-commit model. It says nothing about what any board or kernel accepts.
- **It shows nothing about performance.** The elapsed times in the sweep headers are the host's wall time. No timing claim is made, and none is compared with the earlier report.
- **Not in CI.** The harness is outside the root workspace and runs by hand.

Tags, as in [`platform-capabilities.md`](platform-capabilities.md): every result below is **observed (host)**, 2026-11-29, harness output. "observed" does not mean a board was observed: the origin labels of the inputs (observed / synthetic, dated 2026-11-28) are as the earlier report gives them and are unchanged. A statement of the form "same as the report" is **observed (host)** for this run and **read-from-source** for the report's figure (docs/liftoff-crosscheck-report.md, read on 2026-11-29).

## Versions

| Item | Value |
| --- | --- |
| Date | 2026-11-29 (**observed (host)**) |
| This repository | commit `6e882338cfc86dd661ef7a449f4bd7b5c6b24859` (`6e88233`), clean tree; harness code and fixtures unchanged. The earlier report ran at `7d0481f` plus a harness fix, and its step (f) at `ba1a840` |
| libliftoff | `c4226a79b7a52f59bb51789b1eda112658609125` (`c4226a7`), the pinned commit; `build-liftoff.sh` printed it after its commit check. Fetched by the script into the project's dependency cache and built in a scratch directory, not vendored |
| libdrm | headers only, system libdrm 2.4.134 (same as the report); symbols come from the harness's fake libdrm |
| Toolchain | rustc 1.99.0, GCC 16.2.1 (same as the report). meson 1.12.1 (**observed (host)**, `meson --version`, 2026-11-29, queried after the run on the same host; the ninja version was not recorded) |
| Generator | `GEN_VERSION=1`, seed `0x5eed11f70ffc4226`, 200 samples, `edge=off` (sweep header, same as the report) |
| Model settings | both `structural` and `full`, as in the report |

## Commands

From the repository root, as the README and the report's "Commands" section give them. The release binary was built with `cargo build --release` into a scratch target directory, and the sweeps wrote their frame files into a scratch directory outside the tree. `DRIVER` is the path the build script printed last.

```sh
bash tools/liftoff-crosscheck/build-liftoff.sh        # last line printed = driver path
cd tools/liftoff-crosscheck
cargo run --release -- convert fixtures/rk3588.probe.txt      > rk3588-probe.xcheck
cargo run --release -- convert fixtures/stm32mp257.probe.txt  > stm32mp257-probe.xcheck
cargo run --release -- convert fixtures/bcm2711-cm4.probe.txt # refused
cargo run --release -- convert fixtures/bcm2712.probe.txt     # refused
for f in fixtures/imx95-synthetic.xcheck rk3588-probe.xcheck stm32mp257-probe.xcheck \
         topologies/rk3588.xcheck topologies/stm32mp257.xcheck topologies/imx95-observed.xcheck; do
    cargo run --release -- sweep "$f" --driver "$DRIVER" --out sweep-out
done
for f in frames/section7/*.xcheck calibration/*.xcheck findings/*.xcheck; do
    cargo run --release -- run "$f" --driver "$DRIVER"
done
```

The converted files kept the names `rk3588-probe.xcheck` and `stm32mp257-probe.xcheck`, because the case seed depends on the file name. Defaults `--samples 200` and `--seed 0x5eed11f70ffc4226` were used. The run list was 6 sweeps and 45 frame files (12 under `frames/section7`, 8 under `calibration`, 25 under `findings`). The second `for` loop was run through a scratch wrapper (not committed) that printed each file's per-frame lines; the commands are the same. (observed 2026-11-29)

## Result in one line

**Every count and every per-frame class matches the report of 2026-11-28** (**observed (host)**, 2026-11-29). No difference was found. No frame in any run was `unstable`, `skipped`, `invalid-assignment(...)` or `core-error(...)` except the two `search-effort` frames that the report also lists (`core-error(LimitExceeded)`, both settings).

## Sweeps: per input and setting

Frames per outcome class from this run's sweep output. "Report" is the figure in `liftoff-crosscheck-report.md` (the "Summary per input and model setting" table, and its Step (f) summary for `imx95-observed`).

| Input | Setting | both-accept | both-reject | core-only | liftoff-only | total | Against the report |
| --- | --- | --- | --- | --- | --- | --- | --- |
| imx95-synthetic | structural | 215 | 145 | 0 | 72 | 432 | agrees |
| imx95-synthetic | full | 236 | 195 | 1 | 0 | 432 | agrees |
| rk3588-probe | structural | 176 | 353 | 1 | 40 | 570 | agrees |
| rk3588-probe | full | 176 | 393 | 1 | 0 | 570 | agrees |
| stm32mp257-probe | structural | 147 | 172 | 1 | 58 | 378 | agrees |
| stm32mp257-probe | full | 147 | 230 | 1 | 0 | 378 | agrees |
| rk3588 hand-written | structural | 209 | 346 | 8 | 7 | 570 | agrees |
| rk3588 hand-written | full | 209 | 353 | 8 | 0 | 570 | agrees |
| stm32mp257 hand-written | structural | 146 | 197 | 11 | 22 | 376 | agrees |
| stm32mp257 hand-written | full | 146 | 219 | 11 | 0 | 376 | agrees |
| imx95-observed (step (f)) | structural | 70 | 207 | 156 | 17 | 450 | agrees |
| imx95-observed (step (f)) | full | 80 | 193 | 177 | 0 | 450 | agrees |

By family, the differences sit where the report puts them (**observed (host) 2026-11-29**):

- `rand` and `scale` only, for the five inputs of the first table: imx95-synthetic liftoff-only 60 / 12 (rand / scale), rk3588-probe 28 / 12, stm32mp257-probe 46 / 12, rk3588 hand-written 3 / 4, stm32mp257 hand-written 16 / 6. Core-only: imx95-synthetic 0 rand and 1 `file` (`full` only), rk3588-probe 1, stm32mp257-probe 1, rk3588 hand-written 8, stm32mp257 hand-written 11. All as in the report.
- `fill`, `zperm`, `fmt`, `tie` and `alpha0` agree everywhere for those five inputs.
- imx95-observed, structural / full core-only: `fill` 4 / 4, `zperm` 104 / 104, `tie` 8 / 8, `alpha0` 10 / 10, `rand` 30 / 51; `fmt` 26 both-accept; the 17 structural liftoff-only frames are `scale` 12 and `rand` 5. All as in the report's step (f).
- The full model has no liftoff-only frame on any input, as in the report.

`bcm2711-cm4.probe.txt` and `bcm2712.probe.txt` are refused by the converter, with the same reason as in the report ("planes [...] have no per-plane format list; not inventing one"). They were not swept.

## Committed frame files: per-fixture result

Replayed with `run`, both settings, 2026-11-29. "Same" means that every frame has the class the report gives (or, where the report says "agree", both-accept or both-reject with core and libliftoff matching). Frames not listed in the report's table agree under both settings, and they do so here.

| File | Frames that differ, structural / full | Against the report |
| --- | --- | --- |
| `frames/section7/clipping.xcheck` | `overhang-right-bottom`, `negative-origin`, `fully-outside`: core-only / core-only | same |
| `frames/section7/format-check-skipped.xcheck` | none | same |
| `frames/section7/format-modifier-absent.xcheck` | none | same |
| `frames/section7/invisible-layers.xcheck` | none (alpha0 frames, both-accept) | same |
| `frames/section7/knowledge-gap-scaling-groups.xcheck` | `one-upscaled`, `h-and-v-separately`: liftoff-only / both-accept; `two-upscaled-both`, `downscale-half`: liftoff-only / both-reject | same |
| `frames/section7/planes-per-output.xcheck` | none | same |
| `frames/section7/programmable-zpos.xcheck` | `restack-overlapping`, `restack-disjoint`: core-only / core-only | same |
| `frames/section7/search-effort.xcheck` | `eight-argb-two-nv12-late`: core-error(LimitExceeded) / core-error(LimitExceeded) | same |
| `frames/section7/truncated-format-list.xcheck` | none | same |
| `frames/section7/value-checks-before-test-commit.xcheck` | `half-alpha-one-layer`, `rot180-on-overlay`: liftoff-only / liftoff-only | same |
| `frames/section7/zpos-and-intersection.xcheck` | none (`swapped-disjoint` both-reject, as the report's "predictions refuted") | same |
| `frames/section7/zpos-tie-rule.xcheck` | none | same |
| `calibration/all-planes.xcheck` | none | same |
| `calibration/alpha-zero.xcheck` | none (all three frames both-accept) | same |
| `calibration/format-absent.xcheck` | none (`format-absent`, `modifier-absent` both-reject; control both-accept) | same |
| `calibration/more-layers.xcheck` | none (`four-overlapping`, `four-disjoint` both-reject; control both-accept) | same |
| `calibration/scaled-group.xcheck` | `two-scaled`, `three-scaled`: liftoff-only / both-reject | same |
| `calibration/zpos-disjoint-inverted.xcheck` | `disjoint-inverted`: liftoff-only / liftoff-only | same |
| `calibration/zpos-programmable.xcheck` | `restack-needed`: core-only / core-only | same |
| `calibration/zpos-tie.xcheck` | none | same |

The `fixtures/imx95-synthetic.xcheck` file frame `scaled_small` is part of the sweep above (`file` family: structural both-reject, full core-only), as in the report.

## Committed finding files: per-fixture result

The 25 files under `findings/` replayed with the classes the report cites for them (structural / full):

| File (shortened) | Result | Against the report |
| --- | --- | --- |
| `L1-opaque-blend-without-blend-property` | `half-alpha-one-layer`, `rot180-on-overlay`: liftoff-only / liftoff-only; `opaque-on-primary` and the two `xr24-*` controls: both-accept (core 41 against libliftoff 40 for `opaque-on-primary`) | same (lead L-1) |
| `imx95-synthetic ... scale.0000 ... structural` | liftoff-only / both-accept | same |
| `rk3588-probe ... scale.0000 ... structural` | liftoff-only / both-reject | same |
| `stm32mp257-probe ... scale.0000 ... structural` | liftoff-only / both-reject | same |
| `rk3588 ... rand.0138 ... structural` | liftoff-only (`SOURCE_SIZE`) / both-reject | same |
| `rk3588 ... rand.0005 ... full`, `stm32mp257 ... rand.0015 ... full` | core-only / core-only | same |
| `rk3588-probe ... rand.0195` (finding, `fixed-zpos`, `reordered`) | core-only / both-reject (pinned zpos) / both-accept (layers reordered) | same |
| `stm32mp257-probe ... rand.0028` (finding, `fixed-zpos`, `reordered`) | core-only / both-reject / both-accept | same |
| `stm32mp257 ... rand.0018.lone-reflection` | both-accept under both settings (the harness artefact fix still holds) | same |
| `imx95-observed ... fill.0002` (finding, `fixed-zpos`, `distinct-zpos`, `primary-low`) | core-only / both-reject / both-accept / core-only | same |
| `imx95-observed ... tie.0004` (finding, `distinct-zpos`) | core-only / both-accept | same |
| `imx95-observed ... zperm.0004`, `alpha0.0007` | core-only under both settings | same |
| `imx95-observed ... rand.0000 ... full` | both-reject / core-only | same |
| `imx95-observed ... rand.0062`, `scale.0000` (structural files) | liftoff-only / both-accept | same |

## Differences from the earlier report

**None found in the results** (**observed (host)**, 2026-11-29). The differences that exist are in the run's conditions, not its outcome:

- Repository commit: the report's runs were at `7d0481f` plus a harness fix, and step (f) at `ba1a840`; this run is at `6e88233`. The harness code and fixtures are unchanged between them for what the report cites, and all outcomes agree.
- The converted probe files lived in a different scratch directory than the report's. The case seed uses the file name only, and the counts agree, so the random frames reproduced.
- This run recorded the per-frame lines of all 45 frame files; the report tabulates only the differing frames. Agreement is therefore stated per file here, and per class (counts) for the sweeps. Per-frame outcome of each of the 2,776 sweep frames per setting was not compared line by line against the earlier run, because the earlier run's frame lines were not kept in the repository. The class counts per family agree, which is the strongest comparison the repository's records allow. (observed 2026-11-29)
- The ninja version was not recorded, and the earlier report records neither meson nor ninja versions, so no comparison is possible.

## What this does and does not support

- **Supports (observed (host) 2026-11-29):** on the recorded and synthetic inputs of the harness, the planner on the tip `6e88233` and libliftoff `c4226a7` still agree and disagree on exactly the frames the report triages. The report's triage (S7-3, S7-10, S7-12, S7-2, S7-7 and lead L-1) therefore still describes today's `composition_core` on these inputs. No new class of difference appeared.
- **Does not support:** any statement about a board, a kernel or a driver; any statement about speed, memory or code size of either planner; any statement that the planner is better than libliftoff on real scenes. Whether a real `TEST_ONLY` commit would agree with the harness's model is **not measured**.
- The triage verdicts in the report (including its **inferred** ones, such as the restacking cause of the core-only frames on the i.MX95 plane set) were not re-derived here.

## Scratch files

The run left a scratch wrapper, the converted probe files and the sweep output in the workspace and a scratch directory. None of them is committed. The libliftoff clone and build tree are in the project's dependency cache and scratch directory, not in the repository.
