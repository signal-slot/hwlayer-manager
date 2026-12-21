# WP5 compositor trial on stm32mp257f-dk, 2026-12-20

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This record covers the compositor trial of `docs/wp5-compositor-trial-plan.md` on `stm32mp257f-dk` (STM32MP257F-DK, ST LTDC, ST's stock OpenSTLinux Weston image). It follows `docs/wp5-trial-runbook-stm32mp257f-dk.md`. For each scene it gives:

- the planes the running ST Weston gave each view, read from two debugfs `state` dumps;
- what `composition_core::advise` advises for the same scene;
- the kernel's TEST_ONLY verdict on the advice.

Differences are reported, not graded. Tags: **observed 2026-12-20** (this run), **read from source**, **inferred**, **not measured**. Nothing here counts toward M1, M2 or M3. Raw files are in `wp5-trial-stm32mp257f-dk-2026-12-20/`. `<board>` is the only host placeholder.

## Result in short

Observed 2026-12-20 unless tagged otherwise:

- **Weston gave a plane to one view in six scenes: the full-screen EGL client of scene a.** The client's buffer was scanned out directly on primary plane 34. Every other view was composed by the GL renderer into Weston's own frame on plane 34. That includes the SHM windows, the AR24 and XR24 linear dma-buf windows and the NV12 linear dma-buf video.
- **Overlay planes 42 and 49 were never bound by Weston** (`crtc=(null)`, `fb=0` in all 12 scene dumps and in the idle and after-restore dumps).
- **`advise` puts every view on a plane** (34, or 34 + 42). The kernel accepted that advice by TEST_ONLY for scenes a to e (Weston stopped through `display-guard.sh`).
- **For scene f the kernel refused the advised NV12 640x360 → 960x540 view on plane 42 with `EINVAL`** (four refusals). `advise` then composed the video, and the engine rejected the frame (`BackendRejected`). This is a finding for the engine's capability data (NV12 with a 1.5x upscale on plane 42). It agrees with the 2026-12-15 refusal of `combo-nv12-upscale-2x` (`liftoff-board-stm32mp257f-dk-2026-12-15.md`). Which kernel check refused it was not isolated (inferred).
- Per view: Weston and advise agree on 1 of 10 views (scene a). The other 9 differ: renderer against a plane.
- The `drm-backend` debug scope is **not measured** (it would need an image or unit change: no `--debug`). A KVM picture of every scene was taken through the KVM MCP tool. `scripts/kvm-snapshot.sh` itself could not capture (exit 2, no KVM URL on this machine). The units compare before and after says `SAME`.

## Provenance

| Item | Value (observed 2026-12-20) |
| --- | --- |
| Commit of this repository | `f2f5f4c5c3ce` (tip of `main` when the work started; the scene, frame and runbook files are those of this commit) |
| Weston version (`weston --version`) | Weston 13.0.1 (`weston 13.0.1`; the log says `Build: 13.0.1`). It is the scarthgap version that the source study read (`stm32mp257-weston-debug-scope-source.md`), so the conclusions drawn from the 13.0.1 source apply. |
| Kernel (`uname -r`) | `6.6.129` |
| Image | `ST OpenSTLinux - Weston - 5.0.17-openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10 (scarthgap)` |
| Renderer | GL renderer, `Vivante GCNANOULTRA31_VIP2`, OpenGL ES 3.1 V6.4.21 (Weston log) |
| Running command line | `/usr/bin/weston --modules=systemd-notify.so --log=/home/weston/weston.log` (no `--debug`, `-l` or `-f`); `/etc/default/weston` has no `OPTARGS` |
| Output | HDMI-A-1, CRTC 41, 1920x1080@60 (Weston log and debugfs `mode:` line); the scenes' output size 1920x1080 equals it |
| Host time | the record uses the host UTC clock, 19:49 to 20:10 UTC; the board clock read about 5 minutes behind |

## Capability data used

- Source: a fresh `modetest -M stm -p` read (raw `look/modetest-p.txt`, taken with Weston running, read only) and the debugfs `state` dumps (observed 2026-12-20).
- **It equals the repository's xcheck data for this board.** Planes 34 (primary, CRTC 41), 42 and 49 each have `zpos` range 0..2 and `alpha` 0..65535. There is no `pixel blend mode` property. Every format is LINEAR only. The format lists equal those of `stm32mp257-dk.xcheck` plus `C8`, which the file leaves out on purpose. NV12/NV21/YU12/YV12 are on plane 42 only, the packed YUV formats on 34 and 42, and plane 49 has RGB only. The plane `rotation` property was read but not compared beyond this.
- Xcheck file: `crates/composition-fake/tests/data/trial-scenes/stm32mp257-dk.xcheck`; frame files `stm32mp257-dk-<scene>.frames.xcheck` (`profile generic`, per-plane `scaling=`).

## How the scenes were shown and read

- Clients were started on the board, as root, against Weston's socket `wayland-1` in `XDG_RUNTIME_DIR=/home/weston`. Each got `WAYLAND_DEBUG=client`, which only logs on the client side, so the exact buffers each client handed Weston were recorded (`clients/bufs-*.txt`). Nothing in Weston, its units or its configuration was changed. Helper scripts are in `session-scripts/`.
- Per scene: start the clients, wait 5 s, take state dump 1, wait 4 s, take state dump 2, take 30 samples of the plane fb ids 50 ms apart (`dumps/fbsample-*.txt`), read `/sys/kernel/debug/dri/0/framebuffer` (`dumps/framebuffer-*.txt`), take the KVM picture, then stop the clients.
- `python3 -I scripts/drm-state-assign.py --diff` said `AGREE` (exit 0) for all six pairs, so **the dumps agree** for every scene. `scripts/trial-scene-annotate.py --crtc 41` filled `compositor=` (exit 0 for all six). Two lines were corrected by hand; see scenes d and f. The annotated copies are in `advise/stm32mp257-dk-*.scene`; the scene files in the repository were not changed.
- **Renderer frame and direct scan-out, told apart by framebuffer ids** (observed 2026-12-20):
  - In the renderer-only scenes, plane 34 cycled through Weston's three renderer framebuffers 54, 57 and 58.
  - In scene a, plane 34 cycled through three framebuffers created after the client started (59, 60, 61). The client made three buffers. The three framebuffers were gone after the client stopped, and plane 34 went back to the renderer ring.
  - In scenes d, e and f no framebuffer was ever created for the clients' dma-bufs (the framebuffer list stayed 54/57/58). Weston did not reach `AddFB` for them. Why is **not measured**: the debug scope that would say it was not available.
- The debugfs dumps' `start=`, `dma_addr=` and `vaddr=` values are replaced by `<addr>`; EDID serials in the Weston logs are replaced by `<serial>`.

## Scenes

### Scene stm32mp257-dk-a-egl-fullscreen

Observed 2026-12-20 unless marked otherwise.

- Scene file: `crates/composition-fake/tests/data/trial-scenes/stm32mp257-dk-a-egl-fullscreen.scene`.
- Client: `weston-simple-egl -f -o`. It made three 1920x1080 buffers, stride 7680, through Vivante's private `wl_viv` protocol, not linux-dmabuf. Weston showed them as KMS XR24 linear framebuffers.
- Source of the compositor's assignment: DRM state dumps plus the fb-id samples. The Weston debug scope is not measured.
- State dump 1: `dumps/state-a-egl-fullscreen-1.txt`, taken 19:55:00 board time.
- State dump 2: `dumps/state-a-egl-fullscreen-2.txt`, taken 4 s later.
- The two dumps agree: yes (`AGREE`, 1 active plane).
- Advice: `advise/advise-a-egl-fullscreen.txt`; filled table `advise/filled-a-egl-fullscreen.txt`.

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| full | plane 34 | plane 34 (zpos 0) | yes | yes (observed) |

- Weston: plane 34 carries the client's own buffers (fb 59/60/61, direct scan-out). The shell panel is not visible: the fullscreen client covers it.
- TEST_ONLY result: accepted (`advise=accept advise_placed=1/1 advise_planes=0:34`, engine accept `0:34`).
- Buffer metadata matches the real client buffers: yes for size and format (1920x1080, XR24 on the KMS side, modifier 0x0 in the dump).

### Scene stm32mp257-dk-b-shm-window

Observed 2026-12-20 unless marked otherwise.

- Scene file: `crates/composition-fake/tests/data/trial-scenes/stm32mp257-dk-b-shm-window.scene`.
- Client: `weston-presentation-shm`, a wl_shm 250x250 buffer of format 1 (XRGB8888 = XR24), in a ring of 12 buffers. The image has no `weston-simple-shm`.
- Source of the compositor's assignment: DRM state dumps.
- State dump 1: `dumps/state-b-shm-window-1.txt`, taken 19:55:47 board time.
- State dump 2: `dumps/state-b-shm-window-2.txt`, taken 4 s later.
- The two dumps agree: yes.
- Advice: `advise/advise-b-shm-window.txt`.

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| shm | renderer | plane 34 (zpos 0) | no | yes (observed) |

- Weston: one active plane, 34, carrying renderer frames 54/57/58. The window sat at about 542,142, not at the scene's placeholder `dst`.
- TEST_ONLY result: accepted (`advise_planes=0:34`, engine accept).
- Buffer metadata matches the real client buffers: yes (250x250 XR24).

### Scene stm32mp257-dk-c-shm-terminal

Observed 2026-12-20 unless marked otherwise.

- Scene file: `crates/composition-fake/tests/data/trial-scenes/stm32mp257-dk-c-shm-terminal.scene`.
- Clients: `weston-presentation-shm` (250x250 XR24 wl_shm) and `weston-terminal` (wl_shm 806x491 ARGB8888 = AR24, stride 3224, decorations included).
- Source of the compositor's assignment: DRM state dumps.
- State dump 1: `dumps/state-c-shm-terminal-1.txt`, taken 19:56:15 board time.
- State dump 2: `dumps/state-c-shm-terminal-2.txt`, taken 4 s later.
- The two dumps agree: yes.
- Advice: `advise/advise-c-shm-terminal.txt`.

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| shm-window | renderer | plane 34 (zpos 0) | no | yes (observed) |
| terminal | renderer | plane 42 (zpos 1) | no | yes (observed) |

- TEST_ONLY result: accepted (`advise_planes=0:34,1:42`, engine accept `0:34,1:42`). The kernel took the AR24 `blend=premul` view on plane 42 (premultiplied is the kernel default on a plane without the property, inferred). The engine profile's straight-alpha rule (`Stm32Ltdc`) was not tested here, because the frame files use `profile generic`.
- Buffer metadata matches the real client buffers: **no, for the terminal's size**. The real buffer is 806x491; the scene's placeholder is 700x450. The format (AR24) matches. Mismatch reported, scene file not changed. The scene is kept because both views were on the renderer whatever their size (inferred).

### Scene stm32mp257-dk-d-translucent-panel

Observed 2026-12-20 unless marked otherwise.

- Scene file: `crates/composition-fake/tests/data/trial-scenes/stm32mp257-dk-d-translucent-panel.scene`.
- Client: `gst-launch-1.0 videotestsrc pattern=solid-color foreground-color=0xccff8000 ! video/x-raw,format=BGRA,width=400,height=300 ! waylandsink`. It sends a linear dma-buf of 400x300 AR24 (stride 1664, modifier 0) with per-pixel alpha 0xcc, plus waylandsink's 1x1 XR24 wl_shm background surface. This image's `videotestsrc` has no `alpha` property. No installed client gives a translucent SHM panel of this size.
- Source of the compositor's assignment: DRM state dumps plus the framebuffer list.
- State dump 1: `dumps/state-d-translucent-panel-1.txt`, taken 19:57:12 board time.
- State dump 2: `dumps/state-d-translucent-panel-2.txt`, taken 4 s later.
- The two dumps agree: yes.
- Advice: `advise/advise-d-translucent-panel.txt`.

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| desktop | renderer | plane 34 (zpos 0) | no | yes (observed) |
| panel | renderer | plane 42 (zpos 1) | no | yes (observed) |

- **`desktop` was annotated by hand.** `trial-scene-annotate.py` matched it to `plane:34` by size and format only. Plane 34 carried the renderer ring (54/57/58), and no 1920x1080 client buffer existed in this scene. The "desktop" here is the shell background, the panel and ST's demo launcher, all composed.
- No framebuffer was created for the AR24 dma-buf panel (framebuffer list unchanged).
- TEST_ONLY result: accepted (`advise_planes=0:34,1:42`, engine accept).
- Buffer metadata matches the real client buffers: the panel's size and format match (400x300 AR24, linear). Two things differ:
  - The translucency is per-pixel alpha, not the scene's plane alpha 52428.
  - The scene's desktop layer has no client buffer.
  The picture shows the panel opaque orange, consistent with waylandsink drawing over its black background surface (inferred). Mismatch reported, scene file not changed.

### Scene stm32mp257-dk-e-two-windows

Observed 2026-12-20 unless marked otherwise.

- Scene file: `crates/composition-fake/tests/data/trial-scenes/stm32mp257-dk-e-two-windows.scene`.
- Clients: two `gst-launch-1.0 videotestsrc ... format=BGRx,width=960,height=540 ! waylandsink`, each a linear dma-buf of 960x540 XR24 (stride 3840, modifier 0), each with a 1x1 background surface.
- Source of the compositor's assignment: DRM state dumps plus the framebuffer list.
- State dump 1: `dumps/state-e-two-windows-1.txt`, taken 19:57:43 board time.
- State dump 2: `dumps/state-e-two-windows-2.txt`, taken 4 s later.
- The two dumps agree: yes.
- Advice: `advise/advise-e-two-windows.txt`.

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| window-a | renderer | plane 34 (zpos 0) | no | yes (observed) |
| window-b | renderer | plane 42 (zpos 1) | no | yes (observed) |

- The windows overlapped on the glass (about 307,490 and 329,170). No framebuffer was created for either dma-buf.
- TEST_ONLY result: accepted (`advise_planes=0:34,1:42`, engine accept).
- Buffer metadata matches the real client buffers: yes for size, format and modifier (960x540 XR24 linear). The positions are Weston's, not the scene's placeholder `dst`.

### Scene stm32mp257-dk-f-video-nv12

Observed 2026-12-20 unless marked otherwise.

- Scene file: `crates/composition-fake/tests/data/trial-scenes/stm32mp257-dk-f-video-nv12.scene`.
- Client: `gst-launch-1.0 videotestsrc pattern=smpte ! video/x-raw,format=NV12,width=640,height=360 ! waylandsink`, a linear dma-buf of 640x360 NV12 (two planes, stride 640, modifier 0), plus the 1x1 background surface. `weston-simple-dmabuf-v4l` was not used: it needs a V4L2 capture setup, and gst gives the same buffer kind.
- Source of the compositor's assignment: DRM state dumps plus the framebuffer list.
- State dump 1: `dumps/state-f-video-nv12-1.txt`, taken 19:58:09 board time.
- State dump 2: `dumps/state-f-video-nv12-2.txt`, taken 4 s later.
- The two dumps agree: yes.
- Advice: `advise/advise-f-video-nv12.txt`.

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| desktop | renderer | plane 34 (zpos 0) | no | no, errno=EINVAL (observed) |
| video | renderer | plane 42 (zpos 1) | no | no, errno=EINVAL (observed), plane named in refusal |

- `desktop` was annotated by hand to `renderer`, as in scene d. No framebuffer was created for the NV12 dma-buf. Weston showed the video unscaled at 640x360 (about 102,50), while the scene places it scaled to 960x540.
- TEST_ONLY result: **refused** for the planner-only advice (video NV12 640x360 → 960x540 on plane 42). The board's `advise` run tried that assignment and got `advise_refusals=EINVAL,EINVAL,EINVAL,EINVAL`, then settled on `advise_placed=1/2 advise_planes=0:34,1:- advise_composed=1 advise_target=42 advise_blockers=1:Backend`. The engine gave `engine=reject:BackendRejected{candidates:2}` with `engine_refusals=EINVAL,EINVAL`. The verdict line `scene stm32mp257-dk-f-video-nv12 refused errno=EINVAL plane=42` was transcribed by hand from `testonly/result-f-video-nv12.txt`. The table shows the refusal on both rows because the TEST_ONLY commit covers the whole assignment. **A plane that advise assigns and the kernel refuses is a finding for the engine's capability data:** the xcheck lists plane 42 with `scaling=up:0x4380000` and NV12, and the kernel refused NV12 at 1.5x on it with the CRTC off and a TEST_ONLY modeset. The CRTC state (off, `liftoff-modeset` only for libliftoff) is a possible confounder. Scenes a to e passed in the same state, and the 2026-12-15 run also refused only the NV12 upscale frame, so the upscale or the NV12-with-scaling path is the likely cause (inferred, not isolated).
- Buffer metadata matches the real client buffers: yes for the video buffer (640x360 NV12 linear). The scene's desktop layer has no client buffer.

## Kernel TEST_ONLY of the advice

Observed 2026-12-20. Stdout is in `testonly/tonly-console.txt`; results are `testonly/result-<scene>.txt`, libliftoff output `testonly/liftoff-<scene>.out`, stderr `testonly/{driver,crosscheck}-<scene>.err`.

The hand sequence of runbook §8.3 was used, so Weston was stopped **once**. The bundle copied to the board work directory held:

- `liftoff-crosscheck`, cross-built with `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml` (static, aarch64-unknown-linux-musl);
- `driver_real`, built with `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh` (libliftoff `c4226a7`, libdrm 2.4.123, static);
- `display-guard.sh`, the six frame files and their `liftoff-modeset on` copies (`scripts/liftoff-frame-variant.sh --modeset`, `testonly/*-modeset.xcheck`).

`bash scripts/liftoff-board-run.sh --dry-run ...` was run on the host first and printed the expected command list. Then, on the board:

1. `sh display-guard.sh detect` listed `display-manager.service`, `weston-graphical-session.service` and `seatd-weston.service`.
2. `sh display-guard.sh stop` printed `DISPLAY-GUARD stopped` for each of the three, exit 0. All three were then `inactive`, no process held `/dev/dri`, and `card0-HDMI-A-1/enabled` read `disabled`.
3. Per scene: `./driver_real --device /dev/dri/card0 <scene>-modeset.xcheck`, then `./liftoff-crosscheck real <scene>.xcheck --device /dev/dri/card0 --liftoff liftoff-<scene>.out --iterations 100 --out result-<scene>.txt`. Every call exited 0.
4. `sh display-guard.sh restore` printed `DISPLAY-GUARD restored seatd-weston.service active`, then `weston-graphical-session.service`, then `display-manager.service`, exit 0. All three were `active` and the output `enabled` again.
5. `dmesg` had 1260 lines before and after: TEST_ONLY printed nothing.

Result header: `driver: stm`, `options: profile=Generic scaling=34=up:0x4380000/down:0x10000,42=up:0x4380000/down:0x10000,49=none`, `device-outputs: 41`, `device-planes: 34,42,49`.

| scene | advise (TEST_ONLY on board) | engine | libliftoff (modeset copy) | class |
|---|---|---|---|---|
| a-egl-fullscreen | accept 1/1 `0:34` | accept `0:34` | accept 0/1 | advise-more-planes |
| b-shm-window | accept 1/1 `0:34` | accept `0:34` | accept 0/1 | advise-more-planes |
| c-shm-terminal | accept 2/2 `0:34,1:42` | accept `0:34,1:42` | accept 1/2 `1:34` | advise-more-planes |
| d-translucent-panel | accept 2/2 `0:34,1:42` | accept `0:34,1:42` | accept 1/2 `1:34` | advise-more-planes |
| e-two-windows | accept 2/2 `0:34,1:42` | accept `0:34,1:42` | accept 0/2 | advise-more-planes |
| f-video-nv12 | accept 1/2 `0:34`, video composed (target 42), refusals `EINVAL` x4 | reject `BackendRejected{candidates:2}`, `EINVAL` x2 | accept 0/2 | advise-more-planes |

Verdict lines (`advise/verdicts.txt`, input of `scripts/trial-table-fill.py`, exit 0 for all six):

```
scene stm32mp257-dk-a-egl-fullscreen accepted
scene stm32mp257-dk-b-shm-window accepted
scene stm32mp257-dk-c-shm-terminal accepted
scene stm32mp257-dk-d-translucent-panel accepted
scene stm32mp257-dk-e-two-windows accepted
scene stm32mp257-dk-f-video-nv12 refused errno=EINVAL plane=42
```

The timing fields in the result files were taken but are not compared here (timing is out of scope, not measured as a claim).

## Weston's own assignment (drm-backend debug scope)

**not measured** (it would need a unit change: `--debug` is not on the running command line and cannot be added without a changed unit). Observed 2026-12-20:

- Weston is 13.0.1, and `weston-debug` is installed.
- `weston --help` lists `--debug`, `-l` and `-f`, but the running command line has none of them, and neither `weston.ini` nor `/etc/default/weston` adds them.
- The 13.0.1 flight recorder holds `drm-backend` by default, and the log says `Flight recorder: enabled`. Its dump needs the debug key binding on a seat keyboard. The only input device is `gpio-keys`, and the KVM's HID is not plugged into the board, so the dump was not triggered.

`scripts/weston-debug-planes-parse.py` was not run. Details: `debug-scope.txt`. Weston's `log` scope (not plane lines) is in `weston-log/` (redacted).

## Commands

`<board>` is the only host placeholder; exit statuses observed 2026-12-20.

```sh
ssh <board> 'weston --version'                                           # exit 0: weston 13.0.1
ssh <board> 'mktemp -d /tmp/wp5-trial.XXXXXX'                            # exit 0
ssh <board> 'sh $W/weston-units-snapshot.sh snapshot before-units.txt display-manager weston-graphical-session seatd-weston weston greetd'  # exit 0
ssh <board> 'cat /sys/kernel/debug/dri/0/state'                          # exit 0, idle + 2 per scene + after
ssh <board> 'sh $W/run-scene.sh $W <scene>' / 'sh $W/scene.sh $W <scene> stop'   # exit 0 for each scene
ssh <board> 'modetest -M stm -p'                                         # exit 0 (read only, Weston running)
ssh <board> 'sh $W/tonly.sh $W'                                          # exit 0: display-guard stop, 6x driver_real + liftoff-crosscheck real, display-guard restore
ssh <board> 'sh $W/weston-units-snapshot.sh snapshot after-units.txt ...; sh $W/weston-units-snapshot.sh compare before-units.txt after-units.txt'  # SAME, exit 0
ssh <board> 'rm -rf $W'                                                  # exit 0
sh scripts/kvm-snapshot.sh OUT.jpg                                       # host, exit 2: HWL_KVM_URL is not set
```

Weston's units and configuration were not edited. No image, package, unit or device-tree change was made, and there was no reboot. Console and reset were not used. Extra commands: the client probes with `WAYLAND_DEBUG=client` (`clients/probe-notes.txt`) and `cat /sys/kernel/debug/dri/0/framebuffer`.

## Unit states before and after

| Unit | Before (observed 2026-12-20) | After (observed 2026-12-20) |
| --- | --- | --- |
| `display-manager` | active running, enabled (alias) | active running, enabled |
| `weston-graphical-session` | active running, enabled | active running, enabled |
| `seatd-weston` | active running, enabled | active running, enabled |
| `weston` (system unit) | missing (Weston runs as the user unit of `weston-graphical-session`) | missing |
| `greetd` | missing | missing |

- Units back exactly as found: `SAME` (`sh weston-units-snapshot.sh compare before-units.txt after-units.txt`, exit 0; `units/`).
- Holders of `/dev/dri` before and after: `seatd`, `weston` (the snapshot's `dri-holder` lines). In the after state, Weston holds CRTC 41 `active=1` with plane 34 carrying its 1920x1080 XR24 frame (`dumps/state-after-restore.txt`), the HDMI connector is `enabled` and the ST demo launcher is shown again. Pids are new, by design.
- Files left under `/tmp` on the board: none. `ls -A /tmp` after cleanup equals the before list (`look/tmp-before-names.txt`, which was taken after `mktemp` and so includes the work directory; that directory is gone). `demo_launcher.lock` was there before and was recreated by the restored demo launcher.
- Side effects of the restart that are Weston's own behaviour: `/home/weston/weston.log` was rotated to `weston-previous.log` by the restored Weston, so the board's previous `weston-previous.log` was replaced. The `seatd`, `weston` and demo-launcher processes are new.
- Found before the session: Weston and seatd had been running 1 h 22 min while the board had been up 1 day. The restart happened before this turn's first read; its cause is not known to this record.

## Display capture

The kept frames were captured through the KVM MCP screenshot tool (1920x1080 JPEG, `ok`). `scripts/kvm-snapshot.sh` itself was **not captured**: exit 2, `kvm-snapshot: HWL_KVM_URL is not set` (no KVM address on this machine). The JPEGs are not committed (runbook §7.4). Per scene, two frames were taken and the last kept, because the first was stale. What each shows is in `kvm.txt`:

- a: the full-screen triangle;
- b: the 250x250 window over the launcher;
- c: the window plus a decorated terminal;
- d: an opaque-looking orange 400x300 panel;
- e: two overlapping 960x540 windows;
- f: an unscaled 640x360 SMPTE video;
- after: the launcher, as found.

A picture does not show which plane carried a view.

## Not measured

- Weston's `drm-backend` debug scope, its flight-recorder dump, and so Weston's own reasons for keeping the dma-buf views of d, e and f off the overlay planes. In those scenes no KMS framebuffer was even created for the client buffers.
- Which kernel check refused NV12 640x360 → 960x540 on plane 42. The run was done with the CRTC off (TEST_ONLY modeset) and was not repeated with an active CRTC.
- Whether the `Stm32Ltdc` engine profile's straight-alpha (coverage-only) rule matches the kernel for AR24. The frame files use `profile generic` with `blend=premul`, and the kernel accepted premultiplied AR24 on plane 42 (scenes c, d).
- A dma-buf EGL client (`weston-simple-dmabuf-egl` exits for lack of a render node; Vivante EGL clients use `wl_viv`).
- Placement of a 1920x1080 XR24 desktop client buffer under another view (scenes d and f had none).
- Anything about scenes, boards or Weston versions other than those above. Timing, power and image quality. Whether the scene metadata matches other client buffers than the ones used.
