# Test map: SoW §10 to the tests in this repository

`SoW.md` §10 ("Quality, CI and instrumentation") has six lines. This file
lists, for each, the tests that cover it, the command that runs them, and
what is not covered. Date of writing: 2026-11-28. **Read from source**: test
files, scripts and docs were read at the commit this file was added in; the
tests were not re-run for this file. **Gap** means no test covers the line.
**Not verified on hardware by these tests** means the tests run on a host,
on the fake backend or in a VM, so they say nothing about a board.

Every command runs from the repository root. `cargo test --workspace` runs
all the non-ignored tests below at once; it is the command CI uses
(`docs/ci.md`).

## Summary

| SoW §10 line | Coverage | Hardware |
| --- | --- | --- |
| 1. Unit tests: planner conflicts, scaling limits, format mismatch, z-order, missing resources, event order | covered | not needed |
| 2. Fake-backend property/fuzz tests: malformed frames, adversarial event order | covered; known bugs are `#[ignore]`d (see below) | not needed |
| 3. Hardware integration tests: startup, steady state, stop/restart, lease loss, modeset, recovery | host models only; hardware part is a **gap** | not verified on hardware by these tests |
| 4. Structured traces | covered on the fake backend; no text format, none through the C ABI | not verified on hardware by these tests |
| 5. Image comparison or camera verification of physical output | vkms CRC only; board part is a **gap** | not verified on hardware by these tests |
| 6. Performance metrics | plane assignment time on a host only; the rest is a **gap** | not verified on hardware by these tests |

## 1. Unit tests

Planner conflicts, scaling limits, format mismatch, z-order, missing
resources, event order.

| Topic | Tests | Command |
| --- | --- | --- |
| Planner decisions and explicit errors (conflicts, scaling, format mismatch, z-order, missing plane or buffer) through `Engine::validate`/`present` | `crates/composition-fake/tests/planner.rs`, `engine.rs` | `cargo test -p composition-fake --test planner --test engine` |
| Planner soundness on well-formed random frames | `crates/composition-core/tests/planner_props.rs` | `cargo test -p composition-core --test planner_props` |
| Scale limits (16.16 check in the planner), fixed containers | `crates/composition-core/tests/fixed_props.rs`; unit tests in `src/fixed.rs` | `cargo test -p composition-core --test fixed_props` |
| Capabilities construction, limits, zpos, masks | `crates/composition-core/tests/caps_props.rs`; unit test in `src/caps.rs` | `cargo test -p composition-core --test caps_props` |
| Reference scene on two topologies | `crates/composition-core/tests/m2_scene.rs` | `cargo test -p composition-core --test m2_scene` |
| Presentation state machine (submitted, latched, released), model-based | `crates/composition-core/tests/presentation_model.rs`; unit tests in `src/presentation.rs` | `cargo test -p composition-core --test presentation_model` |
| Unit tests inside the core sources (`planner.rs`, `presentation.rs`, `fixed.rs`, `caps.rs`) | `crates/composition-core/src/` | `cargo test -p composition-core --lib` |
| Event order and buffer rotation with adversarial vsync timing | `crates/composition-fake/tests/rotation.rs`, `event_order.rs` | `cargo test -p composition-fake --test rotation --test event_order` |
| DRM driver profiles (`DriverProfile::apply`), pure code | `crates/composition-drm/tests/profile.rs`; unit tests in `src/profile.rs`, `src/lib.rs` | `cargo test -p composition-drm --test profile --lib` |
| Two-plane C backend with a fake driver (needs `cc`) | `backends/twoplane/tests/twoplane.rs`, `tests/c/twoplane_test.c` | `cargo test -p composition-twoplane --test twoplane` |
| i.MX95 port of that backend | unit tests in `backends/twoplane/src/imx95.rs` | `cargo test -p composition-twoplane --lib` |

Gap: no unit test of a missing resource on a real DRM device (only on the
fake backend and in vkms).

## 2. Fake-backend property and fuzz tests

All generators are hand-written and seeded (xorshift or SplitMix64). No
crate has a property-testing dependency, and `composition-core` has no
dependencies.

| Topic | Tests | Command |
| --- | --- | --- |
| Malformed frame descriptions (zero and extreme sizes, unknown formats, unknown or removed buffers, extreme positions) on the fake backend | `crates/composition-fake/tests/malformed.rs` | `cargo test -p composition-fake --test malformed` |
| Adversarial event ordering on the fake backend (spurious, duplicated, missing latches, device loss and recovery, capability change, replaced pending submission) | `crates/composition-fake/tests/event_order.rs` | `cargo test -p composition-fake --test event_order` |
| Malformed arguments through the C ABI | `crates/composition-ffi/tests/malformed.rs` | `cargo test -p composition-ffi --test malformed` |
| Adversarial event order as a C caller sees it (C program built against the header and the static library; needs `cc` and a nested `cargo build`) | `crates/composition-ffi-staticlib/tests/event_order.rs`, `tests/c/event_order.c` | `cargo test -p composition-ffi-staticlib --test event_order` |
| Adversarial event order against the C two-plane backend | `backends/twoplane/tests/adversarial.rs`, `tests/c/adversarial_test.c` | `cargo test -p composition-twoplane --test adversarial` |
| C API smoke tests | `crates/composition-ffi-staticlib/tests/c_api.rs` | `cargo test -p composition-ffi-staticlib --test c_api` |
| Stateless advisory planner through the C ABI (`ce_advise`, `ce_explain_layer`, `ce_abi_check_advise`: argument checks, error mapping, check callback, deterministic advice) | `crates/composition-ffi/tests/advise.rs` | `cargo test -p composition-ffi --test advise` |
| `ce_advise` as a C caller sees it (C program built against the header and the static library; needs `cc` and a nested `cargo build`) | `crates/composition-ffi-staticlib/tests/advise.rs`, `tests/c/advise.c` | `cargo test -p composition-ffi-staticlib --test advise` |
| Pure parsing code of `composition-drm` (IN_FORMATS and modifier blobs, property enums) | **gap**: no fuzz test | none |

## 3. Hardware integration scenarios

Startup, steady state, app stop/restart, lease loss, modeset, display
recovery.

| Topic | Tests | Command |
| --- | --- | --- |
| The engine-side logic of each scenario on the fake backend | `crates/composition-fake/tests/lifecycle.rs` | `cargo test -p composition-fake --test lifecycle` |
| The kernel DRM/KMS atomic path on vkms: TEST_ONLY, commit, latch and release, rotation, multi-plane output | `crates/composition-drm/tests/vkms.rs` (all `#[ignore = "needs root and vkms"]`; run in a throwaway QEMU VM) | `scripts/vkms-vm-test.sh` (not part of CI; needs QEMU) |
| Board scenarios | `tools/drm-harness` (`src/scenarios.rs`), `scripts/board-scenarios.sh`; plans in `docs/m1-imx95-test-plan.md`, `docs/board-scenarios.md`, `docs/linux-board-scenarios.md`, `3ec4792b:docs/stm32mp257-board-scenarios.md` | harness unit tests: `cargo test -p composition-drm-harness`; the scenarios need a board |
| WP0 "Later" scenarios (video + UI, priority layer held, producer crash and restart): harness scenarios `video-ui`, `priority-hold`, `producer-crash` (`tools/drm-harness/src/wp0_later.rs`), runner `scripts/wp0-later-run.sh`, engine side on the fake backend in `crates/composition-fake/tests/wp0_later*.rs`; method and results in `docs/wp0-later-scenarios.md`. Hardware: BCM2712 observed 2026-11-29 (`docs/platform-capabilities.md` (BCM2712 section)) and rerun 2026-12-04 with the fixed harness and rewritten expectations (`docs/platform-capabilities.md` (BCM2712 section), the run dated in-page; producer-crash still FAIL on the release count on both runs, no unsafe release seen; portability evidence, counts toward no milestone); i.MX95 observed 2026-12-03, kernel 6.6.157-7.8.0 (`docs/platform-capabilities.md` (i.MX95 section), beyond the M1 conditions, no M1 verdict): harness PASS for video-ui and priority-hold, FAIL for producer-crash (release count 0, as on the BCM2712); camera-check FAIL on both expectation sets for all three (layout mismatch, dim exposure) | as listed | `cargo test -p composition-fake --test wp0_later`; the scenarios need a board |

Not verified on hardware by these tests: `lifecycle.rs` (the fake backend has
no real timing, scanout or driver) and vkms (a virtual driver, not a display
controller). Lease loss and display recovery against a real lease manager
and display controller are a **gap**; they are board work.

## 4. Structured traces

Traces for `validate`, `commit`, `latched`, `released`, dropped frames and
resource assignments.

| Topic | Tests | Command |
| --- | --- | --- |
| Exact entry sequence for a normal rotation, refused frames, a replaced pending submission, a latch timeout and a device loss (code in `crates/composition-core/src/trace.rs`) | `crates/composition-fake/tests/trace.rs` | `cargo test -p composition-fake --test trace` |
| Text format of trace lines for board logs | **gap**: `docs/trace-format.md` is a proposal; no sink, formatter or parser | none |
| Traces through the C ABI | **gap** | none |

Not verified on hardware by these tests.

## 5. Image comparison or camera verification

| Topic | Tests | Command |
| --- | --- | --- |
| Composed output of vkms compared by CRC with a buffer painted with the expected result | `crates/composition-drm/tests/vkms.rs` | `scripts/vkms-vm-test.sh` |
| Camera check of a physical output | `scripts/camera-check.py` (`scripts/camera-check-README.md`); no test runs it against a display | none |

Physical output of a real board (KVM or camera captures) is board evidence
in the board docs, not a test: **gap** in the suite. Not verified on
hardware by these tests.

## 6. Performance metrics

| Metric | Tests or tools | Command |
| --- | --- | --- |
| Plane assignment time | `crates/composition-fake/examples/plan_time.rs`, `plan_bench.rs`; results in `docs/host-metrics.md` (host only, "Nothing here is a hardware result") | `cargo run --release -p composition-fake --example plan_time` |
| Ready buffer to latch; end-to-end latency; dropped or late frames | **gap** as tests. `tools/drm-harness` (`stats.rs`, `record.rs`) records them on a board; no test runs it on a board | `cargo test -p composition-drm-harness` runs only its unit tests |
| CPU and memory consumption, DMA/display bandwidth, power | **gap** | none |

Not verified on hardware by these tests.

## Other checks that are not §10 lines

| What | Command |
| --- | --- |
| Header and `composition-ffi` stay in step | `scripts/check-ffi-header.sh` |
| Documentation links, evidence tags, board secrets | `scripts/check-doc-links.sh`, `scripts/check-doc-tags.sh`, `scripts/check-no-board-secrets.sh` |
| libliftoff comparison | `cargo test -p liftoff-crosscheck` |
| Arm link of the C backend (runs nothing) | `CC_KIND=clang scripts/check-arm-link.sh` |

## Known-bug tests (`#[ignore]`d)

Found with `grep -rn '#\[ignore' --include=*.rs .` at the commit of this
file. Each fails today by design; the fix removes `#[ignore]`. Other plan
items (`drm-plane-truncate`, `twoplane-write-errors`) may change this list,
so run the grep again. Run one test with
`cargo test -p <package> --test <file> -- --ignored <name>`.

| Test | File | Reason | Command |
| --- | --- | --- | --- |
| `clipping_overflows_i64_on_extreme_scale` | `crates/composition-fake/tests/malformed.rs` | planner clip overflows i64 for extreme source and destination extents | `cargo test -p composition-fake --test malformed -- --ignored clipping_overflows_i64_on_extreme_scale` |
| `inverted_zpos_range_is_unusable` | `crates/composition-core/tests/caps_props.rs` | planner accepts a `Zpos::Range` with min > max for the lowest layer | `cargo test -p composition-core --test caps_props -- --ignored inverted_zpos_range_is_unusable` |
| `unscaled_axis_must_not_be_limited` | `crates/composition-core/tests/fixed_props.rs` | an unscaled axis is checked against `max_downscale` | `cargo test -p composition-core --test fixed_props -- --ignored unscaled_axis_must_not_be_limited` |
| `init_rejects_storage_below_the_documented_size` | `crates/composition-ffi/tests/malformed.rs` | `ce_engine_init` accepts storage smaller than `CE_ENGINE_SIZE` | `cargo test -p composition-ffi --test malformed -- --ignored init_rejects_storage_below_the_documented_size` |
| `init_rejects_null_ctx` | `crates/composition-ffi/tests/malformed.rs` | `ce_engine_init` accepts a NULL ctx | `cargo test -p composition-ffi --test malformed -- --ignored init_rejects_null_ctx` |
| `flip_error_swallowed` | `backends/twoplane/tests/adversarial.rs` | `ce_twoplane.c` swallows a flip error | `cargo test -p composition-twoplane --test adversarial -- --ignored flip_error_swallowed` |
| `enable_error_swallowed` | `backends/twoplane/tests/adversarial.rs` | `ce_twoplane.c` swallows an enable error | `cargo test -p composition-twoplane --test adversarial -- --ignored enable_error_swallowed` |
| 12 tests | `crates/composition-drm/tests/vkms.rs` | not bugs: `#[ignore = "needs root and vkms"]` | `scripts/vkms-vm-test.sh` |

`crates/composition-ffi-staticlib/tests/event_order.rs` mentions
`#[ignore]`d tests in its header comment, but has none: its one test,
`c_caller_survives_adversarial_event_order`, runs every expected-pass case.
`tests/c/event_order.c` still has a `known_bug` flag for cases that run only
by name.

## How CI runs them

Read from `docs/ci.md`: workflow `ci`, job `checks`, on pull requests to
`main` and pushes to `main`, runs `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test --workspace` (this includes the C tests, which use the runner's
`cc`). Ignored tests do not run, so the known-bug tests and the vkms tests
are not in CI. It then builds `composition-core` and the static library for
`thumbv7em-none-eabihf` and cross-builds for aarch64 Linux (compile and link
only). Job `arm-backend` links the C backend for Cortex-M7 and Cortex-R5 and
runs nothing. A green run says nothing about hardware. `sh
scripts/check-all.sh` runs the same steps locally (`--lint` adds the lint
scripts).

## Board test apps (Zephyr)

Written 2026-11-28. **Read from source**: the scripts and docs named here
were read; nothing was built or run for this section.

The board test apps are Zephyr applications under `tests/board/` (one
directory each, with `CMakeLists.txt`, `prj.conf`, `src/` and a `README.md`
holding its `west build` line). `tests/board/README.md` indexes them.

- **Prepare the workspace and SDK.** `scripts/prepare-zephyr.sh [--dry-run]
  <dest-root>` fetches a pinned west workspace and a minimal Zephyr SDK under
  `<dest-root>/zephyr` and prints the two lines to export,
  `ZEPHYR_WORKSPACE` and `ZEPHYR_SDK_INSTALL_DIR`. Versions and reasons are in
  `docs/zephyr-workspace.md`. `--dry-run` prints the steps and changes
  nothing.
- **Build.** `sh scripts/build-zephyr-apps.sh` runs `west build -p always`
  for every app, with the board taken from the first `-b <board>` of the
  `west build` line in the app's `README.md`. It needs `ZEPHYR_WORKSPACE`,
  `ZEPHYR_SDK_INSTALL_DIR` and `west` on `PATH` (exit 2 if one is missing).
  Flags: `--dry-run` (print the commands; needs no environment),
  `--build-root DIR` (default `$TMPDIR/zephyr-apps`, else `target/zephyr-apps`
  in the repository; never `/tmp`), `--keep-going` (build the remaining apps
  after a failure). Exit 0 all built, 1 a build failed.
- **Lint the layout.** `sh scripts/check-zephyr-apps.sh` checks each app for
  the required files, a source file, a `west build` line in its README, and
  that it holds no IP address or UART device path. It prints `ok <dir>` or
  `fail <dir>: <reason>` per app and exits 1 on a failure. It needs no Zephyr
  environment; `sh scripts/check-all.sh --lint` runs it.

CI does not build these apps (`docs/ci.md`: the board test's firmware is not
built in CI), so a green CI run says nothing about them. A host build shows
that an app compiles and links for its board. It is **not** a hardware
result: nothing about display, timing or ownership follows from it until the
image has run on the board and the run is recorded as a dated measurement.
For board sessions see `docs/imx95-m7-runbook.md`.

## Script tests

Each helper script in `scripts/` with host-testable behaviour has a
self-test next to it, named `scripts/<name>.test.sh`. They run on a host,
use throwaway directories under `$TMPDIR` or fake commands, and touch no
board.

- **All together.** `sh scripts/check-all.sh --lint` runs the CI steps and
  then the repository's lint scripts and the script self-tests that the
  header of `scripts/check-all.sh` lists. Add `--keep-going` to run every
  step after a failure. Without `--lint` only the CI steps run.
- **One test.** Run it from the repository root with the interpreter named
  in its first line, for example `sh scripts/check-doc-links.test.sh` or
  `bash scripts/prepare-zephyr.test.sh`. Most use `#!/bin/sh`; some use
  bash, so check the first line of the file. A failure gives a non-zero
  exit status.
- **Not all are wired in.** `check-all.sh --lint` runs a chosen subset; a
  `*.test.sh` that its header does not list has to be run by hand as above.

These tests check the scripts, not the hardware. A script that talks to a
board is tested against a fake, so a pass is **not** a board result. For
board sessions see `docs/imx95-m7-runbook.md`.

## i.MX95 M2: host-side checks

Written 2026-11-30. **Read from source**: the usage text in each script's
header was read; nothing was built or run for this section. These are the
host-side checks for the i.MX95 Cortex-M7 Zephyr work (milestone M2).

- **Zephyr workspace.** `scripts/prepare-zephyr.sh [--dry-run]
  [--clean-git-config] <dest-root>` fetches Zephyr `v4.5.0`, the west modules
  that `--print-modules` lists, and a minimal SDK, all under
  `<dest-root>/zephyr`. At the end it prints the `ZEPHYR_WORKSPACE` and
  `ZEPHYR_SDK_INSTALL_DIR` lines to export. See
  [docs/zephyr-workspace.md](zephyr-workspace.md) and
  [its README](../scripts/prepare-zephyr-README.md).
- **M7 board apps.** The `tests/board/imx95_m7*` apps are listed in
  [tests/board/README.md](../tests/board/README.md).
  [`scripts/build-zephyr-apps.sh`](../scripts/build-zephyr-apps.sh) builds
  each one for the board named in its README. Its options are `[--dry-run]
  [--build-root DIR] [--keep-going] [--verdin-imx95] [--allow-drift] [ROOT]`.
  `--verdin-imx95` also builds `tests/board/imx95_m7` for the out-of-tree board
  `verdin_imx95/mimx9596/m7`. The script refuses with exit 3 if the workspace
  is not at the pinned tag, unless `--allow-drift` is given. The other exit
  codes are 0 (all built), 1 (a build failed) and 2 (environment missing or
  bad usage).
  [`scripts/check-zephyr-apps.sh [repo-root]`](../scripts/check-zephyr-apps.sh)
  lints the app layouts and needs no Zephyr. For
  `imx95-m7-elf-check.sh`, which checks a built `zephyr.elf`, see
  [its README](../scripts/imx95-m7-elf-check-README.md).
- **QEMU apps.** [`tests/zephyr/qemu_engine`](../tests/zephyr/qemu_engine/README.md)
  and [`tests/zephyr/display_dummy`](../tests/zephyr/display_dummy/README.md)
  are built and run with `west build ... -t run` on QEMU Cortex-M boards
  (`mps2/an386`, `qemu_cortex_m3`), as their READMEs describe. Each prints a
  result line. They exercise the engine's C ABI under Zephyr. They are not the
  i.MX95 and not a display: `display_dummy` uses upstream's dummy display, which
  has no VSYNC and no latch.
- **Script tests.** These run with fakes or synthetic fixtures and touch no
  board: `scripts/imx95-m7-elf-check.test.sh`, `imx95-m7-log.test.sh`,
  `imx95-m7-rproc.test.sh`, `imx95-m7-verdict.test.sh`,
  `imx95-observe.test.sh`, `imx95-observe-diff.test.sh`,
  `imx95-observe-summary.test.sh`, `imx95-rpmsg-tty.test.sh`,
  `imx95-session.test.sh`, `m2-compare-report.test.sh`,
  `m2-compare-report.e2e.test.sh`, `m2-pipeline.test.sh`,
  `check-feasibility-doc.test.sh` and `check-m2-acceptance.test.sh`.
  Run each one with the interpreter named in its first line.
  `sh scripts/check-all.sh --lint` runs them as well and skips any whose tool
  is missing.
- **Doc and acceptance checks.** `scripts/check-feasibility-doc.sh [FILE]`
  checks `docs/imx95-zephyr-feasibility.md` for the evidence tags, a date and
  pinned URLs. `scripts/check-m2-acceptance.sh [--cargo] [BASE_REF]` prints one
  PASS, FAIL or SKIP line per check, c1 to c8. c8 is board-side and always
  SKIP.

CI builds no board program and none of these Zephyr apps
([docs/ci.md](ci.md)). A pass from any check above is **not** a hardware
result. A host build or a QEMU run says nothing about DPU ownership, scanout,
latch timing or the panel. Those claims need a run on the board, recorded as a
dated measurement (see [docs/imx95-m7-runbook.md](imx95-m7-runbook.md)).

## AM62P / MCU R5F host checks and tests

These are host or emulation checks and never a hardware result; board results are in the dated reports.

| Path | How to run it | Description |
| --- | --- | --- |
| [`scripts/am62p-board-info.test.sh`](../scripts/am62p-board-info.test.sh) | `sh scripts/am62p-board-info.test.sh` | Test for am62p-board-info.sh against a fake, generic tree in $TMPDIR. |
| [`scripts/am62p-console-compare.test.sh`](../scripts/am62p-console-compare.test.sh) | `sh scripts/am62p-console-compare.test.sh` | Self-test for am62p-console-compare.py. |
| [`scripts/am62p-dss-regs-diff.test.sh`](../scripts/am62p-dss-regs-diff.test.sh) | `sh scripts/am62p-dss-regs-diff.test.sh` | Self-test for am62p-dss-regs-diff.py. |
| [`scripts/am62p-dss-regs.test.sh`](../scripts/am62p-dss-regs.test.sh) | `sh scripts/am62p-dss-regs.test.sh` | Self-test for am62p-dss-regs.py. |
| [`scripts/am62p-gobit-sample.test.sh`](../scripts/am62p-gobit-sample.test.sh) | `sh scripts/am62p-gobit-sample.test.sh` | Board-side GO-bit sampler (with a fake devmem) and the host parser am62p-gobit-stats.py on synthetic traces. Host only. |
| [`scripts/am62p-host-console.test.sh`](../scripts/am62p-host-console.test.sh) | `sh scripts/am62p-host-console.test.sh` | Regenerate the host-run AM62P console and diff it against the fixture (header line ignored); check am62p-scenes.py summary accepts it. |
| [`scripts/am62p-m3-03-console-compare.test.sh`](../scripts/am62p-m3-03-console-compare.test.sh) | `sh scripts/am62p-m3-03-console-compare.test.sh` | am62p-m3-03-console-compare.py: board M3-03 console against the host reference; pass, missing and differing lines. Host only. |
| [`scripts/am62p-m3-03-params.test.sh`](../scripts/am62p-m3-03-params.test.sh) | `sh scripts/am62p-m3-03-params.test.sh` | am62p-m3-03-params.py: M3_* -D overrides derived from GO-bit timing; refused inputs. Host only. |
| [`scripts/am62p-m3-03-report-skeleton.test.sh`](../scripts/am62p-m3-03-report-skeleton.test.sh) | `sh scripts/am62p-m3-03-report-skeleton.test.sh` | am62p-m3-03-report-skeleton.py: the draft of the dated M3-03 board report passes check-m3-03-report.sh with every fixture input and fails only for the expected reasons with none. Skips without python3. Host only. |
| [`scripts/am62p-photo-manifest.test.sh`](../scripts/am62p-photo-manifest.test.sh) | `sh scripts/am62p-photo-manifest.test.sh` | Self-test for am62p-photo-manifest.py. |
| [`scripts/am62p-r5f-run.test.sh`](../scripts/am62p-r5f-run.test.sh) | `sh scripts/am62p-r5f-run.test.sh` | Host test for am62p-r5f-run.sh against a fake sysfs/debugfs tree and a fake systemctl. |
| [`scripts/am62p-r5f-run-m3-03.test.sh`](../scripts/am62p-r5f-run-m3-03.test.sh) | `sh scripts/am62p-r5f-run-m3-03.test.sh` | End-to-end dry run of am62p-r5f-run.sh against a fake sysfs carrying the M3-03 console (scenes 9 to 12). Host only. |
| [`scripts/am62p-r5f-run-hello.test.sh`](../scripts/am62p-r5f-run-hello.test.sh) | `sh scripts/am62p-r5f-run-hello.test.sh` | Dry run of am62p-r5f-run.sh with the R5F hello app output (no RESULT line): the capture ends on the run limit, lines kept once and in order. Host only. |
| [`scripts/am62p-restore-dryrun.test.sh`](../scripts/am62p-restore-dryrun.test.sh) | `sh scripts/am62p-restore-dryrun.test.sh` | Fake-board dry run of the AM62P restore sequence (board session step 4). |
| [`scripts/am62p-scenes-camera.test.sh`](../scripts/am62p-scenes-camera.test.sh) | `sh scripts/am62p-scenes-camera.test.sh` | Host self-test of scripts/am62p-scenes.py (expect) with scripts/camera-check.py. |
| [`scripts/am62p-scenes-m3-03.test.sh`](../scripts/am62p-scenes-m3-03.test.sh) | `sh scripts/am62p-scenes-m3-03.test.sh` | am62p-scenes.py expect --hold for the M3-03 HOLD states, with a camera-check.py round trip on synthetic pictures. Host only. |
| [`scripts/am62p-scenes.test.sh`](../scripts/am62p-scenes.test.sh) | `sh scripts/am62p-scenes.test.sh` | Self-test for am62p-scenes.py, with a camera-check.py round trip. |
| [`scripts/am62p-state-snapshot.test.sh`](../scripts/am62p-state-snapshot.test.sh) | `sh scripts/am62p-state-snapshot.test.sh` | Self-test for am62p-state-snapshot.sh (fixtures under $TMPDIR). |
| [`scripts/am62p-torizon-check-extra.test.sh`](../scripts/am62p-torizon-check-extra.test.sh) | `sh scripts/am62p-torizon-check-extra.test.sh` | Extra cases for am62p-torizon-check.sh with a fake ssh (scrubbing, remoteproc, verdict). No board. |
| [`scripts/am62p-torizon-check-fake-ssh.test.sh`](../scripts/am62p-torizon-check-fake-ssh.test.sh) | `sh scripts/am62p-torizon-check-fake-ssh.test.sh` | am62p-torizon-check.sh against a stand-in ssh first on PATH. No device is contacted. |
| [`scripts/am62p-torizon-check.test.sh`](../scripts/am62p-torizon-check.test.sh) | `sh scripts/am62p-torizon-check.test.sh` | Host test for am62p-torizon-check.sh with a fake ssh. |
| [`scripts/am62p-trace-extract.test.sh`](../scripts/am62p-trace-extract.test.sh) | `sh scripts/am62p-trace-extract.test.sh` | Self-test for am62p-trace-extract.py. |
| [`scripts/am62p-trace-extract-m3-03.test.sh`](../scripts/am62p-trace-extract-m3-03.test.sh) | `sh scripts/am62p-trace-extract-m3-03.test.sh` | am62p-trace-extract.py on trace0 dumps carrying the M3-03 console, whole and truncated. Host only. |
| [`scripts/check-am62p-board-env.test.sh`](../scripts/check-am62p-board-env.test.sh) | `sh scripts/check-am62p-board-env.test.sh` | Tests for check-am62p-board-env.sh using fake directories under $TMPDIR (falls back to the repository's target/ dir, never /tmp). |
| [`scripts/check-am62p-doc-scenes.test.sh`](../scripts/check-am62p-doc-scenes.test.sh) | `sh scripts/check-am62p-doc-scenes.test.sh` | Self-test: a modified copy of the doc must make check-am62p-doc-scenes.sh FAIL. |
| [`scripts/check-am62p-image-config.test.sh`](../scripts/check-am62p-image-config.test.sh) | `sh scripts/check-am62p-image-config.test.sh` | Test for check-am62p-image-config.sh against fake app directories in $TMPDIR. |
| [`scripts/check-am62p-m3-03-link.sh`](../scripts/check-am62p-m3-03-link.sh) | `sh scripts/check-am62p-m3-03-link.sh` | Rebuilds the M3-03 link probe and re-reads its map: which object supplies `__aeabi_memclr4` (M3-05). Needs ZEPHYR_WORKSPACE, ZEPHYR_SDK_INSTALL_DIR, YAKOGL_DIR and west; without them it prints a `SKIP:` line (a skip, not a pass). Run by check-all.sh. Host only. |
| [`scripts/check-am62p-m3-03-link.test.sh`](../scripts/check-am62p-m3-03-link.test.sh) | `sh scripts/check-am62p-m3-03-link.test.sh` | check-am62p-m3-03-link.sh: skip paths and the map parse path on a plain host (no west, no Zephyr). Skips without python3. Host only. |
| [`scripts/check-am62p-m3-03-params.test.sh`](../scripts/check-am62p-m3-03-params.test.sh) | `sh scripts/check-am62p-m3-03-params.test.sh` | check-am62p-m3-03-params.sh: scenes 9 to 12 compiled on the host with non-default M3_* sets; one set must fail a static assertion. Skips without cc/cargo. Host only. |
| [`scripts/check-am62p-m3-03-sanitize.test.sh`](../scripts/check-am62p-m3-03-sanitize.test.sh) | `sh scripts/check-am62p-m3-03-sanitize.test.sh` | check-am62p-m3-03-sanitize.sh: M3-03 host program under ASan and UBSan; a planted out-of-bounds read must fail. Skips without a sanitizer-capable compiler. Host only. |
| [`scripts/check-am62p-matrix.test.sh`](../scripts/check-am62p-matrix.test.sh) | `sh scripts/check-am62p-matrix.test.sh` | Self-test of check-am62p-matrix.sh. |
| [`scripts/check-am62p-r5f-c.test.sh`](../scripts/check-am62p-r5f-c.test.sh) | `sh scripts/check-am62p-r5f-c.test.sh` | Tests for check-am62p-r5f-c.sh with stub clang, nm, rustup and cargo; no Arm toolchain is needed and nothing is really built. |
| [`scripts/check-am62p-r5f-elf.test.sh`](../scripts/check-am62p-r5f-elf.test.sh) | `sh scripts/check-am62p-r5f-elf.test.sh` | Tests for check-am62p-r5f-elf.sh (a host link check, not a firmware build). |
| [`scripts/check-am62p-scenes-sync.test.sh`](../scripts/check-am62p-scenes-sync.test.sh) | `sh scripts/check-am62p-scenes-sync.test.sh` | Self-test for check-am62p-scenes-sync.sh. |
| [`scripts/check-am62p-trace-size.test.sh`](../scripts/check-am62p-trace-size.test.sh) | `sh scripts/check-am62p-trace-size.test.sh` | Test check-am62p-trace-size.sh on fake inputs; needs no cargo. |
| [`scripts/check-doc-tags-stm32.test.sh`](../scripts/check-doc-tags-stm32.test.sh) | `sh scripts/check-doc-tags-stm32.test.sh` | Fixture test: scripts/check-doc-tags.sh on STM32MP257-shaped docs. |
| [`scripts/check-m3-03-report.test.sh`](../scripts/check-m3-03-report.test.sh) | `sh scripts/check-m3-03-report.test.sh` | check-m3-03-report.sh: one passing and several failing fixtures of the dated M3-03 board report. Host only. |
| [`scripts/check-photo-metadata.test.sh`](../scripts/check-photo-metadata.test.sh) | `sh scripts/check-photo-metadata.test.sh` | check-photo-metadata.py: EXIF, XMP, IPTC and PNG text metadata in committed JPEG and PNG pictures is found and stripped; clean pictures pass. Skips without python3. Host only. |
| [`scripts/check-ffi-r5f-link.test.sh`](../scripts/check-ffi-r5f-link.test.sh) | `sh scripts/check-ffi-r5f-link.test.sh` | Runs check-ffi-r5f-link.sh; accepts PASS or SKIP and checks the output format. |
| [`scripts/check-m3-acceptance.test.sh`](../scripts/check-m3-acceptance.test.sh) | `sh scripts/check-m3-acceptance.test.sh` | Self-test for check-m3-acceptance.sh (always run with --quick; C1 is SKIP). |
| [`scripts/check-m3-report.test.sh`](../scripts/check-m3-report.test.sh) | `sh scripts/check-m3-report.test.sh` | Self-test of check-m3-report.sh. |
| [`scripts/check-m3-session-dir.test.sh`](../scripts/check-m3-session-dir.test.sh) | `sh scripts/check-m3-session-dir.test.sh` | Test of check-m3-session-dir.sh with synthetic session directories (no real data). |
| [`scripts/m3-pipeline-dryrun.test.sh`](../scripts/m3-pipeline-dryrun.test.sh) | `sh scripts/m3-pipeline-dryrun.test.sh` | Host dry run of the M3 report pipeline. |
| [`scripts/map-symbol-provider.test.sh`](../scripts/map-symbol-provider.test.sh) | `sh scripts/map-symbol-provider.test.sh` | map-symbol-provider.py: which object supplies a symbol, on synthetic map snippets. Host only. |
| [`backends/twoplane/tests/adversarial.rs`](../backends/twoplane/tests/adversarial.rs) | `cargo test -p composition-twoplane --test adversarial` | Adversarial event-ordering host tests of the two-plane backend (ce_twoplane.c) behind a fake driver. |
| [`backends/twoplane/tests/counter_wrap.rs`](../backends/twoplane/tests/counter_wrap.rs) | `cargo test -p composition-twoplane --test counter_wrap` | The two-plane backend across the wrap of the hardware's 32-bit commit and latched counts. |
| [`backends/twoplane/tests/formats.rs`](../backends/twoplane/tests/formats.rs) | `cargo test -p composition-twoplane --test formats` | Pixel formats and pitch of the two-plane backend, through the public API of the crate (composition_twoplane::imx95). |
| [`backends/twoplane/tests/geometry_bounds.rs`](../backends/twoplane/tests/geometry_bounds.rs) | `cargo test -p composition-twoplane --test geometry_bounds` | Host test: how the two-plane backend (ce_twoplane.c) and the engine above it treat plane geometry at the edges of the panel, behind a fake driver. |
| [`backends/twoplane/tests/latch_props.rs`](../backends/twoplane/tests/latch_props.rs) | `cargo test -p composition-twoplane --test latch_props` | Seeded property tests of the two-plane backend's commit/latch accounting. |
| [`backends/twoplane/tests/late_commit.rs`](../backends/twoplane/tests/late_commit.rs) | `cargo test -p composition-twoplane --test late_commit` | Host reference for three two-plane GO-bit timing cases (not a board result). |
| [`backends/twoplane/tests/m3_03_host.rs`](../backends/twoplane/tests/m3_03_host.rs) | `cargo test -p composition-twoplane --test m3_03_host` | HOST SIMULATION of the M3-03 board tests (docs/m3-03-board-test-design.md). |
| [`backends/twoplane/tests/refusal_reasons.rs`](../backends/twoplane/tests/refusal_reasons.rs) | `cargo test -p composition-twoplane --test refusal_reasons` | Refusal-reason mapping of the two-plane backend (ce_twoplane.c) behind a fake driver, through the engine's C API. |
| [`backends/twoplane/tests/reinit.rs`](../backends/twoplane/tests/reinit.rs) | `cargo test -p composition-twoplane --test reinit` | Teardown and re-initialisation of the two-plane backend. |
| [`backends/twoplane/tests/release_props.rs`](../backends/twoplane/tests/release_props.rs) | `cargo test -p composition-twoplane --test release_props` | Small seeded test of the two-plane backend's buffer releases and refusals. |
| [`backends/twoplane/tests/twoplane.rs`](../backends/twoplane/tests/twoplane.rs) | `cargo test -p composition-twoplane --test twoplane` | Compiles the two-plane backend (ce_twoplane.c) with the system C compiler: once with tests/c/twoplane_test.c, a fake driver and the static library of the engine, and runs it. |
| [`backends/twoplane/tests/write_failure.rs`](../backends/twoplane/tests/write_failure.rs) | `cargo test -p composition-twoplane --test write_failure` | A failed two-plane hardware write becomes a refusal. |
| [`crates/composition-core/tests/am62p_dss.rs`](../crates/composition-core/tests/am62p_dss.rs) | `cargo test -p composition-core --test am62p_dss` | The AM62P DSS as the MCU R5F sees it through backends/twoplane, planned by the composition-core planner and advise. |
| [`crates/composition-fake/tests/am62p_recovery.rs`](../crates/composition-fake/tests/am62p_recovery.rs) | `cargo test -p composition-fake --test am62p_recovery` | Producer-restart and recovery scenarios on the AM62P DSS two-plane topology, on the fake backend (M3-03, host side). |
| [`crates/composition-fake/tests/am62p_safety.rs`](../crates/composition-fake/tests/am62p_safety.rs) | `cargo test -p composition-fake --test am62p_safety` | M3-03 on the fake engine: the safety layer stays on when the other producer fails (AM62P DSS two-plane topology). |
| [`tests/board/am62p_r5f/`](../tests/board/am62p_r5f/) | build line in [its README](../tests/board/am62p_r5f/README.md); not a host check | A Zephyr application for the MCU Cortex-R5F of a Verdin AM62P. |
| [`tests/board/am62p_r5f_m3_03/`](../tests/board/am62p_r5f_m3_03/) | build line in [its README](../tests/board/am62p_r5f_m3_03/README.md); not a host check | Not built for or run on a board; no hardware result. |
