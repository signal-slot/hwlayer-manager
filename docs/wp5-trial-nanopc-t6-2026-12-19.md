# WP5 compositor trial on the NanoPC-T6, 2026-12-19: advice and kernel TEST_ONLY per scene, Weston blocked by image

> Note, 2026-12-21: the raw logs, captures and pictures, and the superseded or internal pages, that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Record of the compositor trial of [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md) (§4 table, §6 evidence) on the NanoPC-T6 (RK3588, VOP2), for the part that can run on this image. Per scene: what `composition_core::advise` advises (`trial_advise`, [`wp5-trial-advise.md`](wp5-trial-advise.md)) and the kernel's atomic `TEST_ONLY` verdict on that advice. **The Weston column is blocked by image**: the board has no compositor (observed 2026-12-19, [`wp5-trial-nanopc-t6-look-2026-12-19.md`](wp5-trial-nanopc-t6-look-2026-12-19.md)), and nothing was installed (plan §7). The farm-owner request for a compositor is [`wp5-nanopc-t6-compositor-request.md`](wp5-nanopc-t6-compositor-request.md).

Raw files: `wp5-trial-nanopc-t6-2026-12-19/`. Tags: **observed 2026-12-19** (seen on the board in this session, board UTC 21:07:47 to 21:10:36); **observed 2026-12-20** for the `fullscreen-afbc` advise-leg rerun of §6.1 (board UTC 01:04:50 to 01:05:07), **read from source**, **inferred**, **not measured**. Portability evidence only: nothing here counts toward M1, M2 or M3, and no timing is claimed (the `*_ns` fields of the raw files are run context only).

## 1. Result (observed 2026-12-19)

- In the **six scenes the tool could run on 2026-12-19**, the kernel **accepted the advice at its first `TEST_ONLY` check**: `advise=accept`, `advise_candidates=1`, `advise_checks=1`, `advise_refusals=-`, and `advise_planes` equal, plane for plane, the planes `trial_advise` printed on the host from the recorded capability data. No plane the advice assigns was refused, so **there is no finding for the engine's capability data** from these scenes.
- **`rk3588-fullscreen-afbc`: accepted, observed 2026-12-20** (§6.1). On 2026-12-19 the advise leg made linear dumb buffers only (`skipped=buffer-1-not-made`), so the cell was `not measured`. On 2026-12-20 `liftoff-crosscheck real` built with its AFBC frame-layer path (commit `3da767f5c330`) made the 1920x1080 XR24 AFBC buffer (modifier `0x800000000000001`) and ran the advice's own `TEST_ONLY` check: `advise=accept advise_placed=1/1 advise_planes=0:33 advise_candidates=1 advise_checks=1 advise_refusals=-`, plane 33 as `trial_advise` printed on the host. So the kernel **accepted the advice in all seven scenes**. The run's unit states and debugfs state before and after are identical too (§6.1).
- **Unit states and debugfs state before and after are identical** (§5): `diff -u` printed nothing for the unit snapshot, the `systemctl show` output and `/sys/kernel/debug/dri/0/state`; `weston-units-snapshot.sh compare` printed `SAME`; the `dmesg` line count was 1054 before and after.
- Weston's placement: **blocked by image: no compositor installed (observed 2026-12-19)** for every view; `same?` is `n/a` everywhere.

## 2. Premise correction

The plan item assumed the units `weston`, `seatd-weston` and `weston-graphical-session` "installed but inactive" (from `conditions-before.txt` of 2026-12-14 and `board-regression-nanopc-t6-2026-12-15.md`). Those records hold `systemctl is-active` output only, which prints `inactive` for a unit that does not exist. On this board all three are **`LoadState=not-found`** (observed 2026-12-19, §5, as in the read-only look of the same day), and there is no `weston` binary. So no unit could be started, and none was: step 3 of the plan (start Weston, drive the scenes, dump the state twice) has nothing to run on this image.

## 3. Provenance (observed 2026-12-19)

| Item | Value |
| --- | --- |
| Commit of this repository | `11b207c43794` (binaries built from it, both legs) |
| Weston version | none: no weston binary or package on the board (observed 2026-12-19 in the look; not re-run here) |
| Kernel | `6.18.55-current-rockchip64` (`uname -r` in every runner summary, `test-only/*.runner.txt`) |
| Image | Armbian 26.8.10 trixie, as read in the look of 2026-12-19; not re-read in this session |
| Boot | boot id sha256 prefix `a80a7f3a5ec9`, the same before and after (`before/context.txt`, `after/context.txt`) |
| DRM device | `/dev/dri/card0`, driver `rockchip 1.0.0` (`driver.err`); HDMI-A-1 1920x1080 (runner `mode` line) |
| Display | plane 33 (`Cluster0-win0`) on `video_port0` with `fb=90` "allocated by [fbcon]", all other planes `crtc=(null)`, before and after (`before/debugfs-state.txt`) |

## 4. Capability data and tools

- Capability data for the advice: `crates/composition-fake/tests/data/trial-scenes/rk3588-nanopc-t6.xcheck` (from the 2026-12-13 probe, commit `2629a62`). Plane ids 33..75 on CRTC 81 match the debugfs state read in this session (observed 2026-12-19). The known data limits are in that file's header: Cluster planes list AFBC only (32 pairs per plane), linear on a Cluster plane is not listed, and the 5-plane refusal of 2026-11-28 cannot be expressed. No scene uses more than 3 planes, so the plane-count limit was **not exercised** here (not measured).
- `trial_advise` on the host: `cargo run -q -p composition-fake --example trial_advise -- crates/composition-fake/tests/data/trial-scenes/rk3588-nanopc-t6.xcheck <scene>` (exit 0 for all seven; output in `advise/`).
- Board leg: `liftoff-crosscheck real` (static aarch64 musl, `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`) and libliftoff's `driver_real` (`tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, libliftoff `c4226a7`, libdrm 2.4.123), run by `scripts/liftoff-board-run.sh --device /dev/dri/card0 --iterations 10`, no `--display-unit` (no compositor; nothing was stopped). Every commit of both legs is `DRM_MODE_ATOMIC_TEST_ONLY`; nothing was shown and no modeset was made (read from source, `tools/liftoff-crosscheck/README.md` "Real device").
- **How the advise leg tests the advice** (read from source, same README): `real` runs `composition_core::advise` with the device's `TEST_ONLY` check as its callback, on the device's capabilities with the file's per-plane scaling limits. `advise_candidates=1`, `advise_checks=1` and `advise_refusals=-` mean the first candidate was checked once and accepted. That candidate is the advice for the scene: its planes (`advise_planes`) equal `trial_advise`'s in every scene (compared by hand below). The frame files cannot name planes (trial-scenes handoff), so this equality is the link between the two.
- Buffers: the tool's own dumb buffers of the scene's size and format (zero-filled; NV12 as a two-plane DMA-BUF import), not real client buffers. Whether the scenes' metadata matches the gears demos' real buffers is **not measured** (no compositor to run them under).
- Verdicts were put into the tables with `scripts/trial-table-fill.py advise/<scene>.table.txt verdicts.txt` (output in `filled/`); the Weston and `same?` cells were then set to the blocked-by-image text and `n/a`.

## 5. Unit and debugfs state before and after (observed 2026-12-19)

Before: board UTC 21:07:57 (`before/`). After: board UTC 21:10:36 (`after/`). Commands (`<board>` is the only host placeholder, all exit 0):

```sh
ssh <board> sh -s snapshot /dev/stdout weston seatd-weston weston-graphical-session greetd < scripts/weston-units-snapshot.sh
ssh <board> 'for u in weston seatd-weston weston-graphical-session; do echo "== $u"; systemctl show -p LoadState,ActiveState,SubState,UnitFileState $u; done'
ssh <board> 'cat /sys/kernel/debug/dri/0/state'
ssh <board> 'date -u; <boot id sha256 prefix>; dmesg | wc -l; ls /tmp'
```

`before/units-snapshot.txt` (equal to `after/units-snapshot.txt`):

```
default-target graphical.target
dri-holder none
run-user none
unit greetd missing
unit seatd-weston missing
unit weston missing
unit weston-graphical-session missing
```

`before/systemctl-show.txt` (equal to `after/`): for each of `weston`, `seatd-weston`, `weston-graphical-session`: `LoadState=not-found`, `ActiveState=inactive`, `SubState=dead`, `UnitFileState=` (empty).

The compare (`compare.txt`, run on the host on the fetched, redacted files):

```
$ diff -u before/units-snapshot.txt after/units-snapshot.txt
exit=0
$ diff -u before/systemctl-show.txt after/systemctl-show.txt
exit=0
$ diff -u before/debugfs-state.txt after/debugfs-state.txt
exit=0
$ sh scripts/weston-units-snapshot.sh compare before/units-snapshot.txt after/units-snapshot.txt
SAME
exit=0
$ diff -u before/context.txt after/context.txt
--- before/context.txt
+++ after/context.txt
@@ -1,4 +1,4 @@
-Sat Dec 19 09:07:57 PM UTC 2026
+Sat Dec 19 09:10:36 PM UTC 2026
 a80a7f3a5ec9
 1054
 systemd-private-...-rsyslog.service-...
exit=1
```

(File timestamps of the diff header and the `/tmp` entry names are shortened here; the full output is in `compare.txt`.) The only difference is the `date -u` line; boot id, `dmesg` line count (1054) and the `/tmp` listing are the same, so the session left no file in `/tmp` (the runner's work directories were removed: `CLEANUP: board work directory removed`, `restore: ok` in every runner summary). Nothing held `/dev/dri` before or after.

## 6. Per scene: the §4 table (observed 2026-12-19)

Scene files: `crates/composition-fake/tests/data/trial-scenes/rk3588-<name>.scene`; frame files: the matching `rk3588-<name>.frames.xcheck`, unchanged. Raw: `advise/<scene>.table.txt` (host), `test-only/<scene>/result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` and `test-only/<scene>.runner.txt` (board). The verdict line quoted under each table is the frame line of `result.txt` with the `*_ns` timing fields removed.

### 6.1 rk3588-fullscreen-afbc (observed 2026-12-19)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| full | blocked by image: no compositor installed (observed 2026-12-19) | plane 33 (zpos 0) | n/a | yes (observed 2026-12-20, AFBC buffer path) |

**TEST_ONLY of the advice, observed 2026-12-20** (board UTC 01:04:50 to 01:05:07, same boot id prefix `a80a7f3a5ec9` as 2026-12-19). Raw files: `wp5-trial-nanopc-t6-2026-12-19/afbc-2026-12-20/`, the tool's output as `testonly-afbc.txt`, the runner's files in `run/` and its summary in `runner.txt`.

- Binaries from commit `3da767f5c330`: `liftoff-crosscheck` by `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml` (static aarch64 musl), `driver_real` by `tools/liftoff-crosscheck/build-liftoff-aarch64.sh` (libliftoff `c4226a7`, libdrm 2.4.123).
- Command (`<board>` is the only host placeholder): `BOARD_SSH=<board> scripts/liftoff-board-run.sh --bin-dir <bin> --frames docs/wp5-trial-nanopc-t6-2026-12-19/frames/rk3588-fullscreen-afbc-afbc-layers.frames.xcheck --device /dev/dri/card0 --iterations 10 --out <out>`; `STEP driver_real exit=0`, `STEP liftoff-crosscheck exit=0`, `restore: ok`, `run: ok`. The frame file has `liftoff-afbc-layers on` before its first frame and is otherwise the trial frame file; the result header shows `# afbc-layers: on; buffers with an Arm AFBC modifier are AFBC framebuffers (ADDFB2 with the modifier, header plus payload), never written`. Every commit is `TEST_ONLY`; nothing was shown.
- The verdict line (frame line of `testonly-afbc.txt`, `*_ns` timing fields removed):

```
frame 0 fullscreen-afbc layers=1 alpha0=- advise=accept advise_placed=1/1 advise_planes=0:33 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:33 engine_refusals=- engine_stable=1 liftoff=accept liftoff_placed=1/1 liftoff_planes=0:33 liftoff_composed=- class=same-split
```

- `advise_planes=0:33` equals the plane `trial_advise` printed on the host (`advise/rk3588-fullscreen-afbc.table.txt`), so this is the kernel's verdict on the advice. No refusal, so no capability-data finding; the plane-count check of [`rk3588-vop2-atomic-check-source.md`](rk3588-vop2-atomic-check-source.md) §4 was not needed, and the count is 1 anyway: the only plane on CRTC 81 before the run is fbcon's plane 33 (`before/debugfs-state.txt`), the same plane the advice uses, so the commit has one plane on the output, under the budget of four (C1). — inferred from the debugfs state and the verdict line
- The header also has four `# not-offered:` lines: planes 57, 63, 69 and 75 (Esmart) do not offer XR24 with `0x0800000000000001` in IN_FORMATS. These are facts of the kernel's format list, not refusals; no check was sent for them, and the advice did not name those planes.
- Unit states, debugfs state before and after (`afbc-2026-12-20/compare.txt`, the same commands as §5, compared on the host): `diff -u` printed nothing for `units-snapshot.txt` (all three Weston units and `greetd` `missing`, `dri-holder none`), `systemctl-show.txt` (each of `weston`, `seatd-weston`, `weston-graphical-session`: `LoadState=not-found`, `ActiveState=inactive`, `SubState=dead`) and `debugfs-state.txt`; `weston-units-snapshot.sh compare` printed `SAME`. In `context.txt` only the `date -u` line differs; boot id, `dmesg` line count (1059) and the `/tmp` names are equal. The `/tmp` entry `yakogl-kexec` was there before the run and is not this session's. No unit was started, stopped or changed.

The 2026-12-19 advise-leg line, kept for the record:

```
frame 0 fullscreen-afbc layers=1 alpha0=- skipped=buffer-1-not-made liftoff=skipped:unsupported-modifier class=not-compared(liftoff-skipped)
```

Supplementary, libliftoff's leg on the same scene with `liftoff-afbc-layers on` added (`frames/rk3588-fullscreen-afbc-afbc-layers.frames.xcheck`; only the directive and one comment differ from the trial frame file), `test-only/rk3588-fullscreen-afbc-afbc-layers/liftoff.out`:

```
frame 0 fullscreen-afbc liftoff verdict=accept placed=1/1 planes=0:33 composed=- apply_ns=82538 test_ns=27416
```

The kernel accepted a 1920x1080 XR24 AFBC (16x16) buffer on plane 33, the plane the advice names. Not the advised commit itself (libliftoff's request), so the cell above is not filled from it; it is filled from the 2026-12-20 advise-leg run above. — inferred

### 6.2 rk3588-fullscreen-linear (observed 2026-12-19)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| full | blocked by image: no compositor installed (observed 2026-12-19) | plane 57 (zpos 0) | n/a | yes (observed) |

```
frame 0 fullscreen-linear layers=1 alpha0=- advise=accept advise_placed=1/1 advise_planes=0:57 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:57 engine_refusals=- engine_stable=1 liftoff=accept liftoff_placed=1/1 liftoff_planes=0:75 liftoff_composed=- class=same-split
```

### 6.3 rk3588-gears-single (observed 2026-12-19)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| gears | blocked by image: no compositor installed (observed 2026-12-19) | plane 57 (zpos 0) | n/a | yes (observed) |

```
frame 0 gears-single layers=1 alpha0=- advise=accept advise_placed=1/1 advise_planes=0:57 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:57 engine_refusals=- engine_stable=1 liftoff=accept liftoff_placed=1/1 liftoff_planes=0:75 liftoff_composed=- class=same-split
```

### 6.4 rk3588-gears-trio (observed 2026-12-19)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| es2gears | blocked by image: no compositor installed (observed 2026-12-19) | plane 57 (zpos 0) | n/a | yes (observed) |
| eglgears | blocked by image: no compositor installed (observed 2026-12-19) | plane 63 (zpos 1) | n/a | yes (observed) |
| egltri | blocked by image: no compositor installed (observed 2026-12-19) | plane 69 (zpos 2) | n/a | yes (observed) |

```
frame 0 gears-trio layers=3 alpha0=- advise=accept advise_placed=3/3 advise_planes=0:57,1:63,2:69 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:57,1:63,2:69 engine_refusals=- engine_stable=1 liftoff=accept liftoff_placed=3/3 liftoff_planes=0:63,1:69,2:75 liftoff_composed=- class=same-split
```

### 6.5 rk3588-shm-window (observed 2026-12-19)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| shm | blocked by image: no compositor installed (observed 2026-12-19) | plane 57 (zpos 0) | n/a | yes (observed) |

```
frame 0 shm-window layers=1 alpha0=- advise=accept advise_placed=1/1 advise_planes=0:57 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:57 engine_refusals=- engine_stable=1 liftoff=accept liftoff_placed=1/1 liftoff_planes=0:75 liftoff_composed=- class=same-split
```

(The advice sees format and modifier only; a real wl_shm buffer would not be a dmabuf at all, and Weston 12.0.5 sends wl_shm to the renderer, read from source in [`weston-12.0.5-state-propose-source.md`](weston-12.0.5-state-propose-source.md). The verdict is for the dumb buffer of the same size and format.)

### 6.6 rk3588-translucent-panel (observed 2026-12-19)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| desktop | blocked by image: no compositor installed (observed 2026-12-19) | plane 57 (zpos 0) | n/a | yes (observed) |
| panel | blocked by image: no compositor installed (observed 2026-12-19) | plane 63 (zpos 1) | n/a | yes (observed) |

```
frame 0 translucent-panel layers=2 alpha0=- advise=accept advise_placed=2/2 advise_planes=0:57,1:63 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:57,1:63 engine_refusals=- engine_stable=1 liftoff=accept liftoff_placed=2/2 liftoff_planes=0:69,1:75 liftoff_composed=- class=same-split
```

### 6.7 rk3588-video-nv12 (observed 2026-12-19)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| desktop | blocked by image: no compositor installed (observed 2026-12-19) | plane 57 (zpos 0) | n/a | yes (observed) |
| video | blocked by image: no compositor installed (observed 2026-12-19) | plane 63 (zpos 1) | n/a | yes (observed) |

```
frame 0 video-nv12 layers=2 alpha0=- advise=accept advise_placed=2/2 advise_planes=0:57,1:63 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:57,1:63 engine_refusals=- engine_stable=1 liftoff=accept liftoff_placed=2/2 liftoff_planes=0:69,1:75 liftoff_composed=- class=same-split
```

### 6.8 Summary (observed 2026-12-19)

| scene | advice | kernel TEST_ONLY on the advice | libliftoff (separate, its own planes) |
|---|---|---|---|
| fullscreen-afbc | 33 | accepted (observed 2026-12-20, AFBC buffer path) | 33, accepted (with the AFBC opt-in) |
| fullscreen-linear | 57 | accepted | 75, accepted |
| gears-single | 57 | accepted | 75, accepted |
| gears-trio | 57, 63, 69 | accepted | 63, 69, 75, accepted |
| shm-window | 57 | accepted | 75, accepted |
| translucent-panel | 57, 63 | accepted | 69, 75, accepted |
| video-nv12 | 57, 63 | accepted | 69, 75, accepted |

Kernel `TEST_ONLY` on the advice: **accepted in 7 of 7 scenes** (six observed 2026-12-19, `fullscreen-afbc` observed 2026-12-20). Findings for the engine's capability data: **none** (no advised plane was refused). The data limits of the xcheck header (Cluster linear, the 5-plane refusal) were not touched by these scenes: the advice places no linear buffer on a Cluster plane and uses at most 3 planes. — inferred from the table above

## 7. Not measured

- Weston's (or any compositor's) plane assignment on this board; the `same?` column; Weston debug output; two DRM state dumps under a compositor. Blocked by image.
- Whether the scenes' buffer metadata (size, format, modifier) matches what the installed gears demos would get from Mesa under a compositor.
- Any scene above 3 planes, so the 5-plane limit; Cluster planes with linear buffers.
- Timing, power, image quality; no picture (the KVM was not used, nothing was shown).

## 8. What was not done

No package installed; no unit, `weston.ini`, udev, seat or boot configuration created or edited; no unit started or stopped; no non-`TEST_ONLY` commit. Raw files fetched from the board were passed through `scripts/redact-board-log.sh` (no line changed); the runner's own scrub replaced the board's ssh name in its outputs, which also turned the probe file name in the `# origin:` header of `result.txt` into `rk3588-<board>-2026-12-13.probe.txt` (the real name is `fixtures/rk3588-nanopc-t6-2026-12-13.probe.txt`).
