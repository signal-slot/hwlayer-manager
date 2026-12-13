# STM32MP257 host rerun of the libliftoff cross-check: 2026-12-13

Fresh fake-driver rerun of the recorded STM32MP257 inputs of [`tools/liftoff-crosscheck/`](../tools/liftoff-crosscheck/README.md) at the current tip, compared with [the rerun of 2026-11-29](liftoff-crosscheck-rerun-2026-11-29.md). It gives the host baseline for the coming STM32MP257F-DK board run.

## What this is, and what it is not

- **Host evidence only.** Everything ran on one Linux build host, with libliftoff linked against a fake libdrm whose `TEST_ONLY` commits the harness's Rust model answers.
- **No hardware claim.** The inputs are a recorded probe dump and a topology read from source pages. A result says how `composition_core` and libliftoff treat that input under the model. It says nothing about what the DK, its kernel or its LTDC driver accepts.
- **No M1-M3 claim.** Nothing here is evidence for any milestone.
- **No performance claim.** The only time given is the host wall time printed in the sweep header.

Tag: every result below is **observed host 2026-12-13**. Figures taken from the 2026-11-29 page are **read-from-source** (docs/liftoff-crosscheck-rerun-2026-11-29.md, read on 2026-12-13).

## Versions

| Item | Value |
| --- | --- |
| Date | 2026-12-13 (host UTC date, observed host 2026-12-13) |
| Tip commit | `57676de0fd0f29229c75b808acac9bea2f801c58` (`57676de0`), clean tree. The 2026-11-29 run was at `6e88233` |
| Harness changes since `6e88233` | `git log 6e88233..HEAD -- tools/liftoff-crosscheck` lists 10 commits (real-device mode, per-frame sweep budget, `--formats-from`, board frames, new topologies for BCM2711 / BCM2712 / NanoPC-T6, changes to `compare.rs`, `sweep.rs`, `probe.rs`, `main.rs`, `pipe.rs`). No STM32MP257 topology, fixture or finding changed |
| libliftoff | `c4226a79b7a52f59bb51789b1eda112658609125`, printed by `build-liftoff.sh` |
| libdrm | headers only, 2.4.124 from the dependency cache; symbols come from the fake libdrm |
| Toolchain | rustc 1.100.1, GCC 13.3.0, meson 1.12.1, ninja 1.11.1 (the 2026-11-29 page: rustc 1.99.0, GCC 16.2.1, meson 1.12.1) |
| Generator | `GEN_VERSION=1`, seed `0x5eed11f70ffc4226`, 200 samples, `edge=off`, no frame budget (sweep headers) |
| Model settings | `structural` and `full`, both in every run |

## Commands

From the repository root; release binary in a scratch target directory, build and scratch output under `$TMPDIR`.

```sh
bash tools/liftoff-crosscheck/build-liftoff.sh        # last line = DRIVER path
cd tools/liftoff-crosscheck
cargo build --release
cargo run --release -- convert fixtures/stm32mp257.probe.txt > stm32mp257-probe.xcheck
cargo run --release -- sweep stm32mp257-probe.xcheck     --driver "$DRIVER" --out sweep-out
cargo run --release -- sweep topologies/stm32mp257.xcheck --driver "$DRIVER" --out sweep-out
for f in findings/stm32mp257*.xcheck; do
    cargo run --release -- run "$f" --driver "$DRIVER"
done
```

The converted file keeps the name `stm32mp257-probe.xcheck`, because the case seed depends on the file name (as on the 2026-11-29 page). `convert` exited 0. These are the same sweep commands (defaults `--samples 200`, `--seed 0x5eed11f70ffc4226`) as on the 2026-11-29 page. Host wall time of the sweeps: 0.3 s (probe) and 0.6 s (topology), observed host 2026-12-13.

## Sweeps: counts per verdict class

Observed host 2026-12-13. "11-29" is the figure of the 2026-11-29 page.

| Input | Setting | both-accept | both-reject | core-only | liftoff-only | total | Against 11-29 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| stm32mp257-probe (`fixtures/stm32mp257.probe.txt`) | structural | 147 | 172 | 1 | 58 | 378 | same |
| stm32mp257-probe | full | 147 | 230 | 1 | 0 | 378 | same |
| `topologies/stm32mp257.xcheck` | structural | 146 | 197 | 11 | 22 | 376 | same |
| `topologies/stm32mp257.xcheck` | full | 146 | 219 | 11 | 0 | 376 | same |

By family (observed host 2026-12-13):

| Input | Family | structural | full |
| --- | --- | --- | --- |
| probe | alpha0 | both-accept 13, both-reject 2 | same |
| probe | fill | both-accept 3, both-reject 2 | same |
| probe | fmt | both-accept 50 | same |
| probe | rand | both-accept 57, both-reject 96, core-only 1, liftoff-only 46 | both-accept 57, both-reject 142, core-only 1 |
| probe | scale | liftoff-only 12 | both-reject 12 |
| probe | tie | both-accept 8, both-reject 4 | same |
| probe | zperm | both-accept 16, both-reject 68 | same |
| topology | alpha0 | both-accept 13, both-reject 2 | same |
| topology | fill | both-accept 3, both-reject 2 | same |
| topology | fmt | both-accept 48 | same |
| topology | rand | both-accept 52, both-reject 121, core-only 11, liftoff-only 16 | both-accept 52, both-reject 137, core-only 11 |
| topology | scale | both-accept 6, liftoff-only 6 | both-accept 6, both-reject 6 |
| topology | tie | both-accept 8, both-reject 4 | same |
| topology | zperm | both-accept 16, both-reject 68 | same |

The 11-29 page gives the `rand`/`scale` split of the differences: probe liftoff-only 46 / 12 (rand / scale), core-only 1; topology liftoff-only 16 / 6, core-only 11. These match. Total counts and every class count agree with the 2026-11-29 page; no difference was found. `full` has no liftoff-only frame, as on 11-29. The sweep wrote 60 (probe) and 44 (topology) finding files into the scratch directory, not committed.

## Committed findings: current host result

The six `findings/stm32mp257*.xcheck` files, each replayed with `run` (both settings; `run` exited 0). Result line = the class and core / liftoff verdicts of the `all frames` lines. "Reproduces" = same class per setting as the 11-29 page's finding table (structural / full).

| File | Structural | Full | Reproduces |
| --- | --- | --- | --- |
| `stm32mp257-probe.observed.scale.0000.s5173e21bf4dcdf3f.structural.xcheck` | `class=liftoff-only core=reject(NoPlane layer=0 SCALING) liftoff=accept(placed=1/1 apply=ok planes=34 tests=1)` | `class=both-reject core=reject(NoPlane layer=0 SCALING) liftoff=reject(placed=0/1 apply=ok planes=comp tests=3)` | yes (11-29: liftoff-only / both-reject) |
| `stm32mp257-probe.observed.rand.0028.s1dcb3aacd9131757.full.xcheck` | `class=core-only core=accept(planes=42,34,49) liftoff=reject(placed=2/3 apply=ok planes=49,comp,34 tests=3)` | same line | yes (core-only / core-only) |
| `stm32mp257-probe.observed.rand.0028.fixed-zpos.xcheck` | `class=both-reject core=reject(NoPlane layer=0 Z_ORDER \| IN_USE) liftoff=reject(placed=2/3 apply=ok planes=49,comp,34 tests=3)` | same line | yes (both-reject) |
| `stm32mp257-probe.observed.rand.0028.reordered.xcheck` | `class=both-accept core=accept(planes=34,42,49) liftoff=accept(placed=3/3 apply=ok planes=49,42,34 tests=4)` | same line | yes (both-accept) |
| `stm32mp257.observed.rand.0015.s8570e2b48eb42e2d.full.xcheck` | `class=core-only core=accept(planes=42,34) liftoff=reject(placed=1/2 apply=ok planes=comp,34 tests=3)` | same line | yes (core-only / core-only) |
| `stm32mp257.observed.rand.0018.lone-reflection.xcheck` | `class=both-accept core=accept(planes=34,49,42) liftoff=accept(placed=3/3 apply=ok planes=42,34,49 tests=5)` | same line | yes (both-accept; the harness-artefact fix still holds) |

All six findings reproduce on the host; none was changed, fixed or skipped. The 11-29 page's table also lists files of other inputs; those are out of scope here.

## Differences from 2026-11-29

None in the results (observed host 2026-12-13). The conditions differ: tip `57676de0` against `6e88233`, a newer rustc and an older GCC and libdrm header set, and a harness with real-device mode, sweep budget options and more topologies added. The sweep default (no budget) seems unaffected for these inputs, as all counts agree. The per-frame lines of the sweeps were not compared line by line against 11-29, whose lines were not kept; class and family counts agree.

## What this does and does not support

- **Supports (observed host 2026-12-13):** the STM32MP257 host baseline of 2026-11-29 still holds at `57676de0`. The DK board run can be triaged against these counts and the six finding result lines.
- **Does not support:** any statement about the DK, its kernel, LTDC or ADV7535 bridge, any speed claim, or any M1-M3 claim. Whether a real `TEST_ONLY` agrees with the harness model is not measured here.

## Scratch files

The converted probe file, sweep output, run logs and the build tree are in `$TMPDIR` and the dependency cache. None is committed.
