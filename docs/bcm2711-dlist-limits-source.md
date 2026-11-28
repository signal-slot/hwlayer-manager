# BCM2711 HVS5: dlist memory, words per plane, planes per frame

HVS5 counterpart of the BCM2712 dlist read. It answers the dlist and plane-count part of HVS
question Q5 in `hvs-backend-design.md` §7 for BCM2711 (reTerminal CM4), with a `file:line` for every
number, and compares the numbers with the recorded debugfs of the board. The earlier read without
line numbers is [vc4-hvs-dlist-source.md](vc4-hvs-dlist-source.md); this doc pins its HVS5 figures.

Tags: **read from source** (with `file:line`), **inferred** (derived), and, for the debugfs
recordings, the tag "observed" with the recording's date 2026-11-28. Nothing here was run on a board
in this item.

## 1. Source and recordings

- Tree: `raspberrypi/linux`, branch `rpi-6.18.y`, commit `16ae2649dcfadf9d81445b1177a3191efa3cb82e`,
  directory `drivers/gpu/drm/vc4/`.
  Link: <https://github.com/raspberrypi/linux/tree/16ae2649dcfadf9d81445b1177a3191efa3cb82e/drivers/gpu/drm/vc4>
  (read from source, 2026-11-29). Files read: `vc4_hvs.c`, `vc4_plane.c`, `vc4_crtc.c`, `vc4_kms.c`,
  and the constants in `vc4_drv.h` and `vc4_regs.h`. They were downloaded by raw URL at that commit
  on 2026-11-29. Every `file:line` below is a line of that commit. `vc4->gen == VC4_GEN_5` is HVS5
  (BCM2711); the gen-to-SoC mapping is inferred from `hvs-backend-design.md`.
- Recordings (read-only): `crates/composition-drm/tests/data/bcm2711/debugfs-2026-11-28-hvs_dlist_allocs.txt`
  and `debugfs-2026-11-28-hvs_dlists.txt`, from the reTerminal CM4, kernel `6.12.47+rpt-rpi-v8`,
  idle board, observed 2026-11-28.
- The board kernel is 6.12.47, the source is 6.18.y. Whether the dlist code is the same in both is
  HVS Q7 and is not settled here (inferred). Section 5 is only as good as that assumption.

## 2. Dlist memory and its allocation

| Fact | Value | Where | Tag |
|---|---|---|---|
| HVS5 dlist window | `SCALER_DLIST_SIZE` = 0x4000 bytes = 4096 words | `vc4_regs.h:549` | read from source |
| HVS5 dlist base | `hvs->dlist = hvs->regs + SCALER5_DLIST_START` (0x4000) for gen >= 5 | `vc4_regs.h:551`, `vc4_hvs.c:2227` | read from source |
| Bootloader reserve | `HVS_BOOTLOADER_DLIST_END` = 32 words | `vc4_regs.h:1079` | read from source |
| Allocator range (gen 4 and 5) | `dlist_start` = 32, `dlist_size` = 4096 - 32 = 4064 words | `vc4_hvs.c:1641-1642`, `drm_mm_init` at `vc4_hvs.c:1670` | read from source; the sum 4064 is inferred |
| Second `drm_mm_init` | the same range 32 and 4064 is set again for every generation | `vc4_hvs.c:1682-1684` | read from source; same numbers on HVS5, so no effect (inferred) |
| Size of one filter kernel | `VC4_KERNEL_DWORDS` = 11 words | `vc4_hvs.c:447` | read from source |
| Permanent kernels | two (Mitchell-Netravali, nearest neighbour), allocated from `dlist_mm` at bind: 22 words | `vc4_hvs.c:487`, `vc4_hvs.c:2241-2247` | read from source; 22 is inferred |
| Words left for frames | 4064 - 22 = 4042 | n/a | inferred |

How it is allocated per CRTC:

- There is one allocator for the whole HVS, not one per channel or CRTC: a single
  `hvs->dlist_mm` (`vc4_hvs.c:1670`). `HVS_NUM_CHANNELS` is 3 (`vc4_drv.h:330`). The channel is only
  recorded in `alloc->channel` (`vc4_hvs.c:671`, read from source). So there is no per-CRTC quota
  (inferred).
- The block is allocated in the CRTC's atomic check. `vc4_hvs_atomic_check` sums
  `vc4_plane_dlist_size()` over all plane states of the CRTC (`vc4_hvs.c:1161-1169`; the getter is
  `vc4_plane.c:2530`), adds one word for `SCALER_CTL0_END` (`vc4_hvs.c:1172`) and calls
  `vc4_hvs_alloc_dlist_entry` (`vc4_hvs.c:1176`). `vc4_crtc.c:771` calls the HVS check from the CRTC
  atomic check. All read from source.
- Flush writes the planes in zpos order, then `SCALER_CTL0_END`, and warns if the length differs
  from the block size (`vc4_hvs.c:1351`, `vc4_hvs.c:1355`; read from source).
- A block that was never programmed is freed at once. A programmed one goes on
  `stale_dlist_entries` (`vc4_hvs.c:720`) and is freed by `vc4_hvs_dlist_free_work` when the FIFO
  frame counter has moved on (`vc4_hvs.c:810`). The CRTC state destroy marks the block stale
  (`vc4_crtc.c:1155`). All read from source. So during a flip a CRTC holds its old and new block
  (inferred).

## 3. Dlist words per plane (HVS5)

The count is `vc4_state->dlist_count`, returned by `vc4_plane_dlist_size` (`vc4_plane.c:2530`) and
built by the gen-5 branch of `vc4_plane_mode_set` (`vc4_plane.c:1782-1950`). Each
`vc4_dlist_write` adds one word (`vc4_plane.c:487`; the counter at `vc4_plane.c:469-484`).
`N` is `fb->format->num_planes`.

| Part | Words | Where | Tag |
|---|---|---|---|
| CTL0 | 1 | `vc4_plane.c:1784` | read from source |
| POS0 | 1 | `vc4_plane.c:1797` | read from source |
| CTL2 | 1 | `vc4_plane.c:1810` | read from source |
| POS1, only if `!is_unity` | 1 | `vc4_plane.c:1819` | read from source |
| POS2 | 1 | `vc4_plane.c:1828` | read from source |
| POS3 (context) | 1 | `vc4_plane.c:1835` | read from source |
| Pointers | `N` | `vc4_plane.c:1846-1850` | read from source |
| Pointer contexts | `N` | `vc4_plane.c:1853-1854` | read from source |
| Pitches | `N` (word 0, then words 1..N-1) | `vc4_plane.c:1856-1873` | read from source |
| Colour-space words, only if `is_yuv` | 3 | `vc4_plane.c:1875-1890` | read from source |
| LBM base slot, only if any vertical scaling | 1 | `vc4_plane.c:1899-1905` | read from source |
| Scaling parameters, channel 1 (only if `N > 1`) then channel 0 | see below | `vc4_plane.c:1907-1913` | read from source |
| PPF kernel pointers, once, if any channel uses PPF | 4 | `vc4_plane.c:1917-1945` | read from source |
| Own end word | 0 (the CRTC block carries it) | `vc4_hvs.c:1172` | read from source |

Scaling words per channel (`vc4_plane.c:1005-1031`, read from source): horizontal PPF 1,
vertical PPF 2 (parameter plus context word), horizontal TPZ 2, vertical TPZ 3.

When a channel is PPF or TPZ: `vc4_get_scaling_mode` (`vc4_plane.c:329-340`) returns NONE at 1:1,
TPZ for a source of one pixel or less, PPF if `3 * dst >= 2 * src`, else TPZ. For planar YUV,
horizontal and vertical scaling of channel 1 is forced to PPF even at 1:1 (`vc4_plane.c:656-665`),
and PPF replaces TPZ upscales for YUV or a fractional source start (`vc4_plane.c:673-686`). YUV444
at unity forces horizontal PPF on luma and clears `is_unity` (`vc4_plane.c:1487-1494`).
All read from source.

### Results (inferred from the rules above)

Unscaled header = CTL0, POS0, CTL2, POS2, POS3 = 5 words; scaled adds POS1 = 6.

| Plane class | Words | Working |
|---|---|---|
| Linear RGB, unscaled, integer source position | **8** | 5 + 3 |
| RGB, scaled, horizontal TPZ only (smallest scaled) | 11 | 6 + 3 + 2 |
| RGB, horizontal and vertical TPZ | 15 | 6 + 3 + 1 LBM + 2 + 3 |
| RGB, horizontal and vertical PPF | 17 | 6 + 3 + 1 + 1 + 2 + 4 |
| RGB, largest (one axis PPF, one TPZ, kernels) | 18 | 6 + 3 + 1 LBM + 8 |
| NV12-type YUV (`N` = 2), unscaled | **22** | 5 + 6 + 3 CSC + 1 LBM + 3 chroma PPF/PPF + 4 kernels |
| NV12-type YUV, scaled, largest | 29 | 6 + 6 + 3 + 1 + 13 |
| YUV444 (`N` = 3), unscaled | **27** | 6 + 9 + 3 + 1 + 3 chroma + 1 luma H-PPF + 4 |
| Three-plane YUV, largest | 32 | 6 + 9 + 3 + 1 + 13 |

A plane with zero source or destination size returns before the LBM allocation and writes no
extra state (`vc4_plane.c:2482-2484`); a disabled plane has `dlist_count` 0 (`vc4_plane.c:2461`,
`vc4_plane.c:2464-2476`). The CRTC still adds its end word (read from source). SAND modifiers only
change the tiling field and a pitch value, not the word count (inferred from `vc4_plane.c:1782-1950`
having no tiling-dependent `vc4_dlist_write`).

## 4. Plane count per CRTC and per frame

Planes the kernel creates (read from source):

- One primary per CRTC (`vc4_crtc.c:1487`).
- `VC4_NUM_OVERLAY_PLANES` = 16 overlays, shared by the non-writeback CRTCs (`vc4_plane.c:2924`,
  loop `vc4_plane.c:2956`), and `VC4_NUM_TXP_OVERLAY_PLANES` = 32 overlays for the writeback CRTC
  (`vc4_plane.c:2925`).
- One cursor plane per CRTC (`vc4_plane.c:2991`).
- zpos range of overlays 1 to 17, cursor at 17 (`vc4_plane.c:2966-2968`, `vc4_plane.c:2995-2999`).

The kernel's own comment says the limit is the HVS memory and the smallest plane size, and that the
exposed count is arbitrary (`vc4_plane.c:2947-2954`, read from source).

Per frame, using 4042 usable words and the one end word per CRTC (all inferred):

| Case | Words | Fits in 4042 |
|---|---|---|
| One CRTC, primary + 16 shared overlays + cursor = 18 unscaled RGB planes | 18 x 8 + 1 = 145 | yes |
| One CRTC, 16 largest three-plane YUV planes | 16 x 32 + 1 = 513 | yes |
| One CRTC, only the dlist as limit, unscaled RGB | (4042 - 1) / 8 = 505 planes | n/a |
| One CRTC, only the dlist as limit, YUV444 | (4042 - 1) / 27 = 149 planes | n/a |
| Writeback CRTC with 1 + 32 + 1 unscaled RGB planes | 34 x 8 + 1 = 273 | yes |
| Three CRTCs at 16 largest YUV planes with the old block still stale | 3 x 2 x 513 = 3078 | yes (76 %) |

So the dlist does not limit the planes a frame can use on HVS5 (inferred). Per CRTC the plane
count is bounded by what the kernel creates: 1 primary + 16 shared overlays + 1 cursor reach a
connected CRTC on the recording (the per-class counts are in the bcm2711 data README, observed
2026-11-27, not re-read here). Other HVS5 pools can bind earlier for scaled planes:
`VC4_NUM_LBM_HANDLES` = 64 (`vc4_drv.h:304`, `vc4_plane.c:1138-1143` returns the error with
`drm_err` "Out of lbm_handles") and the LBM memory of 60 K words (`vc4_hvs.c:1700`, aligned to 64
words at `vc4_plane.c:1110-1111`, size rule at `vc4_plane.c:840-846`) (read from source).
UPM handles exist for gen 6 only (`vc4_plane.c:1231`).

## 5. Error when the dlist runs out

1. `vc4_hvs_alloc_dlist_entry` tries `drm_mm_insert_node` for the block (`vc4_hvs.c:644-645`).
2. On failure it logs "Failed to allocate DLIST entry. Requested size=... ret=..." with `drm_err`
   (`vc4_hvs.c:649-650`), frees all stale entries and retries once (`vc4_hvs.c:659-664`).
3. If the retry fails it returns `ERR_PTR(ret)` (`vc4_hvs.c:668`); the `ret` is the `drm_mm`
   error. A failed `kzalloc` returns `-ENOMEM` (`vc4_hvs.c:639`).
4. `vc4_hvs_atomic_check` turns that into `PTR_ERR(alloc)` (`vc4_hvs.c:1178`), which the CRTC
   atomic check returns (`vc4_crtc.c:771-773`).

All four steps are read from source. The error the commit gets is therefore the `drm_mm` insertion
error, which is `-ENOSPC` for a range with no free hole of that size in the generic drm_mm code
(inferred: the `drm_mm` code was not read in this item). The commit fails in the check phase, so a
`TEST_ONLY` commit reports it too, because the allocation is made in `vc4_hvs_atomic_check`
(inferred: the helper path was not traced; a never-programmed block is freed at once, `vc4_hvs.c:708`).
`vc4_kms.c` has no dlist check. Its two `-ENOSPC` returns are the bus and HVS load limits of the
load tracker (`vc4_kms.c:746-755`, read from source), a different limit.

## 6. Comparison with the recorded debugfs

Observed 2026-11-28 on the reTerminal CM4, kernel `6.12.47+rpt-rpi-v8`, idle board:

- `hvs_dlist_allocs`: three allocated nodes, `[0x20 + 0xb]`, `[0x2b + 0xb]`, `[0x3f + 0x9]`, no
  stale nodes (observed 2026-11-28).
- `hvs_dlists`: channel 0 holds words 63 to 71 (nine words) and channels 1 and 2 are disabled
  (observed 2026-11-28).

| Observation | Source number | Result |
|---|---|---|
| First node starts at 0x20 = 32 | allocator start 32 (`vc4_hvs.c:1641`, `vc4_regs.h:1079`) | matches (inferred) |
| Two nodes of 0xb = 11 words at 0x20 and 0x2b | kernel size 11 (`vc4_hvs.c:447`), two kernels allocated first at bind (`vc4_hvs.c:2241-2247`) | matches; 0x20 + 11 = 0x2b, so they are adjacent (inferred) |
| Third node 0x3f = 63, size 9 | 8 words for an unscaled RGB plane + 1 end word (section 3) | matches (inferred). 0x2b + 0xb = 0x36, not 0x3f, so nine words (0x36..0x3e) are not allocated; a gap or a freed block is inferred, not shown |
| `hvs_dlists` words 63..71 | node start 63, nine words | the nine words are the third node (inferred) |
| Word 63 = `0x4800d804` | CTL0: bit 31 END clear, bit 30 VALID set, bits 29:24 = 8 (`vc4_regs.h:1137-1141`) | size field 8 = the plane's 8 words (inferred) |
| Word 71 = `0x80000000` | `SCALER_CTL0_END` (`vc4_regs.h:1137`, written at `vc4_hvs.c:1351`) | matches (inferred) |

The recording shows one CRTC with one unscaled plane of 8 words plus its end word, and the two
permanent kernels, which the source numbers predict. It does not show a plane count limit or an
allocation failure, since no frame near 4042 words was ever committed (observed 2026-11-28 for the
dump; nothing else was run). The recording gives 4064 - 22 - 9 = 4033 words free by arithmetic, not
read from the board (inferred).

## 7. What this does not settle

- Whether the 6.12.47 running kernel has the same dlist code as 6.18.y: HVS Q7 (inferred open).
- The exact errno of the out-of-dlist failure: the `drm_mm` code was not read (inferred open).
- An allocation failure was never provoked on a board; `TEST_ONLY` behaviour is inferred from the
  code order (open).
- Raising `MAX_PLANES` is a composition-core decision. The dlist read gives no reason for it on HVS5:
  the dlist holds hundreds of planes per CRTC (inferred).
