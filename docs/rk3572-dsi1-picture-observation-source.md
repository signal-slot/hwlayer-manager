# OK3572-C: what could stand in for a DSI-1 picture in the plan #474 session (source note, 2026-12-20)

Read 2026-12-20 on a host. No board was used and no device was touched. The "What remains" list of
[`observed/ok3572-c-coexistence-2026-12-20.md`](observed/ok3572-c-coexistence-2026-12-20.md) asks for a
DSI-1 picture. The farm KVM for this board sees only HDMI-A-1 and no camera points at the DSI panel
(observed 2026-12-20, same page: "no capture path; not measured"). This note lists three candidate
stand-ins, says what each would prove, who can do it during a lease, and what the session would
record. It is portability evidence only and makes no M1, M2 or M3 claim.

Tags: **read from source** (a file at a pinned commit; line numbers counted on the fetched copy),
**inferred** (reasoning across source rows), **observed** (a dated fact quoted from an existing
page; this note adds none), **not measured**.

## 1. Pins and files read

- Vendor kernel `rockchip-linux/kernel`, `develop-6.12`, commit
  `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`, the pin of
  [`rk3572-vop2-rotate-tiled-source.md`](rk3572-vop2-rotate-tiled-source.md) §1. Its Makefile is
  newer than the board's 6.12.58, and Forlinx's own tree was not fetched, so "the board's kernel
  has the same code" is **not measured**. Files (under `drivers/gpu/drm/rockchip/`):
  `rockchip_drm_vop2.c` (20194 lines), `rockchip_vop2_reg.c` (7591 lines),
  `rockchip_drm_debugfs.c` (507 lines). Three files fetched singly.
- Weston `15.0.2` = `de09947fc128d4c7af3d8e292a1044a812aee954`, the tag of
  [`agl-weston15-lease-build-source.md`](agl-weston15-lease-build-source.md). Files:
  `clients/screenshot.c` (744 lines), `libweston/output-capture.c` (815 lines),
  `libweston/backend-drm/drm.c`. Three files fetched singly.

## 2. Candidate A: a VOP2 writeback connector

Read from source:

- RK3572 has a writeback connector: `rk3572_vop_wb_data` (`rockchip_vop2_reg.c:1214`) is hooked in
  the RK3572 data (`:7474`). `vop2_wb_connector_init()` (`rockchip_drm_vop2.c:4584`) registers it
  through `drm_writeback_connector_init()` (`:4597`) unless the device tree has
  `rockchip,disable-writeback` (`:19848`, init skipped at `:20113`).
- Formats `BGR888`, `ARGB8888`, `RGB565`, `NV12` (`rockchip_vop2_reg.c:242`); `max_output`
  1920x1080 (`:1217`). Linear buffers only in practice (inferred: the writeback atomic check reads
  `fb->obj[0]` plus `offsets[0]` as a plain DMA address, `vop2.c:4510`).
- Source selector property `WB_SOURCE` with enum `CRTC`, `Msmart0`, `Msmart1`
  (`rockchip_vop2_reg.c:1182`, property at `vop2.c:4613`). Default `CRTC` (`:4620` path). The
  writeback encoder accepts any CRTC (`possible_crtcs` covers all, `:4590`), but a plane source
  must be attachable to that video port (`:4478-4491`).
- Size rule: the buffer may be at most the source width, and either source height or half of it
  (`:4511-4516`). DSI-1 mode size is not read here.
- The job is committed with the atomic API: it hangs on the connector as a `writeback_job`
  (`:4477`). So it needs `DRM_CLIENT_CAP_ATOMIC` plus `DRM_CLIENT_CAP_WRITEBACK_CONNECTORS`
  (inferred from the DRM core; core not read here).

What it proves: **that the scanout pipeline of the chosen video port produced the picture**
(pixels after the VOP2 mixer, taken from the CRTC), which is closer to "scanout showed it" than a
compositor-side copy. It does not prove that the DSI panel lit (bridge, panel, backlight are after
the VOP2) (inferred).

Who can do it during a lease: **not measured; doubtful** (inferred). The writeback connector is a
connector and a lease only carries the connectors and CRTCs it was created with. Two things stand in
the way: (a) the lease for DSI-1 does not include the writeback connector unless drm-lease-manager is
told to; (b) the writeback connector reads video port content, so the committing client needs the
CRTC of DSI-1 in its own lease too. The lessor (drm-lease-manager) holds the master fd and could
commit it itself, but it is not a capture tool (not read here; see
[`dlm-aarch64.md`](dlm-aarch64.md)). Whether the DSI-1 CRTC may drive the writeback at all, and
whether the vendor bypass (`CONFIG_DRM_IGNORE_IOTCL_PERMIT`) would hide a refusal, is **not measured**.
Also Weston 14.0.2 / 15.0.2 legacy KMS on this board
([`weston15-drm-backend-lease-fd-source.md`](weston15-drm-backend-lease-fd-source.md)): its
writeback code needs atomic (read from source: `drm.c:773` asserts atomic for the paths around it),
and Weston logged "does not support atomic" here (observed 2026-12-20), so Weston's own writeback
capture would not engage on this board (inferred).

Session would record: the connector list with the writeback connector's id and `WB_SOURCE`, the
commit return code, the writeback buffer (size, format) and its bytes compared to the expected
colours. Cost: a new tool on the board, so more than the plan's "harness and Weston" cast
(inferred).

## 3. Candidate B: Weston 15.0.x screenshooter / output capture

Read from source (15.0.2):

- The AGL-patched Weston's capture path is the `weston_capture_v1` protocol, installed by
  `weston_compositor_install_capture_protocol()` (`libweston/output-capture.c:765`), and used by
  the client `clients/screenshot.c`. Source types `framebuffer` and `writeback`
  (`screenshot.c:589-590`). The framebuffer source accepts only `wl_shm` buffers
  (`screenshot.c:674-677`); `writeback` may use dmabuf. The tool fails with "display does not
  support weston_capture_v1" if the global is absent (`screenshot.c:671`).
- The `writeback` source is only offered when the output has a compatible writeback connector
  (`output-capture.c:212-215`, `:303`, `:324`; DRM backend `drm.c:672`
  `drm_output_find_compatible_writeback`). On the legacy-KMS lessee this reduces to candidate A and
  is **not expected** (inferred, above). The `framebuffer` source reads the compositor's own
  rendered frame (inferred from the name and the shm-only rule; the readback code itself was not
  read), which fits the pixman renderer plan.
- Whether the capture global is advertised by default or only behind a debug or option switch in the
  AGL-patched build: **not measured** (the compositor-side registration was not read).

What it proves: **that the compositor rendered** DSI-1's frame into its own framebuffer. It says
nothing about the scanout: if the lease or modeset failed, the frame would still be captured
(inferred). So it is evidence for "Weston composed on the lease", not "DSI-1 showed it".

Who can do it: **the lessee only**, plus any Wayland client connected to the Weston socket
(inferred; it is a Wayland client request, not a DRM call). It needs no DRM access, so it is
unaffected by the lease and by the permission bypass (inferred). The lessor cannot (it is not a
Wayland client). The client binary `weston-screenshooter`/`screenshot` must be in the prefix built
by the weston-lease-build item; whether it is built is **not measured**.

Session would record: the client command and its exit code, the output size and format, a hash or
average colour of the PNG, and a statement "compositor frame", never "panel".

## 4. Candidate C: reading the plane's framebuffer by debugfs or the summary dump

Read from source (vendor kernel):

- The vendor driver adds `video_portN/vop_dump/dump` per CRTC (`vop2.c:10393-10406`,
  `rockchip_drm_debugfs.c:196-220`). Writing `dump` to it saves each active plane's framebuffer
  into a file (`rockchip_drm_crtc_dump_plane_buffer`, `:96-118`; modes `dump`, `dumpon`,
  `dumpoff`, `dumpN`, `:141-186`). The whole block is under `#if defined(CONFIG_NO_GKI)` and the
  files go to `/data` (`:23`), which a Buildroot board may not have (inferred). Whether the board's
  kernel enables `CONFIG_NO_GKI` is **not measured**.
- A second route, `vop2_crtc_debugfs_dump()` (`vop2.c:9871`), prints the video port state (active
  or disabled, mode, refresh, per-plane source and format) through the CRTC debugfs `summary`
  (`.debugfs_dump` at `:10877`). It prints state, not pixels.
- The generic DRM `state` and `framebuffer` debugfs files list the plane's `fb` ids, `src` and
  `crtc` (inferred; core not read here). The existing helper
  `scripts/drm-lease-state-snapshot.sh` already reads this kind of state read-only (see `scripts/drm-lease-state-snapshot-README.md`).

What it proves: the **dump files** prove that the plane's scanout buffer, which the kernel is
using, holds the expected pixels (the CRTC was fed that content, "the scanout buffer showed it"
before the VOP2 mixer and before the panel). The **summary** proves only that DSI-1's video port is
active with a mode and plane list, "scanout configured", not the colours (read from source).

Who can do it: **only a root process with debugfs access**, neither lessee nor lessor by role
(inferred); it is a board-side step by the session driver. It needs no DRM master, so it works
during the lease. It is invisible to the lease system (inferred). Whether debugfs is mounted and
readable on the board: **not measured**. Pixel dump needs `/data`, a tool to turn the raw dump
into a PNG, and handles the tiled/AFBC modifiers only as raw bytes (`dump` writes the modifier name
into the file name, `:63-66`); the pixman renderer on a linear dumb buffer is easy (inferred).

Session would record: the dump file name (it carries plane name, size, pitch, format, modifier, frame
count), its size, an average colour on a region, and the summary text for DSI-1's video port.

## 5. Comparison

| | A writeback | B Weston capture | C debugfs dump / summary |
|---|---|---|---|
| Proves | the VP output pixels | the compositor rendered | plane buffer pixels (dump); port active (summary) |
| Panel lit? | no | no | no |
| Lessee can | doubtful (needs CRTC and connector) | yes (Wayland client) | no, root-side |
| Lessor can | possible, no tool | no | no, root-side |
| Needs atomic | yes | framebuffer source: no | no |
| Extra tool on board | new commit tool | screenshot client in prefix | a shell, and `/data` for the dump |
| State | not measured | not measured | not measured |

None of them shows the DSI panel, so the page must never say "DSI-1 showed X" from any of them.

## 6. Recommendation (not measured)

Take **B first, with the summary of C as the scanout half**:

1. B, the `framebuffer` source through `weston_capture_v1`, once, after Weston reports DSI-1 enabled
   on its lease. It shows "the compositor rendered a frame for DSI-1", needs no DRM access, and
   works on legacy KMS and with the pixman renderer. If the global is missing, record "not
   measured: no capture global" instead of improvising.
2. The read-only DSI-1 `video_port` summary from C (and, if `CONFIG_NO_GKI` turns out to be on, one
   `dump`) taken before and after, to say "the DSI-1 CRTC was active with the plane list while the
   lease held". Not a pixel proof if only the summary exists.
3. Not A: it adds a lease-visible tool and a new DRM client against the plan's "nothing else on the
   board", and its lease and atomic prerequisites are the two points least likely to hold here
   (inferred).

All of this is **not measured**. The verdict line for DSI-1 on the page would be "compositor frame
captured, scanout state read, panel not observed" at most. The "DSI-1 picture" bullet of the page's
"What remains" stays open to a camera or a second KVM.

## 7. What is not claimed

- No claim that any candidate works on the board's kernel or image (not measured).
- No claim about the panel, bridge or backlight.
- No claim about the permission bypass: whether these paths would behave the same without it is not
  measured.
