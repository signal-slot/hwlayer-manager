# Validation: how to check each SoW §10 bullet today

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Status: written 2026-11-29 from the tree at commit `b536b1edd290`; links and claims rechecked
2026-11-30 against main at `35b7b401a5ae` and again 2026-12-07 against main at `35e3a3ba90f8`.
**No new hardware result is claimed.** Nothing was run on a board for this page, and the commands
below were read from the
repository, not re-run. It claims no milestone. It is a how-to: for each of the six bullets of
`SoW.md` §10 ("Quality, CI and instrumentation") it gives the commands that check the bullet today
and says what is host only and what has a dated board run on main. It is not a coverage audit.
The audit of §6 and §7 is [`sow-6-7-coverage.md`](sow-6-7-coverage.md), and the per-line test map is
[`testing.md`](testing.md); this page links them and does not repeat them. The audit of the six §10
bullets and CI is [`sow-linux-quality-audit.md`](sow-linux-quality-audit.md) (rows `10-1a` to
`10-6h` and `10-CI`; it also covers §4), linked per bullet below.

## Tags

- **observed** (date on the same line or heading, as in 2026-11-28): seen in a real run on a device.
  This page cites such runs; it did not make any. Every board run cited here is portability or
  evidence-gathering work from the dated page named, and none of it is a milestone result.
- **read from source**: read in this repository at the commit above, in the file named. It says
  what a script or test does, not that it passes.
- **inferred**: a conclusion drawn from those lines. A line without a tag is inferred.
- **not measured**: no run, host or board, is recorded on main for it. Nothing is guessed.
- **host only**: runs on a development host, in CI, on the fake backend or in a QEMU VM. It says
  nothing about a board. A host, CI or vkms pass is never a hardware result.

Board commands use placeholders from the environment: `<board>` is the ssh destination from the
lease of the board item, `<harness>` the `drm-harness` binary built for the board, `<out>` a
result directory. The repository holds no address, host name, user or serial path.

## 0. Before any bullet

All commands run from the repository root (read from source).

- Everything the PR CI runs, locally: `sh scripts/check-all.sh` (`scripts/check-all-README.md`).
- Doc lints used on this page's own kind of file: `sh scripts/check-doc-tags.sh docs/validation.md`,
  `sh scripts/check-doc-links.sh`, `sh scripts/check-no-board-secrets.sh`,
  `sh scripts/check-no-farm-ids.sh`.
- Workspace members (read from source, root `Cargo.toml`): `composition-core`,
  `composition-trace`, `composition-fake`, `composition-drm`, `composition-fd`,
  `composition-ffi`, `composition-ffi-staticlib`, `backends/twoplane`
  (package `composition-twoplane`),
  `tools/vm-init`, `tools/drm-harness` (package `composition-drm-harness`).
  `tools/liftoff-crosscheck` is not a member.

## 1. Unit tests (planner conflicts, scaling, format mismatch, z-order, missing resources, event order)

Commands (host only, read from source):

```
cargo test -p composition-core         # planner, caps, advise; crates/composition-core/tests/
cargo test -p composition-fake         # engine, planner, rotation, event_order, readiness, ...
cargo test -p composition-trace        # trace line formatter and parser
cargo test -p composition-drm          # DRM backend logic on recorded data; vkms tests are ignored
cargo test -p composition-ffi          # C ABI: abi_check, events, null_args, ...
cargo test -p composition-ffi-staticlib
cargo test -p composition-twoplane     # backends/twoplane, including its C tests
cargo test -p composition-drm-harness  # unit tests of tools/drm-harness only
cargo test -p composition-fd           # OUT_FENCE_PTR descriptor ownership (unit tests in src)
cargo test --workspace                 # all of the above; this is what CI runs
```

Which file pins which behaviour of the bullet (read from source, `crates/*/tests/`): `planner.rs`
(conflicts, resources), `rotation.rs`, `event_order.rs`, `readiness.rs`, `pending_busy.rs`,
`engine.rs` in `composition-fake`; `planner_props.rs`, `fixed_props.rs`, `caps_props.rs`,
`m2_scene.rs` in `composition-core`. The row-by-row mapping of §6 and §7 is in
[`sow-6-7-coverage.md`](sow-6-7-coverage.md); the full table is in [`testing.md`](testing.md) §1.
Audit of this bullet: [`sow-linux-quality-audit.md`](sow-linux-quality-audit.md) rows `10-1a` to
`10-1f`.

Host only: all of it. **Board run: none, by design**; these tests need no hardware. Per-platform
capability tables also have host tests on recorded kernel data (`crates/composition-drm/tests/`,
for example `profile_*.rs`, `*_recorded.rs`), and those recordings come from dated board sessions
under `crates/composition-drm/tests/data/` (dumps observed 2026-11-27 and 2026-11-28, dated in
each directory's `README.md`); the sessions they come from are recorded in
[`platform-capabilities.md`](platform-capabilities.md). The test itself still runs on the
host only.

## 2. Fake-backend property and fuzz tests (malformed frames, adversarial event order)

Commands (host only, read from source). These use seeded generators and need no extra crate:

```
cargo test -p composition-fake --test malformed_frames   # seeded malformed frame descriptions
cargo test -p composition-fake --test malformed
cargo test -p composition-fake --test event_order        # event ordering
cargo test -p composition-fake --test lifecycle
cargo test -p composition-fake --test soak
cargo test -p composition-fake --test advise_fuzz
cargo test -p composition-fake --test advise_random_scenes
cargo test -p composition-fake --test sow7_missing_latch --test sow7_stale_producer \
    --test sow7_unready_scanout --test sow7_buffer_validation --test sow7_backend_reset
cargo test -p composition-fake            # every test file of the crate
```

Other seeded or fuzz-style test files (read from source): `crates/composition-core/tests/planner_props.rs`,
`caps_props.rs`, `advise_props.rs`; `crates/composition-trace/tests/parse_fuzz.rs`;
`crates/composition-drm/tests/parse_fuzz.rs`; `crates/composition-ffi/tests/random_sequences.rs`,
`malformed.rs`; `backends/twoplane/tests/adversarial.rs`, `latch_props.rs`, `release_props.rs`
(run each with `cargo test -p <crate> --test <name>`).

Known-bug tests are `#[ignore]`d; the list and how to run them is in [`testing.md`](testing.md)
("Known-bug tests"). Which §7 failure case each `sow7_*` file pins is in
[`sow-6-7-coverage.md`](sow-6-7-coverage.md). Audit of this bullet:
[`sow-linux-quality-audit.md`](sow-linux-quality-audit.md) rows `10-2a, 10-2b`.

Host only: all of it. **Board run: none.** The fake backend has no real timing, scanout or driver,
so these tests cannot show how a real kernel orders events. Whether hardware ever produces an order
the fake did not try: not measured.

## 3. Hardware integration tests (startup, steady state, stop/restart, lease loss, modeset, recovery)

The six scenarios are rows A1 to A6 of [`board-scenarios.md`](board-scenarios.md): A1 startup, A2
steady state, A3 stop/restart, A4 lease loss, A5 modeset, A6 display recovery.

### 3.1 Host-only parts

```
cargo test -p composition-fake --test lifecycle          # engine side of each scenario
cargo test -p composition-drm-harness                    # harness unit tests
sh scripts/board-scenarios.test.sh                       # the runner against a fake harness
sh scripts/check-board-results.test.sh                   # the result-file checker's own test
sh scripts/vkms-vm-test.sh                               # kernel DRM path on vkms, see 3.2
```

### 3.2 `scripts/vkms-vm-test.sh`: outside CI, only on a suitable node

Read from source (`scripts/vkms-vm-test-README.md`, `.github/workflows/ci.yml`, `docs/ci.md`): the
script boots a throwaway QEMU VM with the node's own kernel and its own `vkms` module and runs the
`#[ignore]`d tests of `crates/composition-drm/tests/vkms.rs`, `vkms_fence.rs` and
`latch_two_events.rs`, and the `twoplane` example. CI does not
run it: the vkms tests stay ignored in `cargo test --workspace`. It needs `cargo` with the
`x86_64-unknown-linux-musl` target, `qemu-system-x86_64`, `cpio`, `gzip`, `timeout`, and a readable
kernel image (`VKMS_KERNEL`) and module directory (`VKMS_MODULES`) of the same build containing an
uncompressed `vkms.ko`. Exit 2 means a precondition failed. **Host only**: vkms is a virtual
driver, not a display controller, and a pass is not a hardware result.

### 3.3 On a board

```
# build for the board (static aarch64; recipe in docs/ci.md and scripts/cross-aarch64-README.md)
scripts/cross-aarch64.sh
# copy <harness> and scripts/board-scenarios.sh to <board> under /tmp, then on the board:
sh board-scenarios.sh --out <out> --trace <harness>
# on the host, check the structure of a results page you wrote from the run:
sh scripts/check-board-results.sh docs/<your-dated-results-page>.md
sh scripts/check-trace-log.sh <trace log files>
```

Read from source (`scripts/board-scenarios-README.md`): the runner drives `drm-harness` for rows A1
to A6, judges its records and writes one result file per row; options are `--rows`, `--hold`,
`--seconds`, `--loss`, `--trace`. It runs on a Linux board with no compositor, so the display
manager is stopped before the run and restored after it by the person running it. Follow the board
rules in `board-scenarios.md` §0. `scripts/check-board-results.sh` checks only the layout of a dated
results page (disclaimer line, one `## Board:` section per board, rows A1 to A6 with verdict, host
time and tag), not whether the result is true (read from source,
`scripts/check-board-results-README.md`). Each of those files is read from source; the layout of
the evidence directory is in `board-scenarios.md` and `scripts/board-run-bundle-README.md`.

### 3.4 Dated board runs on main

Audit of this bullet: [`sow-linux-quality-audit.md`](sow-linux-quality-audit.md) rows `10-3a` to
`10-3f`.

Each page below says it is portability evidence that never counts toward M1, M2 or M3, and this
page repeats nothing beyond which rows ran and when.

- observed 2026-11-27 and 2026-11-28: rows of A1 to A5 on a NanoPC-T6 (RK3588, 2026-11-27) and a
  Raspberry Pi 5 (BCM2712, 2026-11-28), in [`linux-board-scenarios.md`](linux-board-scenarios.md).
- observed 2026-12-01 to 2026-12-04: re-runs of A1 to A6 on a NanoPC-T6 (RK3588), a Raspberry Pi 5
  (BCM2712) and a reTerminal (CM4), in
  [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) (the file name keeps
  2026-11-28, the date of the original runs that page says it replaced and does not use).
- observed 2026-11-28: A1 to A6 with `--trace` on an STM32MP257F-DK, in
  `stm32mp257-board-scenarios-2026-11-28-trace.md`.
  That page records A6 (display recovery) as FAIL and A5 as PASS on that run; read it for the
  reason.
- observed 2026-12-08: A1 to A6 with `--trace` on an STM32MP257F-DK at main `eee299cb`, in
  [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md).
  That page records A1 to A3, A5 and A6 as PASS and A4 (lease loss) as FAIL on that run; read it
  for the reason. It follows an A5/A6 re-run on that board (host UTC 2026-11-30) in
  [`stm32mp257-board-scenarios-2026-11-29-a6.md`](stm32mp257-board-scenarios-2026-11-29-a6.md).
- Other dated sessions are recorded per SoC in
  [`platform-capabilities.md`](platform-capabilities.md) (for example its BCM2711 and BCM2712
  sections).

Lease loss and display recovery against a lease manager on the target boards of the SoW, and
the AM62P and Zephyr paths: not measured on this page; their plans and any results are in
[`open-issues.md`](open-issues.md) and the platform docs, which this page does not summarise.

## 4. Structured traces (`validate`, `commit`, `latched`, `released`, dropped frames, resource assignments)

Commands (host only, read from source):

```
cargo test -p composition-fake --test trace          # exact entry sequences on the fake backend
cargo test -p composition-fake --test trace_counts
cargo test -p composition-trace                      # CETRACE v=1 formatter and strict parser
sh scripts/check-trace-log.sh <log>...               # header rules of a trace log
sh scripts/trace-events.sh <log>...                  # which event kinds a log contains
```

The event vocabulary and the line format are in [`trace-format.md`](trace-format.md) (read from
source: format version 1, implemented in `crates/composition-trace`; the engine's own entries are
in `crates/composition-core/src/trace.rs`). That page says the example lines in it are invented
and that no producer emitted the lines when it was written; check its current status line before
relying on it.

Host only: the fake-backend tests and the parser tests. Board runs with trace on main: observed
2026-11-28, the STM32MP257F-DK session above records that every trace file parsed strictly
(`trace-check` exit 0) and that the runner's cross-check of trace counts against the harness records
found no mismatch (read it in
`stm32mp257-board-scenarios-2026-11-28-trace.md`).
Traces through the C ABI: not measured on this page; see [`testing.md`](testing.md) §4. Audit of this
bullet: [`sow-linux-quality-audit.md`](sow-linux-quality-audit.md) rows `10-4a` to `10-4f`.

## 5. Image comparison or camera verification

Commands:

```
python3 scripts/camera-check.py --self-test                          # host only
python3 scripts/camera-check.py <picture> <EXPECT.json>              # exit 0 PASS, 1 FAIL, 2 input error
python3 scripts/camera-check.py <picture> <EXPECT.json> --compare <picture2>
sh scripts/camera-check.test.sh                                      # host only
sh scripts/vkms-vm-test.sh                                           # CRC compare on vkms, host only
```

Read from source (`scripts/camera-check-README.md`): the tool rotates the picture (default 180),
finds the panel, and compares regions against expected colours; `--compare` asserts that two
pictures changed or stayed the same. It is a judge for a picture you already have, taken by the
camera or a KVM capture of the board; it does not take pictures. Where its `EXPECT.json`, rotation
and panel corners come from for each board, and which log evidence must accompany a picture, is in
[`camera-check-boards.md`](camera-check-boards.md) (read from source). A picture never passes a
scenario on its own: the log verdict stays separate. Audit of this bullet:
[`sow-linux-quality-audit.md`](sow-linux-quality-audit.md) row `10-5`.

Host only: the self-test, `camera-check.test.sh` (synthetic pictures) and the vkms CRC test (a
virtual display). Dated board runs that judged pictures: observed 2026-11-28 (Raspberry Pi 5) and
2026-11-27 (NanoPC-T6), in [`linux-board-scenarios.md`](linux-board-scenarios.md), and as re-runs
observed 2026-12-03 (Raspberry Pi 5) and 2026-12-04 (NanoPC-T6), in
[`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) (the reTerminal re-run
of 2026-12-01 on the same page took no pictures); the
STM32MP257F-DK trace session of 2026-11-28 records "not observed" for its picture column. Any other
board's physical-output verification: not measured on this page.

## 6. Performance metrics

Audit of this bullet: [`sow-linux-quality-audit.md`](sow-linux-quality-audit.md) rows `10-6a` to
`10-6h`.

| Metric | Command | Host only or board |
| --- | --- | --- |
| Plane assignment time | `cargo run --release -p composition-fake --example plan_time` (also `plan_bench`) | host only; results in [`host-metrics.md`](host-metrics.md) |
| Ready buffer to latch, dropped and late frames | run the board scenarios with `--trace` (3.3), then `python3 -I scripts/trace-to-metrics.py [--stage S] [--refresh-us N] <log> > <metrics.txt>` | the converter is host only; the log must come from a board run |
| End-to-end presentation latency | the harness records `latency_us` per commit (read from source, `docs/linux-board-scenarios.md`, row A1) | board; see the dated pages in 3.4 |
| CPU and memory of the `m2scene` process | runs sampled with `scripts/proc-sample.sh` (definitions in [`board-metrics.md`](board-metrics.md), (e) and (f)) | board; dated figures in [`platform-capabilities.md`](platform-capabilities.md), collected in [`board-metrics.md`](board-metrics.md) under "Board figures (non-milestone)" |
| DMA and display bandwidth, power | none | not available: the farm has no instrument for either (read from source, [`board-metrics.md`](board-metrics.md) (h)) |

Read from source (`scripts/trace-to-metrics-README.md`): `trace-to-metrics.py` turns one `CETRACE v=1`
log into the `RUN` and `METRIC` lines that `scripts/m2-compare-report.py` reads. It needs a
`# date: YYYY-MM-DD` comment in the log, because the trace format carries no calendar date, and it
exits 2 without one. A variant run (a `RUN` line with `alpha=`) produces no output. Tests:
`sh scripts/trace-to-metrics.test.sh`.

The method for taking the first board figures, with the definitions every board page must use, is
[`board-metrics.md`](board-metrics.md) (read from source). It is the method plus one section,
"Board figures (non-milestone)", that collects the dated figures and links the record for each;
its "What an observed page holds" section still describes the staging layout
`docs/observed/<soc>-metrics-<date>.md`. Those staging pages were folded into
[`platform-capabilities.md`](platform-capabilities.md) and deleted (inferred from
`git log -- docs/observed`); the figures now sit in that file's per-SoC sections. Each record says it sits
outside the milestones; this page copies no number and claims no milestone from any of them:

- Raspberry Pi 5 (BCM2712), `m2scene`: observed 2026-11-29
  ([BCM2712 section](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5)).
- reTerminal (CM4, BCM2711), `m2scene` on HDMI and DSI: observed 2026-11-28
  ([BCM2711 section](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal)).
- Raspberry Pi 4 (BCM2711), `m2scene`: observed 2026-11-29 (same BCM2711 section).
- NanoPC-T6 (RK3588), `m2scene`: observed 2026-11-29
  ([RK3588 section](platform-capabilities.md#rockchip-rk3588-vop2-nanopc-t6)).
- STM32MP257F-DK: a dated record of a refused run (`m2scene` exited 2 before the first frame), so
  no figure: observed 2026-11-30
  ([STM32MP257 section](platform-capabilities.md#stm32mp257-ltdc)).
- [`m1-imx95-report.md`](m1-imx95-report.md) has i.MX95 board figures, such as a latch-interval,
  CPU and memory line, observed 2026-11-27 and 2026-11-28 as that page dates them. It is a separate
  report with its own verdicts; this page does not adopt them.

Bandwidth and power: not available on any board (no instrument on the farm, read from source,
[`board-metrics.md`](board-metrics.md) (h)). Which of time to latch, late frames, dropped frames,
CPU and memory each record measured is for that record to say. The host plane-assignment time has
figures in [`host-metrics.md`](host-metrics.md) (host only, not a hardware figure).

## What this page does not do

- It does not say which §6 or §7 requirement is covered; see [`sow-6-7-coverage.md`](sow-6-7-coverage.md).
- It does not repeat the test map or the list of known-bug tests; see [`testing.md`](testing.md).
- It does not describe each CI job; see [`ci.md`](ci.md), the audit
  [`sow-linux-quality-audit.md`](sow-linux-quality-audit.md) row `10-CI` and
  `.github/workflows/ci.yml`. In short
  (read from source): job `checks` runs fmt, clippy and `cargo test --workspace` plus bare-metal and
  aarch64 builds; `arm-backend` links the C backend for Cortex-M7 and R5; `msrv` builds and tests with
  the declared minimum Rust. None runs hardware or vkms.
- It makes no claim about M1, M2 or M3.
