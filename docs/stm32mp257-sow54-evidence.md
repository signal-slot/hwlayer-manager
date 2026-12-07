# STM32MP257F-DK: SoW §5.4 requirements mapped to the merged evidence

Written 2026-11-29 from the integration tip only; refreshed 2026-11-30 (see
"Evidence merged since the first version"). This file records no new
observation: every date below is the date of the cited document, which this
file only points at. Nothing was run on a board for it.

This is **portability evidence only**. It counts toward neither M1, M2 nor M3.

SoW §10 is a different section and is not covered here.

## Tags and statuses

- Tag "observed 2026-11-28" (or the date on the row): seen on the STM32MP257F-DK (kernel 6.6.129) and
  recorded in the cited document.
- **read from source**: stated by ST's kernel tree, as read in the cited
  document.
- **inferred**: concluded, neither seen nor stated.
- **host test, not measured**: a test on the fake backend, the core or the
  profile. It shows what the software does with a model typed in from the
  observed topology. It is never hardware evidence.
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

## Requirement rows

| # | §5.4 requirement | Merged docs and tests | Evidence type | Status |
|---|---|---|---|---|
| R0 | Candidate target, dependent on board availability (the board exists and was used; the STM32MP257 is not a named candidate) | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc), [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) | observed 2026-11-28 (board used over ssh, kernel 6.6.129) | partial: board available; hardware verification of the picture items is open (R7) |
| R1 | Document the SoC's **actual display topology** | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (one CRTC, one connector `HDMI-A-1`, planes 34 Primary, 42 and 49 Overlay); [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) (Q8 other outputs, DSI and LVDS device-tree nodes, loaded modules); [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md); [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc); [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md) | observed 2026-11-28 (planes, CRTC, connector, DT nodes); read from source (layer count, variants, two-output reading) | covered for the HDMI route on this board; a second simultaneous output is read from source only, never run |
| R2a | Plane types and **z-order** restrictions | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (zpos mutable 0..2); [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) Q5 (crossed zpos commits and the hardware follows it); [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md); `crates/composition-drm/tests/stm32_ltdc_profile.rs`; `crates/composition-fake/tests/stm32mp257_advise.rs` | observed 2026-11-27 (Q5, CRC); observed 2026-11-28 (properties); read from source (blend) | covered for zpos writes; the picture check of the order (Q1) is open (R7) |
| R2b | **Pixel format** restrictions | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (21, 25 and 17 formats per plane, LINEAR only); [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) Q9 (NV12 commits on plane 42 at 1:1, refused on 49 and when scaled; colours not judged); [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md); `crates/composition-fake/tests/stm32mp257_formats.rs`; `crates/composition-drm/tests/stm32_ltdc_profile.rs` | observed 2026-11-27 and 2026-11-28 (lists, commits); read from source (YUV paths); the model tests are inferred | partial: placement and commit covered; NV12 colours (COLOR_ENCODING, COLOR_RANGE) never seen on a picture |
| R2c | **Scaling** restrictions | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) Q3 (plane 42 upscales to the mode size, plane 49 does not scale, nothing downscales, only `fifo_underrun_warning` grows); [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) Q4 (scaler layers per variant); [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md) (plane 34 scaling: not run) | observed 2026-11-27 (planes 42, 49); read from source (Q4: per-layer hardware register, no static table, no numeric cap); the per-variant claim is inferred | partial: plane 34 not probed; scaler layers on other variants open (public reference manual not read) |
| R2d | **Alpha** restrictions (plane alpha, premultiplication) | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) Q2 (straight alpha on plane 42 from the output CRC); [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (alpha 0..65535, no `pixel blend mode` property); [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md); `crates/composition-drm/tests/stm32_ltdc_profile.rs` | observed 2026-11-27 (CRC); observed 2026-11-28 (properties); read from source (blend); the formula is inferred | partial: measured by CRC only; the picture check (Q1, `--plane-alpha 32768`) is open |
| R2e | **Transform** restrictions (part of the plane restrictions) | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) Q6 and Q10; [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md); [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md) (Q6 pictures: not run) | observed 2026-11-27 (what commits or is refused); read from source (90/270 path, `rotation-memory`) | partial: 180 and reflections commit but give an unstable CRC; 90/270 pass TEST_ONLY against what the source says; no picture |
| R2f | The profile the planner uses encodes these restrictions | [`stm32mp257-profile-evidence.md`](stm32mp257-profile-evidence.md) (one row per `Stm32Ltdc` claim); `crates/composition-drm/tests/stm32_ltdc_profile.rs`; [`stm32mp257-ltdc-board.md`](stm32mp257-ltdc-board.md) | mixed per row, as tagged in the ledger; the test pins the profile, not hardware | partial: claims that need a picture are marked not yet supported |
| R3 | **Framebuffer memory accessibility** | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) (CMA 128 MiB; 16 buffers cannot be allocated, the limit is memory, not the driver); [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (LINEAR only; reserved-memory nodes for the secure layer and rotation; no `rotation-memory` property seen); [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (memory bandwidth property not seen in `ltdc.c`); [`stm32mp257-ltdc-memory-source.md`](stm32mp257-ltdc-memory-source.md) (GEM DMA only, no IOMMU, 32-bit DMA mask, dumb-buffer pitch rounded to 128 bytes but no pitch or address check in `ltdc.c`, framebuffer limit 2048x2048, reserved regions for the secure layer and rotation); [`stm32mp257-ltdc-modifier-source.md`](stm32mp257-ltdc-modifier-source.md) (LINEAR is the only modifier, `fb_create` is `drm_gem_fb_create`); [`stm32mp257-gpu-export-source.md`](stm32mp257-gpu-export-source.md) (galcore exports render-node dma-bufs with no modifier; contiguity and cache attributes are the copy risks; closed userland not read); [`stm32mp257-nv12-producers-source.md`](stm32mp257-nv12-producers-source.md) (DCMIPP main pipe and VDEC write NV12 into contiguous memory; 16-byte alignment only warned on); [`stm32mp257-m33-display-short.md`](stm32mp257-m33-display-short.md) (RIFSC layer split between the A35 and the M33, from an ST wiki page for the EV1 board) | observed 2026-11-27 (CMA, allocation limit); observed 2026-11-28 (DT nodes); read from source (rotation memory; LTDC memory path, alignment and modifiers, read 2026-11-29 at one pinned commit of the ST tree; GPU export from the `gcnano-binaries` driver source; NV12 producers; M33 layer ownership from a public ST wiki page, partly summarised); inferred (contiguity as a consequence; that LTDC accepts an imported dma-buf only as one contiguous range; that a misaligned buffer would be programmed as-is; the copy risks before scanout) | partial: dumb-buffer allocation observed; source reads now cover GPU dma-buf import and export, pitch and address alignment, and RIFSC layer ownership for the EV1 case. Still open: no board test of an imported GPU or NV12 buffer, DRM core and GEM helper behaviour not read, no LTDC cache or coherency note beyond the DMA mask, closed GPU userland not read, and RIF ownership on the DK has no merged source note |
| R4 | **Synchronization semantics** | [`stm32mp257-ltdc-sync-source.md`](stm32mp257-ltdc-sync-source.md) (flip event armed in `atomic_flush`, completed on the line interrupt; registers latch at vertical blanking); [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md); [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md); [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) (A2: 1800 commits, 1800 latched, 3598 released); [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md); `crates/composition-fake/tests/stm32mp257_scenarios.rs` | read from source (sync, recovery); observed 2026-11-28 (commit, latch and release counts, A6 FAIL); the line-interrupt position and the MP25 reload path are inferred in the sync document | partial: counts recorded; A6 recovery FAILs on the board; vblank position inferred |
| R5 | **Testable board configuration** | [`stm32mp257-session-c-runbook.md`](stm32mp257-session-c-runbook.md); [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) and the [`--trace` run](stm32mp257-board-scenarios-2026-11-28-trace.md) (A1-A6 with the repository's runner; Weston stopped for the run and `is-active` printed `active` twice afterwards); [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc); `crates/composition-fake/tests/stm32mp257_scenarios.rs` | observed 2026-11-28 (the runs, the restore, the KVM failures) | partial: the harness runs over ssh; the KVM picture path failed in every recorded rehearsal (MCP HTTP 404), so no pixel-level check exists |
| R6 | Document **before** implementing: a design and a profile ledger precede the `Stm32Ltdc` profile claims | [`design/stm32mp257-backend.md`](design/stm32mp257-backend.md); [`stm32mp257-profile-evidence.md`](stm32mp257-profile-evidence.md) | inferred (the order of work is read from the documents' dates); open questions are listed in the design's §7 | partial: R1-R5 state which parts are still open |
| R7 | Hardware verification (the list's condition) of the pictures | [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md) (Q1, Q6, NV12 colours and plane 34 scaling all "not run"); [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) | observed 2026-11-28 (the gate failed at each rehearsal) | open |

## Open points that keep rows partial

- Q1 pixel colours, Q6 transforms on planes 34, 42 and 49, NV12 colours on
  plane 42 and plane 34 scaling: not run, no picture (R2a to R2e, R7).
- Scaler capability per layer on other variants: public reference manual not
  read (R2c).
- Framebuffer memory beyond dumb buffers: the GPU export path, alignment
  limits and the M33 layer split are now read from source (R3), but no board
  test imports a GPU or NV12 buffer, and LTDC cache and coherency and RIF
  layer ownership on the DK have no merged note.
- A6 display recovery: FAIL on the board in the recorded run (R4).

## Evidence merged since the first version (2026-11-30)

Each row names the requirement it adds to and gives the tag the cited file
gives. No row changes a status above by itself; a row only says what is now
documented. Nothing was run on a board for this refresh.

### Source notes

| Req. | Note | What it adds | Tag |
|---|---|---|---|
| R3, R1 | [`stm32mp257-ltdc-rif-source.md`](stm32mp257-ltdc-rif-source.md) | RIF ids of the four LTDC resources (common 80, layers 119 and 120, rotator 121); on the DK every LTDC resource is non-secure and unprivileged in OP-TEE's RIF file, so Linux owns all three layers; OP-TEE has a secure-layer LTDC driver that is disabled on the DK; two `no-map` reserved regions exist for the secure layer and rotation. Closes the "RIF ownership on the DK has no merged note" point of R3 | read from source (OP-TEE, TF-A, ST Linux pins named in the note; 2026-11-30); the meaning of the RIF fields and the secure-layer design are inferred; the node ids and three planes are observed 2026-11-28 | 
| R1 | [`stm32mp257-dk-dt-display-source.md`](stm32mp257-dk-dt-display-source.md) | Display nodes (LTDC, DSI, ADV7535, LVDS) in the DK device tree at the ST 6.18 and 6.6 pins; mainline v6.18 has the DK file without the display graph | read from source 2026-11-30 (a blobless fetch of the commits); board kernel is 6.6.129, so the 6.18 reading is inferred for the board |
| R1, R5 | [`stm32mp257-dsi-host-source.md`](stm32mp257-dsi-host-source.md) (with [`stm32mp257-dsi-modeset-source.md`](stm32mp257-dsi-modeset-source.md)) | DSI host enable path, lanes, PLL and `mode_valid` limits, hand-off to the ADV7535 | read from source 2026-11-29; the host note carries its line numbers from the modeset note and re-read none, `adv7511_drv.c` and `drm_bridge.c` not read there |
| R2c | [`stm32mp257-ltdc-scale-check-source.md`](stm32mp257-ltdc-scale-check-source.md) | Scale bounds in `ltdc_plane_atomic_check` are open-coded comparisons; mainline v6.18 `ltdc.c` was fetched and read, the ST rows are citations of earlier notes | read from source (fetched, mainline) and read from source (cited, ST tree) |
| R2c | [`stm32mp257-rm0457-ltdc-scaling.md`](stm32mp257-rm0457-ltdc-scaling.md) | **Not read.** RM0457 was not opened (two guessed ST URLs returned HTTP 404). The per-layer `SCA` bit and scale limits stay open | not-read record 2026-11-29; the open rows are inferred. This does not close the "public reference manual not read" point |
| R4 | [`stm32mp257-ltdc-async-source.md`](stm32mp257-ltdc-async-source.md) | No `atomic_async_check` or `atomic_async_update`, no driver `commit_tail`: the engine must not depend on async page flips | read from source 2026-11-29 (mainline v6.18); DRM core behaviour is inferred |
| R4, R5 | [`stm32mp257-ltdc-fence-source.md`](stm32mp257-ltdc-fence-source.md), [`stm32mp257-ltdc-vblank-source.md`](stm32mp257-ltdc-vblank-source.md), [`stm32mp257-ltdc-flip-event-timing-source.md`](stm32mp257-ltdc-flip-event-timing-source.md), [`stm32mp257-ltdc-underrun-source.md`](stm32mp257-ltdc-underrun-source.md) | Explicit and implicit fences, flip-event and shadow-register reload, underrun and transfer-error path | read from source 2026-11-29; no timing measured |
| R4, R5 | [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md), [`stm32mp257-ltdc-debugfs-source.md`](stm32mp257-ltdc-debugfs-source.md) | The CRC readout as a picture-free pixel check, and the debugfs files the driver exposes (the driver registers none of its own; only the DRM-core CRC files exist, and they may be missing if a layer is RIF-secured). A CRC-based check could replace the picture path for R7 only if run; none was run for it | read from source (2026-11-28, 2026-11-29); the probe of the files on the board is folded into [`platform-capabilities.md` (STM32MP257, further board records)](platform-capabilities.md#stm32mp257-further-board-records-observed-2026-11-28-to-2026-11-30) (the note `observed/stm32mp257-crc-probe-2026-11-28.md` was deleted by commit `7a876efb`), observed 2026-11-28 |
| R5 | [`stm32mp257-ltdc-writeback-source.md`](stm32mp257-ltdc-writeback-source.md) | The ST driver directory has no writeback connector, so there is no in-kernel frame readback besides CRC; session C pictures need the KVM or the CRC route | read from source 2026-11-29 (`ltdc.c` and `drv.c` at the ST 6.6 pin; mainline partly summarised) |
| R1 | [`stm32mp257-wp5-07-precheck.md`](stm32mp257-wp5-07-precheck.md) | Q8 shows one connector, one encoder and one CRTC, so WP5-07 (a lease next to Weston) is **blocked by hardware and driver** on the DK as it stands; no-go for a board run | observed 2026-11-28 (Q8, quoted); read from source (one CRTC for the SoC, v6.18 pin, board kernel 6.6.129 so inferred for the board); the recommendation is inferred; repository read only |

### Host tests

All rows below are **host test, not measured**. A passing test shows what the
profile or the engine does with the modelled topology; it says nothing about
the hardware.

| Req. | Test | What it pins |
|---|---|---|
| R2a, R2f | `crates/composition-drm/tests/stm32_ltdc_zpos_claims.rs` | zpos range and mutability claims of `Stm32Ltdc` |
| R2d, R2f | `crates/composition-drm/tests/stm32_ltdc_blend_claims.rs` | blend and plane-alpha claims of `Stm32Ltdc` against the blend source note |
| R2b, R2f | `crates/composition-drm/tests/stm32_ltdc_format_claims.rs` | per-plane format claims |
| R2c, R2f | `crates/composition-drm/tests/stm32_ltdc_plane_select.rs` | plane selection for NV12, plane-34 scaling and alpha layers |
| R2e, R2f | `crates/composition-drm/tests/stm32_ltdc_rotation_profile.rs` | plane 34 rotation handling (see [`stm32mp257-plane34-rotation-defect.md`](stm32mp257-plane34-rotation-defect.md)) |
| R2e | `crates/composition-fake/tests/stm32mp257_transform_combos.rs` | combined transforms on planes 34, 42, 49 |
| R2b | `crates/composition-ffi/tests/stm32mp257_nv12.rs` | an NV12 layer through the C API on the modelled topology |
| R2d | `crates/composition-ffi/tests/stm32mp257_plane_alpha.rs` | layer opacity through the C API |
| R2d | `crates/composition-core/tests/stm32mp257_core_alpha.rs` | alpha and opaque layers on a three-plane core model (core only, no DRM) |
| R1 | `crates/composition-fake/tests/stm32mp257_two_output.rs`, `crates/composition-ffi/tests/stm32mp257_two_output.rs` | a hypothetical second output; it does not show the board can do it (see the WP5-07 row above) |

Notes on these tests: the existing test files named in the R2 and R4 rows
(`stm32_ltdc_profile.rs`, `stm32mp257_formats.rs`, `stm32mp257_scenarios.rs`)
are host tests in the same sense. The index
[`stm32mp257-README.md`](stm32mp257-README.md) lists the other model tests.

## Status after the refresh

- R3: the RIF ownership point is now covered by a source note (the Linux layer
  ownership on the DK is read from source and inferred; observed only as far
  as three planes exist). The other open points of R3 stay open.
- R2c: the plane-34 scale check is read from source; RM0457 is still not read.
- R1: WP5-07 is blocked by hardware and driver; the second output is not run.
- R7 and the picture items are unchanged by this refresh.

**None of this counts toward M1, M2 or M3.** It is portability evidence, and
no host test in it is a hardware result.

The SoW §10 mapping is in [`stm32mp257-sow10-evidence.md`](stm32mp257-sow10-evidence.md).
