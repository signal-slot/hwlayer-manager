# Expected TEST_ONLY verdicts on the i.MX95 DPU: source note, zpos writability

Date: 2026-11-29. **Nothing here is run and nothing is observed on a board.** No hardware claim is made. This note predicts, from kernel source, what a `DRM_MODE_ATOMIC_TEST_ONLY` commit on the i.MX95 DPU should answer for layer sets, and sets each rule of the harness's fake kernel against it. It is the baseline the Verdin iMX95 board report triages against.

## Tags and sources

- **read from source**: read on 2026-11-29 in the NXP clone `linux-imx` tag `lf-6.6.52-2.2.2`, commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (pin in [imx95-source-pins.md](imx95-source-pins.md), [imx95-dpu-planes-source.md](imx95-dpu-planes-source.md)). Short form **src**. Line numbers are those of that tag. `P` = `drivers/gpu/drm/imx/dpu95/`, `D` = `drivers/gpu/drm/`.
- **src (note)**: a fact read at that tag by an earlier note ([imx95-dpu-planes-source.md](imx95-dpu-planes-source.md), or [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) at Toradex `64f85d65c112`) and **not re-read** today. The lines are theirs.
- **inferred**: a conclusion the source does not state itself.
- The board runs Toradex `6.6.157-7.8.0`. That its `dpu95` and DRM core match the NXP tag in the files below is **inferred**: no diff was made. The probe values ([imx95-probe-2026-11-28.txt](imx95-probe-2026-11-28.txt), observed 2026-11-28) agree with the source for plane count, zpos range, alpha and blend modes.
- Model side: `tools/liftoff-crosscheck/src/model.rs` and `notes/model-rules.md` at the workspace tip (`7306ed7`), read-only.

## 1. Zpos writability: answer

**A client may set zpos on every plane, and distinct values are not required.** From source:

| Step | What the source does | Where | Tag |
| --- | --- | --- | --- |
| Property is mutable, range 0..5 | `drm_plane_create_zpos_property(plane, zpos, 0, DPU95_HW_PLANES - 1)` for every plane (primary and overlay alike, one init function); `D`drm_blend.c:369-390 creates a normal range property named `zpos` (no immutable flag; the immutable variant is :408-429) | `P`dpu95-plane.c:612-614; `D`drm_blend.c:369-390 | read from source |
| Atomic write is stored as given | `state->zpos = val` | `D`drm_atomic_uapi.c:577-578 | read from source |
| Out of range is refused at the ioctl, not in the driver | range property validity: `value < values[0] \|\| value > values[1]` is invalid; the atomic ioctl calls this | `D`drm_property.c:884-886; call `D`drm_atomic_uapi.c:1018 | read from source (that line 1018 is the atomic-ioctl path: inferred from the file layout, not traced) |
| Equal zpos is not refused; it is normalised | `drm_atomic_normalize_zpos()` is called from the driver's `atomic_check`; planes of a CRTC are sorted by `zpos`, ties broken by plane object id (`return sa->plane->base.id - sb->plane->base.id`), and `normalized_zpos = i` gives unique 0..n-1 | `P`dpu95-kms.c:459; `D`drm_blend.c:431-440, 476-484, 510-540 | read from source |
| Driver uses only the normalised value | blend stage order and bottom-plane test use `normalized_zpos` (sort `P`dpu95-kms.c:28-33, 52; `lb` and ConstFrame at `P`dpu95-plane.c:564, 572) | as listed | read from source |
| No driver check refers to `zpos` otherwise | `grep zpos` in `dpu95-plane.c`, `-kms.c`, `-crtc.c` gives only the lines above (default, create, reset, normalise, sort) | `P`dpu95-plane.c:46-72, 564, 572, 612-614; `P`dpu95-kms.c:28-33, 459 | read from source (grep, 2026-11-29) |

Consequences, all **inferred** from the rows above:

1. A `TEST_ONLY` commit that writes distinct zpos 0..5 on planes 31, 51..83 passes the zpos step. Writing the same value on several planes also passes; the kernel orders them by plane id (31 < 51 < 59 < 67 < 75 < 83 by the probe ids).
2. Weston's equal-at-1 state (overlays all 1, 31 at 5 in the dump, per plan section 3.3) is therefore not a constraint on the client. libliftoff, which re-submits each plane's current zpos and never writes a new one, will not be refused for the duplicates.
3. A zpos outside 0..5 is refused (`-EINVAL` from the property check; the errno class is **inferred**).
4. zpos 0 plane: its alpha and blend mode are ignored (section 3, row alpha).

What is **not determinable from source**: whether the Toradex 6.6.157 tree changed any of these files; whether the Weston/atomic client on the board sets `ALLOW_MODESET` (affects the fetch-unit rules in section 2, not zpos). Both are left to the board's `TEST_ONLY`, as plan section 5 item 1 asks.

Effect on the 156 / 177 core-only frames: the fake kernel's R6(c) refuses duplicate zpos and the model has no normalisation, so frames libliftoff proposes with all overlays at zpos 1 are refused by the model. The source says the real kernel would accept them. If the board agrees, those frames' libliftoff-side refusals are an artefact of the fake kernel (R6c, stricter), not a planner constraint gap. Only the board can settle it (**inferred**).

## 2. Rules that matter for layer sets

| Rule | What the source says | Where | Tag |
| --- | --- | --- | --- |
| Reach per CRTC | 2 CRTCs, stream 0 = CRTC 39, stream 1 = CRTC 50 (order from the probe). Overlays have `possible_crtcs` = both; each primary only its own CRTC. One CRTC sees primary + 5 overlays = 6 planes. Probe: plane 31 `outputs 0b1`, 42 `0b0` (index bit), overlays `0b1` | `P`dpu95-kms.c:611-622; `P`dpu95-crtc.c:679 (note: dpu95-planes-source.md) | src (note); primary mask inferred; probe observed 2026-11-28 |
| Planes on one CRTC | up to 6; hardware pool `fl[2]`, `fy[4]`, `lb[6]` shared by both CRTCs, so the other CRTC's active planes reduce what is left | `P`dpu95.h:739-758 (note) | src (note) |
| No plane-count or primary rule | no check that the primary is enabled; only "an active CRTC needs at least one plane" | `P`dpu95-crtc.c:246-250 (note) | src (note); overlay-only acceptance inferred |
| Formats | one list of 13 for all planes, including NV12 and NV21; YUYV, UYVY; linear modifier only (`format_mod_supported` is `modifier == LINEAR`) | `P`dpu95-plane.c:29-44, 107-112, 602-606 | read from source (lines 602-606 re-read today) |
| NV12 needs a FetchYUV | multi-plane format needs FETCHECO; FetchLayer's `cap_mask` is never assigned (zero inferred), FetchYUV (4) has it; first-fit scan visits FetchLayer0,1 then FetchYUV0..3 | `P`dpu95-kms.c:178-183, 201-209, 223-224, 248-253; `P`dpu95-fetchyuv.c:16-25 (note) | src (note); FetchLayer zero inferred. At most 4 YUV or scaled layers |
| Scaling limits | `min_scale = 1/2048`, `max_scale = DRM_PLANE_NO_SCALING`, `can_position = true`: upscale up to 2048x, **no downscale** | `P`dpu95-plane.c:364-367 | read from source (re-read); meaning of the arguments inferred |
| Scaler count | one HScaler, one VScaler in the group; second user refused. VScaler4 absent on SoC rev 1.0/1.1: any `src_h != dst_h` is then refused | `P`dpu95-kms.c:69-133; `P`dpu95-core.c:35-37, 1084-1087 (note) | src (note); board revision unknown |
| Source size | `src_w == dst_w \|\| src_h == dst_h`: each source side at most 8192; else at most 2048 | `P`dpu95-plane.c:178-204 (note) | src (note) |
| Placement | destination fully inside the CRTC mode (no clipping); even source x/y/w/h for 4:2:0 and 4:2:2; address and pitch alignment; interlaced refused; BT.709 + full range on YUV refused | `P`dpu95-plane.c:155-176, 206-248 (note) | src (note) |
| Fetch-unit sharing between planes | units are in one group; each `atomic_check` frees them all, then assigns per layer; a unit bound to the other stream is not migrated (refusal without a modeset); a CRTC not in the commit keeps its units | `P`dpu95-kms.c:190-199, 226-229, 420-488 (452-457, 475-488 read today) | read from source; consequences inferred |
| Alpha | `alpha` property on every plane; written to the fetch unit constant alpha and the LayerBlend. 0xffff is the DRM default | `P`dpu95-plane.c:618, 483-484, 572-573; `P`dpu95-fetchunit.c:214-234 | read from source |
| Blend modes | None (`PIXEL_NONE`: constant alpha), Premultiplied, Coverage; all three on every plane. Default mode pre-multiplied (inferred, DRM core) | `P`dpu95-plane.c:622-625; `P`dpu95-layerblend.c:228-241 | read from source |
| Bottom plane opaque | `normalized_zpos == 0`: primary term ZERO, constant alpha forced to `DRM_BLEND_ALPHA_OPAQUE`; its alpha and blend mode are ignored (never refused) | `P`dpu95-layerblend.c:219-227 | read from source |
| Rotation | no rotation property | `P`dpu95-plane.c:602-641 | read from source |
| Bandwidth / clock | none found in the three kms files | `P`dpu95-plane.c, `-crtc.c`, `-kms.c` | read from source (absence) |

Predicted TEST_ONLY verdicts (all **inferred**, none run):

- Two layers (M1 scene) on 31 and 51, six RGB layers on 31, 51, 59, 67, 75, 83: accepted. This agrees with M1's observation of `TEST_ONLY` accepting six planes ([m1-imx95-report.md](m1-imx95-report.md), 2026-11-27).
- Any zpos assignment in 0..5 incl. duplicates: accepted (section 1).
- Five NV12 layers, or five scaled layers: refused (`-EINVAL` from fetch-unit assignment; only 4 FetchYUV).
- Two layers scaled horizontally, or two scaled vertically: refused (one scaler each).
- Any downscale, or upscale above 2048x: refused.
- Any destination partly off-screen: refused.
- Layer with non-opaque alpha or any blend mode on the bottom plane: accepted, effect ignored.
- Rotation property written: not available.

## 3. Model rules against the source

Fake kernel: `Model::check` (`src/model.rs`), rule numbers R1-R14 of `notes/model-rules.md`. `Imx95Dpu` (`DriverProfile::Imx95Dpu.apply`) feeds R8, R11, R13 in the `full` setting; the profile values are those of [imx95-dpu-planes-source.md](imx95-dpu-planes-source.md) section 3. Verdict is the model against this source: **looser** (model accepts what the source refuses), **stricter** (model refuses what the source accepts), **same**. All verdicts are **inferred** (nothing run).

| Rule | Model | Source | Verdict |
| --- | --- | --- | --- |
| R1 plane and output exist | unknown id refused, `EINVAL` | DRM core refuses unknown object ids | same (inferred, core) |
| R2 possible CRTCs | output bit in `outputs` mask | primaries tied to one CRTC, overlays to both | same, provided the topology file carries the probe masks (observed 2026-11-28) |
| R3 plane type | cursor planes refused (guard); no primary rule | no cursor plane exists; no primary rule in the driver | same for the cursor guard (no cursor planes); the model's "no primary rule" is same, and the profile's overlay-only refusal in the planner is **not** a kernel rule (see imx95-dpu-source-6.6.md, row 13) |
| R4 buffer exists | unknown fb refused | DRM core | same |
| R5 format and modifier | pair must be in the plane's list; 13 formats linear | one list of 13, linear only | same; but the model does not know the fetch-unit capability needs of R13-class (see R13) |
| R6a fixed zpos | refuses `st.zpos != n` | zpos is mutable on every plane, no fixed value | n/a here (the observed topology says `0..5`, not fixed); same |
| R6b zpos range | outside `min..max` refused (`EINVAL` in `model.rs`; notes say `ERANGE`) | outside 0..5 refused by property validity (`D`drm_property.c:884-886) | same on the verdict; errno class differs between code and notes, source gives the ioctl failure, errno inferred |
| R6c zpos unique | two enabled planes with equal zpos refused (`seen_zpos` over the whole state, `model.rs:273`) | equal zpos accepted, normalised by plane id (`D`drm_blend.c:431-440, 510-540) | **stricter**. This is the main contradiction expected, and drives the 156 / 177 core-only frames |
| R7a source inside buffer, non-empty | refused | DRM core `check_plane_state` refuses a source outside the fb | same (inferred, core) |
| R7b empty destination | refused | zero-size destination: plane treated as invisible by core, not obviously refused (**not determined**) | not determined |
| R7c destination inside output | refused if outside | refused if outside (`P`dpu95-plane.c:155-166, note) | same |
| R7 alignment | none | even source coords for subsampled formats, address and pitch alignment, pitch limit (`P`dpu95-plane.c:206-333, note) | **looser**: affects NV12 frames with odd sizes or odd offsets; M1 and board frames should use even values |
| R8 scaling (full) | profile: up 2048x, down 1x, applied to every plane; ratios on both axes | same limits (`P`dpu95-plane.c:364-367) | same on limits. The model does not know the scaler counts as plane-level facts: see R13. VScaler4 absence on rev 1.x is **not** in the model (looser on that SoC revision) |
| R9a alpha | plane `alpha` property required for non-opaque alpha | present on all planes, any value 0..65535 accepted | same |
| R9b blend | layer mode must be in the plane's list | three modes on all planes | same |
| R9 bottom-plane rule | not modelled | alpha and blend ignored for the zpos-0 plane, not refused | same on the verdict (model accepts); only rendering differs |
| R9c rotation | listed bits only; `ROTATE_0` always passes | no rotation property | same |
| R10 plane used once | refused | an atomic commit sets each plane once; not a kernel refusal, a property of the harness's state set | same (harness invariant, not a kernel rule) |
| R11 max source (full) | profile: 8192x8192 | 8192 unscaled (or scaled on one axis only), 2048 when scaled on both axes (`P`dpu95-plane.c:178-204, note) | **looser** for layers scaled on both axes with a source above 2048 |
| R12 full-output planes | per file field; none for this topology | none in the driver | same (not applicable) |
| R13 resource groups (full) | profile groups: `ANY` cap 6, `SCALED∪YUV` cap 4, `SCALED_H` cap 1, `SCALED_V` cap 1; counts planes | six lb, four FetchYUV, one HScaler, one VScaler (`P`dpu95.h:739-758, note); first-fit by capability | same on the counts for a single CRTC. **Looser** when the other CRTC (50) also holds planes, since the pool is shared by both CRTCs and the model groups cover one output's planes; **looser** on SoC rev 1.x (no VScaler4); stricter-or-same for the model's "SCALED_V" count of one, as source also allows one |
| R14 per-CRTC count, bandwidth | none | no bandwidth check found; at most 6 planes by hardware | same |
| (extra) Modeset-dependent refusals | none | units bound to the other stream are not migrated without a modeset | **looser**; a `TEST_ONLY` without `ALLOW_MODESET` on a CRTC with units held by the other stream may refuse what the model accepts |
| (extra) Mode limits | none | `MODE_CLOCK_HIGH` over 350 MHz, LDB limits | not applicable at the recorded mode (1280x800) (read from source) |

Net, expected: the model is **stricter** in one place (R6c, duplicate zpos), **looser** in several narrow places (R7 alignment, R11 scaled-on-both-axes above 2048, R13 cross-CRTC sharing and rev 1.x VScaler, modeset-dependent migration), and **same** elsewhere. If the board's TEST_ONLY contradicts a "same" row, triage it as a source or kernel-tree difference first (inferred match of Toradex to NXP).

## 4. What a frame list must avoid or include to test these predictions

(Hand-off to frame authors; not a change to any frame file.)

- Include a frame with distinct zpos and one with duplicate zpos on the same planes: the pair answers R6c directly.
- Include five NV12 layers (expect refusal) and four (expect accept); two horizontally-scaled layers (expect refusal).
- Keep source sizes and offsets even for NV12 frames unless alignment is the subject.
- The Weston state and the `ALLOW_MODESET` flag change the CRTC-50 and migration rules: record both for every run.

## 5. Not known

- The board's SoC revision (decides VScaler4); the Toradex tree's differences from the NXP tag in these files; the errno the ioctl returns for each refusal (the harness records the verdict, not the errno); the exact `drm_atomic_uapi.c` path that reaches line 1018 (not traced).
- The overlay and DT of the board's panel were not read ([imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md)).
- Re-reading the rest of the NXP lines marked "note" is left undone.
