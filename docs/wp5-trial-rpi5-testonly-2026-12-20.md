# WP5 compositor trial on the Raspberry Pi 5, 2026-12-20: advice and kernel TEST_ONLY per scene, Weston blocked by image

> Note, 2026-12-21: the raw logs, captures and pictures, and the superseded or internal pages, that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Record of the compositor trial of [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md) (§4 table, §6 evidence) on the Raspberry Pi 5 (BCM2712, vc4/HVS6), for the part that can run on this image, done as the NanoPC-T6 record [`wp5-trial-nanopc-t6-2026-12-19.md`](wp5-trial-nanopc-t6-2026-12-19.md) did it. Per scene: what `composition_core::advise` advises (`trial_advise`, [`wp5-trial-advise.md`](wp5-trial-advise.md)) and the kernel's atomic `TEST_ONLY` verdict on that advice. **The Weston column is blocked by image**: the board has no compositor (observed 2026-12-19 in [`wp5-trial-rpi5-2026-12-19.md`](wp5-trial-rpi5-2026-12-19.md), and the unit states read again on 2026-12-20, §5), and nothing was installed (plan §7). The farm-owner request for a compositor is `wp5-rpi5-compositor-request.md`.

Raw files: `wp5-trial-rpi5-testonly-2026-12-20/`. Tags: **observed 2026-12-20** (seen on the board in this session, board UTC 09:03:44 to 09:05:07), **read from source**, **inferred**, **not measured**. Portability evidence only: nothing here counts toward M1, M2 or M3, and no timing is claimed (the `*_ns` fields of the raw files are run context only).

## 1. Result (observed 2026-12-20)

- In **all six `bcm2712-rpi5-*` scenes** the kernel **accepted the advice at its first `TEST_ONLY` check**: `advise=accept`, `advise_candidates=1`, `advise_checks=1`, `advise_refusals=-`, and `advise_planes` (with `advise_target` for the composed scene) equal, plane for plane, what `trial_advise` printed on the host from `bcm2712-rpi5.xcheck`. No plane the advice assigns was refused, so **there is no finding for the engine's capability data** from these scenes.
- `video-nv12`: the advice composes the 640x360 to 960x540 NV12 video (blocker `Static(SCALING)`, from the file's `scaling=none`) onto a compose target on plane 107, with the desktop on plane 83; the kernel accepted that commit. Whether HVS6 would take the scaled NV12 layer on a plane of its own was **not tested** (the advice does not ask for it; see §7).
- **Unit, `/dev/dri` and debugfs state before and after are identical** (§5): `diff -u` printed nothing for any of the five compared files, and `weston-units-snapshot.sh compare` printed `SAME`. Only the `date -u` line differs.
- Weston's placement: **blocked by image: no compositor installed (observed 2026-12-19)** for every view; `same?` is `n/a` everywhere.

## 2. Provenance (observed 2026-12-20)

| Item | Value |
| --- | --- |
| Commit of this repository | `1f94d7e5db94` (host `trial_advise` and the board binary built from it) |
| Weston version | none: no compositor binary, package or unit (observed 2026-12-19 in the look; the units re-read as `not-found` in §5) |
| Kernel | `6.18.50+rpt-rpi-2712` (`uname -r`; also the `# kernel:` header of every `test-only/*.result.txt`) |
| Image | Raspberry Pi OS Lite trixie, as read in the look of 2026-12-19; not re-read here |
| Boot | boot id sha256 prefix `e1c71d98a8da`, the same before and after (`before/context.txt`, `after/context.txt`) |
| DRM device | `/dev/dri/card1`, driver `vc4-drm` (`/sys/class/drm/card1/device/driver`); `card0` is `v3d` (render only). debugfs `dri/1` is the vc4 device |
| Display | CRTC 94 (`crtc-2`) active on connector 35 `HDMI-A-1`; plane 83 on it with `fb=680` (fbcon), every other plane `crtc=(null)`, before and after (`before/debugfs-state.txt`) |
| `drm.debug` | `0`, before and after (`context.txt`); not written |

## 3. Capability data and plane-id check (observed 2026-12-20)

- Capability data for the advice: `crates/composition-fake/tests/data/trial-scenes/bcm2712-rpi5.xcheck` (from the 2026-11-28 probe; [`wp5-trial-scenes-rpi5.md`](wp5-trial-scenes-rpi5.md)), unchanged. Frame files: the matching `bcm2712-rpi5-<name>.frames.xcheck`, unchanged.
- **Plane ids match.** The file's output 94 and its 16 planes (primaries 48, 67, 83, 95; overlays 107, 118, 129, ..., 228) are all present with these ids in the board's debugfs state; CRTC 94 is the active CRTC. The tool's own probe of the device lists the planes that reach output 94 as `83,107,118,...,228,239,250,657` (`# device-planes:` header of each result file): the file's reachable planes (83 and the 12 overlays) plus 239, 250 and 657, which lie outside the file's 16-plane cut view (a documented limit of the data, `bcm2712-rpi5.xcheck` header). No id of the file is missing or different on the board, so the stop condition did not hold.
- `trial_advise` on the host: `cargo run -q -p composition-fake --example trial_advise -- crates/composition-fake/tests/data/trial-scenes/bcm2712-rpi5.xcheck <scene>` (exit 0 for all six; output in `advise/`).
- Board leg: `liftoff-crosscheck real` only (static aarch64 musl, `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, rustup musl target), copied to a work directory under `/tmp` on the board with the six frame files. Per scene: `liftoff-crosscheck real <scene>.frames.xcheck --device /dev/dri/card1 --out <scene>.result.txt`, run as the lease's login (in group `video`), no `sudo`; exit 0 for all six. libliftoff's `driver_real` was not built or run (`liftoff=not-run`), so there is no libliftoff column here. Every commit is `DRM_MODE_ATOMIC_TEST_ONLY`; nothing was shown and no modeset was made (read from source, `tools/liftoff-crosscheck/README.md` "Real device"). The work directory was removed afterwards.
- How the advise leg tests the advice (read from source, same README): `real` runs `composition_core::advise` with the device's `TEST_ONLY` check as its callback, on the device's capabilities with the file's per-plane scaling limits (here `none` on every plane). `advise_candidates=1`, `advise_checks=1` and `advise_refusals=-` mean the first candidate was checked once and accepted. Its planes equal `trial_advise`'s in every scene (compared in §6), which is the link between the host advice and the kernel verdict.
- Buffers: the tool's own zero-filled dumb buffers of the scene's size and format (NV12 as a two-plane import), all linear, not real client buffers.
- `dmesg` line count: 585 before the six runs and 585 after (no kernel line). With no refusal there was nothing to sort, so `drm.debug` was not touched.
- Verdicts were put into the tables with `python3 -I scripts/trial-table-fill.py advise/<scene>.table.txt verdicts.txt` (output in `filled/`); the Weston and `same?` cells were then set to the blocked-by-image text and `n/a`, and the composed row's cell extended with the target's verdict.

## 4. Commands (`<board>` is the only host placeholder)

```sh
# read-only look and before/after snapshot (all exit 0)
ssh <board> 'date -u; uname -r; ls /dev/dri; sudo -n fuser -v /dev/dri/*'
# <units> = weston seatd seatd-weston weston-graphical-session greetd lightdm gdm and the tty1 getty
ssh <board> "sudo -n sh -s snapshot /dev/stdout <units>" < scripts/weston-units-snapshot.sh
ssh <board> 'for u in <units>; do echo "== $u"; systemctl show -p LoadState,ActiveState,SubState,UnitFileState $u; done'
ssh <board> 'sudo -n cat /sys/kernel/debug/dri/1/state'
ssh <board> 'ls -l /dev/dri; sudo -n fuser -v /dev/dri/*'      # fuser exit 1: no holder
ssh <board> '<boot id sha256 prefix>; sudo -n dmesg | wc -l; sudo -n cat /sys/module/drm/parameters/debug; ls -A /tmp'
# TEST_ONLY of the advice, per scene (exit 0 each)
./liftoff-crosscheck real bcm2712-rpi5-<name>.frames.xcheck --device /dev/dri/card1 --out bcm2712-rpi5-<name>.result.txt
```

Raw files fetched from the board were passed through `sh scripts/redact-session-logs.sh --host <name> --user <login>` (no line changed). The empty `stderr` captures of the six runs were not kept.

## 5. Unit, /dev/dri and debugfs state before and after (observed 2026-12-20)

Before: board UTC 09:04:17 (`before/`), taken before anything was copied to the board. After: board UTC 09:05:07 (`after/`), taken after the six runs and after the work directory was removed.

`before/units-snapshot.txt` (equal to `after/units-snapshot.txt`):

```
default-target multi-user.target
dri-holder none
run-user none
unit gdm missing
unit getty@tty1 ActiveState active
unit getty@tty1 SubState running
unit getty@tty1 UnitFileState enabled
unit greetd missing
unit lightdm missing
unit seatd missing
unit seatd-weston missing
unit weston missing
unit weston-graphical-session missing
```

`before/systemctl-show.txt` (equal to `after/`): `weston`, `seatd`, `seatd-weston`, `weston-graphical-session`, `greetd`, `lightdm`, `gdm` each `LoadState=not-found`, `ActiveState=inactive`, `SubState=dead`; `getty@tty1` `loaded`, `active`, `running`, `enabled`. `before/dev-dri.txt` (equal to `after/`): `card0`, `card1`, `renderD128`, `by-path`; no holder.

The compare (`compare.txt`, run on the host on the fetched, redacted files):

```
$ diff -u before/units-snapshot.txt after/units-snapshot.txt
exit=0
$ diff -u before/systemctl-show.txt after/systemctl-show.txt
exit=0
$ diff -u before/debugfs-state.txt after/debugfs-state.txt
exit=0
$ diff -u before/dev-dri.txt after/dev-dri.txt
exit=0
$ diff -u before/context.txt after/context.txt
exit=0
$ sh scripts/weston-units-snapshot.sh compare before/units-snapshot.txt after/units-snapshot.txt
SAME
exit=0
$ diff -u before/date.txt after/date.txt
--- before/date.txt
+++ after/date.txt
@@ -1 +1 @@
-Sun 20 Dec 09:04:17 UTC 2026
+Sun 20 Dec 09:05:07 UTC 2026
exit=1
```

The only difference is the time. `context.txt` (boot id prefix, `dmesg` line count 585, `drm.debug` 0, the `/tmp` names) is identical, so the session left no file in `/tmp`. The full debugfs state (682 lines: planes, CRTCs, connectors) is identical, so the display was left on fbcon's plane 83 as found. No unit was started, stopped or changed.

## 6. Per scene: the §4 table (observed 2026-12-20)

Scene files: `crates/composition-fake/tests/data/trial-scenes/bcm2712-rpi5-<name>.scene`. Raw: `advise/<scene>.table.txt` and `filled/<scene>.table.txt` (host), `test-only/<scene>.result.txt` and `test-only/<scene>.stdout` (board). The verdict line under each table is the frame line of `result.txt` with the `*_ns` timing fields removed.

### 6.1 bcm2712-rpi5-fullscreen-linear (observed 2026-12-20)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| full | blocked by image: no compositor installed (observed 2026-12-19) | plane 83 (zpos 0) | n/a | yes (observed) |

```
frame 0 fullscreen-linear layers=1 alpha0=- advise=accept advise_placed=1/1 advise_planes=0:83 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:83 engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

### 6.2 bcm2712-rpi5-gears-single (observed 2026-12-20)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| gears | blocked by image: no compositor installed (observed 2026-12-19) | plane 83 (zpos 0) | n/a | yes (observed) |

```
frame 0 gears-single layers=1 alpha0=- advise=accept advise_placed=1/1 advise_planes=0:83 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:83 engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

### 6.3 bcm2712-rpi5-gears-trio (observed 2026-12-20)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| gearsa | blocked by image: no compositor installed (observed 2026-12-19) | plane 83 (zpos 0) | n/a | yes (observed) |
| gearsb | blocked by image: no compositor installed (observed 2026-12-19) | plane 107 (zpos 1) | n/a | yes (observed) |
| gearsc | blocked by image: no compositor installed (observed 2026-12-19) | plane 118 (zpos 2) | n/a | yes (observed) |

```
frame 0 gears-trio layers=3 alpha0=- advise=accept advise_placed=3/3 advise_planes=0:83,1:107,2:118 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:83,1:107,2:118 engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

Three linear XR24 300x300 layers on one HVS6 channel: no LBM/UPM/dlist refusal at this size (those budgets are not in the data; this scene did not reach them). — inferred from the verdict

### 6.4 bcm2712-rpi5-shm-window (observed 2026-12-20)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| shm | blocked by image: no compositor installed (observed 2026-12-19) | plane 83 (zpos 0) | n/a | yes (observed) |

```
frame 0 shm-window layers=1 alpha0=- advise=accept advise_placed=1/1 advise_planes=0:83 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:83 engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

(The advice sees format and modifier only; a real wl_shm buffer would not be a dmabuf. The verdict is for the dumb buffer of the same size and format.)

### 6.5 bcm2712-rpi5-translucent-panel (observed 2026-12-20)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| desktop | blocked by image: no compositor installed (observed 2026-12-19) | plane 83 (zpos 0) | n/a | yes (observed) |
| panel | blocked by image: no compositor installed (observed 2026-12-19) | plane 107 (zpos 1) | n/a | yes (observed) |

```
frame 0 translucent-panel layers=2 alpha0=- advise=accept advise_placed=2/2 advise_planes=0:83,1:107 advise_composed=- advise_blockers=- advise_target=- advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=accept engine=accept engine_planes=0:83,1:107 engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

The panel is AR24 with plane alpha 52428 and premultiplied blending; vc4 accepted both properties on overlay 107.

### 6.6 bcm2712-rpi5-video-nv12 (observed 2026-12-20)

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| desktop | blocked by image: no compositor installed (observed 2026-12-19) | plane 83 (zpos 0) | n/a | yes (observed) |
| video | blocked by image: no compositor installed (observed 2026-12-19) | compose (blocker: static, SCALING) | n/a | n/a (composed); its compose target on plane 107 accepted (observed) |

```
frame 0 video-nv12 layers=2 alpha0=- advise=accept advise_placed=1/2 advise_planes=0:83,1:- advise_composed=1 advise_blockers=1:Static(SCALING) advise_target=107 advise_candidates=1 advise_checks=1 advise_unmatched=0 advise_refusals=- advise_stable=1 plan=reject:NoPlane{layer:1;reasons:SCALING} engine=reject:NoPlane{layer:1;reasons:SCALING} engine_planes=- engine_refusals=- engine_stable=1 liftoff=not-run class=not-compared(no-liftoff)
```

`advise_target=107` equals `trial_advise`'s "compose run: 1..1, target on plane 107". The static planner and the engine refuse the frame (`NoPlane ... SCALING`) because they have no compose fallback; that is the data limit `scaling=none`, not a kernel verdict (`engine_refusals=-`, no check sent).

### 6.7 Summary (observed 2026-12-20)

| scene | advice | kernel TEST_ONLY on the advice |
|---|---|---|
| fullscreen-linear | 83 | accepted |
| gears-single | 83 | accepted |
| gears-trio | 83, 107, 118 | accepted |
| shm-window | 83 | accepted |
| translucent-panel | 83, 107 | accepted |
| video-nv12 | 83; video composed, target 107 | accepted |

Kernel `TEST_ONLY` on the advice: **accepted in 6 of 6 scenes**. Findings for the engine's capability data: **none** (no advised plane was refused). The data gaps of the xcheck header (scaling limits, SAND modifiers, LBM/UPM/dlist budgets) were not reached by an advised commit: the advice places at most three linear layers and no scaled one. — inferred from the table above

## 7. Not measured

- Weston's (or any compositor's) plane assignment on this board; the `same?` column; Weston debug output; two DRM state dumps under a compositor. Blocked by image.
- Whether HVS6 accepts the scaled NV12 video layer on a plane (the advice composes it, so no check asked for it); SAND-modifier buffers; any scene above three planes, so the LBM/UPM/dlist budgets.
- libliftoff's leg (`driver_real` not run in this item).
- Whether the scenes' buffer metadata matches what real clients would allocate on this stack.
- Timing, power, image quality; no picture (the KVM was not used, nothing was shown).

## 8. What was not done

No package installed; no compositor started; no unit, seat, udev, `config.txt`, `cmdline.txt` or boot configuration created or edited; no unit started or stopped; `drm.debug` not written; no non-`TEST_ONLY` commit. The capability data and the scene and frame files were not changed.
