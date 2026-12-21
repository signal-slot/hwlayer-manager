# WP5 trial: which source note sorts which TEST_ONLY refusal, per board

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-20, refreshed 2026-12-20 against the merged tip (RK3572 xcheck findings C1 and C3 fixed, `profile imx8mp` in `trial_advise`, `full_output` carried by `liftoff-crosscheck real`, the i.MX95 modifier note, and the committed trial records). Host only. No board was touched and no source was read for this page: every line is taken from a merged note, and the tag of the note is kept (**observed**, **read from source**, **inferred**, **not measured**). The page is an index; a claim here is only as good as the section it names.

How a session uses it: when the kernel refuses a plane set that `composition_core::advise` produced (the table of §4 of [wp5-compositor-trial-plan.md](wp5-compositor-trial-plan.md)), open the atomic-check note of the board first. Its "reading a refusal" section says whether the refusal is a **capability finding** (the engine's data over-claims), a **harness or frame** problem (the frame differs from the scene, or a plane was left on), or a **model gap** (a kernel rule the xcheck cannot state). The Weston note says what Weston will do with the same scene, so a difference between Weston and advise can be told from a refusal. The modifier note says which buffer modifier a real client brings, so a wrong scene `modifier=` is told from wrong capability data.

Differences between Weston and advise are expected and are reported, not graded. A plane that advise assigns and the kernel refuses is a finding for the capability data (plan §1).

Trial records (committed): [NanoPC-T6](wp5-trial-nanopc-t6-2026-12-19.md), [OK3572-C](wp5-trial-ok3572-2026-12-20.md), [Armadillo-X2](wp5-trial-x2-2026-12-20.md), [Raspberry Pi 5](wp5-trial-rpi5-2026-12-19.md) and its [TEST_ONLY record](wp5-trial-rpi5-testonly-2026-12-20.md); the cross-board table is [wp5-trial-summary.md](wp5-trial-summary.md). A "Status" line at the top of each board section quotes only what its record says, with the record's tag.

Runbooks: [NanoPC-T6](wp5-trial-runbook-nanopc-t6.md), [OK3572-C](wp5-trial-runbook-ok3572.md), [Armadillo-X2](wp5-trial-runbook-x2.md), [Verdin iMX95](wp5-trial-runbook-imx95.md). The Raspberry Pi 5 has no runbook yet; its scenes are in [wp5-trial-scenes-rpi5.md](wp5-trial-scenes-rpi5.md) and its trial is blocked by image ([wp5-rpi5-compositor-request.md](wp5-rpi5-compositor-request.md)). Scene pages for the other boards: [rk3588](wp5-trial-scenes-rk3588.md), [ok3572](wp5-trial-scenes-ok3572.md), [x2](wp5-trial-scenes-imx8mp-x2.md), [imx95](wp5-trial-scenes-imx95.md).

The notes use their own tags; the "tag" column below is the tag the note gives the quoted section.

## 1. NanoPC-T6 (RK3588, VOP2, Weston 12.0.5)

Status: the Weston rows below are still **predictions**, not comparisons: the board image has no compositor, so the Weston column of the record is blocked by image (observed 2026-12-19, [record](wp5-trial-nanopc-t6-2026-12-19.md)). The kernel accepted the advice at its first `TEST_ONLY` check in 7 of 7 scenes, `fullscreen-afbc` observed 2026-12-20 and the other six observed 2026-12-19; no refusal, so none of the atomic-check rows below has been exercised by a refusal yet (observed, record §1).

| Kind | Note | Section to read | What it settles (one line) | Tag |
|---|---|---|---|---|
| Weston | [weston-12.0.5-state-propose-source.md](weston-12.0.5-state-propose-source.md) | §9 Expected Weston placement on the RK3588 planes | Per-scene expected plane for Weston (gears on Esmart 57 or Cluster 45, translucent and `wl_shm` views to the renderer), to compare with the dump | inferred (nothing measured) |
| Weston | same | §5 TEST_ONLY use | Weston logs no errno of its TEST_ONLY; "atomic test failed" and "atomic test not OK" are the only trace, so a Weston refusal is read from the next mode it falls to | read from source |
| Weston | same | §7 What the drm-backend scope logs | Which debug lines to expect (`[view] ... format:`, "no free ... planes matching format ... modifier") when reading Weston's assignment from the debug scope | read from source |
| Atomic check | [rk3588-vop2-atomic-check-source.md](rk3588-vop2-atomic-check-source.md) | §4 Reading a TEST_ONLY refusal of the advice | Six steps: more than four planes on the CRTC (C1) is a capability finding only if the advice itself has five or more, otherwise a harness or frame finding; `-ERANGE` points at the frame, not the data; "Invalid source ... max input" (S3) is a capability finding; odd xpos on YUV (O1) is a model gap | inferred (source rows read from source) |
| Atomic check | same | §3 Every refusal, with the model's coverage | The rule table (F, S, R, O, Z, C rows) the §4 steps refer to | read from source |
| Modifier | [rk3588-mesa-modifier-source.md](rk3588-mesa-modifier-source.md) | §6 Per-scene prediction | Which scene `modifier=` values Mesa can produce (`0x0800000000000051`, never `0x...01`) and so which scene must be re-typed from the dump rather than blamed on the data | inferred |
| Modifier | same | §7 Notes for the board run and the capability data | The xcheck lists a truncated Cluster set, so advise places nothing on a Cluster for `0x...51` while the kernel accepts it: a data-truncation artefact, not a plane refusal | inferred |

## 2. OK3572-C (RK3572, VOP2, upstream Weston 14.0.2)

Status (observed 2026-12-20, [record](wp5-trial-ok3572-2026-12-20.md)): Weston 14.0.2 here is a vendor build on the legacy KMS path with mirror mode, and put every client view on the renderer in all four scenes (0 of 5 views agree with advise). The kernel accepted the advice in 4 of 4 scenes with no refusal. The upstream 14.0.2 delta note therefore does not describe what this Weston did (the record's cause is inferred; the legacy-path branch was not read).

Open findings of the xcheck against the source (read from source, [rk3572-vop2-atomic-check-source.md](rk3572-vop2-atomic-check-source.md) §5):

| Finding | State on the merged tip | Tag |
|---|---|---|
| C1 (Cluster downscale 4x, the kernel takes 8x) | **fixed** in `rk3572-ok3572c.xcheck` (down 4 to 8) and, in the follow-up merge, in `tools/liftoff-crosscheck/topologies/rk3572-ok3572-c.xcheck`; no refusal could follow, it was a missed chance | read from source; the 4x/6x downscale PASS is observed 2026-12-14 (cited by the xcheck header) |
| C3 (`flip_h` on Clusters without a buffer condition, R2 `-EINVAL`) | **fixed**: `flip_h` dropped from Clusters 149 and 167 in both files; `flip_h` on an AFBC buffer is accepted by the kernel but is not claimed, because the model has no buffer-conditional transform | read from source |
| C2 (the xcheck lists 6 AFBC pairs per Cluster, the kernel takes more) | **still open**: the engine holds at most 32 format pairs per plane (`MAX_FORMATS`) and the planes already use 32, so listing more needs an engine change. A refusal cannot follow; advise may refuse a modifier the kernel accepts, as the §7 row of the modifier note says. The C2 note is [rk3572-vop2-rotate-tiled-source.md](rk3572-vop2-rotate-tiled-source.md): its §4 confirms the count limit, its §3 gives rotation and reflection by buffer kind, and its §5 and §6 say C2 stays open for the engine decision on `MAX_FORMATS` and on buffer-conditional transforms | read from source (xcheck header; the C2 note, whose board probe is not measured); the engine limit is as that header states it |


| Kind | Note | Section to read | What it settles (one line) | Tag |
|---|---|---|---|---|
| Weston | [weston-14.0.2-state-propose-delta.md](weston-14.0.2-state-propose-delta.md) | §4 What the OK3572-C trial should expect | Underlay is gated twice (zpos range below the primary, `opaque_substitute`); a Weston-versus-advise difference on a stacked scene is expected because advise has no hole concept | inferred (gates read from source) |
| Weston | same | §3 Which claims of the 12.0.5 note still hold; §1 | Which 12.0.5 statements to reuse and the new 14.0.2 log strings (underlay, hole lines) a parser must know | read from source |
| Weston | [weston-12.0.5-state-propose-source.md](weston-12.0.5-state-propose-source.md) | §1 to §6 (candidate walk, buffer gates, TEST_ONLY use) | The base rules the delta applies to; not RK3588-specific except §8 and §9, which are not for this board | read from source |
| Atomic check | [rk3572-vop2-atomic-check-source.md](rk3572-vop2-atomic-check-source.md) | §6 Reading a TEST_ONLY refusal of the advice (RK3572) | Eight steps: "Unsupported linear rotation" (R2/C3) was a capability finding (the xcheck over-claimed `flip_h`); after the fix a refusal of that kind on a Cluster means a scene asked for a transform the data no longer claims, so read it as a harness or frame problem first; mirror on a tiled buffer (R3), "unsupported format" (F1/F2) and `-ERANGE` on a cursor point at the frame; a plane count refusal means the kernel differs from the pin | inferred |
| Atomic check | same | §5 Contradictions with `rk3572-ok3572c.xcheck` | Where the xcheck disagreed with the source: C1 and C3 are corrected on the merged tip (table above), C2 stays open, so only C2 can still show up as a known data finding | read from source |
| Modifier | [rk3572-gl-modifier-source.md](rk3572-gl-modifier-source.md) | §6 Prediction table | The GL stack is libmali, not Mesa; with atomic and GBM modifiers off in Weston (observed log) every scene ends renderer-only, so "no plane" is expected, not a refusal | inferred (the log is observed 2026-12-15) |
| Modifier | same | §7 Comparison with the scene files | The scene `modifier=0x0` cannot be confirmed; the harness's own AFBC pick `...42` is not in the xcheck (C2, open), so advise would refuse a buffer the kernel accepts (the reverse finding) | read from source; inferred |

## 3. Armadillo-X2 (i.MX8MP, imx-lcdifv3, Weston 14.0.2+imx-3)

Status ([record](wp5-trial-x2-2026-12-20.md), observed 2026-12-20): Weston is blocked by image (no owner decision on a temporary container; `weston --version` not run), so the Weston rows are predictions. The kernel accepted the advice in 6 of 6 scenes, none refused. In scenes A and C the device-side run had one extra `EINVAL` first candidate because `liftoff-crosscheck real` did not yet apply `full_output=1` under `profile generic` (observed; the cause is read from source in the record).

What the merged changes mean for this section:

- `trial_advise` understands `profile imx8mp` (`DriverProfile::Imx8mpLcdifv3`, [wp5-trial-advise.md](wp5-trial-advise.md), `imx8mp-x2.xcheck`), so the host table applies the profile's rules, not only the xcheck's `full_output=1` (read from source).
- `liftoff-crosscheck real` now carries `full_output` from the xcheck plane lines into the `TEST_ONLY` candidates (`tools/liftoff-crosscheck/src/real.rs`, read from source). The record was taken before this change and still describes the old behaviour; it was not re-measured on the board. `liftoff-crosscheck real` now maps `profile imx8mp` too: `Profile::Imx8mp` in `tools/liftoff-crosscheck/src/xcheck.rs` (scaling none and full-output-only on every non-cursor plane, no resource group added) and `DriverProfile::Imx8mpLcdifv3` in `real.rs` (read from source).
- Consequence for the atomic-check row below: its first step (a destination not at (0,0) is a capability finding about `full_output`) now matches what the device-side run applies; a refusal there would be a finding for the tool's handling of the flag, not new capability data (inferred).

The merged Weston note is [weston-14.0.2-imx-3-state-propose-source.md](weston-14.0.2-imx-3-state-propose-source.md). A separate `weston-12.0.5-x2-state-propose-notes.md` is **none yet** (no such file is merged).

| Kind | Note | Section to read | What it settles (one line) | Tag |
|---|---|---|---|---|
| Weston | [weston-14.0.2-imx-3-state-propose-source.md](weston-14.0.2-imx-3-state-propose-source.md) | What the X2 trial should expect (after §9) | Scene by scene: in MIXED no client view reaches a plane, planes-only admits one fullscreen opaque view, so only scene B can place; advise's blocker and Weston's differ but give the same answer | inferred |
| Weston | same | §7.6 `DRM_FORMAT_MOD_LINEAR` in the format fallback | The one NXP-fork line that decides whether even the fullscreen case works | read from source |
| Weston | same | §8 Differences from 12.0.5 | What to change in a parser or expectation built on 12.0.5 | read from source |
| Atomic check | [imx8mp-x2-display-atomic-check-source.md](imx8mp-x2-display-atomic-check-source.md) | §5 Reading a TEST_ONLY refusal of the advice | Eight steps: a destination not at (0,0) is a capability finding about `full_output`; `-ERANGE` or a scaled frame is a harness finding; more than one plane in the frame is refused by the harness first (P3), not by the kernel; a modifier at ADDFB2 (F3/F4) is not capability data | inferred |
| Atomic check | same | §6 Comparison with the recorded sweeps and the xcheck | Which recorded cases (observed 2026-11-28) agree with the rules; no row contradicts `imx8mp-x2.xcheck` | observed; read from source |
| Modifier | [imx8mp-x2-gl-modifier-source.md](imx8mp-x2-gl-modifier-source.md) | §5 Per client type | The Vivante blob picks the modifier; no hex value can be stated, a plane is possible only if it is `0x0`, and `wl_shm` is renderer-only | read from source (candidate set); not measured (choice) |
| Modifier | same | §6 Not read, not measured | What the closed blob prevents; settle by one state dump (`modifier=` per fb) or the `[view] ... format:` line | not measured |

## 4. Verdin iMX95 (DPU, NXP Weston 12.0.4)

The board has been switched off since 2026-12-10 (runbook), and there is no trial record for it yet; nothing in this section is a board result. No state-propose note exists for the Weston of this image; the nearest merged reads are listed, and the 12.0.5 note applies to the DRM backend of 12.0.4 per [weston-imx-12.0.4-source.md](weston-imx-12.0.4-source.md) §3 (read from source).

| Kind | Note | Section to read | What it settles (one line) | Tag |
|---|---|---|---|---|
| Weston | [imx95-weston-plane-use.md](imx95-weston-plane-use.md) | (b.3) Which planes Weston picks, rules W1 to W11 | `wl_shm` never reaches a DPU plane (no cursor plane), the NXP underlay path cannot place anything (W6), `TEST_ONLY` is the final arbiter (W10); a Weston-versus-advise difference on an underlay or `wl_shm` view is expected | read from source; the summary is inferred |
| Weston | [weston-imx-12.0.4-source.md](weston-imx-12.0.4-source.md) | §3 and §4 | The 12.0.4 and 12.0.5 DRM backend trees are identical, so the 12.0.5 note's reads carry over | read from source |
| Weston | [weston-12.0.5-state-propose-source.md](weston-12.0.5-state-propose-source.md) | §1 to §7 | Generic candidate walk and log lines (its §8 and §9 are RK3588 only) | read from source |
| Atomic check | [imx95-dpu-planes-source.md](imx95-dpu-planes-source.md) | §3 Comparison with `DriverProfile::Imx95Dpu` | Rules the profile does not model and `TEST_ONLY` will therefore refuse: odd source coordinates on subsampled formats, BT.709 full range on YCbCr, scaled sources above 2048; these are model gaps, not wrong data | read from source (2026-12-03); applying it to the Toradex 6.6.157 tree is inferred |
| Atomic check | [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) | Differences from `DriverProfile::Imx95Dpu` | The same comparison on the Toradex 6.6.157-7.8.0 tree | read from source |
| Modifier | [imx95-gl-modifier-source.md](imx95-gl-modifier-source.md) | §1 Short answer; §7 Predictions a §5.B trial can check | The GL stack is NXP's `mali-imx` blob, not Mesa panthor (read from source, the recipes; that the image has these packages is inferred); P1 to P6: no plane shows a modifier other than `0x0`; if the client is not on a plane, read its modifier from the refusal line, and the scene `modifier=0x0` is then wrong, not the capability data | inferred |
| Modifier | same | §8 What to do with this | Do not carry the RK3588 AFBC reading over to this board | read from source |

## 5. Raspberry Pi 5 (BCM2712, HVS6)

Weston is blocked by image: no compositor is installed (observed 2026-12-19, [wp5-trial-rpi5-2026-12-19.md](wp5-trial-rpi5-2026-12-19.md)). The `TEST_ONLY` record is [wp5-trial-rpi5-testonly-2026-12-20.md](wp5-trial-rpi5-testonly-2026-12-20.md): the kernel accepted the advice at its first check in 6 of 6 scenes, with no capability finding (observed 2026-12-20, record §1).

| Kind | Note | Section to read | What it settles (one line) | Tag |
|---|---|---|---|---|
| Weston | none yet | no compositor on the image, so no Weston version to read | none yet | none yet |
| Atomic check | `bcm2712-session-b-predictions.md` | §4 Planes that one frame can enable before something refuses it | D1 to D9: full-screen XR24 planes are refused at the 17th (UPM pool, expected `-ENOSPC`), not by dlist or load; a refusal below 16 planes means the arithmetic is wrong, not the scene | read from source; counts inferred |
| Atomic check | [bcm2712-dlist-limits-source.md](bcm2712-dlist-limits-source.md) | §4 Errno when dlist space runs out | dlist exhaustion comes back as the allocator's errno from `vc4_hvs_atomic_check`; open at the 6.18 pin | read from source (6.12); still open at the pin |
| Atomic check | [bcm2712-plane-count-source.md](bcm2712-plane-count-source.md) | §2 Derived plane arithmetic | Which planes exist per CRTC, so a plane id in the advice that the kernel does not list is a data finding | inferred |
| Atomic check | [bcm2712-hvs-plane-source.md](bcm2712-hvs-plane-source.md) | §8 Which gaps could make `TEST_ONLY` refuse advice built from the current xcheck | The HVS plane limits the xcheck does not state (G1 to G8): G3 and G4 (LBM and UPM budgets) are the two that could be a capability finding; none bit in the 6 of 6 accepted run | read from source (pinned `rpi-6.18.y`); directions inferred |
| Atomic check | [bcm2712-yuv-planes-source.md](bcm2712-yuv-planes-source.md) | §1 and §4 | Which planes take NV12 and the alignment rules behind a YUV refusal | read from source |
| Modifier | none yet | no GL stack note for this board | none yet | none yet |

## Not covered

- RPi5 has no runbook, no Weston note and no modifier note; the rows say so.
- The notes' own "not covered" sections stay with the notes. Several rows rest on source that was not read at the board's kernel (RK3572 Forlinx tree, Armbian patches, Toradex 6.6.157 diff); each note says so.
- No advised plane has been refused by the kernel in any merged trial record (NanoPC-T6 7 of 7, OK3572-C 4 of 4, Armadillo-X2 6 of 6, Raspberry Pi 5 6 of 6 accepted, observed 2026-12-19 and 2026-12-20): every "capability finding" label above is the note's reading, not a result. The one refusal seen, the X2's extra `EINVAL` candidate, was a harness effect (observed; cause read from source in the record).
- Weston's own placement was measured on one board only (OK3572-C, renderer for every view); all other Weston rows are predictions.
