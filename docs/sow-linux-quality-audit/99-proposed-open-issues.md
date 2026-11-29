### docs/open-issues.md: X and WP5 row updates

Proposal only. `docs/open-issues.md` is not edited by this audit; its owner lands these changes. Each entry gives the row's current text in short, the evidence on main (path plus observed date or source pin), and the proposed wording. Tags are as in [`platform-capabilities.md`](../platform-capabilities.md): observed (dated), read from source, inferred, not measured. Nothing below is a new measurement; every hardware figure is cited from an existing document with its date, and host, CI, vkms and liftoff-crosscheck runs are never counted as hardware results. Drafted 2026-11-29 against main at 5b8a4a2. Part files of the audit that were not yet on main at that commit could not be aligned with; the merge item reconciles statuses.

#### X rows

**X-01** (CI)
- Current: CI is host-only; vkms tests are `#[ignore]`, outside CI; a `msrv` job (Rust 1.83.0) was added 2026-11-28 and has not run on a pull request; the aarch64 cross-build job is said to be item `ci-aarch64`, in review and not counted.
- Evidence: [`ci.md`](../ci.md) and [`../.github/workflows/ci.yml`](../../.github/workflows/ci.yml) (read from source, 2026-11-29): job `checks` already ends with `scripts/cross-aarch64.sh --locked` (compile and link of `composition-drm`, `probe` and `drm-harness`; runs nothing), plus jobs `arm-backend` and `msrv`. `ci.md` still says the `msrv` job has not run on a pull request (observed 2026-11-28). No run result is recorded in the repository, so no green run is claimed here (not measured).
- Proposed: update the row. The aarch64 cross-build is in CI (read from source, compile and link only), so drop the "item `ci-aarch64`, not counted" parenthesis. Keep "vkms tests not in CI" open. Keep "MSRV job needs a green run on a PR to count" until a run is recorded in `ci.md`. Add that no CI job runs anything on a board. Plan 480 covers further CI work.

**X-02** (hardware integration tests)
- Current: no hardware integration tests in CI or in a repeatable script; lease revocation only on vkms; modeset and display recovery missing.
- Evidence: the row is out of date. [`../scripts/board-scenarios.sh`](../../scripts/board-scenarios.sh) is a repeatable runner for rows A1-A5 (A6 in later runs) over `tools/drm-harness`; design in [`board-scenarios.md`](../board-scenarios.md) (design only); first runs in [`linux-board-scenarios.md`](../linux-board-scenarios.md) (observed 2026-11-27 NanoPC-T6, 2026-11-28 Raspberry Pi 5) and [`linux-board-scenarios-2026-11-28.md`](../linux-board-scenarios-2026-11-28.md) (observed 2026-11-28, NanoPC-T6, Raspberry Pi 5, reTerminal CM4). From those pages: Raspberry Pi 5 A1-A5 PASS including A4 lease loss (device-lost event, buffers released, observed 2026-11-28) and A5 modeset 1920x1080@60 to @50 (observed 2026-11-28); NanoPC-T6 A1-A5 PASS in the 2026-11-28 page, A5 BLOCKED in the 2026-11-27 run (observed 2026-11-27); A6 (display recovery) FAIL on the NanoPC-T6 and Raspberry Pi 5, because `composition-drm` does not release the buffers that were on screen after the CRTC loss (observed 2026-11-28; fix held by plan 454 per that page). Per-row times, trace counts and kernel versions for the 2026-11-28 page are not measured there. The i.MX95 scenarios are not run from the script (`m1-imx95-report.md` covers the M1 runs). These runs are portability evidence and count toward no milestone. A pass/fail result file per scenario exists (`result.txt` convention in [`board-scenarios.md`](../board-scenarios.md), a proposal; the script prints one `ROW` line per row). It is not run in CI and not from the farm automatically.
- Proposed: partly met on three Linux DRM boards (dated above), not met on i.MX95 through the script, not in CI. Next step: fix A6 (buffer release after CRTC loss, plan 454), fill the 2026-11-28 page's missing per-row values from raw logs, run the script on the i.MX95 board, and decide whether a farm job calls it. Plan 461 covers the §10 board scenarios.

**X-03** (structured traces)
- Current: traces exist in the core and are tested on host; whether the DRM backend and harness emit all required events on hardware, in a parseable form, is not verified.
- Evidence: [`trace-format.md`](../trace-format.md) and the crate `crates/composition-trace` (format version 1, read from source, 2026-11-28; the document itself still says no producer emits the lines, which the later board pages contradict). `scripts/board-scenarios.sh` runs a trace check per row, and [`linux-board-scenarios-2026-11-28.md`](../linux-board-scenarios-2026-11-28.md) says trace emission was checked on the three boards (observed 2026-11-28) but records trace counts and confirmed event types as not measured for most rows. Tools: `scripts/check-trace-log.sh`, `scripts/trace-events.sh`. Host tests: `crates/composition-trace/tests/` and `crates/composition-fake/tests/trace.rs`.
- Proposed: partial. Format and parser exist and are read from source; emission by the Linux harness is exercised in the board scenario runs (observed 2026-11-28), but the per-event confirmation list (`validate`, `commit`, `latched`, `released`, dropped, resource assignment) is not in any committed page (not measured). Next step: fill the "event types confirmed" column from raw logs; update the status paragraph of `trace-format.md` (another plan's file). The Zephyr emission side belongs to M2 (plan 455).

**X-04** (performance metrics)
- Current: host-only; only `plan_time` measured; latch time, latency, dropped frames, CPU, memory, bandwidth and power not measured anywhere; M1 produces the first board figures.
- Evidence: [`m1-imx95-report.md`](../m1-imx95-report.md) (observed 2026-11-27, i.MX95) now records board figures: frame loss (`rotate` 3000 frames: dropped 0, missed vblanks 0), submit-to-latch latency (median 11 168 us, p99 14 490 us, no kernel vblank timestamp), harness CPU (34.4 % of one core for `rotate`) and memory (peak RSS, dumb-buffer size, CMA). Recorded there as not measured: drm-lease-manager CPU and memory, CMA during a run, latency against a kernel vblank timestamp, input-to-photon. [`host-metrics.md`](../host-metrics.md) is host only (2026-11-28). The board-metrics page of plan 475 is not on main; board figures for other boards and extra metrics are plans 475 and 479 (not measured until those land). Bandwidth and power: no instrument recorded (not measured).
- Proposed: split by metric. Assignment time: met on host only. Latch latency, dropped frames, CPU, memory: observed 2026-11-27 on i.MX95 (M1 report). Bandwidth, power, end-to-end latency, lease-manager overhead: not measured. Next step: plans 475 and 479; record "not available" for bandwidth and power if no instrument exists.

**X-05** (camera / image verification)
- Current: host checker for M1 plus test plan; not generic across boards or in a regression run.
- Evidence: [`camera-check-boards.md`](../camera-check-boards.md) (written 2026-11-28, read from source, claims no picture) states per-board EXPECT sources and log evidence; `scripts/camera-check.py` has a README and self-test. Pictures were judged in the board scenario runs ([`linux-board-scenarios.md`](../linux-board-scenarios.md), observed 2026-11-28, KVM pictures), with several rows not measured or without a valid picture ([`linux-board-scenarios-2026-11-28.md`](../linux-board-scenarios-2026-11-28.md)). Not in CI or any automatic regression run (read from source, [`ci.md`](../ci.md)).
- Proposed: partial. Generic per-board guidance exists as a document (read from source); use on three Linux boards happened in the scenario runs (observed 2026-11-28, partly). Not met: regression-run integration, AM62P (M3-01) and Zephyr (M2) use. Keep the picture-and-log rule.

**X-06** (property and fuzz coverage)
- Current: host-only on the fake backend and C ABI; planner-conflict tests queued as items `planner-tests` and `malformed-tests`; the row ends "Those items merged; no further action here".
- Evidence: `crates/composition-fake/tests/` holds `planner.rs`, `malformed.rs`, `malformed_frames.rs`, `event_order.rs`, `advise_fuzz.rs`, `soak.rs` and others; `crates/composition-trace/tests/parse_fuzz.rs`. Host only (read from source, 2026-11-29). New SoW §10 unit coverage is being added by plan 482's test items (`crates/composition-fake/tests/sow_section10.rs`, not yet on main).
- Proposed: no change to the status, host-only stays. Reword the queued-items clause to say the tests exist, naming the files above, so the row does not read as pending.

**X-07** (capability data for other boards)
- Current: BCM2711/2712, RK3588 and STM32MP257 data in `docs/observed/`; only STM32MP257 and BCM2711 record a two-plane run.
- Evidence: [`observed/`](../observed/) now also holds `bcm2711-cm4-glass-2026-11-28.md`, `bcm2711-cm4-two-outputs-2026-11-28.md`, `bcm2711-cm4-in-formats-2026-11-28.md`, `bcm2711-cm4-coexistence-2026-11-28.md`, `bcm2712-two-outputs-2026-11-28.md` and `bcm2712-load-2026-11-28.md`, all observed 2026-11-28. [`linux-board-scenarios.md`](../linux-board-scenarios.md) records harness two-plane runs (A1) on the Raspberry Pi 5 and NanoPC-T6 (observed 2026-11-27 and 2026-11-28).
- Proposed: update. Two-plane runs are recorded for BCM2711, BCM2712 and RK3588 as well as STM32MP257 (dates above); scope remains portability evidence outside M1-M3.

**X-08** (`twoplane --swap-z` prints EXPECT before the swap is known impossible)
- Current: open; seen on vc4.
- Evidence: the row names `crates/composition-drm/examples/twoplane.rs` and `observed/bcm2711-cm4.md`; `crates/composition-drm` is held by other plans (457, 461, 467, 474), and no document on main records a fix (not checked beyond the row and the file list).
- Proposed: no change; the fix is in a file held by other plans.

**X-09** (`MAX_PLANES` truncation)
- Current: already marked resolved (observed 2026-11-28, fix 92a74e0, re-probe on reTerminal CM4); two overlays beyond 16 still cut.
- Evidence: [`observed/bcm2711-cm4-x09-2026-11-28.md`](../observed/bcm2711-cm4-x09-2026-11-28.md).
- Proposed: no change; the row already carries its evidence and date. Optionally move the leftover "two overlays cut" into a separate row if the owner wants the resolved part closed.

#### WP5 rows

**WP5-01** (Weston lease premise)
- Current: premise false at upstream `main`; which Weston the board and AGL ship is unknown.
- Evidence: [`weston-imx-lease.md`](../weston-imx-lease.md) (read from source, 2026-11-28): no lease code in NXP `weston-imx` at the three revisions searched; whether the Toradex 7.8.0 image uses it is inferred; AGL carries lease patches for Weston as a lease client against 13.0.x, not as lease source. [`wp5-gap-analysis.md`](../wp5-gap-analysis.md) (Weston `c8d00e2`, read 2026-11-28). No `weston --version` was taken from a board (not measured).
- Proposed: partly answered from source. Remaining: confirm the Weston version on the Toradex image from the board (one read-only command).

**WP5-02** (partial Weston read)
- Current: partial read; already records `docs/weston-release-read.md` (tags 16.0.2 and 12.0.5, 2026-11-28).
- Evidence: no newer document. [`weston-imx-lease.md`](../weston-imx-lease.md) covers the NXP changes for lease code only (read from source, 2026-11-28).
- Proposed: add that the NXP `weston-imx` lease question is answered by that file; the remaining items (files the read skipped) stay.

**WP5-03** (advisory planner)
- Current: partly implemented, host only; owner decisions open; no hardware result.
- Evidence: [`wp5-03-decisions.md`](../wp5-03-decisions.md) exists on main (not read in detail for this draft); crates and tests named in the row. `crates/composition-core/src` is held by plan 474, so `advise.rs` was not re-read.
- Proposed: no change; link `wp5-03-decisions.md` in the row if it is not already linked.

**WP5-04** (libliftoff cross-check)
- Current: no cross-check; the observed i.MX95 topology is the natural input.
- Evidence: [`liftoff-crosscheck-report.md`](../liftoff-crosscheck-report.md) (host run, 2026-11-28; inputs include the probe dumps observed 2026-11-28) with harness `tools/liftoff-crosscheck/`. Sweeps cover i.MX95 synthetic, RK3588 and STM32MP257 probes and hand-written topologies, plus step (f) on the observed i.MX95 topology (450 frames per setting). Differences are triaged; one lead, L-1, is open. No hardware result, not in CI, no timing. Design: [`wp5-04-crosscheck-plan.md`](../wp5-04-crosscheck-plan.md).
- Proposed: done on host. State that the cross-check exists with the pointers above, that it compares planners over a model of the kernel's test commits, and that it proves nothing about boards. Remaining: lead L-1 and a compositor or board trial.

**WP5-05** (licensing and contribution set)
- Current: no `NOTICE`, contribution guidelines or sign-off policy; licences of drm-lease-manager and libdlmclient not recorded.
- Evidence: the row is stale. `NOTICE`, `CONTRIBUTING.md` and `LICENSE` exist on main (Apache-2.0). [`third-party-licences.md`](../third-party-licences.md) section 3.1 records drm-lease-manager and libdlmclient (Apache-2.0 headers on all 29 files at the pinned commit, read from source, 2026-11-28). [`wp5-licence-options.md`](../wp5-licence-options.md) (2026-11-28) says `CONTRIBUTING.md` has no sign-off or DCO text and sets out Apache-2.0 vs MIT without recommending one. The decision is the owner's.
- Proposed: partly done. Update the row to name the files above. Remaining: owner decisions on a sign-off policy and on Apache-2.0 vs MIT for any upstream offer; Weston's human-DCO and AI-contribution rules stay noted.

**WP5-06** (no measurement behind not reusing libliftoff)
- Current: desk argument; benchmarks plus the WP5-04 cross-check wanted.
- Evidence: the cross-check exists on host (see WP5-04; it compares acceptance, not time). Board figures for the engine exist from M1 ([`m1-imx95-report.md`](../m1-imx95-report.md), observed 2026-11-27) but none for libliftoff on a board (not measured). `liftoff-crosscheck-report.md` makes no performance claim.
- Proposed: update the row: the acceptance cross-check is done on host; the timing comparison on hardware is not measured. No advantage is claimed.

**WP5-07** (coexistence)
- Current: no evidence; the Verdin has one panel; M1 covers only the standalone leased output.
- Evidence: [`wp5-coexistence-survey.md`](../wp5-coexistence-survey.md) (observed 2026-11-28, three idle boards, read-only, not the trial). [`observed/bcm2711-cm4-coexistence-2026-11-28.md`](../observed/bcm2711-cm4-coexistence-2026-11-28.md) (observed 2026-11-28, reTerminal CM4): a compositor and drm-lease-manager on the same card side by side do not work (both need DRM master); two lease clients on two connectors at once work (HDMI `modeset` and DSI `two-planes`), with the second harness instance standing in for a compositor, so it is not Weston coexistence. [`m1-imx95-report.md`](../m1-imx95-report.md) condition 6 covers lease without a Weston fork on i.MX95. Weston leasing one output while owning another: no evidence.
- Proposed: partial. The standalone leased output is observed (i.MX95, 2026-11-27); the shape of the problem on vc4 is observed (2026-11-28); a real Weston-owned output beside a lease is not run. Keep open for a board with two outputs and a Weston that carries lease support, or record "blocked by hardware". Plan 470 covers WP5.

**WP5-08** (reproducible demo)
- Current: depends on the M1 report; cross-build recipes exist; demo-from-clean-checkout instructions do not.
- Evidence: [`wp5-demo.md`](../wp5-demo.md) (written 2026-11-28 at `df507ed`): host part verified from a fresh checkout; board part not run from the page, expected lines read from source of `m1-imx95/lease-run.md`. [`wp5-evidence.md`](../wp5-evidence.md) and [`wp5-evidence-plan.md`](../wp5-evidence-plan.md) list the evidence and its gating after M1.
- Proposed: update. The instructions exist; the board walk-through has not been run from that page (not measured). Next step: one run from a clean checkout on the board, then record the date.

**WP5-09** (`DriverProfile::Imx95Dpu`)
- Current: per-driver table, may have no upstream path; values from source until `profile-check`.
- Evidence: [`wp5-09-profile-options.md`](../wp5-09-profile-options.md) (owner decision brief, 2026-11-28) recommends keeping it in this project for now and recording the data so it could be offered later; it does not decide. Whether `profile-check` has run on the board is not established from the files read (not measured).
- Proposed: link the brief and mark the decision as pending with the recommendation noted. Next step: owner decision.
