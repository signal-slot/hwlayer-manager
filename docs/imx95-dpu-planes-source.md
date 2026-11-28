# i.MX95 display driver planes in NXP linux-imx: source read (incomplete)

Date: 2026-11-29. **Status: the driver source of linux-imx was not read.** The shallow clone and the raw-file fetch of `lf-6.6.52-2.2.2` were refused in this session (the network commands needed an approval that was not available, 2026-11-29). So every "driver source value" cell below that would come from linux-imx is **not read**. Nothing here is observed on a board, and nothing is claimed about the board image's kernel except as tagged **inferred**.

This is the doc the item `imx95-dpu-planes-read` asked for. It pins the tag and records what is known, so that a rerun only has to clone and fill the table.

## 1. Pinned tag

| Item | Value | Tag |
| --- | --- | --- |
| Repository | <https://github.com/nxp-imx/linux-imx> | n/a |
| Tag | `lf-6.6.52-2.2.2` (annotated tag object `f9a8e33f5cde3e96a57569e9dfa70481fe688943`) | observed (`git ls-remote`, 2026-11-29) |
| Commit | `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (peeled `^{}` entry of the tag) | observed (`git ls-remote`, 2026-11-29) |
| Why this tag | The BSP kernel is `6.6-2.2.x` ([toradex-weston-recipe-source.md](toradex-weston-recipe-source.md) names branch `toradex_6.6-2.2.x-imx`, BSP 7.8.0; [imx95-board.md](imx95-board.md) says NXP kernel 6.6). `lf-6.6.52-2.2.2` is the newest `lf-6.6.*` tag in `git ls-remote` (2026-11-29). The board image's kernel is a Toradex tree (see section 3), so the match is **inferred** | inferred |
| Clone | `git clone --depth 1 --branch lf-6.6.52-2.2.2`: refused, not run | not read |
| Driver path | expected `drivers/gpu/drm/imx/dpu95/` (named by [imx95-display-clocks.md](imx95-display-clocks.md), which lists `dpu95-{core,drv,crtc,kms,framegen}.c` at this tag); the `compatible` string was not grepped | not read |

Earlier docs name the same tag and commit (`imx95-display-clocks.md`, `imx95-display-handover.md`); those cite individual raw files for clocks and handover, not plane code.

## 2. Constraints encoded by `DriverProfile::Imx95Dpu`

Listed from `crates/composition-drm/src/profile.rs` (the variant's doc comment and the `apply` arm), read 2026-11-29 and not edited:

| # | Constraint | `profile.rs` value |
| --- | --- | --- |
| C1 | Planes per output | six (primary + five overlays), all alike |
| C2 | Shared fetch/blend pool | resource group `ANY`, capacity 6, over all planes |
| C3 | YCbCr or scaled layer | group `SCALED ∪ YUV`, capacity 4 (FetchYUV units) |
| C4 | Horizontal scaler | group `SCALED_H`, capacity 1 |
| C5 | Vertical scaler | group `SCALED_V`, capacity 1 (absent on silicon revision 1.x; profile assumes revision 2.0) |
| C6 | Upscale limit | `max_upscale = 2048 << 16` |
| C7 | Downscale limit | `max_downscale = 1 << 16` (none) |
| C8 | Source size | `max_source` 8192x8192 on every non-cursor plane (scaled-source limit 2048 stated as not modelled) |
| C9 | Scaling on planes | every non-cursor plane |
| C10 | Not modelled (stated in the doc comment) | 2048 scaled-source limit, even source coordinates for subsampled formats, off-screen destinations, BT.709 full range on YCbCr, bottom plane forced opaque, units bound to the other stream |

Left to KMS, not set by the profile: formats, modifiers, zpos, alpha, blend modes, rotation (none of these is in `profile.rs` for this variant).

`crates/composition-ffi/tests/advise_profiles.rs` restates C1–C9 in `imx95()` (six planes, `scaling = (2048 << 16, 1 << 16)`, `max_source = (8192, 8192)`, groups `(ANY, 6)`, `(SCALED_H|SCALED_V|YUV, 4)`, `(SCALED_H, 1)`, `(SCALED_V, 1)`), read 2026-11-29. It agrees with `profile.rs` on every value above.

## 3. Comparison against driver source

Column "driver source value (linux-imx `lf-6.6.52-2.2.2`)" is **not read** in every row. The last column gives the verdict against linux-imx; the final column adds what the repository already holds from a *different* tree (Toradex `linux-toradex`, kernel 6.6.157, commit `64f85d65c112`), as recorded in [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) (read from source there on 2026-11-28; **not re-read here**, quoted as that doc states it).

| constraint | profile.rs value | driver source value (linux-imx `lf-6.6.52-2.2.2`) | agree / differ / not found | Toradex 6.6.157 read (other doc, not re-read) |
| --- | --- | --- | --- | --- |
| C1 planes per output | 6 | not read | not read | 7 planes in total (2 primaries + 5 overlays), one CRTC sees primary + 5 overlays = 6; agrees |
| C2 shared pool | `ANY` capacity 6 | not read | not read | `lb[6]` shared by both streams; agrees |
| C3 YUV/scaled units | capacity 4 | not read | not read | FetchYUV x4 carry the scaler/YUV caps, FetchLayer x2 mask 0 (the 0 is inferred there); agrees |
| C4 horizontal scaler | 1 | not read | not read | one `hs` in the shared group; agrees |
| C5 vertical scaler | 1, revision 2.0 assumed | not read | not read | one `vs`, only when the SoC is not revision 1.0/1.1; agrees, revision of the board only inferred |
| C6 upscale | 2048x | not read | not read | `min_scale = 1/2048`; agrees |
| C7 downscale | none | not read | not read | `max_scale = DRM_PLANE_NO_SCALING`; agrees |
| C8 `max_source` | 8192x8192 | not read | not read | 8192 unscaled; 2048 per axis when scaled; the one-axis case gets 8192. profile.rs states the 2048 limit is not modelled: consistent |
| C9 scaling planes | all non-cursor | not read | not read | same limits on all planes; no cursor plane; agrees |
| formats | not set (KMS) | not read | not read | 13 formats, one list; linear modifier only |
| zpos | not set (KMS) | not read | not read | mutable, 0..5 |
| alpha / blend modes | not set (KMS) | not read | not read | plane alpha; None / Pre-multiplied / Coverage |
| rotation | not set (KMS) | not read | not read | no rotation property |
| plane size/position limits | not modelled beyond C8 | not read | not read | `can_position = true`; source alignment rules for subsampled formats; mode max 8192x8192 |
| cursor plane | exempt from C8, C9 | not read | not read | no cursor plane |

Result: **no row could be compared against linux-imx**; there is no `differ` or `agree` verdict in this doc. Against the other tree, the repository's own read found no disagreement with C1–C9 beyond what `profile.rs` already declares not modelled. That is not evidence about linux-imx: NXP's tree and Toradex's tree may differ, and the two were not diffed.

## 4. What is not known

- Whether `drivers/gpu/drm/imx/dpu95/` at `lf-6.6.52-2.2.2` registers the same planes, formats, limits and properties as the Toradex tree: **not read**.
- The `compatible` string and where it is matched: **not read**.
- Behaviour on the board image: **not measured**. The board's kernel is `6.6.157-7.8.0` per [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) (from the board, as that doc records), a Toradex tree rather than this NXP tag, so any link from this tag to the board is **inferred**.

## 5. To finish this read

1. `git clone --depth 1 --branch lf-6.6.52-2.2.2 https://github.com/nxp-imx/linux-imx <dir>` and check `git rev-parse HEAD` equals the commit in section 1.
2. `grep -rn 'imx95\|dpu95' drivers/gpu/drm/imx/ --include=Makefile --include=Kconfig` and `grep -rn 'compatible' drivers/gpu/drm/imx/dpu95/dpu95-drv.c` for the path and compatible string.
3. Read `dpu95-plane.c`, `dpu95-kms.c`, `dpu95-core.c`, `dpu95-crtc.c`, `dpu95-drv.h`, `dpu95.h` for the rows of section 3, with `file:function` references, and tag each `read from source (date, linux-imx lf-6.6.52-2.2.2 5a0a5e71d2bd)`.
4. Replace each "not read" cell with agree / differ / not found.
