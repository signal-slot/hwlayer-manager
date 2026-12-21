# SoW §11 risks and §13 dependencies: audit

Written 2026-11-28 (merged 2026-11-29). This page makes no new hardware claim: it was audited from the repository only, and every date and pin below comes from the documents it cites.

Tags used in evidence bullets, as in `docs/platform-capabilities.md`: **observed YYYY-MM-DD** (read from a real board, date given), **read from source** (driver, tool or document source, pinned, not run), **inferred** (a conclusion drawn from the source, not stated by it), **not measured** (no evidence exists), **host only** (ran on the host or is a desk design, nothing ran on hardware).

## Summary

| ID | Title | Materialised | Mitigation | Open item covering the gap |
|----|-------|--------------|------------|----------------------------|
| R-01 | Lease topology | partly materialised | partial | X-02, WP5-07, M3 rows; rest none |
| R-02 | DRM property differences across drivers | materialised | partial | X-01 (vkms only), profile-tighten; hardware CI none |
| R-03 | Shared scalers/bandwidth | partly materialised | partial | none (Q4 RK3588 session has no ID) |
| R-04 | i.MX95 upstream-vs-vendor DPU/DRM | partly materialised | partial | none (X-01 does not cover it) |
| R-05 | i.MX95 Zephyr composition mode | materialised | partial | M2-01..M2-12; gate-evaluation script none |
| R-06 | AM62P extraction regression | not known | partial | M3-01, M3-02, M3-03, M3-05; baseline record none |
| R-07 | Presentation vs buffer release | partly materialised | partial | #454, #460, #453; A2 counts none |
| R-08 | MCU cache/DMA/memory | partly materialised | partial | M3 session plan, M2 comparison plan; coherency clause none |
| R-09 | Safety layer vs certification | not materialised | partial | M3-03; limits doc and priority-layer policy none |
| R-10 | Scope creep into compositor/renderer | not materialised | partial | route-3 plan doc; dependency guard none |
| R-11 | Weston/libliftoff reimplementation | partly materialised | partial | WP5-03, WP5-04, WP5-06, WP5-08; L-1 triage and CI cross-check none |
| D-01 | i.MX95 hardware access for M1 | partly materialised | partial | M2-02 (M2 only); equivalence decision none |
| D-02 | Zephyr i.MX95 ownership and M2 gate | partly materialised | partial | M2-01, M2-02, M2-03, M2-08, M2-09, M2-10 |
| D-03 | AM62P secondary for M3 | not materialised | partial | M3-01..M3-05 |
| D-04 | Usable atomic DRM and lease path | not materialised | partial | X-02, WP5-07; revocation and other tests none |
| D-05 | Mixed-criticality UI code as reference | partly materialised | partial | M3-01, M3-05 |
| D-06 | External firmware, bootloader, SoC permissions | materialised | partial | M2-01, M2-08, M2-12; register none |
| D-07 | Extra MCU boards optional until M1/M2 | partly materialised | partial | M2-01..M2-04; M3-06 decision none |
| D-08 | Milestones, no commercial terms | not materialised | exists | none needed |

## R-01 Lease topology

> Risk: Lease lacks required CRTC/planes or drivers restrict leased objects
> Mitigation: Probe actual leased resources; report unsupported topology; use a different lease configuration/board

### Materialised

Status: partly materialised

- On the i.MX95 (Verdin module, kernel 6.6.157-7.8.0) the risk did not bite for the kernel lease: it accepted a lease of connector 41, CRTC 39, primary 31 and overlays 51..83, including overlays whose `possible_crtcs` also name the second CRTC. `two-planes`, `rotate` and `revoke` passed over it. See `docs/m1-imx95/lease-run.md` ("What the lease exposes") and `docs/m1-imx95-report.md` (condition 6). Tag: `observed 2026-11-27`.
- On the same board the AGL drm-lease-manager lease carried the primary and overlay 51 only because the TOML config listed planes 31 and 51 by id. The lessee saw exactly 31 and 51, and the planner refused a third layer (`NoPlane`, `IN_USE`) where the master run accepted six. That is the risk in a mild form: a lease smaller than the topology, caught by the planner. See `docs/m1-imx95/lease-run.md` and `docs/m1-imx95/lease-logs/dlmd-two-planes.log`. Tag: `observed 2026-11-27`.
- A default drm-lease-manager lease on i.MX95 would contain the primary only, because the overlays are shared between both CRTCs, so overlays must be listed by id. This comes from the source read; the default lease was not run. See `docs/platform-capabilities.md` ("AGL drm-lease-manager") and `docs/dlm-aarch64.md`. Tag: `read from source` (drm-lease-manager `68c48758c46d`, 2026-11-28).
- Kernel behaviour for a lessee, read from mainline 6.18 drm_lease.c, drm_plane.c, drm_mode_object.c and drm_atomic_uapi.c: a lessee lists only leased planes, `possible_crtcs` is masked and renumbered, out-of-lease ids give `ENOENT` or `EACCES`, and `IN_FORMATS` and properties are not lease-filtered. For the NanoPC-T6 lease this means 7 of 8 planes visible and plane 69 reaching no leased CRTC. See `docs/drm-lease-source.md` (sections 2 to 6). Tag: `read from source` (mainline 6.18, 2026-11-28); the T6 consequences in its section 6 are `inferred`.
- Whether a driver hides a plane from a lease's CRTC on a real board is not known: the RK3588 master run lists plane 69 with `possible_crtcs` 0b11, and its README says the earlier lessee view may hide it, "not tested here". The T6 lease's CRTC set is not recorded. See `crates/composition-drm/tests/data/rk3588/README.md`. Tag: `not measured` for the lessee view (the master view is `observed 2026-11-27`).
- A lease while Weston owns another output was not shown: the i.MX95 board has one panel and Weston was stopped during every run. See `docs/m1-imx95-report.md` (condition 6) and `docs/open-issues.md` (WP5-07). Tag: `not measured`.
- Weston at tags 12.0.5 and 16.0.2 and NXP `weston-imx` have no lease code, so Weston cannot supply a lease on these images. See `docs/weston-drm-lease-source-read.md` and `docs/weston-imx-lease.md`. Tag: `read from source` (Weston 12.0.5 first hand, 2026-11-28; 16.0.2 via another doc).
- No lease run is recorded on AM62P, Armadillo X2, Pi or STM32MP2; the AM62P lease rows in `docs/platform-capabilities.md` (TI AM62P section) are an empty template. Tag: `not measured`.

### Mitigation in the repository

Status: partial

- Probe actual leased resources: `composition-drm` takes over a lease fd and reports the capabilities of only the leased objects, and the harness writes a `lease_check` record with `not_leased` and `leased_not_seen` for the lessee's plane set. The probe example has no lease option, and no probe run under a lease is recorded. See `crates/composition-drm/src/lib.rs`, `tools/drm-harness/src/session.rs` and `crates/composition-drm/examples/probe.rs`. Tag: `observed 2026-11-27` for `lease_check` on i.MX95 (`docs/m1-imx95/lease-run.md`); the probe under a lease is `not measured`.
- Report unsupported topology: the planner returns `PlanError::NoPlane` with named reasons, seen on the board as the refusal of a third layer under a two-plane lease (`docs/m1-imx95/lease-run.md`). A revoked lease gives `DeviceLost` (once on the board, `docs/m1-imx95-report.md`; a vkms test in `crates/composition-drm/tests/lost_master.rs`). No message names "lease lacks a CRTC or connector" separately. See `crates/composition-core/src/planner.rs`. Tag: `observed 2026-11-27` for `NoPlane` under a lease; the vkms test is `host only`.
- Use a different lease configuration: drm-lease-manager is configured per connector by plane id, and the harness lessor takes `--planes`; both ran with different plane sets on i.MX95. See `docs/dlm-aarch64.md`, `docs/m1-imx95/lease-run.md` and `docs/m1-imx95/lease-logs/kl-p51-all.log`. Tag: `observed 2026-11-27`. A bad config falls back silently to default leases (`docs/platform-capabilities.md`), tag `read from source` (`68c48758c46d`, 2026-11-28).
- Use a different board: the lease route ran on the i.MX95, and a NanoPC-T6 kernel lease was observed on 2026-11-27 but recorded only as plane ids; other boards have master-run fixtures. See `docs/drm-lease-source.md` and `crates/composition-drm/tests/data/rk3588/topology-2026-11-28.md`. Tag: `observed 2026-11-27` for the T6 plane ids; a second-board lease comparison with full object sets is `not measured`.

### Closing the gap

- A probe run as a lessee that records the lease's CRTC, connector and plane set and the renumbered `possible_crtcs` (open points E7 and section 7 of `docs/drm-lease-source.md`): no open item covers this.
- A named, tested error for "lease lacks a CRTC, a connector or enough planes", distinct from `NoPlane`: no open item covers this.
- A lease while Weston owns another output, or a recorded "blocked by hardware": WP5-07 in `docs/open-issues.md`.
- Hardware tests of lease loss and the other scenarios in a repeatable script: X-02 in `docs/open-issues.md`.
- drm-lease-manager revocation with a client holding the lease, `-t`, `-k` and a read of `lease-manager.c` (limitation 2 in `docs/m1-imx95/lease-run.md`): no open item covers this.
- A lease run on a second board with the full object set: the M3 rows of `docs/open-issues.md` for AM62P; no open item covers the NanoPC-T6.

## R-02 DRM property differences across drivers

> Risk: Linux DRM property behavior differs across drivers
> Mitigation: TEST_ONLY, capability probing, backend quirks and hardware CI

### Materialised

Status: materialised

- Scaling support differs between drivers under the same engine build. On the STM32MP257F-DK the kernel `TEST_ONLY` accepted 2x upscaling and rejected 2x downscaling, while the capability set claims no scaling. On the BCM2711 (reTerminal CM4) the kernel accepted both scale-up and scale-down in `TEST_ONLY`. Sources: `docs/platform-capabilities.md` (STM32MP257 section), observed 2026-11-27; `docs/platform-capabilities.md` (BCM2711 section), observed 2026-11-28.
- RK3588 VOP2 scaling limits were measured per plane on the NanoPC-T6 with `TEST_ONLY | ALLOW_MODESET` requests only (no frame committed), e.g. 8.0 up / 8.0 down on the cluster and esmart planes. `docs/platform-capabilities.md` (RK3588 section), observed 2026-11-28 (TEST_ONLY). The same file marks rows that contradict `docs/platform-capabilities.md` (RK3588 section), so raw property values differed from what the first topology capture reported.
- KMS does not report scaling on vc4 (BCM2711, BCM2712): the probe prints "not claimed", which is the engine's assumption and not a read property; the kernel later accepted scaling. `docs/platform-capabilities.md` (BCM2711 section) and `docs/platform-capabilities.md` (BCM2712 section), observed 2026-11-28. Per-driver property sets (rotation values, `IN_FORMATS`, plane masks) are in `docs/platform-capabilities.md` (BCM2712 section), `docs/platform-capabilities.md` (RK3588 section) and `docs/platform-capabilities.md` (STM32MP257 section), observed on the dates those files state.
- Driver source differs from the running kernel: several vc4 refusal rules read at `rpi-6.18.y` commit `16ae2649dcfadf9d81445b1177a3191efa3cb82e` are marked "differs" against what the Raspberry Pi boards likely run (rows R1-R5). `docs/vc4-rk-kernel-compare.md`, read from source (history), inferred; no board was visited, 2026-11-28.
- i.MX8M Plus is desk research only (`docs/imx8mp-lcdif-source.md`, read from source) and the AM62P Linux side is a draft (`docs/platform-capabilities.md`, section TI AM62P, not measured). No Linux DRM property capture from either exists.
- The cross-SoC comparison is a draft: `docs/wp4-difference-matrix.md` (written 2026-11-28, per-cell tags) covers AM62P against i.MX95 only and says which constraints are not yet shown to be generic (inferred).

### Mitigation in the repository

Status: partial

- TEST_ONLY path: exists. `DrmBackend::check` in `crates/composition-drm/src/lib.rs` issues an atomic commit with `TEST_ONLY`, retries with `ALLOW_MODESET` to classify a frame that needs a modeset, and refuses it; the module doc names the atomic `TEST_ONLY` check as the final word. Tag: read from source (integration tip c04d073). On boards: every frame of every BCM2711 run passed validation and `TEST_ONLY`, and "No combination was refused by `TEST_ONLY` alone" (`docs/platform-capabilities.md` (BCM2711 section), observed 2026-11-28); the RK3588 scaling limits are `TEST_ONLY` results (`docs/platform-capabilities.md` (RK3588 section), observed 2026-11-28). A refusal-then-recovery through the backend's own check path was not recorded in those files (not measured).
- Capability probe: exists. The `probe` example prints the capabilities the backend derives and, with `--raw`, the unprocessed KMS view (`crates/composition-drm/examples/probe.rs`, read from source); `crates/composition-drm/examples/props.rs`, `crates/composition-drm/examples/scale_probe.rs` and `crates/composition-drm/examples/zpos_probe.rs` extend it. It ran on the NanoPC-T6, Pi 5, reTerminal CM4 and STM32MP257F-DK (`docs/platform-capabilities.md` (RK3588 section), `docs/platform-capabilities.md` (BCM2712 section), `docs/platform-capabilities.md` (BCM2711 section), `docs/platform-capabilities.md` (STM32MP257 section), observed 2026-11-27/28 as each file states). Limit: KMS exposes no scaling or alignment, so probing cannot detect them (`docs/platform-capabilities.md` (BCM2711 section), observed 2026-11-28).
- Backend quirks: exists for RK3588, vc4 (HVS5, HVS6) and STM32 LTDC only. `DriverProfile::apply` in `crates/composition-drm/src/profile.rs` adds the per-driver claims, with `crates/composition-drm/src/profile/rk3588.rs` and `crates/composition-drm/src/profile/vc4.rs`; tests pin them against recorded data (`crates/composition-drm/tests/profile_rk3588.rs`, `crates/composition-drm/tests/profile_vc4.rs`, `crates/composition-drm/tests/stm32_ltdc_profile.rs`, `crates/composition-drm/tests/claims_baseline_rk_hvs.rs`), host only. Evidence ledgers: `docs/rk-hvs-profile-deltas.md` and `docs/stm32mp257-profile-evidence.md` (claim tags as those files state, 2026-11-28). Some claims stay unmodelled, e.g. the 2048 scaled-source limit (`docs/platform-capabilities.md`, read from source). No profile exists for i.MX95, i.MX8M Plus or AM62P Linux (read from source: `crates/composition-drm/src/profile.rs`).
- Hardware CI: missing. CI builds and tests on the host and runs nothing on a board; the vkms tests are `#[ignore]` and outside CI (`docs/ci.md`, read from source; `docs/open-issues.md` X-01). Board captures were manual sessions (observed on the dates above); nothing re-runs them automatically. Everything CI does is host only.

### Closing the gap

- Hardware CI: X-01 in `docs/open-issues.md` covers only a vkms job (VM or privileged runner). No open item covers this for a job that runs the probe or `TEST_ONLY` checks on real boards, so it becomes a follow-up.
- Record a kernel `TEST_ONLY` refusal through the backend's check path on a driver that refuses something (the STM32 2x downscale is a candidate): no open item covers this; a read-only `tools/drm-harness` observation on an idle board would supply it.
- Profiles for i.MX95, i.MX8M Plus and AM62P Linux drivers: no open item covers this.
- Reconcile the vc4 source rows with the running kernels and tighten the profile claims: `docs/vc4-rk-kernel-compare.md` lists the open rows and `docs/rk-hvs-profile-deltas.md` proposes the changes (item `profile-tighten`).
- The §11 row for `docs/sow-traceability.md`: plan 476.

## R-03 Shared scalers/bandwidth cause unexpected assignment failures

> Risk: Shared scalers/bandwidth cause unexpected assignment failures
> Mitigation: Model resource conflicts; preserve evidence from failed atomic tests

### Materialised

Status: partly materialised

- A shared resource that KMS properties do not show exists on i.MX95: 6 fetch units (4 of them FetchYUV), one HScaler and one VScaler, upscale only, shared across both CRTCs; `docs/imx95-dpu-source-6.6.md` (read from source, 6.6.157-7.8.0, 64f85d65c112, 2026-11-28) and `docs/m1-imx95-report.md` (read from source; the vertical scaler is inferred from SoC revision 2.0).
- On the i.MX95 board no assignment failure came from these resources: `combos` accepted 16 of 20 sets, 4 were refused by the planner for named reasons, and `test_only_refused=0` (`docs/m1-imx95/logs/combos.log`, observed 2026-11-27). Up to six planes passed TEST_ONLY. A fifth YUV layer, the case the 4-unit pool predicts to fail, was not run on the board (`docs/m1-imx95-report.md`, not measured).
- RK3588: TEST_ONLY refused every set of five or more planes at 1920x1080 with `EINVAL` while every set of up to four passed (`docs/rk3588-vop2-session-2026-11-28.md`, observed 2026-11-28, TEST_ONLY). This is an unexpected assignment failure of the kind the risk names, but the cause (shared resource, bandwidth or a driver limit) is not identified (not measured). The source reading finds that each window has its own scaler and no shared scaler group (`docs/rk3588-vc4-profiles.md`, read from source; "no group needed" inferred; `docs/rk3588-vop2-scale-source.md`, read from source, mainline 6.18).
- vc4 HVS (Raspberry Pi 5, CM4): gen 5 and gen 6 never reject a commit for load, so TEST_ONLY cannot reveal a bandwidth or HVS-cycle overload (`docs/vc4-hvs-load-source.md`, read from source, rpi-6.18.y; the conclusion is inferred). The LBM and UPM pools can run out, with `-ENOSPC` expected (`docs/vc4-hvs-lbm-upm-source.md`, read from source, 2026-11-28; errno inferred). No board run has hit pool exhaustion (`docs/vc4-hvs-lbm-upm-source.md`, not measured).
- Bandwidth as a cause of a failure on any board: no document records one (`docs/vc4-hvs-load-source.md`, not measured).

### Mitigation in the repository

Status: partial

- Model resource conflicts: `ResourceGroup` and `LayerTraits` describe a pool of units shared by a set of planes, and the planner counts users per group and rejects an assignment over capacity (`crates/composition-core/src/caps.rs`, `crates/composition-core/src/planner.rs`; host only). The test `shared_scaler_limits_scaled_layers` covers a shared scaler of capacity 1 (`crates/composition-core/src/planner.rs`, host only).
- The i.MX95 profile fills the groups from the source reading (6 units for all layers, 4 for scaled or YUV layers, one each for horizontal and vertical scaling), with the test `a_fifth_yuv_layer_has_no_fetch_unit` (`crates/composition-drm/src/profile.rs`, read from source for the numbers, host only for the test; no board check of the pool sizes).
- The model is per output frame: a resource used by other outputs can be exhausted without the planner knowing, and the backend check has the last word (`crates/composition-core/src/caps.rs`, read from source). Bandwidth and HVS load are not modelled; the vc4 load formula is only described (`docs/vc4-hvs-load-source.md`, inferred).
- Preserve evidence from failed atomic tests: the harness counts refusals as `test_only_refused` in its combos result and `scripts/harness-summary.py` carries the count into its summary (`scripts/harness-summary.py`, host only). The per-set outcome with plane ids, scale, source, destination and `result=EINVAL` is pasted into session docs: the RK3588 `COMBO k=5 ... result=EINVAL` lines (`docs/rk3588-vop2-session-2026-11-28.md`, observed 2026-11-28, TEST_ONLY) and an STM32MP257 table of TEST_ONLY `EINVAL` with layers and host time (`docs/stm32mp257-ltdc-session-2026-11-28.md`, observed 2026-11-27 and 2026-11-28).
- A failed hardware TEST_ONLY is therefore preserved with its errno and a summary of the request (plane set, scale, geometry) in prose and pasted tool output. It is not preserved as a machine-readable record of the full atomic request (property values, formats, modifiers) that could be replayed; `tools/drm-harness/README.md` lists no such record kind (`tools/drm-harness/README.md`, read from source).

### Closing the gap

- Preserve each failed TEST_ONLY on hardware as a structured record with errno and the full request, and replay it in a host test: no open item covers this.
- Find the cause of the RK3588 five-plane `EINVAL` and, if it is a shared resource, add a group to the profile: the Q4 session named in `docs/rk3588-vop2-session-2026-11-28.md`; no open-issues ID was checked.
- Run a fifth-YUV-layer and a scaled-layer TEST_ONLY on the i.MX95 to check the pool sizes: no open item covers this.
- Measure the vc4 bandwidth threshold and the errno on pool exhaustion on a Raspberry Pi board (the "threshold that only a board run can supply" in `docs/vc4-hvs-load-source.md`): no open item covers this.
- Model cross-output resource use and bandwidth in the planner: no open item covers this.

## R-04 i.MX95 upstream-vs-vendor DPU/DRM

> Risk: i.MX95 DPU/DRM upstream-vs-vendor differences obstruct plane/lease behavior
> Mitigation: Pin BSP/kernel revision; inspect actual topology and patch status; reproduce limitations before choosing workarounds

### Materialised

Status: partly materialised

- The difference exists: the i.MX95 DPU is not in mainline, and the upstream `dc` series was unmerged and its planes are XRGB8888, primary only, so M1 had to use the vendor kernel. `docs/platform-capabilities.md`, "Consequences for this project" (mainline checked at v7.4-rc3; the primary-only point is stated there as inferred). read from source
- It did not obstruct plane or lease behaviour on the vendor kernel: two layers on two distinct planes, 3000 frames with 0 dropped, kernel lease and AGL drm-lease-manager both passed, and the report states no BSP limitation blocked the route. `docs/m1-imx95-report.md`, conditions 3, 5 and 6 (kernel `6.6.157-7.8.0`). observed 2026-11-27
- Driver limits that KMS does not show (shared fetch-unit pool, one HScaler and one VScaler, upscale only, 2048 scaled source, FetchLayer takes unscaled RGB only) restrict plane assignment on this vendor driver. They were read from the 6.6.157-7.8.0 source, were never triggered on the board, and are not measured. `docs/imx95-dpu-source-6.6.md` (commit `64f85d65c112`). read from source
- The vertical scaler being present rests on SoC revision 2.0 rather than 1.x, where vertical scaling is refused. `docs/platform-capabilities.md` (i.MX95 profile paragraph); board revision in `docs/m1-imx95-report.md`. inferred
- Only one board and one BSP were used (Verdin iMX95 on a Mallow carrier, not an EVK, not Torizon). Behaviour of an upstream-based BSP or another revision was never run. `docs/m1-imx95-report.md`. not measured

### Mitigation in the repository

Status: partial

- Pin the BSP/kernel revision: the running BSP (Reference Multimedia Image 7.8.0), kernel `6.6.157-7.8.0` and driver `imx95-dpu` 1.0.0 are recorded with a date, and the driver source is read at pinned kernel commit `64f85d65c112`. That the board's BSP is that recipe state is inferred from the version string; no release tag was seen. `docs/m1-imx95-report.md`, `docs/imx95-dpu-source-6.6.md`. observed 2026-11-27
- Pin gaps: the `meta-toradex-nxp` SRCREV is pinned in `docs/imx95-dpu-source-6.6.md`, but `docs/imx95-verdin-bsp-src.md` pins only a branch head (`8ad2b7ff6b56`, inferred to be near, not equal to, the running kernel) and says the recipe was unread. Two imx-sm pins are in use across the notes and neither is proven to be the board's. The panel overlay and the Verdin SM configuration are unread. `docs/imx95-verdin-bsp-src.md`. read from source
- Inspect the actual topology: `probe --raw` captured 2 CRTCs, 1 connector, 7 planes, zpos 0..5, linear only, no rotation, no cursor plane. `docs/imx95-probe-2026-11-28.txt`, `docs/platform-capabilities.md`. observed 2026-11-28
- Inspect patch status (vendor against mainline): the vendor driver is read, and the mainline absence and the unmerged upstream series are recorded. No document diffs the vendor driver against the upstream series or lists the Toradex patches on top of NXP's, and not all upstream patches were read. `docs/platform-capabilities.md`, `docs/imx95-dpu-source-6.6.md`. read from source
- Reproduce limitations before choosing workarounds: no limitation was reproduced on the board. `combos` had 0 refusals by kernel `TEST_ONLY`, the forced-past-planner run (test plan §6.1, `--skip-planner`) was not done, and the 2048 scaled-source, even-coordinate and BT.709 full-range limits are untested. The `Imx95Dpu` profile workaround rests on source reading only. `docs/m1-imx95-report.md` (condition 4), `docs/m1-imx95-test-plan.md`. not measured

### Closing the gap

- Reproduce the source-only limits on the board with kernel `TEST_ONLY` refusals (forced past the planner) and keep the evidence. X-01 in `docs/open-issues.md` covers host-only CI and hardware CI, not this reproduction, so no open item covers this.
- Resolve the BSP pin: read the `meta-toradex-nxp` recipe state for the running image and reconcile the two imx-sm pins. No open item covers this.
- Write the vendor-versus-upstream patch-status comparison (vendor driver against the upstream `dc` series, with the Toradex delta). No open item covers this.

## R-05 i.MX95 Zephyr composition mode

> Risk: i.MX95 Zephyr board support does not cover required composition mode
> Mitigation: Verify ownership/driver availability in WP0; gate M2 on real scanout, then actual overlays; report blockers

### Materialised

Status: materialised

- Display ownership under NXP's `mx95evk` System Manager config: Linux (LM2) owns the DPU, LVDS, display clocks and power domain, and the M7 logical machine has none. No NXP config reviewed gives the display to an M7 LM that runs beside Linux. Read from source in `docs/imx95-zephyr-feasibility.md`, pinned to `imx-sm` tag `rel_imx_sm_2025q3` (commit `af1e37026c6b`), dated 2026-11-28. `read from source`
- The Verdin's own System Manager config (`verdin-imx95`, fork `imx-sm-toradex`) is still unread, so the ownership verdict for the real board stays open. `docs/imx95-verdin-sm-config.md` names the recipe pin, and `docs/imx95-zephyr-feasibility.md` lists B1 as unresolved. `not measured`
- Linux holds the display on the Verdin today: DPU and LDB `okay`, display power domain on, Weston active. Snapshot `docs/imx95-zephyr/observed-2026-11-27.txt`, summarised in `docs/imx95-zephyr-feasibility.md`. `observed 2026-11-27`
- The stock Zephyr `socionext,dpu` driver is a single-framebuffer pipeline with a blocking commit and no plane, scaling or alpha support. Zephyr has no LDB/LVDS driver, and its only DPU route is DSI, while the board's panel is LVDS. No Zephyr board for the Verdin exists upstream. Read from Zephyr `main` at `e53873cbd0ef` (2026-11-28) in `docs/imx95-zephyr-feasibility.md` (B5 to B7) and `docs/imx95-m7-dpu-driver.md`. `read from source`
- Nothing has run on the M7. The remoteproc is `offline`. The M7 run was skipped on 2026-11-28 because gate check (c) is not met: no evidence that the SM lets Linux start `CPU_M7P`. `docs/imx95-zephyr-feasibility.md` §8 and `docs/m2-status.md` record no M7 run, no scanout, no VSYNC and no latch. `observed 2026-11-27`
- The M7 firmware apps for the probe, scanout and engine are built on the host only and have never run on a board: `tests/board/imx95_m7/`, `tests/board/imx95_m7_scanout/`, `tests/board/imx95_m7_engine/` and `tests/board/imx95_m7_scmi_probe/` (its README says it has not run on any board). `host only`
- Reading: the risk has materialised as a blocker on ownership and drivers. M2 is open and unmeasured, and whether the M7 can reach the DPU on the Verdin at all is not known. `docs/m2-status.md` `inferred`

### Mitigation in the repository

Status: partial

- Verify ownership and driver availability in WP0: done as a source study plus a Linux-side snapshot, not as an ownership proof on the Verdin. The studies are `docs/imx95-zephyr-feasibility.md` and `docs/imx95-sm-display-lm.md`. `docs/m2-status.md` says "the snapshots are not an ownership proof, so the verdict stays open". The Linux side is observed 2026-11-27 and the NXP config is read from source. The Toradex config and the TRDC/DID rules are unread (`docs/open-issues.md` M2-01, M2-09). `read from source`
- Gate M2 on real scanout, then actual overlays: the gate is written down and applied, and it is not met. `docs/imx95-zephyr-feasibility.md` §8 gives checks (a) and (b) met and (c) not met, and the M7 run was skipped twice on 2026-11-28. No scanout has run on the M7. The overlay is a design only (`docs/imx95-m7-overlay-design.md`). The scanout app is a host build (`tests/board/imx95_m7_scanout/`), and the board procedure is `docs/imx95-m7-runbook.md`. `scripts/check-feasibility-doc.sh` checks only the form of the feasibility doc, not the gate itself. `host only`
- Report blockers: the blocker report exists as `docs/imx95-zephyr-feasibility.md` §6 (B1 to B8) and as the M2-01..M2-12 rows of `docs/open-issues.md`. A reduced-scope bring-up fallback is designed in `docs/imx95-m7-reduced-scope.md`, written 2026-11-28 and marked "Everything below is not measured". This follows SoW §5.1 and WP3: record the blocker and keep Linux i.MX95, with no parity claim. `read from source`

### Closing the gap

- Evidence for gate check (c), the Toradex SM config (`verdin-imx95.cfg` of `imx-sm-toradex` at the recipe SRCREV): `docs/open-issues.md` M2-01 and M2-08 cover it, with `docs/imx95-verdin-sm-config.md` §7 as the how-to.
- A decision on the M2 board (a reflashable Verdin or a 19x19 EVK), without which the deliverable stays the blocker report plus the reduced scope: M2-02 in `docs/open-issues.md`.
- Real scanout, VSYNC/latch reporting and the overlay: M2-03, M2-04 and M2-05, blocked behind M2-01, M2-02 and M2-08. The overlay design (`docs/imx95-m7-overlay-design.md`) comes after scanout and latch.
- TRDC/DID rules and interrupt routing: M2-09. LDB driver for the Verdin panel: M2-10. M7 console: M2-11. Boot address and `firmware_class` path: M2-12 (all in `docs/open-issues.md`).
- The same-scene Linux versus Zephyr comparison: M2-07 in `docs/open-issues.md`. The §11/§13 rows for `docs/sow-traceability.md`: plan 476.
- A script that evaluates the gate from recorded evidence, not only the form of the doc: no open item covers this.

## R-06 Existing AM62P behavior regresses during extraction

> Risk: Existing AM62P behavior regresses during extraction
> Mitigation: Adapter-first strategy; retain baseline demos and regression tests

### Materialised

Status: not known

- No AM62P board observation exists in the repository, so a regression of the existing demo's behaviour can be neither shown nor excluded on hardware. `docs/m3-am62p-risks.md` (written 2026-11-28, "No AM62P board observation exists in this repository yet") says its likelihoods are judgements. Tag: `not measured`.
- The board run that would compare extracted and baseline behaviour is issue #12 (M3-01). `3ec4792b:docs/m3-roadmap.md` (2026-11-28) states that no document records an AM62P board observation and that the session report (planned in `docs/m3-am62p-test-plan.md`) does not exist yet. Tag: `not measured`.
- The extracted backend has not run on an AM62P: the board-test image builds from this repository (2026-11-28) but "Nothing has run on a board"; the scene sequence runs on the host behind a fake panel (`docs/board-test-am62p-r5f.md`). Tag: `host only`.
- Host tests give no sign of a regression of the extracted logic: `backends/twoplane/tests/twoplane.rs`, `backends/twoplane/tests/latch_props.rs` and `backends/twoplane/tests/m3_03_host.rs` pin commit/latch accounting and release on a fake driver. They are host references and say nothing about the demo's hardware behaviour (`docs/twoplane-backend.md`). Tag: `host only`.
- What the host cannot show is the likeliest place for a regression: real concurrency, whether `latched_count` follows the GO bit, caches and memory ordering between the R5F, the DSS and the producer (`docs/twoplane-backend.md`, "What the host test cannot show"). Tag: `not measured`.
- The GO bit is shared when Linux and a remote core both program one video port, so one core's commit can latch the other's half-written registers. This is a source finding about the hardware, not a regression seen (`docs/am62p-dss-sharing-source.md`, with the pins that doc gives). Tag: `read from source`.
- Whether the extracted copy differs from the demo's own copy is not compared anywhere in the repository: the demo's driver and backend are outside it, and `docs/m3-am62p-risks.md` records that the demo's own documents were not read. The private showcase repository was not read for this audit. Tag: `not measured`.

### Mitigation in the repository

Status: partial

- Adapter-first strategy: the engine reaches the display through a backend adapter, `backends/twoplane/ce_twoplane.c`, with a port table and a driver table (`struct ce_twoplane_hw`) in place of Zephyr calls, and `tests/board/am62p_r5f/src/hw_am62p.c` binds it to the demo's DSS driver without moving or replacing the demo's code (`docs/twoplane-backend.md`: "the demo still builds its own copy of the backend"). Tag: `read from source` (the files at the audit's base commit; not run on a board).
- Adapter builds for the MCU targets: CI compiles the backend for Cortex-M7 and Cortex-R5 and links it into freestanding images (`scripts/check-arm-link.sh`, `.github/workflows/ci.yml`); `scripts/check-armv7r-build.sh` and `scripts/check-ffi-r5f-link.sh` guard the engine's R5F link. Link only, nothing is run. Tag: `host only`.
- Retain baseline demos: the demo is not in this repository, and nothing in the repository pins, snapshots or builds it as a baseline. The R5F board test `tests/board/am62p_r5f/` is a separate image that "uses no Slint and none of the demo's application code" (`docs/board-test-am62p-r5f.md`), so it is not the baseline demo. Tag: `not measured` (no baseline record, build or run exists here).
- Regression tests: host regression tests exist (`backends/twoplane/tests/twoplane.rs`, `backends/twoplane/tests/latch_props.rs`, `backends/twoplane/tests/m3_03_host.rs`, `backends/twoplane/tests/adversarial.rs`, `backends/twoplane/tests/release_props.rs`, `backends/twoplane/tests/reinit.rs`), as do the scene and matrix checks `scripts/am62p-scenes.py` and `scripts/check-am62p-matrix.sh`. Tag: `host only`.
- Regression report and board comparison: the plan and templates exist (`docs/m3-am62p-test-plan.md`, `docs/m3-am62p-report-template.md`, `docs/m3-am62p-risks.md`, `scripts/check-m3-report.sh`), but the report itself does not exist (`3ec4792b:docs/m3-roadmap.md`). Tag: `not measured`.

### Closing the gap

- Board run of the two-plane backend on the AM62P and the regression report: covered by issue #12 and `docs/open-issues.md` M3-01 (this audit does not touch the AM62P board work).
- Firmware, build and run script in this repository, so the extracted code is built the way the demo builds it: covered by `docs/open-issues.md` M3-02, with the link in a real firmware build under M3-05 (`3ec4792b:docs/m3-roadmap.md`).
- Safety flip and producer failure under real concurrency: covered by `docs/open-issues.md` M3-03 (`docs/m3-03-board-test-design.md`).
- Retaining the baseline demo (a pinned revision, or a recorded build and output of the demo, that the extracted backend is compared against, kept without copying the private showcase repository): no open item covers this.
- Recording that §11 is traced in `docs/sow-traceability.md`: plan 476.

## R-07 Presentation events are mistaken for buffer release

> Risk: Presentation events are mistaken for buffer release
> Mitigation: Explicit separate lifecycle events and state machine

### Materialised

Status: partly materialised

- The state-machine risk (a latch or accepted submission treated as release) shows up in no run on record: the model-based and event-order tests find no violation. These tests are host only and are not hardware evidence. `crates/composition-core/tests/presentation_model.rs`, `crates/composition-fake/tests/event_order.rs`. host only
- On the Raspberry Pi 5 (`vc4`) the A2 steady-state row passed with presented 1800, dropped 0, order_violations 0 and released 3598 (= 2*(1800-1)), so the release count ran separately from the presented count, in order. `docs/linux-board-scenarios.md`. observed 2026-11-28
- On the STM32MP257F-DK the two-plane runs report latched 600 and released 1198, and after the run "released 1200 of 1200 buffer uses, 0 still on screen". `docs/platform-capabilities.md` (STM32MP257 section). observed 2026-11-28
- A6 (display recovery) FAILed on the NanoPC-T6 and the Raspberry Pi 5 because `composition-drm` never releases the two buffers that were on screen after the CRTC was lost. This is a different defect from the SoW risk: the lifecycle events exist, and `Released` is never emitted on the loss path. That is a missing release, not a presentation event taken for a release. The reTerminal verdict is not in the report (a FAIL is only predicted, inferred). So the release path failed on hardware, and the confusion of events did not, hence "partly materialised". `3ec4792b:docs/linux-board-scenarios-2026-11-28.md`. observed 2026-11-28
- The fake-backend lease-loss tests show the engine can drop pending buffers and release them, so the gap is in the DRM backend or engine glue for a lost CRTC, not in the state machine. This is a host run and says nothing about hardware. `crates/composition-fake/tests/lifecycle.rs`. host only
- Release is tied to the latch of the replacing submission and the backend reports one flip event per commit, so a buffer is never released early with respect to scanout but may be released later than the earliest safe moment. `docs/sync-fences.md`. read from source
- Core, vc4 and VOP2 page-flip events are sent at or after the hardware took the new configuration, never before, as read at the commit the document names; "at or after the latch" and the one-frame lag on vc4 are inferred. `docs/drm-pending-commit-source.md`. read from source
- Weston 16.0.2 and 12.0.5 were read for plane assignment only (desk read, 2026-11-28); the document says nothing about release behaviour or this row on hardware. `docs/weston-release-read.md`. read from source
- The i.MX95 in-fence path, where a signal gates the flip and `Released` must come after `Presented`, has no board result yet; only a test design exists. `docs/fences/imx95-board-check-design.md`. not measured
- A2 release counts on the NanoPC-T6 and the reTerminal are not in the cited reports. `3ec4792b:docs/linux-board-scenarios-2026-11-28.md`. not measured

### Mitigation in the repository

Status: partial

- Explicit separate lifecycle events: `DisplayEvent::Presented`, `DisplayEvent::Released` and `DisplayEvent::Dropped` are distinct, and the module states that an accepted submission proves neither presentation nor release. `crates/composition-core/src/presentation.rs`. read from source
- State machine: the buffer states Writable, Ready, Submitted and Scanning, with a pending-signal sub-state, are implemented and checked against a reference model with random sequences, a full-queue test and a reset test. `crates/composition-core/tests/presentation_model.rs`. host only
- Event order: seeded random sequences check the engine invariants, and the lifecycle tests check that every rotated buffer is released exactly once and that lease loss reports `Presented` first. `crates/composition-fake/tests/event_order.rs`, `crates/composition-fake/tests/lifecycle.rs`. host only
- The design records the separation of submitted, latched and released and the limit that release is tied to the replacing latch. `docs/sync-fences.md`. read from source
- The mitigation is incomplete on hardware for loss: the A6 recovery row fails on release after the CRTC is lost. `3ec4792b:docs/linux-board-scenarios-2026-11-28.md`. observed 2026-11-28

### Closing the gap

- Release the buffers that were on screen when the CRTC was lost, or redo the modeset, so that A6 passes: the report assigns this to plans #454 and #460 (held files in `crates/composition-drm`); covered there. `3ec4792b:docs/linux-board-scenarios-2026-11-28.md`. inferred
- Run the in-fence check on the Verdin iMX95 so that submit, latch and release are shown separately there: the design is written and waits for the M1 plan (#453). `docs/fences/imx95-board-check-design.md`. read from source
- Fill in the A2 release counts for the NanoPC-T6 and the reTerminal from the raw logs: the report lists this under "What is left". No open item covers this.

## R-08 Cache/DMA/physical memory handling differs on MCUs

> Risk: Cache/DMA/physical memory handling differs on MCUs
> Mitigation: Backend-specific buffer import and explicit memory coherency contracts

### Materialised

Status: partly materialised

- On the i.MX95 M7 the difference shows in the source Zephyr ships: the stock DPU driver hands the DPU a raw CPU pointer and does no cache maintenance, while the M7 SRAM region is write-back cacheable, so the DPU could fetch stale DDR. Nobody has run it to see (`docs/imx95-m7-fb-memory.md`, written 2026-11-28; Zephyr v4.5.0 commit 41d10b59). Tag: read from source.
- Memory placement is a second difference: the 42 MiB DDR window becomes a 64 MiB cacheable MPU region, and no OCRAM node or DPU reach to the TCM was found (`docs/imx95-m7-fb-memory.md`, 2026-11-28; `docs/imx95-m7-memory-map.md`, Linux, Toradex kernel and Zephyr sources pinned there, read 2026-11-28). Tag: read from source.
- The three other MCU candidates differ in alignment and cache duty: 64-byte alignment and cache clean before scan-out on one, no Zephyr cache clean on another, 32-byte alignment and cache flush on the third. The model has no field for alignment, stride or memory region (`docs/mcu-candidates-contract-map.md`, 2026-11-28, desk study from earlier source docs). Tag: read from source.
- Whether stale data actually reached a panel on any MCU, and what a flush or a non-cacheable region costs, has not been seen. The cost is "not measured" in `docs/imx95-m7-fb-memory.md`, and the AM62P R5F cache scene (12a/12b) has run only on the host behind a fake panel (`tests/board/am62p_r5f_m3_03/README.md`, status 2026-11-28; `docs/board-test-am62p-r5f.md`). Tag: not measured.
- The host fake panel cannot show caches, memory ordering or DMA visibility (`docs/twoplane-backend.md`, "What the host test cannot show"). No hardware claim follows from the host runs. Tag: host only.

### Mitigation in the repository

Status: partial

- Backend-specific buffer import: exists as a design rule. Import is outside the `Backend` trait and each backend offers its own function keyed by `BufferId` (`crates/composition-core/src/backend.rs`, module comment). `ce_twoplane` takes a `lookup(id)` port that returns address, size, stride and format (`backends/twoplane/ce_twoplane.h`, `docs/twoplane-backend.md`). The engine's C header only has `CE_ERR_BACKEND_UNKNOWN_BUFFER` and the registered-buffer table (`crates/composition-ffi/include/composition_engine.h`). Tag: read from source.
- Import code that checks address rules: the i.MX95 alignment and stride rules exist as `check_app_buffer` in `backends/twoplane/src/imx95.rs` (host-tested data). No `ce_twoplane_hw` binding uses it, and `twoplane_check` in `backends/twoplane/ce_twoplane.c` tests only the record, a nonzero address and the format, so a refusal arrives at commit (`docs/imx95-m7-backend-contract.md`, read from source 2026-11-28). Tag: read from source.
- Explicit memory coherency contract, written down: a design note states the rule for the M7 (clean the range before submit, no CPU writes until `Released`, release only after the shadow-load event, DDR in a `no-map` carve-out, a nocache region or a flush as two build options). It is marked inferred in part, and the Arm and NXP manuals were not read (`docs/imx95-m7-fb-memory.md`, 2026-11-28). The backend contract row "MCU memory protection, cache" is "not read" (`docs/imx95-m7-backend-contract.md`). Tag: inferred.
- Explicit memory coherency contract, in the C or Rust interface: missing. Neither `backends/twoplane/ce_twoplane.h`, `crates/composition-ffi/include/composition_engine.h` nor `crates/composition-core/src/backend.rs` has a flush hook, a cache-attribute field or a coherency clause. The backend contract names the cache rule as a still-to-do ("Cache maintenance rule documented", step 3 in `docs/imx95-m7-backend-contract.md`). Tag: read from source.
- A producer-side flush exists only in board test code for the AM62P R5F: `env->flush` is called before the buffer is presented, and scene 12 is meant to test it (`tests/board/am62p_r5f/src/scenes.c`, `tests/board/am62p_r5f_m3_03/src/main.c`). It has not run on a board. Tag: not measured.

### Closing the gap

- Put a coherency clause (who cleans, when, which address the DPU sees, alignment) into the backend contract and carry it in the headers or as a `ce_twoplane_hw` hook: no open item covers this.
- Move the alignment check from commit into `twoplane_check`, so `check` sees buffer rules: no open item covers this.
- Run scene 12 and record the MPU attributes on the AM62P R5F, which the M3 session plan owns: `docs/m3-am62p-test-plan.md`.
- Measure flush against nocache on the i.MX95 M7: `docs/m2-comparison-plan.md`.
- The three other MCU candidates need their manuals read before any backend: `docs/mcu-candidates-contract-map.md` (open question 5); no open item covers a backend for them.

## R-09 Safety layer vs certification

> Risk: Safety-layer priority is confused with functional-safety certification
> Mitigation: Document limits and platform-enforced isolation separately

### Materialised

Status: not materialised

- Grep, so the check can be repeated (run from the repository root, case-insensitive, over `docs/`, `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, the `src` directory of every crate under crates/, `crates/composition-ffi/include`, `backends/twoplane`, files `*.md`, `*.rs`, `*.h` only): `grep -rnEi 'safety|certif|ISO 26262|IEC 61508|ASIL|\bSIL\b|priority layer|mixed-criticality|isolation|freedom.from.interference'`, then `grep -rniE 'not (a )?(certif|safety)|no safety|not a safety'`. The first pass gave about 150 lines; all were read. Result: no line implies certification, an ASIL/SIL, ISO 26262 or IEC 61508 conformance, or freedom from interference for the engine or its priority layer. The "certif" hits are the Developer Certificate of Origin (`docs/agl-contribution-policy-read.md:34`, `docs/upstream-contribution-policy-read.md:27`, `CONTRIBUTING.md:49`) and a client TLS certificate (`docs/zephyr-workspace.md:51`). `ASIL`, `SIL`, `ISO 26262` and `IEC 61508` match nowhere outside `SoW.md`. `host only` (text search, not a measurement).
- "Safety" in `SECURITY.md:57` and `SECURITY.md:91` is the Rust `# Safety` contract of `unsafe` FFI functions, not functional safety; the crates' `#![forbid(unsafe_code)]` is the same Rust sense. Not the safety the SoW means. `read from source` (`SECURITY.md`, this commit).
- "Safety plane" and "safety layer" name a layer role of the AM62P two-plane design (application plane below, ARGB8888 safety plane above), for example `backends/twoplane/ce_twoplane.h:9`, `docs/architecture.md:115`, `docs/twoplane-backend.md:29`. They describe a driver contract and a buffer naming, not a safety property. `read from source` (the cited files, this commit).
- "The safety plane is never switched off" and "a frame without a safety layer is refused" (`docs/m3-03-board-test-design.md:16`, `docs/mcu-candidates-contract-map.md:154`) describe a backend policy; the second file calls it "a policy of the contract". Neither carries a certification or integrity claim. `read from source` (the cited files, this commit).
- The nearest wording to a guarantee is `docs/m3-03-r5f-fault-source.md:177`: "the safety layer's purpose is that the safety plane stays visible". It is tagged inferred in place, and the file's status line (written 2026-11-28) says it claims nothing about hardware. `inferred` (as the cited file tags it).
- Where the AM62P crash-survival configuration is described, the caveat is attached: `docs/platform-capabilities.md` (TI AM62P section) says it holds "in shared mode only" and that without it a Linux crash proves nothing. `read from source` (TI demo page as read in `docs/am62p-dss-sharing-source.md:198`, written 2026-11-28; the caveat is inferred there).
- No board result bears on this risk: no document shows an isolation or safety test passing on hardware. `not measured` (`docs/open-issues.md` M3-03 lists real R5F/DSS concurrency as untested).

### Mitigation in the repository

Status: partial

- Part (a), limits stated: in `SoW.md` only, as one place. §2 (lines 43 and 51): priority is "a policy mechanism, not a safety certification claim"; certification, freedom-from-interference and ASIL claims are out of scope. §7 (line 233): an R5F safety plane surviving an A53 crash "is evidence of a particular configuration, not a general safety guarantee". `read from source` (`SoW.md`, this commit).
- Part (a), repeated as per-document disclaimers, each scoped to one test plan: `docs/m3-03-test-plan.md:305` ("Safety claims: None"), `docs/m3-am62p-test-plan.md:186` ("nothing here is a safety argument"), `docs/m1-imx95-test-plan.md:292` ("no safety claim"), `docs/am62p-imx95-matrix.md:53` (quotes the SoW §7 sentence). `README.md`, `docs/architecture.md`, `docs/twoplane-backend.md` and the C header `crates/composition-ffi/include/composition_engine.h` do not state the limits, and no document says that a priority layer is a composition policy, not a safety mechanism. `read from source` (the cited files, dated 2026-11-28 where they carry a date).
- Part (a), the priority layer itself: `composition-core` has no priority or protected-layer concept yet, so the policy that the limits would qualify is not implemented on `main`; `docs/m1-imx95-test-plan.md:186` and `docs/m1-imx95-test-plan.md:292` call it planned. `read from source` (`docs/m1-imx95-test-plan.md`, this commit).
- Part (b), platform-enforced isolation, documented per platform and apart from the engine: i.MX95 logical machines and display ownership in `docs/imx95-sm-display-lm.md` (imx-sm@af1e3702, 2026-11-28) and `docs/imx95-zephyr-feasibility.md:70` (no NXP config gives the display to an M7 LM next to Linux; `mx95alt` puts M7 and A55 in one LM with "no isolation", inferred there); AM62P DSS shared mode and crash isolation in `docs/am62p-dss-sharing-source.md:198` (source read 2026-11-28, no hardware claim). `read from source` (the cited docs).
- Part (b), what enforces the AM62P split is recorded as unknown: `docs/am62p-imx95-matrix.md:53` ("What enforces the split: not recorded"); `docs/m3-03-r5f-fault-source.md` studies what the R5F's death does to the planes. The behaviour on a board is `not measured`.
- The two parts are not documented side by side as "limits" versus "enforced isolation" in one place that a reader of the engine would find; the separation exists in `SoW.md` and as scattered per-document notes. `inferred` (from the grep above).

### Closing the gap

- Add one short document, linked from the README and the architecture overview, that states the limits (the engine is not certified; a priority layer is a composition policy; no ASIL or freedom-from-interference claim) and, in a separate section, points to the per-platform enforced-isolation sources above. No open item covers this.
- Define the priority-layer policy and its refusal cases in the core, so the limits text has a feature to qualify; `docs/m1-imx95-test-plan.md` lists it as planned and no `docs/open-issues.md` ID names it. No open item covers this.
- Safety-layer and producer-failure behaviour under real R5F/DSS concurrency: covered by M3-03 in `docs/open-issues.md` with `docs/m3-03-test-plan.md`. Nothing to add here.
- What enforces the AM62P R5F/A53 split on the real configuration: `docs/am62p-dss-sharing-source.md` is the source study, and any board confirmation sits under the M3 plans and M3-03, not under a separate item. The AM62P is busy, so no board use for this audit.

## R-10 Scope expands into new Wayland compositor or GPU renderer

> Risk: Scope expands into new Wayland compositor or GPU renderer
> Mitigation: Keep them out of M1; publish integration/extension interfaces only

### Materialised

Status: not materialised

- No workspace crate depends on a Wayland server, compositor, GPU or render library. The only third-party crates in the lockfile are `drm` 0.15 (with `drm-ffi`, `drm-sys`, `drm-fourcc`), `rustix`, `signal-hook`, `libc`, `bitflags`, `bytemuck` and proc-macro and Windows support crates. There is no `wayland-*`, `smithay`, `wgpu`, `ash`, `glow`, `gbm`, `skia`, `tiny-skia` or `pixman` entry. `read from source` in `Cargo.lock`, `crates/composition-drm/Cargo.toml` and `tools/drm-harness/Cargo.toml`, at repository commit c04d073 (2026-11-29).
- Workspace members are `composition-core`, `composition-trace`, `composition-fake`, `composition-drm`, `composition-ffi`, `composition-ffi-staticlib`, `backends/twoplane`, `tools/vm-init` and `tools/drm-harness`. The core, fake, trace, ffi and ffi-staticlib crates depend only on other workspace crates. `read from source` in `Cargo.toml`, `crates/composition-core/Cargo.toml`, `crates/composition-ffi/Cargo.toml` and `crates/composition-fake/Cargo.toml`.
- `tools/liftoff-crosscheck` is not a workspace member. Its manifest depends only on `composition-core` and `composition-drm`; its c/ sources are a fake DRM device for comparing against libliftoff, not a renderer. `read from source` in `tools/liftoff-crosscheck/Cargo.toml` and `tools/liftoff-crosscheck/c/fake_drm.c`.
- A grep for `wl_`, `wayland`, `egl`, `gles`, `vulkan`, `wgpu`, `skia`, `pixman`, `smithay`, `wlroots`, `gbm` and `render` in `crates/`, `tools/` and `backends/` finds no code use of any of them. Every `render` hit is a doc comment ("the caller renders the composed layers"), the cargo flag `--message-format=json-render-diagnostics` in the C-ABI test drivers, or a test fixture text. The word `blend` appears only as the `BlendMode` descriptor, the plane `blend_modes` capability mask and the `RejectReasons::BLEND` planner reason. These describe what a plane can do; none of them blends pixels. `read from source` in `crates/composition-core/src/types.rs`, `crates/composition-core/src/planner.rs` and `crates/composition-core/src/advise.rs`.
- The only code that writes pixels is the external producer of the harness, which draws fill, border and checker patterns into dumb buffers to drive the engine. It is a test pattern generator, not a renderer. `read from source` in `tools/drm-harness/src/producer.rs`. `host only` for any run of it; no hardware result is claimed here.
- `backends/twoplane/ce_twoplane.c` mentions "Slint's software renderer" in a comment only, to explain why the safety plane is set premultiplied. It does not call or implement one. `read from source` in `backends/twoplane/ce_twoplane.c`.
- Planning documents propose pre-composition as an interface, not as a renderer, and none of it is implemented. `docs/imx8mp-route3-precomposition.md` is a desk design note that says it is not an M1 deliverable, that nothing is implemented and that no file under `crates/` changes; its `PrecomposeStage` and `ComposeExecutor` names occur in no crate, tool or backend. `docs/wp5-proposal.md` (decision D5) takes "advise only, no software compositor". `docs/wp5-gap-analysis.md` lists a libliftoff-compatible front as a large option but proposes no compositor. `read from source` in `docs/imx8mp-route3-precomposition.md`, `docs/wp5-proposal.md` and `docs/wp5-gap-analysis.md` (last doc commits 2026-11-28).
- `docs/host-demo.md` describes a host run of planner scenes against the fake backend and timing of `Engine::validate`; it has no rendering step. `host only` in `docs/host-demo.md`.
- Commands run for this check, from the repository root, so that it can be repeated: `grep -n -A12 dependencies crates/*/Cargo.toml tools/*/Cargo.toml backends/*/Cargo.toml`; `grep '^name' Cargo.lock | sort`; `grep -rniE 'wl_|wayland|egl|gles|vulkan|render|wgpu|skia|pixman|smithay|wlroots|gbm' crates tools backends --include=*.rs --include=*.toml --include=*.h --include=*.c`; `grep -rniE 'wayland|egl|gles|vulkan|wgpu|skia|pixman|smithay|wlroots|gbm' Cargo.lock crates/*/Cargo.toml tools/*/Cargo.toml backends/*/Cargo.toml` (no output); `grep -rln 'PrecomposeStage\|ComposeExecutor' crates tools backends` (no output). The `blend` hits were classified by reading the `BlendMode` uses. `read from source` in `Cargo.toml`.
- The check is a read of the tree at one commit, not a standing guard (`scripts/check-all.sh` has no such check). A dependency added later would not be caught by it. `not measured` for any later commit of `Cargo.lock`.

### Mitigation in the repository

Status: partial

- "Keep them out of M1": the scope is stated in `SoW.md` §2 "Out of scope for initial release" (a complete Wayland compositor, a general-purpose GPU renderer, and full 2D/GPU pre-composition in the first milestone). §4.2 says a Wayland producer protocol is not required for M1 and "an elementary producer harness suffices". `docs/m1-imx95-test-plan.md` keeps M1 to the DRM harness: the Weston-owned output is not tested in M1 and the external-producer scenario is optional. `read from source` in `SoW.md` and `docs/m1-imx95-test-plan.md`. The tree matches this, as the section above shows.
- "publish integration/extension interfaces only", Rust side: the `DisplayBackend` trait is the contract a display backend implements. `read from source` in `crates/composition-core/src/backend.rs`, described in `docs/architecture.md` §3.5.
- The C side: `crates/composition-ffi/include/composition_engine.h` is the published C ABI. Its advisory-planning block says the caller renders the composed layers into one buffer, so the engine plans and the caller draws. `read from source` in `crates/composition-ffi/include/composition_engine.h`; `docs/architecture.md` §5.3 describes the crate. `host only` for the header checks run by `scripts/check-ffi-header.sh`.
- The extension point for pre-composition is specified but not published as code. It exists only as a proposal with open questions in `docs/imx8mp-route3-precomposition.md`. SoW §2 asks for extension points to be specified first, so the gap is a pending decision, not a compositor. `read from source` in `docs/imx8mp-route3-precomposition.md`.
- There is no automated guard that keeps a compositor or renderer out. Nothing in `scripts/check-all.sh` or the other check scripts inspects the dependency list or flags a new Wayland or GPU crate; the exclusion rests on review. `not measured` in `scripts/check-all.sh`.

### Closing the gap

- Pre-composition interface (`PrecomposeStage`): decide it and publish it after M1, as the Route 3 note's open questions say. Covered by the plan doc `docs/imx8mp-route3-precomposition.md`; it has no docs/open-issues.md ID.
- A dependency guard (a check that fails on a new Wayland, GPU or render crate): no open item covers this. Left as a follow-up for the planner; this item adds no lint, by its contract.
- The §11 row in the SoW traceability table: plan 476 (`docs/sow-traceability.md`).

## R-11 Existing Weston/libliftoff capabilities are reimplemented unnecessarily

> Risk: Existing Weston/libliftoff capabilities are reimplemented unnecessarily
> Mitigation: Compare before implementation; reuse rather than replace where feasible

### Materialised

Status: partly materialised

- The planner was written before the comparison. `crates/composition-core/src/planner.rs` first appears in commit `20b8859` (2026-11-21, "Hardware composition engine: no_std core, fake and DRM/KMS backends, C ABI"). The libliftoff and Weston comparison files first appear on 2026-11-28 (`docs/wp5-gap-analysis.md`, `docs/libliftoff-api-mapping.md`, `docs/libliftoff-crosscheck.md`, `docs/weston-imx-nxp-read.md`). Order from `git log` commit dates; whether any comparison happened off-repository before 2026-11-21 is unknown. `inferred`
- The overlap is real, and the repository says so. Both libliftoff and the planner search for a plane assignment with `TEST_ONLY` commits. libliftoff maximises the layers placed and accepts a partial result; the planner refuses unless every layer is placed. `docs/wp5-gap-analysis.md` section 4 calls this the deciding difference. `read from source` (libliftoff `c4226a7`, 2026-11-28, as `docs/wp5-gap-analysis.md` pins it)
- The SoW §4.1 reasons for not reusing libliftoff are source facts: libliftoff allocates per call and owns a DRM fd, while the engine is `no_std` and bounded; libliftoff has no buffer lifecycle and returns no typed refusal reasons. `docs/libliftoff-api-mapping.md` section 4 states that no speed, allocation-count, placement-quality or power advantage is evidenced. `read from source` (libliftoff `c4226a7`, 2026-11-28); advantages `not measured`
- Where the two planners were run on the same inputs, the `fill`, `zperm`, `fmt`, `tie` and `alpha0` families agree. Differences in `rand` and `scale` were all triaged. One lead remains (L-1: opaque blend on a plane without a blend property, where the planner refuses and libliftoff accepts). `docs/liftoff-crosscheck-report.md` says this ran on a fake kernel model, not a board. `host only` (2026-11-28)
- Weston, both upstream releases and the NXP `weston-imx` fork, has no lease route and no hook for an external planner. The NXP fork changes plane assignment in `drm_output_propose_state`. Any use of `advise` inside Weston would be a patch to the DRM backend that cannot go upstream as is. `docs/weston-imx-nxp-read.md` (NXP `12.0.5` against upstream `12.0.5`), `docs/weston-release-read.md`. `read from source` (2026-11-28); the patch conclusion is `inferred`
- No board run of either planner against the other exists, and no libliftoff timing exists in the repository. `docs/wp5-coexistence-survey.md` records that no compositor ran on the three surveyed boards on 2026-11-28. `docs/libliftoff-api-mapping.md` section 4 lists speed, placement quality and power as not measured. `observed 2026-11-28` (survey: no compositor running); the comparison on hardware is `not measured`

### Mitigation in the repository

Status: partial

- "Compare before implementation": the comparison exists as source reads and a host cross-check, but it was done after the first planner. See `docs/wp5-gap-analysis.md` (written 2026-11-28, libliftoff `c4226a7`, Weston `c8d00e2`), `docs/libliftoff-crosscheck.md` (design), `docs/liftoff-crosscheck-report.md` (sweep of 2026-11-28) and the harness `tools/liftoff-crosscheck/README.md`, run by `scripts/check-liftoff-crosscheck.sh` (not part of CI). `read from source` for the libliftoff and Weston sides; the sweep is `host only`; the "before" ordering is `inferred` from commit dates
- "Reuse rather than replace where feasible": reuse was considered and, for the planner core, rejected on stated grounds. `docs/wp5-gap-analysis.md` section 4 lists "Keep separate and document why" as option 1 and marks the memory model, the buffer state machine and the composition layer "Not shared". `docs/libliftoff-api-mapping.md` section 4 gives the supporting facts. `read from source` (libliftoff `c4226a7`, 2026-11-28); no owner decision on this is recorded, so the outcome is `inferred`
- Reuse as an upstream contribution is only proposed. `docs/wp5-03-decisions.md` (2026-11-28, repository at `df507ed`) ends every item with "Decision: open (owner)". `docs/wp5-licence-options.md` leaves Apache-2.0 or MIT open. `docs/libliftoff-licence-source.md` records libliftoff as MIT and lists reads that still need network. `read from source` (2026-11-28); nothing decided
- Reuse of libliftoff ideas (intersection-aware zpos, allocation reuse) is option 3 in `docs/wp5-gap-analysis.md` section 4 and is not implemented. The cross-check report finds a case where the planner refuses and libliftoff places both layers (disjoint layers needing out-of-order fixed-zpos planes, S7-2). `read from source` (2026-11-28); `host only` for the sweep
- Reuse of Weston was assessed as not possible without a patch to Weston's DRM backend. `docs/weston-imx-nxp-read.md` section 6. `read from source` (2026-11-28); the patch conclusion is `inferred`

### Closing the gap

- Measure the planner against libliftoff on a board (timing, placement quality) so the §4.1 "do not reuse" argument stops being a desk argument: covered by `docs/open-issues.md` WP5-06 and WP5-04, with WP5-08 for the benchmark path. No board measurement exists yet.
- Owner decisions on the advisory planner, the upstream licence and the offer form: covered by `docs/wp5-03-decisions.md` and `docs/wp5-licence-options.md`, tracked as WP5-03 in `docs/open-issues.md`.
- Triage the open lead L-1 from the cross-check (opaque blend on a plane without a blend property): no open item covers this.
- Run the cross-check harness check in CI or a regular job so the comparison does not go stale: no open item covers this.
- Record whether any comparison was done before the planner was written; the repository evidence shows the order the other way round: no open item covers this.

## D-01 i.MX95 hardware access for M1

> Primary hardware access: an NXP i.MX95 EVK or equivalent i.MX95 board with working display, documented board revision, and Linux BSP is required for M1.

### Materialised

Status: partly materialised

- The board used is not an EVK: it is a Toradex Verdin iMX95 WB module on a Mallow carrier, read from the device-tree model node ("Toradex Verdin iMX95 WB on Verdin Development Board"), SoC i.MX95 revision 2.0. `docs/imx95-probe-2026-11-28.txt`, `docs/m1-imx95-report.md` (condition 7, "Not an NXP EVK"). observed 2026-11-28 (probe; the report also cites reads on 2026-11-27)
- The "equivalent" is recorded as a fact but not decided: the report says whether this board counts as "equivalent" is the project owner's decision, and only records what was used. The report names the sentence as SoW §11; the text is in §13, so that pointer is slightly off. `docs/m1-imx95-report.md`. read from source (repository text at `c04d073`)
- Working display: LVDS-1 connected and enabled, 1280x800, driver `imx95-dpu`, 7 planes, atomic client cap true. `docs/imx95-probe-2026-11-28.txt`. observed 2026-11-28
- Linux BSP documented: Toradex Reference Multimedia Image 7.8.0 (scarthgap, not Torizon), kernel `6.6.157-7.8.0`. `docs/imx95-probe-2026-11-28.txt`. observed 2026-11-28
- The access did not block M1: the report records its overall M1 verdict as passed, with hardware evidence from 2026-11-27 on this board. `docs/m1-imx95-report.md`. observed 2026-11-27
- Board revision is only partly documented: module and carrier PCB revisions were not read from the board. `docs/m1-imx95-report.md`. not measured
- The BSP kernel is the Toradex vendor 6.6 kernel; the driver source was read at kernel commit `64f85d65c112` (`linux-toradex`, 2026-11-28). That this is the running kernel is inferred from the version string. `docs/imx95-dpu-source-6.6.md`, `docs/imx95-verdin-bsp-src.md`. read from source (`linux-toradex` `64f85d65c112`)
- The board's System Manager configuration is Toradex's own and is unread, and board rules forbid reflashing. This limits M2, not M1. `docs/imx95-verdin-bsp-src.md`, `docs/open-issues.md` (M2-01, M2-02). read from source (2026-11-28)

### Mitigation in the repository

Status: partial

- Board and image are named and the cross-build and run procedure for the Verdin is written down, without addresses. `docs/imx95-board.md`, `scripts/cross-aarch64.sh`. inferred (the page states it carries no dated observation)
- The M1 test plan lists the evidence to capture as the board-revision record (model string, module and carrier revision, kernel, probe output). `docs/m1-imx95-test-plan.md`. host only (a plan; the module and carrier revision field was not filled)
- The report's condition 7 holds the board revision, BSP, kernel and driver fields, with the revision gaps marked, and `scripts/check-m1-report.sh` checks its format. `docs/m1-imx95-report.md`. observed 2026-11-27 (fields); the checker is host only
- A raw probe capture is kept as the display and BSP evidence. `docs/imx95-probe-2026-11-28.txt`. observed 2026-11-28
- No document records the project owner's decision that the Verdin is an acceptable "equivalent", and the module and carrier PCB revisions are absent. `docs/m1-imx95-report.md`. not measured

### Closing the gap

- Project owner's decision that a Verdin iMX95 on a Mallow carrier counts as the SoW's "equivalent i.MX95 board": no open item covers this. The report leaves it to the project owner; plan 476 (`docs/sow-traceability.md`) could carry the answer once given.
- Module and carrier PCB revisions (read-only, from the Toradex tools if installed, no serial numbers): no open item covers this. It is a field of the M1 test plan that the report marks not measured.
- The board for M2 (Verdin with a reflashable setup, or a 19x19 EVK) is covered by `docs/open-issues.md` M2-02; it concerns M2, not M1 access.

## D-02 Zephyr i.MX95 ownership, peripheral access and driver availability

> Zephyr i.MX95 display ownership, peripheral access and driver availability must be verified; M2 has an explicit feasibility gate.

### Materialised

Status: partly materialised

- The assumption that ownership and access can be verified has not been met yet. The feasibility study ends with "Gate: not met" (nothing shows the System Manager lets Linux start or stop `CPU_M7P`), and the M7 run was skipped on 2026-11-28, not failed. `docs/imx95-zephyr-feasibility.md` section 8 (observed 2026-11-27 for the core state `offline`; the gate verdict is read from source)
- Ownership is only half settled. Under NXP's `mx95evk` configuration Linux owns the DPU, LVDS, display clocks and `PD_DISPLAY`, and the M7 logical machine has none (read from source, `imx-sm` tag `rel_imx_sm_2025q3`, pin `af1e37026c6b`). Linux holds them on the board now (observed 2026-11-27). Toradex builds its own `verdin-imx95` configuration, which is unread, so the Verdin assignment is inferred. `docs/imx95-zephyr-feasibility.md` section 1, `docs/imx95-verdin-sm-config.md` (read from source, 2026-11-28; `imx-sm-toradex` `SRCREV` `9e5555333eb27c75dc670945443a13dfc2760f16`), `docs/open-issues.md` M2-01 and M2-08
- Peripheral access has not been probed from the M7. The M7 is `offline`, TRDC/DID rules are unread, and no M7 has booted, so no access result exists. `docs/imx95-zephyr/observed-2026-11-28.txt` (observed 2026-11-27, Linux side only), `docs/open-issues.md` M2-09 and M2-11 (not measured for the M7 side)
- Driver availability is partly known and partly short. The stock `socionext,dpu` driver is a single-framebuffer pipeline (no planes, scaling or alpha), and upstream Zephyr has no LVDS/LDB driver while the Verdin panel is LVDS. `docs/imx95-m7-dpu-driver.md` and `docs/imx95-zephyr-feasibility.md` section 5 (read from source, Zephyr `main` at `e53873cbd0ef`, 2026-11-28); `docs/open-issues.md` M2-03 and M2-10
- No Zephyr board for the Verdin exists upstream. An out-of-tree board definition exists but was only built on the host and never booted. `tests/board/boards/toradex/verdin_imx95/verdin_imx95_mimx9596_m7.dts` and `docs/m2-status.md` (host only); `docs/imx95-verdin-zephyr-board.md` (read from source, 2026-11-28)
- Whether this blocks the composition mode is the subject of R-05, not repeated here (see `docs/imx95-zephyr-feasibility.md`). Tag: inferred.

### Mitigation in the repository

Status: partial

- The SoW names an explicit gate for M2, and the repository records it with its state and the reason it is unmet (check (c): `CPU_M7P` right). `docs/imx95-zephyr-feasibility.md` section 8 (read from source; skip recorded 2026-11-28 as no-go, nothing changed on the board)
- The verification work is split into items M2-01 to M2-12, each with state and next step, and a per-item status page says nothing is done on hardware. `docs/open-issues.md` and `docs/m2-status.md` (inferred status summary of the 2026-11-28 tip; no hardware claim)
- Ownership and access sources have been studied: System Manager configuration, Linux-facing interfaces and the Toradex recipe pin. `docs/imx95-verdin-sm-config.md`, `docs/imx95-sm-linux-interfaces.md`, `docs/imx95-verdin-bsp-src.md` (read from source, 2026-11-28; the Verdin `verdin-imx95.cfg` itself is unread)
- Linux-side facts were captured read-only on the board. `docs/imx95-zephyr/observed-2026-11-27.txt` (observed 2026-11-27). They do not show what the M7 can access.
- Tooling for the gated run exists but has not run on a board. `scripts/imx95-m7-rproc.sh` and `tests/board/imx95_m7/README.md` (host only, not run on a board)
- The SoW's rule that M2 is not declared passed on another SoC is reflected in the reduced-scope fallback. `docs/imx95-m7-reduced-scope.md` (inferred design, not measured)

### Closing the gap

- Read the Verdin SM configuration file of the Toradex fork at the recipe pin, then get evidence of the board's SM configuration and the AP `CPU_M7P` right: `docs/open-issues.md` M2-01 and M2-08 cover this.
- Run the gated M7 load, then an M7-side probe of DPU and power-domain access, and record dated results: `docs/open-issues.md` M2-08 and M2-01 cover this. Settling the TRDC/DID rules and interrupt routing is M2-09.
- Decide the M2 board (reflashable Verdin or a 19x19 EVK), or accept the blocker report: `docs/open-issues.md` M2-02 covers this.
- Driver gaps (scanout, LDB driver) are M2-03 and M2-10 in `docs/open-issues.md`.
- Adding this bullet to the SoW traceability table: plan 476 (`docs/sow-traceability.md`).

## D-03 AM62P secondary for M3

> An AM62P setup remains a secondary reference for M3, not a prerequisite for M1.

### Materialised

Status: not materialised

- M1 evidence does not use an AM62P. `docs/m1-imx95-report.md` records every hardware result as taken on the i.MX95 board on 2026-11-27 and 2026-11-28; its only AM62P lines say the board run is issue #12, "queued, not done", and "Not touched by this report". `observed 2026-11-28`
- `docs/m1-imx95-test-plan.md` has no mention of the AM62P at all (grep over the file, 2026-11-29): the M1 scenarios, commands and pass criteria are written for the i.MX95 only. `read from source` (the file at the base commit `c04d073`)
- M3 uses the AM62P as the second, contrasting backend, as the SoW says. `3ec4792b:docs/m3-roadmap.md` (written 2026-11-28) puts the AM62P work after the first board session and states that no AM62P board observation exists yet. `read from source` (`3ec4792b:docs/m3-roadmap.md`, `c04d073`)
- No AM62P board observation exists anywhere in the repository: `docs/m3-am62p-risks.md` ("No AM62P board observation exists in this repository yet") and the matrix `docs/am62p-imx95-matrix.md` ("Nothing is observed on an AM62P") agree. The M3 acceptance conditions (two-plane composition, GO-bit latch tracking, safe release) therefore stay `not measured`. `not measured`
- `docs/twoplane-backend.md` states "Not measured: no AM62P board measurement of the GO bit, the latch, or its timing exists yet"; the AM62P column of the difference matrix is mostly "not recorded". The assumption that the AM62P is not needed for M1 held, and the cost is that M3 has no hardware result yet. `read from source` (`docs/twoplane-backend.md`, `docs/am62p-imx95-matrix.md`, `c04d073`)

### Mitigation in the repository

Status: partial

- The separation is recorded in the M3 plan documents: `docs/m3-am62p-test-plan.md` is the session plan, `3ec4792b:docs/m3-roadmap.md` lists what remains after it, and `docs/m3-am62p-risks.md` is a risk and fallback register written before any session (likelihood is judgement, not measurement). `host only`
- AM62P source studies stand in for the missing board: `docs/am62p-dss-gobit-source.md`, `docs/am62p-dss-limits-source.md`, `docs/am62p-dss-sharing-source.md`, `docs/am62p-dss-source.md`, `docs/am62p-dt-source.md`, `docs/am62p-r5f-remoteproc-source.md`. They are read from source and make no board claim. `read from source` (each study names its own pin)
- The comparison with i.MX95 exists as a desk document, `docs/am62p-imx95-matrix.md`; its AM62P cells carry no board-observation tag. `read from source`
- The host-side part of the backend (`docs/twoplane-backend.md`) is tested with a fake driver and cross-built for two Arm targets in CI; this is not hardware evidence. `host only`
- Missing: the M3 report and the AM62P observed page are planned in `docs/m3-am62p-test-plan.md` and do not exist yet. The one place the AM62P is a real dependency, the board, is untried. `not measured`

### Closing the gap

- Run the AM62P board session and record the result: M3-01 to M3-05 in `docs/open-issues.md` (issue #12; plan in `docs/m3-am62p-test-plan.md`, follow-on in `3ec4792b:docs/m3-roadmap.md`). The AM62P board is busy and out of scope for this audit.
- Fill the AM62P column of the difference matrix from that report: M3-04 in `docs/open-issues.md`.
- The traceability row for this bullet: plan 476 (`docs/sow-traceability.md`). No other gap lacks an open item.

## D-04 Usable atomic DRM and lease path

> Linux target exposes usable atomic DRM resources and a valid lease path; this must be established in WP0, not assumed.

### Materialised

Status: not materialised

- The assumption held on the i.MX95 board. The topology probe found 2 CRTCs, 1 connector and 7 planes with zpos, plane alpha and blend modes, on kernel `6.6.157-7.8.0`. Captured 2026-11-28 (board clock 2026-11-27 UTC). Weston stayed active, since the probe needs no DRM master. Evidence: `docs/imx95-probe-2026-11-28.txt`, summarised in `docs/m1-imx95-report.md` condition 2. Tag: observed 2026-11-28.
- Atomic use works on that board as DRM master. Every accepted frame passed atomic `TEST_ONLY` and was committed, with no non-zero errno. Evidence: `docs/m1-imx95/logs/two-planes.log` and `docs/m1-imx95/logs/rotate-b3.log`, conditions 3 and 5 in `docs/m1-imx95-report.md`. Tag: observed 2026-11-27.
- The lease path is valid on that board. A kernel lease (`DRM_IOCTL_MODE_CREATE_LEASE`) carried connector 41, CRTC 39, primary 31 and the overlays, and the lessee composed two planes and rotated 1800 frames with 0 dropped. The AGL drm-lease-manager at `68c48758c46d` did the same with planes 31 and 51. Evidence: `docs/m1-imx95/lease-run.md`, logs in `docs/m1-imx95/lease-logs/` (for example `docs/m1-imx95/lease-logs/kl-rotate.log` and `docs/m1-imx95/lease-logs/dlmd-rotate.log`). Tag: observed 2026-11-27 (kernel lease 20:08-20:12 UTC, daemon 20:18-20:21 UTC).
- Date established on hardware: 2026-11-27 for atomic and lease use, 2026-11-28 for the topology probe. All on one Toradex Verdin iMX95, which is not an EVK (`docs/m1-imx95-report.md`, top note). No other board is counted here. Tag: observed 2026-11-27.
- What the lease run did not cover. Weston was stopped during every run, so a lease next to a running Weston is not shown. The board has one panel. The daemon's revocation while a client holds the lease, `-t` and `-k` were not tried. The `-v` log stayed empty (cause inferred, not checked), and lease-manager.c was not read. Evidence: `docs/m1-imx95/lease-run.md` (sections "Weston before and after" and "Limitations"), `docs/m1-imx95-report.md` condition 6. Tag: not measured.
- No kernel `TEST_ONLY` refusal was obtained, so the planner and the kernel were never seen to disagree. The source-only limits (2048 scaled source and others) are untested on the board. Evidence: `docs/m1-imx95-report.md` condition 4. Tag: not measured.
- What a lessee sees under a lease was also read from mainline Linux v6.18 (commit `7d0a66e4bb90`), read 2026-11-28, with no board touched. The document cites a NanoPC-T6 kernel lease it calls observed 2026-11-27; this audit did not re-check that board evidence. Evidence: `docs/drm-lease-source.md`. Tag: read from source.
- The status line of `docs/dlm-aarch64.md` still says nothing was run on a board. That predates the lease run: the daemon did run on the i.MX95 on 2026-11-27 (`docs/m1-imx95/lease-run.md`). The document's own content is the source reading and build record at pin `68c48758c46d`. Tag: read from source.
- Whether the lease topology makes this harder on other boards is the topology row; see R-01 and `docs/drm-lease-source.md`. Not repeated here. Tag: inferred.

### Mitigation in the repository

Status: partial

- The SoW asks that this be established in WP0 instead of assumed. It was: the probe `crates/composition-drm/examples/probe.rs` produced `docs/imx95-probe-2026-11-28.txt`, cross-built with `scripts/cross-aarch64.sh`. Tag: observed 2026-11-28 (probe output); the cross-build alone is host only.
- The establishing test is written down: `docs/m1-imx95-test-plan.md`, with the harness in `tools/drm-harness`. Verdicts per condition are in `docs/m1-imx95-report.md`. Tag: observed 2026-11-27.
- The daemon build is reproducible: `scripts/build-dlm-aarch64.sh` pins all three sources by full commit hash and `docs/dlm-aarch64.md` records the build. Tag: host only.
- Lease revocation is also tested on vkms, per X-02 in `docs/open-issues.md`. That is not hardware evidence. Tag: host only.
- Missing: nothing re-checks this on a board automatically. No CI job or script reruns the probe or the lease run, and Weston coexistence has no evidence (`docs/open-issues.md` X-02 and WP5-07). Tag: not measured.

### Closing the gap

- Hardware CI or a repeatable board script for the lease and atomic scenarios: X-02 in `docs/open-issues.md`.
- Lease next to a running Weston, which needs a board with two outputs or a recorded "blocked by hardware": WP5-07 in `docs/open-issues.md`.
- Daemon-side revocation, `-t`/`-k`, a logged `-v` run, a kernel `TEST_ONLY` refusal and a `rotate` checker that expects a lease loss: listed as M1 open items in `docs/m1-imx95-report.md` ("Open items for M1 itself") but no `docs/open-issues.md` ID covers them; no open item covers this.
- Stale status line in `docs/dlm-aarch64.md`: no open item covers this.
- The §13 row in the traceability table: plan 476.

## D-05 Mixed-criticality UI code as reference

> Existing mixed-criticality UI code can be used as a reference and adapter integration target.

### Materialised

Status: partly materialised

- The reference code is a private showcase repository and was never read for this repository's documents. `docs/am62p-zephyr-upstream-source.md` says "The showcase was not read", and `docs/imx8mp-route3-precomposition.md` says the directory did not exist on the node that wrote it, so no claim there is "from the private reference". Whether the SoW §5.2 invariants (latched-vsync acknowledgement, single GO/commit owner, producer-stop resilience) hold in that code is not measured here. `not measured`.
- As an adapter integration target the assumption held for the backend: `backends/twoplane/` was brought over from the demo's MCU firmware on 2026-11-26, with the Zephyr calls replaced by a port table, and it builds and passes its tests on the host. `docs/twoplane-backend.md` also records one hand-built Arm compile of 2026-11-26. `host only`.
- The integration is not demonstrated on hardware. `docs/twoplane-backend.md` says no board run has been made from this repository and nothing about the backend on hardware has been measured. `not measured`.
- The demo's own firmware stays outside this repository, which blocks the link step. `3ec4792b:docs/m3-roadmap.md` lists "Where the firmware build lives; the producer link" as unresolved for M3-05, and `docs/twoplane-backend.md` says the demo's driver table (`display_port_<soc>.c`) is not here. This repository's AM62P binding is `tests/board/am62p_r5f/src/hw_am62p.c`, and `docs/board-tests.md` says its board support comes from the private module. `read from source`, those docs as of 2026-11-28.
- The showcase pins a commit of this repository in its west.yml. `docs/m3-05-firmware-link-plan.md` records that this was not read, and names header, library and ce_twoplane.c drifting apart as a risk. `inferred`.

### Mitigation in the repository

Status: partial

- The SoW's own mitigation is to wrap the existing driver first (SoW §5.2). The repository has the port table and a host fake-driver test of GO-bit timing, teardown and re-initialisation: `backends/twoplane/tests/c/twoplane_test.c`, `docs/twoplane-backend.md`. `host only`.
- As of 2026-11-28 the repository did not copy the private code: `docs/board-tests.md` told the reader to point an environment variable at their own checkout. Changed by the owner on 2026-12-11: the repository no longer refers to the showcase at all; #6502 copied the AM62P R5F board definition, device tree and SoC boot code from it (at `f4e80ed`) into `tests/board`, and nothing else of it is copied. `read from source`.
- What the backend expects of a driver is written down in `docs/twoplane-backend.md` (table `struct ce_twoplane_hw`). It does not replace a read of the demo's driver, which is `not measured`.
- Upstream Zephyr is pinned in `docs/zephyr-workspace.md` (pins dated 2026-11-28, applied by `scripts/prepare-zephyr.sh`), so, as of that date, board apps depended on the showcase only for AM62P board support; since 2026-12-11 the AM62P apps depend on yakogl (public) instead, whose display drivers do not yet build for the R5F (`tests/board/am62p_r5f/README.md`). `read from source`.
- The link into a real firmware build has a plan and an evidence checklist, including the commit-pin check C6: `docs/m3-05-firmware-link-plan.md`, `docs/m3-05-evidence-checklist.md`. Neither has been run. `not measured`.
- The unread reference is recorded as a gap, not filled in: the §5.2 row of `docs/sow-traceability.md` says the existing implementation "was not read". `inferred`: no document in the repository claims otherwise.

### Closing the gap

- A real firmware build that links the engine from the pinned commit, and a board run of the two-plane backend on the AM62P: M3-05 and M3-01 in `docs/open-issues.md`, with the order in `3ec4792b:docs/m3-roadmap.md`.
- The showcase's own locking and its `west.yml` pin are known only to the showcase's owner. They are to be recorded in the M3 report, per `docs/m3-05-firmware-link-plan.md`. No new open item is needed.
- The §13 row for `docs/sow-traceability.md`: plan 476.

## D-06 External firmware, bootloader, driver and SoC permissions

> Platform-specific firmware, bootloader, driver, and SoC permissions remain external dependencies.

### Materialised

Status: materialised

- i.MX95: the System Manager (SM) configuration decides which logical machine owns the display and may start the M7. Under NXP's `mx95evk` configuration Linux owns the DPU, LVDS, display clocks and power domain and the M7 owns none of them. The Toradex `verdin-imx95` configuration, which decides the answer for the board, could not be read, so the owner on the Verdin is unknown. See `docs/imx95-verdin-sm-config.md` (read from source, imx-sm `af1e37026c6b`, meta-toradex-nxp `33dc3310b4ee`, 2026-11-28; the Verdin rows are inferred for Verdin) and `docs/open-issues.md` M2-01.
- i.MX95: an SM configuration that gives the display to the M7 was designed but "cannot be applied here". Installing it needs a write to the eMMC boot area, which the shared-board rules forbid (`docs/imx95-board.md`). A bad SM image could also leave the shared board unbootable. See `docs/imx95-sm-display-lm.md` section 6. That is a desk design (read from source, imx-sm `af1e3702`, 2026-11-28); nothing was built, flashed or run (host only).
- i.MX95: the remoteproc gate for the M7 is "not met". Nothing shows that the SM lets Linux start `CPU_M7P`, and the M7 run was skipped twice on 2026-11-28 without touching the board. `docs/imx95-zephyr-feasibility.md` section 8 records the gate verdict. NXP's default `mx95evk` refuses the start (read from source). The outcome under the Toradex configuration is not measured. See `docs/imx95-m7-rproc-load.md` and `docs/open-issues.md` M2-08 and M2-12.
- AM62P: the Torizon boot chain and the R5F firmware path are only partly read. The uEnv.txt template, the origin of any R5F firmware under /lib/firmware, and the Toradex kernel tree (the host answers fetches with an anti-bot page) were not read. See `docs/am62p-torizon-boot-source.md` ("Open points for the next session"; read from source, meta-toradex-ti `fe6bdf3e93d7`, 2026-11-28) and `docs/am62p-r5f-remoteproc-source.md` ("What was not read"; read from source, TI `a7758da1`, 2026-11-28). The driver study describes the TI 6.6 tree, not the Toradex tree on the board (inferred).
- AM62P: a second stop of the R5F fails, so a second image needs a reboot. The driver source gives the reason (read from source, TI `ti-linux-6.6.y` `a7758da1`, 2026-11-28, `docs/am62p-r5f-remoteproc-source.md` section 2). `docs/m3-am62p-risks.md` R6 and R7 plan around the reboot and the return to Torizon (inferred; written before any board session, not measured).
- RK3588: the vendor-versus-mainline split constrains which source rows apply. The NanoPC-T6 runs `6.18.55-current-rockchip64`, an Armbian kernel (observed 2026-11-28, `docs/platform-capabilities.md` (RK3588 section)). It is inferred to be mainline plus Armbian patches, not the Rockchip vendor 6.1 tree on which earlier design rows were based. `docs/rk3588-kernel-compare.md` shows that several rows differ from the vendor tree (inferred; the vendor ref was not re-fetched) and that the mixer-order code changed between `v6.18` and `v6.18.55` (read from source, 2026-11-28). The vendor tree was not run (not measured).
- STM32MP257: the board runs ST's 6.6.129 kernel while the earlier source reads used ST's v6.18 tree. `docs/stm32mp257-ltdc-source-diff-6.6.md` re-checks each row (read from source, ST `548f960c` against `3056405e`, 2026-11-28); the sync and vblank rows it lists match. That the board kernel is built from `548f960c` is inferred, and the OpenSTLinux patches were not read.

### Mitigation in the repository

Status: partial

- No single place lists these external dependencies. A search of `docs/` and `README.md` for "external dependency" finds only `docs/third-party-licences.md` (crate dependencies, host only) and `docs/m3-05-firmware-link-plan.md` (a cargo note). The per-platform facts are spread over the source studies above (inferred from that search).
- The dependencies are recorded per platform as open issues with pins: `docs/open-issues.md` M2-01 and M2-08 (i.MX95 SM configuration and the `CPU_M7P` right) and M2-12 (the boot address `imx_rproc` takes). Each names what is unread (read from source, 2026-11-28).
- The shared i.MX95 board is protected by written rules that forbid boot-area writes, `fw_setenv` and root-filesystem changes (`docs/imx95-board.md`; read from source of the rule text). They make the SM dependency a stop condition, not a silent risk (inferred).
- The AM62P board run has a host-tested check of the Torizon boot chain, `scripts/am62p-torizon-check.sh` with `scripts/am62p-torizon-check.test.sh`, and an R5F run script, `scripts/am62p-r5f-run.sh`. These cover verifying and restoring the chain (host only; no board result is claimed here). The plan is in `docs/am62p-torizon-boot-source.md` (inferred).
- The i.MX95 M7 load has a host-tested load, stop and restore script, `scripts/imx95-m7-rproc.sh` with `scripts/imx95-m7-rproc.test.sh`. It has not run on the board because the gate is not met (host only; not measured).
- Kernel pins are recorded per platform in `docs/rk3588-kernel-compare.md` (read from source, `v6.18` and `v6.18.55`, 2026-11-28) and `docs/stm32mp257-ltdc-source-diff-6.6.md` (read from source, ST `548f960c`, 2026-11-28).
- Missing: a consolidated register of what each platform needs from outside the repository (SM configuration, boot container, remoteproc firmware path, kernel tree and patches, permission to write firmware), with owner, status and unread items. None was found in `docs/` (inferred).

### Closing the gap

- Write one external-dependency register that links the per-platform studies above and names each one's open item. No open item covers this. The merged `docs/sow-risks.md` will carry the §13 rows, and `docs/sow-traceability.md` (plan 476) could link to it.
- Read the Toradex `configs/verdin-imx95.cfg` and the board's SM configuration, then record a dated result for the `CPU_M7P` right: `docs/open-issues.md` M2-01 and M2-08 cover this, and M2-12 covers the remoteproc boot address.
- Read the Torizon `uEnv.txt` template, the R5F firmware origin and the Toradex kernel tree, then fill the rows tagged inferred. `docs/am62p-torizon-boot-source.md` ("Open points") lists them and `docs/m3-am62p-risks.md` plans the session; no `docs/open-issues.md` ID names the Toradex tree read.
- Record the board kernel commit for the STM32MP257 and the Armbian patch set for the RK3588. `docs/stm32mp257-ltdc-source-diff-6.6.md` names the STM32MP257 board check (`uname -a` in its session file); no open item covers the Armbian patch read.

## D-07 Additional MCU boards and 2D engines optional until M1/M2

> Additional MCU boards and 2D engines are optional until i.MX95 M1 (and the M2 feasibility decision) is complete.

### Materialised

Status: partly materialised

- M1 was finished before the other-target work was recorded as finished: the M1 report gives the verdict "passed" on 2026-11-28, with hardware runs on 2026-11-27 (`docs/m1-imx95-report.md`). observed 2026-11-27
- The M2 feasibility decision is not complete: the remoteproc gate reads "not met", and the M7 run was skipped twice, on 2026-11-28 (`docs/imx95-zephyr-feasibility.md`). `docs/open-issues.md` says "M2 is not passed". read from source (the two docs, at this repository commit). The condition "until ... M2 ... is complete" is therefore still unmet.
- Work on other Linux DRM targets went ahead anyway. It is dated 2026-11-27 and 2026-11-28 and is mostly board observation: STM32MP257 (`docs/platform-capabilities.md` (STM32MP257 section), observed 2026-11-27; `3ec4792b:docs/stm32mp257-board-scenarios.md`, observed 2026-11-28), RK3588 (`docs/rk3588-vop2-session-2026-11-28.md`, observed 2026-11-28), VC4/HVS on rpi5 and cm4 (`docs/vc4-hvs-session-rpi5-scale-2026-11-28.md`, `docs/vc4-hvs-session-cm4-scale-2026-11-28.md`, observed 2026-11-28) and i.MX8M Plus on the Armadillo X2 (`docs/imx8mp-x2-board.md`, observed 2026-11-28). The STM32MP257 two-plane run (2026-11-27) is dated the same day as the M1 runs, so it was not strictly after M1. observed 2026-11-27 to 2026-11-28
- The Linux DRM work is labelled as outside the milestones in the documents themselves. `docs/imx8mp-x2-board.md` says "It counts toward none of M1, M2 or M3". `docs/rk3588-vc4-profiles.md` has a section "Portability evidence, not milestone evidence". `docs/sow-traceability.md` says "outside the milestones" and points at `docs/open-issues.md` X-07 ("Not required for M1-M3"). read from source (those docs, at this repository commit)
- Source-only desk studies of the MCU candidates exist: RT1170 (`docs/rt1170-lcdifv2-source.md`), RA8P1 (`docs/ra8p1-glcdc-source.md`), STM32H7 (`docs/stm32h7-ltdc-source.md`), the mapping in `docs/mcu-candidates-contract-map.md` and the decision inputs in `docs/m3-06-third-target-options.md`. All say no device was used and that they count toward none of M1, M2 or M3. No MCU backend or board prototype exists for these targets, and `docs/open-issues.md` M3-06 says "not started". read from source (each doc, dated 2026-11-28)
- 2D engines: the SoW names DRW (RA8P1) and DMA2D (STM32H7) in §5.4. The repository has paper work only: PXP appears in `docs/rt1170-lcdifv2-source.md`, DMA2D in `docs/stm32h7-ltdc-source.md`, and DRW in `docs/ra8p1-glcdc-source.md`. `docs/m3-06-third-target-options.md` lists a 2D-engine plane model only as a decision criterion (C4). No 2D-engine code or run exists. read from source (the docs, 2026-11-28)
- Did the other-target work displace M1 or M2 work? No document says so. M1 passed without waiting on it. The M2 blockers named in `docs/open-issues.md` (M2-01, M2-02) are SM configuration and board access, not effort spent elsewhere. This is a judgement. inferred

### Mitigation in the repository

Status: partial

- The SoW's ordering rule is stated and applied in the documents. `docs/m3-06-third-target-options.md` quotes the §13 sentence, "makes no decision", and leaves the decision to after M1. `docs/open-issues.md` M3-06 records "Decision recorded after M1; not required for M3". read from source (those docs, 2026-11-28)
- Other-target work is kept apart from milestone evidence by wording in each document (see the quotes above) and by the `docs/open-issues.md` X-07 row. This is wording, not a mechanism. `docs/sow-traceability.md` carries the "outside the milestones" label (read only; plan 476 owns that file). read from source
- Missing: no document counts the effort or the order of work between M1/M2 and the other targets. The ordering claim above rests on document dates and is inferred (`docs/open-issues.md`). M3-06 is still undecided although M1 is passed. inferred

### Closing the gap

- Record the M3-06 decision now that M1 is passed. The M2 gate stays open, so the note should say whether M2 must also be complete first. The `docs/open-issues.md` M3-06 row names the decision as open; no other open item covers writing it.
- Close M2 itself: `docs/open-issues.md` M2-01 to M2-04 and `docs/imx95-zephyr-feasibility.md` section 8 (gate). Plan 476 covers the traceability row.
- No open item covers a statement of the ordering, such as a table of milestone versus other-target dates; that table would turn the inferred judgement into a read fact.

## D-08 Milestones, no commercial terms

> The work is organized by technical milestones; cost, staffing, contractual dates, and commercial deliverables are not specified in this draft.

### Materialised

Status: not materialised

- The assumption holds: the repository tracks work by technical milestone and acceptance condition, not by cost or date. `docs/sow-traceability.md` has one row per condition for M1 (M1-1 to M1-7), M2 (M2-a to M2-g) and M3 (M3-a to M3-e), each pointing at repository evidence. Read only here. `read from source` (`docs/sow-traceability.md`, integration tip `c04d073`).
- Each milestone has its own report or status page keyed to the SoW acceptance conditions: `docs/m1-imx95-report.md` (verdict passed, dated 2026-11-28), `docs/m2-status.md` (M2 open, status as of 2026-11-28) and `3ec4792b:docs/m3-roadmap.md` (written 2026-11-28, no row marked done). `read from source` (those three files, tip `c04d073`). Hardware results inside them keep their own dated tags; none is restated here.
- Contradiction grep, run on tip `c04d073`: `grep -rniE "\b(price|pricing|staffing|headcount|deadline|contractual|invoice|person-days?|man-days?|euros?)\b|€" docs README.md --include=*.md`. Every hit is technical: "deadline" in `docs/libliftoff-api-mapping.md` and `docs/libliftoff-crosscheck.md` is libliftoff's 1 ms search timeout (read from source), and "budget" in `docs/advisory-planner-design.md` is the planner's step budget. A narrower grep for `price|staffing|contractual|invoice|headcount` returned 0 hits. No cost, staffing, contractual date or commercial deliverable is stated in `docs/` or `README.md`. `host only` (text search, no hardware claim).

### Mitigation in the repository

Status: exists

- The SoW names no mitigation for this bullet; it states a scope limit. What the repository does is keep the milestone structure: `docs/sow-traceability.md` (sections M1, M2, M3 under "Milestone acceptance criteria (SoW §9)") plus the per-milestone pages `docs/m1-imx95-report.md`, `docs/m2-status.md` and `3ec4792b:docs/m3-roadmap.md`. `read from source` (tip `c04d073`).
- `3ec4792b:docs/m3-roadmap.md` states that the rows live in `docs/open-issues.md` and that status is tracked in `docs/sow-traceability.md`, so milestone state has one home. `read from source` (tip `c04d073`).
- The grep above found nothing that contradicts the bullet. It is a one-off search, not a script (`scripts/check-all.sh` has no such check); no CI check guards against commercial wording being added later. `host only`.

### Closing the gap

- Nothing to close. Optional: re-run the grep when the SoW becomes a contract; no open item covers a recurring check, and none is needed while the SoW stays a draft.
- The §13 row for `docs/sow-traceability.md` belongs to plan 476.

## Follow-ups

Written 2026-11-30. Work this audit found but did not do. It edits no reserved file: the rows and the README line below are proposals for whoever owns those files once they are free. Nothing here is a hardware claim; the status cells repeat only tags that the cited section carries.

### Rows for docs/sow-traceability.md

One row per audited item, in the style of the tables of `docs/sow-traceability.md` (SoW reference, item, evidence, status). The links are relative to `docs/`, so the rows can be pasted into that file as they are. "Materialised" and "Mitigation" are the Status values of the section, verbatim. A status cell holds "observed <date>" or "host only" only where the section itself carries that tag. Where a section carries both, both are named; no section supports "planned" or "not started" for the audit itself.

| SoW | Item | Evidence in the repository | Status |
| --- | --- | --- | --- |
| SoW §11 row 1 (R-01) | Lease topology | Materialised: partly materialised. Mitigation: partial. Section: [R-01](sow-risks.md#r-01-lease-topology) | observed 2026-11-27; host only |
| SoW §11 row 2 (R-02) | DRM property differences across drivers | Materialised: materialised. Mitigation: partial. Section: [R-02](sow-risks.md#r-02-drm-property-differences-across-drivers) | observed 2026-11-27, 2026-11-28; host only |
| SoW §11 row 3 (R-03) | Shared scalers/bandwidth cause unexpected assignment failures | Materialised: partly materialised. Mitigation: partial. Section: [R-03](sow-risks.md#r-03-shared-scalersbandwidth-cause-unexpected-assignment-failures) | observed 2026-11-27, 2026-11-28; host only |
| SoW §11 row 4 (R-04) | i.MX95 upstream-vs-vendor DPU/DRM | Materialised: partly materialised. Mitigation: partial. Section: [R-04](sow-risks.md#r-04-imx95-upstream-vs-vendor-dpudrm) | observed 2026-11-27, 2026-11-28 |
| SoW §11 row 5 (R-05) | i.MX95 Zephyr composition mode | Materialised: materialised. Mitigation: partial. Section: [R-05](sow-risks.md#r-05-imx95-zephyr-composition-mode) | observed 2026-11-27; host only |
| SoW §11 row 6 (R-06) | Existing AM62P behavior regresses during extraction | Materialised: not known. Mitigation: partial. Section: [R-06](sow-risks.md#r-06-existing-am62p-behavior-regresses-during-extraction) | host only |
| SoW §11 row 7 (R-07) | Presentation events are mistaken for buffer release | Materialised: partly materialised. Mitigation: partial. Section: [R-07](sow-risks.md#r-07-presentation-events-are-mistaken-for-buffer-release) | observed 2026-11-28; host only |
| SoW §11 row 8 (R-08) | Cache/DMA/physical memory handling differs on MCUs | Materialised: partly materialised. Mitigation: partial. Section: [R-08](sow-risks.md#r-08-cachedmaphysical-memory-handling-differs-on-mcus) | host only |
| SoW §11 row 9 (R-09) | Safety layer vs certification | Materialised: not materialised. Mitigation: partial. Section: [R-09](sow-risks.md#r-09-safety-layer-vs-certification) | host only |
| SoW §11 row 10 (R-10) | Scope expands into new Wayland compositor or GPU renderer | Materialised: not materialised. Mitigation: partial. Section: [R-10](sow-risks.md#r-10-scope-expands-into-new-wayland-compositor-or-gpu-renderer) | host only |
| SoW §11 row 11 (R-11) | Existing Weston/libliftoff capabilities are reimplemented unnecessarily | Materialised: partly materialised. Mitigation: partial. Section: [R-11](sow-risks.md#r-11-existing-westonlibliftoff-capabilities-are-reimplemented-unnecessarily) | observed 2026-11-28; host only |
| SoW §13 bullet 1 (D-01) | i.MX95 hardware access for M1 | Materialised: partly materialised. Mitigation: partial. Section: [D-01](sow-risks.md#d-01-imx95-hardware-access-for-m1) | observed 2026-11-27, 2026-11-28; host only |
| SoW §13 bullet 2 (D-02) | Zephyr i.MX95 ownership, peripheral access and driver availability | Materialised: partly materialised. Mitigation: partial. Section: [D-02](sow-risks.md#d-02-zephyr-imx95-ownership-peripheral-access-and-driver-availability) | observed 2026-11-27; host only |
| SoW §13 bullet 3 (D-03) | AM62P secondary for M3 | Materialised: not materialised. Mitigation: partial. Section: [D-03](sow-risks.md#d-03-am62p-secondary-for-m3) | observed 2026-11-28; host only |
| SoW §13 bullet 4 (D-04) | Usable atomic DRM and lease path | Materialised: not materialised. Mitigation: partial. Section: [D-04](sow-risks.md#d-04-usable-atomic-drm-and-lease-path) | observed 2026-11-27, 2026-11-28; host only |
| SoW §13 bullet 5 (D-05) | Mixed-criticality UI code as reference | Materialised: partly materialised. Mitigation: partial. Section: [D-05](sow-risks.md#d-05-mixed-criticality-ui-code-as-reference) | host only |
| SoW §13 bullet 6 (D-06) | External firmware, bootloader, driver and SoC permissions | Materialised: materialised. Mitigation: partial. Section: [D-06](sow-risks.md#d-06-external-firmware-bootloader-driver-and-soc-permissions) | observed 2026-11-28; host only |
| SoW §13 bullet 7 (D-07) | Additional MCU boards and 2D engines optional until M1/M2 | Materialised: partly materialised. Mitigation: partial. Section: [D-07](sow-risks.md#d-07-additional-mcu-boards-and-2d-engines-optional-until-m1m2) | observed 2026-11-27, 2026-11-28 |
| SoW §13 bullet 8 (D-08) | Milestones, no commercial terms | Materialised: not materialised. Mitigation: exists. Section: [D-08](sow-risks.md#d-08-milestones-no-commercial-terms) | host only |

### README index link

Add this line to the docs index of `README.md`, after the `docs/sow-1-audit.md` line, in the same style as its neighbours:

```
- [`docs/sow-risks.md`](docs/sow-risks.md): SoW §11 risks and §13 dependencies, audited one row at a time with the observed / read-from-source / inferred evidence split.
```

`scripts/check-readme-docs.sh` reports `docs/sow-risks.md` as missing from the README until that line is added.

### Future items for missing mitigations

One bullet per gap that no open item covers, or per mitigation marked partial or missing whose closing needs new work. Gaps that an open item already covers are listed at the end with that item, so nothing is duplicated. Files named as new are proposed paths, not existing files.

- R-01 / D-04: lease probe and daemon-side revocation tests. Title: "Lease topology probe and drm-lease-manager revocation runs". Delivers a probe run as a lessee that records the lease's CRTC, connector, plane set and renumbered `possible_crtcs`, a named and tested error for a lease that lacks a CRTC, connector or planes (distinct from `NoPlane`), and the M1 open items of `docs/m1-imx95-report.md`: revocation with a client holding the lease, `-t`, `-k`, a logged `-v` run, a kernel `TEST_ONLY` refusal and a `rotate` checker that expects a lease loss. Touches `crates/composition-drm`, `tools/drm-harness`, `docs/m1-imx95/lease-run.md` (reserved files are changed by the plan that owns them). A lease run on a NanoPC-T6 has no open item either.
- R-02: hardware CI and driver profiles. Title: "Hardware CI job on idle boards, and profiles for i.MX95, i.MX8M Plus and AM62P". Delivers a job (or farm script) that runs the probe and `TEST_ONLY` checks on real boards, which X-01 (vkms only) does not cover, plus profile tables for the three Linux drivers named. Touches `.github/workflows/ci.yml`, `docs/ci.md`, `crates/composition-drm/src/profile.rs`. Part of the same gap as D-04's hardware CI; X-02 covers the per-scenario board scripts.
- R-02 / R-03 / R-04: preserved kernel `TEST_ONLY` refusals. Title: "Preserve failed TEST_ONLY requests as replayable records". Delivers a structured record (errno and the full request) from a read-only `tools/drm-harness` observation on an idle board, a host test that replays it, the RK3588 five-plane `EINVAL` cause, the STM32 2x downscale refusal, and a fifth-YUV-layer and scaled-layer check on the i.MX95. Touches `tools/drm-harness`, `crates/composition-drm/tests/`, `docs/platform-capabilities.md`. The RK3588 Q4 session in `docs/rk3588-vop2-session-2026-11-28.md` has no open-issues ID.
- R-03: bandwidth and cross-output resource model. Title: "vc4 bandwidth threshold and cross-output planning". Delivers the vc4 threshold and the errno on pool exhaustion from a Raspberry Pi run, and a planner model of cross-output resource use. Touches `docs/vc4-hvs-load-source.md`, `crates/composition-core/src/planner.rs`.
- R-04: i.MX95 vendor-versus-upstream record. Title: "i.MX95 BSP pin and vendor/upstream patch-status comparison". Delivers the `meta-toradex-nxp` recipe state for the running image, the two imx-sm pins reconciled, and a comparison of the vendor driver with the upstream `dc` series. Touches `docs/imx95-dpu-source-6.6.md`, `docs/imx95-verdin-bsp-src.md`.
- R-05: M2 gate script. Title: "Script that evaluates the M2 gate from recorded evidence". Delivers `scripts/check-m2-gate.sh` (proposed new file) with a host test and README, reading the recorded evidence, not only the form of `docs/imx95-zephyr-feasibility.md` (`scripts/check-feasibility-doc.sh` does the form). Touches `scripts/`, `docs/imx95-zephyr-feasibility.md`.
- R-06: AM62P baseline. Title: "Baseline AM62P demo record". Delivers a pinned revision or a recorded build and output of the existing demo that the extracted backend is compared against, without copying the private showcase repository, and a note on whether any comparison preceded the planner. Touches `docs/m3-am62p-risks.md`, `docs/m3-am62p-report-template.md`.
- R-07: A2 release counts. Title: "A2 buffer-release counts for NanoPC-T6 and reTerminal". Delivers the counts, filled in from the raw logs the report already lists under "What is left" (no new board run). Touches `3ec4792b:docs/linux-board-scenarios-2026-11-28.md`.
- R-08: MCU coherency contract. Title: "Coherency clause in the backend contract". Delivers who cleans, when, which address the DPU sees and alignment, in the headers or as a `ce_twoplane_hw` hook, and moves the alignment check from commit into `twoplane_check`. Touches `backends/twoplane/ce_twoplane.h`, `backends/twoplane/ce_twoplane.c`, `backends/twoplane/src/lib.rs`, `docs/imx95-m7-backend-contract.md`. The three other MCU candidates need their manuals read first (`docs/mcu-candidates-contract-map.md`, open question 5); no open item covers a backend for them.
- R-09: safety limits and priority-layer policy. Title: "Safety limits document and priority-layer policy in the core". Delivers one short document stating that the engine is not certified, a priority layer is a composition policy, and no ASIL or freedom-from-interference claim is made, linked from the README and the architecture overview, and the policy and its refusal cases in the core. Touches `docs/safety-limits.md` (proposed new file), `docs/architecture.md`, `crates/composition-core/src/planner.rs`.
- R-10: dependency guard. Title: "Dependency guard against Wayland, GPU and render crates". Delivers a check that fails when `Cargo.lock` gains a Wayland, GPU or render crate, with a host test. Touches `scripts/check-no-render-deps.sh` and `scripts/check-no-render-deps.test.sh` (proposed new files), `scripts/check-all.sh`, `docs/ci.md`.
- R-11: Weston and libliftoff follow-ups. Title: "Cross-check lead L-1 and a regular cross-check job". Delivers the triage of lead L-1 (opaque blend on a plane without a blend property) and a CI or scheduled run of the cross-check harness so the comparison does not go stale. Touches `docs/liftoff-crosscheck-report.md`, `tools/liftoff-crosscheck/`, `.github/workflows/ci.yml`.
- D-01: equivalence decision and board revisions. Title: "Decision: Verdin iMX95 on a Mallow carrier as the SoW's equivalent board". Delivers the project owner's decision, recorded in a note, and the module and carrier PCB revisions read-only from the Toradex tools (no serial numbers). Touches `docs/m1-imx95-report.md`, `docs/m1-imx95-test-plan.md`.
- D-01: SoW citation slip. Title: "Fix the §11-versus-§13 citation in the M1 report". Delivers a one-line correction of the SoW section cited in `docs/m1-imx95-report.md`. Touches `docs/m1-imx95-report.md`.
- D-02: stale board-file line. Title: "Correct the 'no board file exists' line". Delivers an update of `docs/imx95-verdin-zephyr-board.md` to say what exists now. Touches `docs/imx95-verdin-zephyr-board.md`.
- D-04: stale status line. Title: "Refresh the status line of docs/dlm-aarch64.md". Delivers the line brought in line with the 2026-11-28 build and the lease runs. Touches `docs/dlm-aarch64.md`. (The daemon-side tests of D-04 are in the first bullet above.)
- D-06: external-dependency register. Title: "External-dependency register". Delivers one document linking the per-platform studies and naming each one's open item, plus the Toradex tree read (Torizon `uEnv.txt` template, R5F firmware origin, kernel tree), the STM32MP257 board kernel commit and the RK3588 Armbian patch set. Touches `docs/external-dependencies.md` (proposed new file), `docs/am62p-torizon-boot-source.md`, `docs/stm32mp257-ltdc-source-diff-6.6.md`.
- D-07: milestone ordering. Title: "Milestone-versus-other-target date table and a written M3-06 decision". Delivers a table of milestone dates against other-target dates, which turns the inferred ordering into a read fact, and the M3-06 decision, including whether M2 must be complete first. Touches `3ec4792b:docs/m3-roadmap.md`, `docs/open-issues.md` (reserved; the owner edits it).
- D-08: optional recurring check. Title: "Commercial-wording grep as a script". Not needed while the SoW is a draft; if the SoW becomes a contract, add `scripts/check-no-commercial-terms.sh` (proposed new file) with the grep recorded in D-08.
- X-01 (hardware part): hardware-CI job. Same item as the R-02 hardware CI bullet above; X-01 itself covers a vkms job only.
- SoW §12: repository-structure naming. §12 leaves the repository structure to a separate decision, so this is a decision item, not a code item. Touches `SoW.md` §12 and `README.md` (reserved).

Gaps that an open item already covers (named there, not proposed again): R-01 lease next to Weston, D-04 lease next to Weston: WP5-07; R-01 / D-04 board scripts: X-02; R-05 and D-02 (M2 gate, board choice, scanout, TRDC/DID, LDB, console, boot address, comparison): M2-01 to M2-12; R-06, D-03, D-05, R-08 (AM62P parts), R-09 (M3-03): M3-01 to M3-05 and issue #12; R-07: plans #454, #460 and #453; R-10 pre-composition interface: `docs/imx8mp-route3-precomposition.md` (no open-issues ID); R-11: WP5-03, WP5-04, WP5-06, WP5-08; R-02 profile tightening: item `profile-tighten`.

### Roadmap

Once the reserved files are free: (1) add the 19 rows above to `docs/sow-traceability.md` (plan 476 owns it); (2) add the README index line above to `README.md`; (3) open one item per bullet of the future-items list. Until (2) is done, `scripts/check-readme-docs.sh` fails for `docs/sow-risks.md`.
