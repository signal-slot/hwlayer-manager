# STM32MP257F-DK: SoW §5.4 requirements mapped to the merged evidence

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-11-29 from the integration tip only; refreshed 2026-11-30 with
the source notes and host tests merged since, and on 2026-12-08 that refresh
was folded into rows R0-R7 (see "History of this file"). This file records no
new observation: every date below is the date of the cited document, which
this file only points at. Nothing was run on a board for it.

This is **portability evidence only**. It counts toward neither M1, M2 nor M3.

SoW §10 is a different section and is not covered here; its mapping is in
[`stm32mp257-sow10-evidence.md`](stm32mp257-sow10-evidence.md).

## Tags and statuses

- Tag "observed 2026-11-28" (or the date on the row): seen on the STM32MP257F-DK (kernel 6.6.129) and
  recorded in the cited document.
- **read from source**: stated by ST's kernel tree (or the OP-TEE, TF-A or
  mainline tree the cited note names), as read in the cited document.
- **inferred**: concluded, neither seen nor stated.
- **host test, not measured**: a test on the fake backend, the core, the C
  API or the profile. It shows what the software does with a model typed in
  from the observed topology. It is never hardware evidence.
- Status: **covered** = documented with observed or read-from-source evidence
  and nothing material open; **partial** = some documented, the rest open or
  only inferred; **open** = no evidence on the tip.
- No tag is upgraded here. A row's tag is the weakest tag the cited document
  gives for the part of the requirement it claims.

## What §5.4 says

SoW §5.4 ("Additional MCU/SoC targets (subsequent phases)") lists candidate
backends, dependent on board availability and hardware verification: NXP
i.MX RT1170, Renesas RA8P1, STM32H7, Raspberry Pi 4/5 and Rockchip RK3588. The
STM32MP257 (ST LTDC on Linux) is **not** in that list. The rule that binds any
additional target is the last paragraph: implement a backend only after
documenting the SoC's actual display topology, plane, format, scaling and
alpha restrictions, framebuffer memory accessibility, synchronization
semantics, and testable board configuration. The rows below take that
paragraph apart, plus the list's own condition (R0 and R7). Tests named below
are host tests on a model or on the profile; none is a hardware result.

## Picture and CRC status (applies to R2a-R2e and R7)

- **Pictures: not run.** The KVM capture gate failed in session C
  (2026-11-28), again in session D at 2026-11-30 03:07 host UTC, and again in
  the newest rehearsal, 2026-12-08 08:43 host UTC (MCP relay HTTP 404, no
  screenshot tool registered, no frame, `scripts/camera-check.py` not run), so
  Q1, Q6, NV12 colours and plane-34 scaling were not run
  ([`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md), observed
  2026-12-08; earlier: [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md),
  observed 2026-11-30).
- **CRC cases: not run.** The picture-free CRC check stopped at the debugfs
  gate O1: one write of `auto` to `crc/control` needs the owner's approval,
  and no approval was on record. No CRC was read
  ([`stm32mp257-ltdc-crc-session-2026-11-30.md`](stm32mp257-ltdc-crc-session-2026-11-30.md),
  observed 2026-11-30; method in
  [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) and
  [`stm32mp257-ltdc-crc-runbook.md`](stm32mp257-ltdc-crc-runbook.md)).

## Requirement rows

Host tests are listed in each row's "Merged docs and tests" cell after the
words "Host tests". Every one of them is **host test, not measured**.

| # | §5.4 requirement | Merged docs and tests | Evidence type | Status |
|---|---|---|---|---|
| R0 | Candidate target, dependent on board availability (the board exists and was used; the STM32MP257 is not a named candidate) | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc), [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md), [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md), [`stm32mp257-ltdc-crc-session-2026-11-30.md`](stm32mp257-ltdc-crc-session-2026-11-30.md) | observed 2026-11-28 (board used over ssh, kernel 6.6.129); observed 2026-11-30 (sessions D and CRC reached the board over ssh, kernel 6.6.129) | partial: board available; hardware verification of the picture items is open (R7): pictures not run (newest KVM rehearsal failed 2026-12-08 08:43 UTC), CRC cases not run (O1 approval absent) |
| R1 | Document the SoC's **actual display topology** | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (one CRTC, one connector `HDMI-A-1`, planes 34 Primary, 42 and 49 Overlay); [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) (Q8 other outputs, DSI and LVDS device-tree nodes, loaded modules); [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md); [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md); [`stm32mp257-dk-dt-display-source.md`](stm32mp257-dk-dt-display-source.md) (LTDC, DSI, ADV7535 and LVDS nodes of the DK device tree at the ST 6.18 and 6.6 pins; mainline v6.18 has the DK file without the display graph); [`stm32mp257-dsi-host-source.md`](stm32mp257-dsi-host-source.md) with [`stm32mp257-dsi-modeset-source.md`](stm32mp257-dsi-modeset-source.md) (DSI enable path, lanes, PLL, `mode_valid`, hand-off to the ADV7535); [`stm32mp257-ltdc-rif-source.md`](stm32mp257-ltdc-rif-source.md) (RIF ids of the LTDC resources); [`stm32mp257-wp5-07-precheck.md`](stm32mp257-wp5-07-precheck.md) (one connector, one encoder, one CRTC: WP5-07 blocked by hardware and driver on the DK). Host tests: `crates/composition-fake/tests/stm32mp257_two_output.rs`, `crates/composition-ffi/tests/stm32mp257_two_output.rs` (a hypothetical second output; they do not show the board can do it) | observed 2026-11-28 (planes, CRTC, connector, DT nodes, RIF ids on the nodes, Q8); read from source (layer count, variants, two-output reading; DK device tree 2026-11-30, the 6.18 reading inferred for the 6.6.129 board; DSI host 2026-11-29, `adv7511_drv.c` and `drm_bridge.c` not read there; one CRTC for the SoC at v6.18, inferred for the board); inferred (the WP5-07 recommendation); host test, not measured (two-output tests) | covered for the HDMI route on this board; a second simultaneous output is read from source only, never run, and WP5-07 is blocked by hardware and driver |
| R2a | Plane types and **z-order** restrictions | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (zpos mutable 0..2); [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) Q5 (crossed zpos commits and the hardware follows it); [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md); [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md) and [`stm32mp257-ltdc-crc-session-2026-11-30.md`](stm32mp257-ltdc-crc-session-2026-11-30.md) (Q1 not run). Host tests: `crates/composition-drm/tests/stm32_ltdc_profile.rs`, `crates/composition-drm/tests/stm32_ltdc_zpos_claims.rs`, `crates/composition-fake/tests/stm32mp257_advise.rs` | observed 2026-11-27 (Q5, CRC); observed 2026-11-28 (properties); read from source (blend); host test, not measured (zpos claims, advise) | covered for zpos writes; the picture check of the order (Q1) is not run (newest KVM rehearsal failed 2026-12-08 08:43 UTC) and its CRC case is not run (O1 approval absent) |
| R2b | **Pixel format** restrictions | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (21, 25 and 17 formats per plane, LINEAR only); [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) Q9 (NV12 commits on plane 42 at 1:1, refused on 49 and when scaled; colours not judged); [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md); [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md) and [`stm32mp257-ltdc-crc-session-2026-11-30.md`](stm32mp257-ltdc-crc-session-2026-11-30.md) (NV12 on plane 42 not run). Host tests: `crates/composition-fake/tests/stm32mp257_formats.rs`, `crates/composition-drm/tests/stm32_ltdc_profile.rs`, `crates/composition-drm/tests/stm32_ltdc_format_claims.rs`, `crates/composition-ffi/tests/stm32mp257_nv12.rs` | observed 2026-11-27 and 2026-11-28 (lists, commits); read from source (YUV paths); host test, not measured (model and claim tests) | partial: placement and commit covered; NV12 colours (COLOR_ENCODING, COLOR_RANGE) never seen: picture not run (newest KVM rehearsal failed 2026-12-08 08:43 UTC), CRC case not run (O1 approval absent) |
| R2c | **Scaling** restrictions | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) Q3 (plane 42 upscales to the mode size, plane 49 does not scale, nothing downscales, only `fifo_underrun_warning` grows); [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) Q4 (scaler layers per variant); [`stm32mp257-ltdc-scale-check-source.md`](stm32mp257-ltdc-scale-check-source.md) (scale bounds in `ltdc_plane_atomic_check` are open-coded comparisons); [`stm32mp257-rm0457-ltdc-scaling.md`](stm32mp257-rm0457-ltdc-scaling.md) (**not read**: RM0457 was not opened); [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md), [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md) and [`stm32mp257-ltdc-crc-session-2026-11-30.md`](stm32mp257-ltdc-crc-session-2026-11-30.md) (plane 34 scaling not run). Host tests: `crates/composition-drm/tests/stm32_ltdc_plane_select.rs` | observed 2026-11-27 (planes 42, 49); read from source (Q4: per-layer hardware register, no static table, no numeric cap; scale check fetched and read at mainline v6.18, the ST rows cited from earlier notes); not-read record 2026-11-29 (RM0457); the per-variant claim is inferred; host test, not measured (plane selection) | partial: plane 34 not probed on the board (picture not run, newest KVM rehearsal failed 2026-12-08 08:43 UTC; CRC case not run, O1 approval absent); scaler layers on other variants open (public reference manual not read) |
| R2d | **Alpha** restrictions (plane alpha, premultiplication) | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) Q2 (straight alpha on plane 42 from the output CRC); [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (alpha 0..65535, no `pixel blend mode` property); [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md); [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md) and [`stm32mp257-ltdc-crc-session-2026-11-30.md`](stm32mp257-ltdc-crc-session-2026-11-30.md) (Q1 `--plane-alpha 32768` not run). Host tests: `crates/composition-drm/tests/stm32_ltdc_profile.rs`, `crates/composition-drm/tests/stm32_ltdc_blend_claims.rs`, `crates/composition-ffi/tests/stm32mp257_plane_alpha.rs`, `crates/composition-core/tests/stm32mp257_core_alpha.rs` (core only, no DRM) | observed 2026-11-27 (CRC); observed 2026-11-28 (properties); read from source (blend); the formula is inferred; host test, not measured (claim, C API and core tests) | partial: measured by the 2026-11-27 CRC only; the picture check (Q1, `--plane-alpha 32768`) is not run (newest KVM rehearsal failed 2026-12-08 08:43 UTC) and its CRC case is not run (O1 approval absent) |
| R2e | **Transform** restrictions (part of the plane restrictions) | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) Q6 and Q10; [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md); [`stm32mp257-plane34-rotation-defect.md`](stm32mp257-plane34-rotation-defect.md); [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md), [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md) and [`stm32mp257-ltdc-crc-session-2026-11-30.md`](stm32mp257-ltdc-crc-session-2026-11-30.md) (Q6 on planes 34, 42, 49 not run). Host tests: `crates/composition-drm/tests/stm32_ltdc_rotation_profile.rs`, `crates/composition-fake/tests/stm32mp257_transform_combos.rs` | observed 2026-11-27 (what commits or is refused); read from source (90/270 path, `rotation-memory`); host test, not measured (rotation profile, transform combos) | partial: 180 and reflections commit but give an unstable CRC; 90/270 pass TEST_ONLY against what the source says; no picture (newest KVM rehearsal failed 2026-12-08 08:43 UTC); CRC cases not run (O1 approval absent) |
| R2f | The profile the planner uses encodes these restrictions | [`stm32mp257-profile-evidence.md`](stm32mp257-profile-evidence.md) (one row per `Stm32Ltdc` claim); [`stm32mp257-ltdc-board.md`](stm32mp257-ltdc-board.md). Host tests: `crates/composition-drm/tests/stm32_ltdc_profile.rs`, `stm32_ltdc_zpos_claims.rs`, `stm32_ltdc_blend_claims.rs`, `stm32_ltdc_format_claims.rs`, `stm32_ltdc_plane_select.rs`, `stm32_ltdc_rotation_profile.rs` (all in `crates/composition-drm/tests/`) | mixed per row, as tagged in the ledger; host test, not measured (the tests pin the profile, not hardware) | partial: claims that need a picture are marked not yet supported |
| R3 | **Framebuffer memory accessibility** | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) (CMA 128 MiB; 16 buffers cannot be allocated, the limit is memory, not the driver); [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (LINEAR only; reserved-memory nodes for the secure layer and rotation; no `rotation-memory` property seen; memory bandwidth property not seen in `ltdc.c`); [`stm32mp257-ltdc-memory-source.md`](stm32mp257-ltdc-memory-source.md) (GEM DMA only, no IOMMU, 32-bit DMA mask, dumb-buffer pitch rounded to 128 bytes but no pitch or address check in `ltdc.c`, framebuffer limit 2048x2048, reserved regions for the secure layer and rotation); [`stm32mp257-ltdc-modifier-source.md`](stm32mp257-ltdc-modifier-source.md) (LINEAR is the only modifier, `fb_create` is `drm_gem_fb_create`); [`stm32mp257-gpu-export-source.md`](stm32mp257-gpu-export-source.md) (galcore exports render-node dma-bufs with no modifier; contiguity and cache attributes are the copy risks; closed userland not read); [`stm32mp257-nv12-producers-source.md`](stm32mp257-nv12-producers-source.md) (DCMIPP main pipe and VDEC write NV12 into contiguous memory; 16-byte alignment only warned on); [`stm32mp257-m33-display-short.md`](stm32mp257-m33-display-short.md) (RIFSC layer split between the A35 and the M33, from an ST wiki page for the EV1 board); [`stm32mp257-ltdc-rif-source.md`](stm32mp257-ltdc-rif-source.md) (RIF ids 80, 119, 120, 121; on the DK every LTDC resource is non-secure and unprivileged in OP-TEE's RIF file, so Linux owns all three layers; OP-TEE's secure-layer LTDC driver is disabled on the DK; two `no-map` reserved regions for the secure layer and rotation) | observed 2026-11-27 (CMA, allocation limit); observed 2026-11-28 (DT nodes, RIF ids on the nodes, three planes); read from source (rotation memory; LTDC memory path, alignment and modifiers, read 2026-11-29 at one pinned commit of the ST tree; GPU export from the `gcnano-binaries` driver source; NV12 producers; M33 layer ownership from a public ST wiki page, partly summarised; DK RIF configuration from the OP-TEE, TF-A and ST Linux pins named in the RIF note, 2026-11-30); inferred (contiguity as a consequence; that LTDC accepts an imported dma-buf only as one contiguous range; that a misaligned buffer would be programmed as-is; the copy risks before scanout; the meaning of the RIF fields and the secure-layer design) | partial: dumb-buffer allocation observed; source reads cover GPU dma-buf import and export, pitch and address alignment, RIFSC layer ownership for the EV1 case and the DK RIF configuration (Linux owns all three layers, read from source and inferred, observed only as far as three planes exist). Still open: no board test of an imported GPU or NV12 buffer, DRM core and GEM helper behaviour not read, no LTDC cache or coherency note beyond the DMA mask, closed GPU userland not read |
| R4 | **Synchronization semantics** | [`stm32mp257-ltdc-sync-source.md`](stm32mp257-ltdc-sync-source.md) (flip event armed in `atomic_flush`, completed on the line interrupt; registers latch at vertical blanking); [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md); [`stm32mp257-ltdc-async-source.md`](stm32mp257-ltdc-async-source.md) (no `atomic_async_check` or `atomic_async_update`, no driver `commit_tail`: the engine must not depend on async page flips); [`stm32mp257-ltdc-fence-source.md`](stm32mp257-ltdc-fence-source.md), [`stm32mp257-ltdc-vblank-source.md`](stm32mp257-ltdc-vblank-source.md), [`stm32mp257-ltdc-flip-event-timing-source.md`](stm32mp257-ltdc-flip-event-timing-source.md), [`stm32mp257-ltdc-underrun-source.md`](stm32mp257-ltdc-underrun-source.md) (fences, flip event and shadow-register reload, underrun and transfer-error path); [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md), [`stm32mp257-ltdc-debugfs-source.md`](stm32mp257-ltdc-debugfs-source.md) (only the DRM-core CRC files exist); [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) (A2: 1800 commits, 1800 latched, 3598 released); `stm32mp257-board-scenarios-2026-11-28-trace.md`. Host tests: `crates/composition-fake/tests/stm32mp257_scenarios.rs` | read from source (sync, recovery; async at mainline v6.18, DRM core behaviour inferred; fences, vblank, flip-event timing and underrun 2026-11-29, no timing measured; CRC and debugfs 2026-11-28 and 2026-11-29); observed 2026-11-28 (commit, latch and release counts, A6 FAIL) and 2026-12-08 (A6 PASS in [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md): master loss reported, no buffer held beyond the last latched frame, a new run latched 177 commits); the line-interrupt position and the MP25 reload path are inferred in the sync document; host test, not measured (scenarios) | partial: counts recorded; A6 recovery FAILed on the board on 2026-11-28 and PASSed on 2026-12-08 (observed, one run each); vblank position inferred |
| R5 | **Testable board configuration** | [`stm32mp257-session-c-runbook.md`](stm32mp257-session-c-runbook.md); [`stm32mp257-ltdc-crc-runbook.md`](stm32mp257-ltdc-crc-runbook.md); [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) and the `--trace` run (A1-A6 with the repository's runner; Weston stopped for the run and `is-active` printed `active` twice afterwards); [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc); [`observed/stm32mp257-crc-probe-2026-11-28.md`](observed/stm32mp257-crc-probe-2026-11-28.md) (`crc/control` and `crc/data` present, read-only probe); [`stm32mp257-ltdc-writeback-source.md`](stm32mp257-ltdc-writeback-source.md) (no writeback connector, so no in-kernel frame readback besides CRC); [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md), [`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md) and [`stm32mp257-ltdc-crc-session-2026-11-30.md`](stm32mp257-ltdc-crc-session-2026-11-30.md) (the picture and CRC routes, not run). Host tests: `crates/composition-fake/tests/stm32mp257_scenarios.rs` | observed 2026-11-28 (the runs, the restore, the KVM failures, the CRC files); observed 2026-11-30 (session D capture failure at 03:07 UTC; CRC session C0 passed, then stopped at O1); observed 2026-12-08 (seventh KVM rehearsal failed); read from source (writeback, 2026-11-29); host test, not measured (scenarios) | partial: the harness runs over ssh; the KVM picture path failed in every recorded rehearsal (MCP HTTP 404), and the CRC route is not run because O1 approval is absent, so no pixel-level check exists |
| R6 | Document **before** implementing: a design and a profile ledger precede the `Stm32Ltdc` profile claims | [`design/stm32mp257-backend.md`](design/stm32mp257-backend.md); [`stm32mp257-profile-evidence.md`](stm32mp257-profile-evidence.md) | inferred (the order of work is read from the documents' dates); open questions are listed in the design's §7 | partial: R1-R5 state which parts are still open |
| R7 | Hardware verification (the list's condition) of the pictures | [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md) (Q1, Q6, NV12 colours and plane 34 scaling all "not run"); [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md) (the retry: capture failed 2026-11-30 03:07 UTC, no case run); [`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md) (rehearsals up to 2026-12-08, all failed); [`stm32mp257-ltdc-crc-session-2026-11-30.md`](stm32mp257-ltdc-crc-session-2026-11-30.md) (CRC cases not run, O1 approval absent); [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) | observed 2026-11-28 (the gate failed at each rehearsal); observed 2026-11-30 (session D gate failed; CRC session stopped at O1); observed 2026-12-08 (seventh rehearsal failed) | open: pictures not run (newest KVM rehearsal failed 2026-12-08 08:43 UTC); CRC cases not run (O1 approval absent) |

## Open points that keep rows partial

- Q1 pixel colours, Q6 transforms on planes 34, 42 and 49, NV12 colours on
  plane 42 and plane 34 scaling: pictures not run, because the newest KVM
  rehearsal, 2026-12-08 08:43 UTC, failed (as did session D at 2026-11-30
  03:07 UTC, [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md))
  and no rehearsal has succeeded
  ([`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md)); CRC cases not
  run, because O1 approval is absent
  ([`stm32mp257-ltdc-crc-session-2026-11-30.md`](stm32mp257-ltdc-crc-session-2026-11-30.md))
  (R2a to R2e, R5, R7).
- Scaler capability per layer on other variants: public reference manual
  (RM0457) not read; the attempt is recorded in
  [`stm32mp257-rm0457-ltdc-scaling.md`](stm32mp257-rm0457-ltdc-scaling.md)
  (R2c).
- Framebuffer memory beyond dumb buffers: the GPU export path, alignment
  limits, the M33 layer split and the DK RIF ownership are read from source
  (R3), but no board test imports a GPU or NV12 buffer, and LTDC cache and
  coherency have no merged note.
- A second simultaneous output: read from source only; WP5-07 is blocked by
  hardware and driver on the DK (R1).
- A6 display recovery: FAIL on the board in the recorded run (R4).
- Pointer, newer than the lines above (observed 2026-12-08): the newest
  `## KVM rehearsal` section of
  [`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md) (2026-12-08
  08:43 UTC) gives the verdict "capture fails", so the picture items stay
  not run. The A1-A6 `--trace` rerun in
  [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)
  (observed 2026-12-08) has A5 PASS and A6 PASS; A4 FAILs
  ("buffer 2 released after the revocation but was not on screen"), a
  harness defect reported there and owned by plan 461 (`tools/drm-harness/**`),
  not fixed here. That file's `host_start=` lines read 2026-12-05 because
  the board clock is not NTP-synchronised; the host times are in the file.
  The A6 FAIL above is the earlier record, superseded by this A6 PASS.

## History of this file

- 2026-11-29: first version.
- 2026-11-30: a section "Evidence merged since the first version" listed the
  source notes and host tests merged after the first version.
- 2026-12-08: that section was folded into the rows above (R1, R2a-R2f, R3,
  R4, R5) and the open points; the picture and CRC status was added from the
  session D and CRC session files. No status was upgraded by the fold; R3's
  RIF point is closed by the merged RIF note
  ([`stm32mp257-ltdc-rif-source.md`](stm32mp257-ltdc-rif-source.md)).
- 2026-12-08: the picture and CRC status, rows R0, R2a-R2e, R5 and R7 and the
  open points now name the 2026-12-08 08:43 UTC KVM rehearsal as the newest
  capture failure (session D, 2026-11-30 03:07 UTC, is the earlier one).
  Pictures stay not run; no other claim changed.

Other STM32MP257 model tests not named above are listed in the index
[`stm32mp257-README.md`](stm32mp257-README.md); they are host tests, not
measured, in the same sense.

**None of this counts toward M1, M2 or M3.** It is portability evidence, and
no host test in it is a hardware result.
