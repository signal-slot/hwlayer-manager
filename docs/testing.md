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
| Board scenarios | `tools/drm-harness` (`src/scenarios.rs`), `scripts/board-scenarios.sh`; plans in `docs/m1-imx95-test-plan.md`, `docs/board-scenarios.md`, `docs/linux-board-scenarios.md`, `docs/stm32mp257-board-scenarios.md` | harness unit tests: `cargo test -p composition-drm-harness`; the scenarios need a board |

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

## Host-side M2 checks (i.MX95 M7)

Written 2026-11-29. **Read from source**: the usage text of the scripts and
the READMEs named here were read; nothing was built or run for this section.
Every check below runs on a host. **None is a hardware result**, and none
counts towards M1, M2 or M3 until a board run is recorded as a dated
measurement. CI builds none of the board programs (`docs/ci.md`).

**Zephyr apps for the M7 (`tests/board/imx95_m7*`).**

1. `sh scripts/prepare-zephyr.sh [--dry-run] <dest-root>` fetches the pinned
   west workspace and SDK and prints the `ZEPHYR_WORKSPACE` and
   `ZEPHYR_SDK_INSTALL_DIR` lines to export (`docs/zephyr-workspace.md`;
   `scripts/prepare-zephyr-README.md`). Its self-test is
   `bash scripts/prepare-zephyr.test.sh`.
2. `sh scripts/build-zephyr-apps.sh [--dry-run] [--build-root DIR]
   [--keep-going]` runs `west build -p always` for each app, with the board
   from the app's README (the i.MX95 apps use `imx95_evk/mimx9596/m7/ddr`).
   Exit 0 all built, 1 a build failed, 2 missing environment
   (`scripts/build-zephyr-apps-README.md`). To build one app, use the `west
   build` line in its README, indexed in `tests/board/README.md`.
3. `sh scripts/check-zephyr-apps.sh` lints the app layout and needs no Zephyr
   environment (`scripts/check-zephyr-apps-README.md`).

A successful build shows that the app compiles and links, nothing more.

**QEMU apps (`tests/zephyr/`).** `qemu_engine` runs the engine's C ABI and
`display_dummy` drives the engine against upstream's dummy display, both on a
QEMU Cortex-M board. Build with the `west build` line in each README, then
`west build -d <build-dir> -t run`; the last console line is `PASS` or
`FAIL` and the exit status follows it. QEMU is not the i.MX95: the dummy
display has no VSYNC and no latch (`tests/zephyr/qemu_engine/README.md`,
`tests/zephyr/display_dummy/README.md`).

**Script self-tests for the i.MX95 work.** Run each from the repository root,
with the interpreter on its first line. They use fixtures under
`scripts/testdata/` or fake commands and touch no board.

- `scripts/imx95-observe.test.sh`, `scripts/imx95-observe-summary.test.sh`
- `scripts/imx95-m7-rproc.test.sh`, `scripts/imx95-m7-log.test.sh`,
  `scripts/imx95-m7-verdict.test.sh`, `scripts/imx95-session.test.sh`
- `scripts/m2-compare-report.test.sh`, `scripts/m2-pipeline.test.sh`
  (synthetic trace logs through `trace-to-metrics` to the comparison table;
  the numbers are invented)
- `scripts/check-feasibility-doc.test.sh`,
  `scripts/check-m2-acceptance.test.sh`, `scripts/check-m2-status.test.sh`

A pass shows the script handles its fixtures. A script that would talk to the
board is tested against a fake. For real board sessions see
`docs/imx95-m7-runbook.md`.
