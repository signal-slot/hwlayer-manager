# BCM2712 HVS6 session B: predictions for plane types and per-CRTC plane arithmetic (HVS Q5 rest)

Written 2026-11-29 (host UTC), before RPi5 session B runs, from merged docs only.
**Nothing in this document is a measurement.** No board was used, no command was run, and the
last column of every table is empty on purpose: the session fills it, in its own session doc, not
here. Every row is tagged **read from source** or **inferred**. The downscale ladder (HVS Q1) is
not covered here; it has its own predictions doc.

Scope: what session B should see on BCM2712 HVS6 (Raspberry Pi 5) about plane types, which CRTC
each plane reaches, the plane count per CRTC, and how many planes one frame can enable before the
dlist or the LBM/UPM pools refuse it. This is the rest of question 5 of
[`hvs-backend-design.md`](hvs-backend-design.md) section 7. Everything is portability evidence and
never counts toward M1, M2 or M3.

## Sources and how to read the tags

| Short name | Document |
|---|---|
| PC | [`bcm2712-plane-count-source.md`](bcm2712-plane-count-source.md) (rows S1 to S14) |
| DT | [`bcm2712-dt-source.md`](bcm2712-dt-source.md) |
| DL | [`vc4-hvs-dlist-source.md`](vc4-hvs-dlist-source.md) |
| LD | [`vc4-hvs-load-source.md`](vc4-hvs-load-source.md) |
| LU | [`vc4-hvs-lbm-upm-source.md`](vc4-hvs-lbm-upm-source.md) |
| KC | [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) |
| SS | [`vc4-hvs-session-summary-2026-11-29.md`](vc4-hvs-session-summary-2026-11-29.md) and [`hvs-q-evidence-index.md`](hvs-q-evidence-index.md) |
| T | `crates/composition-drm/tests/plane_types_bcm2712.rs` (read only; it pins a recording of 2026-11-27, which this doc does not re-tag) |

Source pin of PC, DL, LD and LU: raspberrypi/linux, branch `rpi-6.18.y`, commit
`16ae2649dcfadf9d81445b1177a3191efa3cb82e`
(<https://github.com/raspberrypi/linux/tree/16ae2649dcfadf9d81445b1177a3191efa3cb82e/drivers/gpu/drm/vc4>),
files under `drivers/gpu/drm/vc4/`. **read from source** below means "the cited merged doc read
this at that pin". Only LU gives `file:line` (for `vc4_plane.c`, counted by hand, "can be off by
one or two lines"). PC, DT, DL and LD name `file:function` only, because the fetch tool returned
no line numbers; those rows give `file:function`, which a checkout finds with `grep -n`.

**Kernel caveat.** The pin is not the kernel the board runs. The Pi 5 ran `6.18.50+rpt-rpi-2712`
in the earlier sessions, a package dated before the pin, with about twenty `vc4_plane.c` commits
between them (KC, Pi 5 table). KC says the plane counts (row R22) and the rotation mask match the
board, and that the TXP zpos range (row R23) and the LBM sizing changed after the package. Rows
that depend on those carry that note. Session B should record the running kernel string first.

## 1. Plane count and plane types per CRTC

CRTC index order is mop (0), moplet (1), pixelvalve0 (2), pixelvalve1 (3) (DT, "CRTC order";
inferred from bind order). Which of the two pixelvalve CRTC ids is pv0 is not settled by the
sources.

| # | Prediction | Basis | Tag | Confirming output | Board result (session B) |
|---|---|---|---|---|---|
| A1 | 4 CRTCs | DT section 2 (nodes `pixelvalve0/1`, `mop`, `moplet` bind `vc4_crtc_init`); PC S9. `vc4_crtc.c:vc4_crtc_bind`, `vc4_txp.c:vc4_txp_bind` | read from source | `probe --raw`: the `crtcs` section lists 4 CRTCs; `plane-count-expect.py --expect-crtcs 4` exits 0 | |
| A2 | 56 planes in all: 2N + 48 with N = 4 | DT section 1 (`2N + 48`); PC S2, S4, S6 to S8 | read from source (creation code); the sum is inferred | `probe --raw`: 56 `plane N type ...` lines; `plane-count-expect.py --expect-planes 56` exits 0 | |
| A3 | Types: 4 Primary, 48 Overlay (16 + 32), 4 Cursor | PC S2, S6, S7, S8 and PC section 5 | read from source | `plane-count-expect.py`: per-type totals line shows primary 4, overlay 48, cursor 4; `probe --raw` type field of each plane | |
| A4 | Reachable planes per CRTC index 0 / 1 / 2 / 3 = 34 / 18 / 18 / 18 | PC section 2 table; DT section 2 table. `vc4_plane.c:vc4_plane_create_additional_planes` | read from source (masks); counts inferred | `plane-count-expect.py` per-CRTC lines; or count `possible crtcs` masks in `probe --raw` | |
| A5 | Per display CRTC (index 2 and 3): 1 primary + 16 shared overlays + 1 cursor, so 18 planes. Of these, only 17 non-cursor planes are usable as a layer by `scale_probe` and `kms_sweep` | PC section 2; the examples skip cursors | inferred | `plane-count-expect.py`: for the CRTC of HDMI-A-1, split primary 1, overlay 16, beyond-primary-plus-overlays 1 ("all cursor") | |
| A6 | For CRTC index 0 (mop): 1 primary + 32 TXP overlays + 1 cursor = 34, and 0 shared overlays | PC S5, S7, S8 | read from source | `plane-count-expect.py` line for CRTC 59 (index 0): overlay 32, one extra plane | |
| A7 | CRTC index 1 (moplet) gets the shared overlays, like a display CRTC, because the TXP choice stops at the first `feeds_txp` CRTC (mop) | PC S5 and its note that the `break` makes the second TXP unit a shared-mask CRTC; DT "Planes per CRTC" | inferred (the code was not run; the bind order of the two TXP nodes was not traced) | `plane-count-expect.py`: CRTC index 1 reach = 18 with 16 overlays | |
| A8 | If A7 fails (moplet is first TXP CRTC), the counts swap: moplet 34, mop 18; the total stays 56 | PC S5 | inferred | same lines; the CRTC with 32 overlays is the one named in the `crtcs` section | |

## 2. The extra per-CRTC plane: cursor or overlay

| # | Prediction | Basis | Tag | Confirming output | Board result (session B) |
|---|---|---|---|---|---|
| B1 | Beyond its primary and overlays, every CRTC reaches exactly one more plane, and its `type` is **Cursor** (not Overlay) | PC S8: `drm_for_each_crtc` creates one `DRM_PLANE_TYPE_CURSOR` plane per CRTC; `vc4_crtc_init` passes no cursor. DT "Cursors" | read from source | `plane-count-expect.py`: one line "extra planes are cursors: yes", and "all cursor" on each CRTC | |
| B2 | The cursors' `possible_crtcs` is the own CRTC only: 0b0001, 0b0010, 0b0100, 0b1000 | PC S8 (`drm_crtc_mask(crtc)`) | read from source | `probe --raw`: `plane N type cursor possible crtcs 0b... (one id)` | |
| B3 | Cursor object ids are the last four of the 56, 11 apart: 635 (CRTC 0), 646, 657, 668. They come after all overlays because the cursor loop runs last | PC S8 ("highest plane id of its group"); DT "Object-id check" (step of 11) | read from source (loop order); the numeric ids are inferred and depend on the boot, so a different id set with the same order is not a failure | `probe --raw` / `props`: the four `type cursor` planes and their ids | |
| B4 | The four cursor ids, 635 included, are all typed Cursor. Plane 635 is CRTC 0's own cursor, inside its 34, and was never typed individually in the session docs | PC section 4 items 1 and 2; DT "Object-id check" | inferred | `props` for plane 635: `type` = Cursor | |
| B5 | Cursor `zpos` current value 17 | PC S8 | read from source | `props`: `zpos` line of each cursor | |
| B6 | Cursor `zpos` range is 1..17 on the three display CRTCs. On CRTC 0 the source says 1..33 (the TXP overlays range 1..33). The running kernel may report 1..17 there instead, because KC row R23 says the TXP zpos range changed after the Pi 5 package; the test file T pins 1..=17 for every non-primary plane in the earlier recording, and says it does not explain the difference | PC S7, S8; KC R23; T | read from source for 1..33; the 1..17 outcome is inferred from KC | `props`: `zpos (id N): range lo..=hi` of planes 107 (shared) and 283 (first TXP overlay) and of 635 | |
| B7 | The 32 TXP overlays (first id 283) are type Overlay with `possible_crtcs` 0b0001; the 16 shared overlays (first id 107, last 272) are type Overlay with 0b1110 | PC S6, S7; DT arithmetic table | read from source | `probe --raw`: masks `0b1110` on 16 planes and `0b1` on the 32 | |
| B8 | The four primaries reach their own CRTC only (0b0001, 0b0010, 0b0100, 0b1000) and have zpos immutable 0 | PC S1, S2 | read from source | `props`: `zpos ... range 0..=0 [immutable]` on the primaries | |
| B9 | The 34 CRTC-0 planes cannot drive HDMI-A-1 (the CRTC with the active connector is index 2): they are writeback-only for the backend | DT section 4 last bullet | read from source (masks) | `probe`: planes listed for the connected output do not include masks `0b0001`-only planes; `scale_probe` and `kms_sweep` print `possible_on_crtc false` for them | |

## 3. How the engine's view should look

| # | Prediction | Basis | Tag | Confirming output | Board result (session B) |
|---|---|---|---|---|---|
| C1 | The engine view for HDMI-A-1 (output 0) holds 16 planes (`MAX_PLANES`): the reachable primary, 14 shared overlays and the reachable cursor. The last two shared overlays (ids 261 and 272 in the earlier id set) are cut. 18 reach, 16 are kept | DT section 4 (`keep_planes`: reachable first, then primary, overlays, cursor) | read from source (`keep_planes`); the ids are inferred | `probe` (without `--raw`): 16 planes for output 0, the first a Primary and the last a Cursor; `plane-count-expect.py` ends with "caps would hide planes" | |
| C2 | A profile that wants a whole display CRTC needs a limit of at least 18, not 56. Raising `MAX_PLANES` is a composition-core decision and is not made here | DT section 4; PC section 6 | inferred | the same two outputs; no change to the engine from session B | |

## 4. Planes that one frame can enable before something refuses it

Limits that exist at all, in the order they bind (DL section 5, LU sections 3 to 5). Two
conditions matter for every number: full-screen planes of 1920x1080 XR24 at 1:1 (the shape that
`kms_sweep combos` sends), and nothing else holding the pools.

| # | Prediction | Basis | Tag | Confirming output | Board result (session B) |
|---|---|---|---|---|---|
| D1 | **Dlist is not the limit.** An unscaled linear RGB plane writes 9 dlist words on HVS6; 4042 words are usable (4096 - 32 bootloader words - 22 permanent kernel words), so one CRTC could hold about 449 such planes. Even 17 or 18 planes use about 160 words | DL sections 2, 3.3, 5: `vc4_hvs.c:__vc4_hvs_alloc`, `vc4_plane.c:vc6_plane_mode_set` | read from source for each rule; the totals are inferred | `kms_sweep combos`: no refusal at any k up to 17 can be blamed on the dlist; if a refusal appears below the UPM figure of D2, the dlist estimate is wrong | |
| D2 | **UPM bytes bind first for full-screen XR24.** One XR24 1920-wide plane (pitch 7680) takes 15616 bytes of the 262144-byte pool, so **16 planes fit and the 17th is refused**. The refusal comes from `vc6_plane_allocate_upm` through `vc4_plane_atomic_check`; the expected errno is `-ENOSPC` (the errno is from the generic allocator, not read in the source docs) | LU 3, 4, 5.2: `vc4_plane.c:1189-1266` (`vc6_plane_allocate_upm`), `958-984` (`vc6_upm_size`), `2485-2493` (`vc4_plane_atomic_check`) | read from source (pool, size formula, call site); 16 and the errno are inferred | `kms_sweep combos --max 17`: `COMBO k=16 ... result=ok`, `COMBO k=17 ... result=ENOSPC`, `COMBO_MAX accepted_k=16`; `scripts/kms-sweep-expect.py` on that log | |
| D3 | The 16 / 17 boundary does not depend on which 16 planes are chosen, on the CRTC index among the display CRTCs, or on the primary being among them, because every plane costs the same 15616 bytes | LU 5.2 | inferred | `kms_sweep combos`: every set at k=16 is `ok`; the one k=17 set is `ENOSPC` | |
| D4 | The UPM pool is global to the HVS, shared by all three channels, not per CRTC. Two CRTCs with 8 full-screen XR24 planes each should hit the same total of 16 (only one HDMI output is connected on the board, so this cannot be run with the existing examples) | LU 1: one `struct vc4_hvs`, one `upm_mm` | read from source (one pool); the two-CRTC total is inferred | not testable with the connected hardware; record as not checked | |
| D5 | Unscaled XR24 planes take **no LBM**: the combos sweep at scale 1x1 never touches the LBM pool | LU 2.1 (both y modes NONE: `vc4_plane.c:948-950`, `1102-1104`) | read from source | `kms_sweep combos` at 1x1 refuses only at k=17 and with the D2 cause; no `Out of lbm_handles` or `Failed to allocate LBM entry` in the kernel log of the run | |
| D6 | With vertical scaling the LBM binds instead. For 1920-wide XR24 with vertical TPZ (`--scale-v 0.5`, a downscale beyond 1.5x), 1920 x 2 words x 4 components = 15360, which is 120 lines of the 1024-line pool, so **8 planes fit and the 9th is refused**; with vertical PPF it is 180 lines (XRGB), 5 planes. LU's own figures are 4 for ARGB and 5 for XRGB with PPF. These figures come from the pin; KC says the LBM sizing changed after the Pi 5 package, so a different k on the board is a kernel difference first. Not a downscale-limit question: only the plane count at one ratio is asked here | LU 2.3, 5.1: `vc4_plane.c:868-940` (`vc4_lbm_channel_size`), `931-940` | read from source (formula); the plane counts are inferred | `kms_sweep combos --scale-v 0.5 --max 17`: `COMBO_MAX accepted_k=8` (inferred) | |
| D7 | UPM handles (32, one per colour plane) bind only for planes with several colour planes or tiny planes; with the 17 non-cursor planes of one CRTC they cannot bind first for RGB. A two-plane format such as NV12 takes 2 handles and 8192 bytes, so 16 planes by handles | LU 3, 5.2, DL section 5 conclusion 2 | read from source (32 handles); counts inferred | none with the existing examples: `kms_sweep combos` sends XR24 only; record as not checked | |
| D8 | Bandwidth and HVS load never refuse a commit on HVS6: the load tracker accumulates but its limits are enforced for the oldest generation only | LD section 3 table: `vc4_kms.c:vc4_load_tracker_atomic_check`, `vc4_kms_load` | read from source | `kms_sweep combos`: no refusal of any set at k <= 16 from load; the only refusal is D2's | |
| D9 | The cursor is not in the `kms_sweep` candidate set, so the sweep's 17 candidates are 1 primary + 16 overlays; the full 18 planes of the CRTC (with the cursor) are not exercised by the existing examples | session summary: "17 planes that can drive the HDMI CRTC"; `scale_probe` skip rule | inferred (the examples were not re-read for this doc) | `kms_sweep combos`: the `planes=` list of a k=17 set has 17 ids and no cursor id | |

## 5. What session B should run (existing tools only)

Run order, read-only except `TEST_ONLY` requests; the page-flip tools are not needed for this
question.

1. `uname -r` on the board, to compare with the kernel caveat above.
2. `probe --raw` on the DRM card, saved. Feed it to
   `scripts/plane-count-expect.py --expect-crtcs 4 --expect-planes 56`: confirms A1 to A8 and B1.
3. `props` on the card, saved: planes 635, 646, 657, 668, 283, 107, 272 and the four primaries
   (B2 to B8).
4. `kms_sweep combos --max 17`, judged by `scripts/kms-sweep-expect.py`: D2, D3, D5, D8, D9.
5. `kms_sweep combos --scale-v 0.5 --max 17`: D6 (optional; mark it as kernel-dependent).
6. Also capture the kernel log lines of steps 4 and 5 if they can be read without changing the
   board (LU section 4 gives the message strings).

## 6. What is predicted but cannot be confirmed with the existing examples

- D4 and D7 need a second connected output, small planes, or a multi-plane format. No existing
  example does that for `combos`.
- The number of planes of one frame with the cursor included (18) is untested by D9.
- The numeric values of `SCALER6_CXM_SIZE` and the LBM size: LU 1 and DL section 6 say the driver
  uses constants and not the register, so the board cannot show them without `hvs_dlists`
  debugfs, which is outside the allowed tools.

## 7. Notes for the planner (not part of the predictions)

- SS attributes a 16/17 refusal to "dlist memory" as inferred. DL puts the dlist at about 449
  planes and LU gives exactly 16 for UPM bytes at XR24 1920x1080. This doc therefore predicts UPM
  (D1, D2); session B's `kms_sweep` output and the kernel log decide between the two.
- SS says "the extra per-CRTC planes are not cursors; the cursors are the four per-CRTC
  planes". The wording is easy to misread: PC and DT, and the test T, state that the extra
  per-CRTC plane **is** the Cursor, one per CRTC. B1 predicts that; the board `type` read decides.
