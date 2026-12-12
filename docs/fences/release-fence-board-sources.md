# When vc4 and STM32 LTDC signal the release (OUT_FENCE_PTR) fence, read from source

Date: 2026-12-12. Scope: what the external-producer release-fence runs
(`--producers external`, see `docs/fences/out-fence-request.md`) can expect
on the Raspberry Pi 4 (BCM2711, `vc4`) and the STM32MP257F-DK (LTDC). The
release fence of a buffer is the `OUT_FENCE_PTR` `sync_file` of the commit
that took the buffer off screen
(`crates/composition-drm/src/releasefence.rs`, commit `544243a2`). This page
reads the kernel side of that fence. Nothing here was run: no board was
touched and no figure was observed. It makes no hardware claim and claims
none of M1 to M3.

Tags: **read from source** (file and function named, at a pinned version),
**inferred** (reasoned from read text, not read directly), **unknown**.

## Pins

Kernel trees were fetched on 2026-12-12 as shallow clones (sparse, only
`drivers/gpu/drm`, `drivers/dma-buf`, `include`) into the dependency cache.

| Tree | Ref | Commit | Used for |
| --- | --- | --- | --- |
| stable Linux (`gregkh/linux`) | tag `v6.12.62` | `53d3c6ddbb9749ebc06956a13ed6eead31402a7d` | DRM core, Pi 4 kernel version |
| raspberrypi/linux | branch `rpi-6.12.y` | `02212865b4a1d97d139e83643b9c740ff1784458` (tip on 2026-12-12) | `drivers/gpu/drm/vc4` |
| stable Linux (`gregkh/linux`) | tag `v6.6.129` | `4fc00fe35d46b4fc8dac2eb543a0e3d44bb15f47` | DRM core and `drivers/gpu/drm/stm`, STM32 kernel version |

Kernels of the board runs, as recorded in
[`out-fence-rpi4-2026-12-12.md`](out-fence-rpi4-2026-12-12.md) (observed
2026-12-12): Raspberry Pi 4 `6.12.62+rpt-rpi-v8`; and in
[`out-fence-stm32mp257f-dk-2026-12-12.md`](out-fence-stm32mp257f-dk-2026-12-12.md):
STM32MP257F-DK `6.6.129` (ST OpenSTLinux).
[`kernel-versions.md`](kernel-versions.md) records only the first mainline
release of each fence piece: `OUT_FENCE_PTR` is in v4.10 (read from source,
that table), so both pins are well above it.

Caveats, all **read from source** as facts about the pins: `v6.12.62` is the
mainline stable release matching the Pi's version number, but the Pi runs the
Raspberry Pi tree, whose branch tip is later than 6.12.62. The `vc4` text was
read in the rpi tree and the DRM core in the stable tag; the Pi's own kernel
is **inferred** to carry the same text. The STM32 board runs ST's vendor
kernel, which is not mainline: the `stm` text was read in mainline stable
`v6.6.129`, and ST's patches on top of it are **unknown**. Line numbers
below are of these checkouts.

## (a) Where the CRTC out-fence is signalled

All three steps are DRM core and identical in `v6.6.129` and `v6.12.62`
except for line numbers.

1. **Creation.** Read from source (`v6.12.62`,
   `drivers/gpu/drm/drm_atomic_uapi.c`, `prepare_signaling`, lines 1178 to
   1250): for each CRTC in the commit state that has an `OUT_FENCE_PTR`
   pointer, it creates a vblank event (`create_vblank_event`), calls
   `drm_crtc_create_fence` (line 1238), installs the fence as a `sync_file`
   fd through `setup_out_fence` (line 1161) and stores the fence in
   `crtc_state->event->base.fence`. The fence therefore is the fence of the
   CRTC's pending event, one per CRTC per commit. (`v6.6.129`: same
   function, `drm_crtc_create_fence` at line 1215.)
2. **The fence object.** Read from source (`v6.12.62`,
   `drivers/gpu/drm/drm_crtc.c`, `drm_crtc_create_fence`, line 184): a
   `dma_fence` on the CRTC's own timeline (`crtc->fence_context`, sequence
   `++crtc->fence_seqno`). Nothing else signals it: no driver code holds it.
3. **Signal.** Read from source (`v6.12.62`, `drivers/gpu/drm/drm_file.c`,
   `drm_send_event_helper`, line 729): `if (e->fence)` it calls
   `dma_fence_signal_timestamp(e->fence, timestamp)` (line 742) or
   `dma_fence_signal(e->fence)` (line 744), then `dma_fence_put`. Read from
   source (`drivers/gpu/drm/drm_vblank.c`, `send_vblank_event`, line 1024):
   it ends with `drm_send_event_timestamp_locked(dev, &e->base, now)`, with
   the comment that the same timestamp is used for the fence signal and the
   vsync. `send_vblank_event` is called from
   `drm_crtc_send_vblank_event` (line 1123, used immediately) and from the
   vblank interrupt path for events armed with `drm_crtc_arm_vblank_event`
   (line 1098): the loops in `drm_handle_vblank` and
   `drm_crtc_handle_vblank` (line 1991) call it for each armed event whose
   sequence has passed. `v6.6.129`: same functions
   (`drm_send_event_helper` line 808).

So the out-fence signals when the CRTC's event is sent, on the same call as
the `DRM_EVENT_FLIP_COMPLETE` event. Which call that is depends on the
driver.

### vc4 (BCM2711), rpi-6.12.y `02212865`

- Read from source (`drivers/gpu/drm/vc4/vc4_hvs.c`, `vc4_hvs_atomic_flush`
  line 1248, and `vc4_hvs_update_dlist` line 1177): when the CRTC is active
  before and after the commit, atomic flush installs the display list and
  `vc4_hvs_update_dlist` takes `crtc->state->event` into `vc4_crtc->event`
  under `event_lock` (lines 1184 to 1196, after a `drm_crtc_vblank_get`) and
  clears `crtc->state->event`.
- Read from source (`vc4_crtc.c`, `vc4_crtc_irq_handler` line 884,
  `vc4_crtc_handle_vblank` line 870, `vc4_crtc_handle_page_flip` line 832):
  on the pixel-valve interrupt `PV_INT_VFP_START` the handler calls
  `drm_crtc_handle_vblank` and then `vc4_crtc_handle_page_flip`. That
  function calls `drm_crtc_send_vblank_event(crtc, vc4_crtc->event)` (line
  853) when the HVS's active display list equals the one installed by the
  commit (`vc4_crtc->current_dlist == current_dlist`) or the CRTC feeds the
  writeback block. That call reaches `drm_send_event_helper` and signals the
  fence. So the vc4 out-fence signals at the first pixel-valve vblank
  interrupt at which the hardware scans out the new display list.
- Read from source (`vc4_crtc.c`, `vc4_crtc_send_vblank` line 614): for a
  CRTC being disabled the event is sent at once.
- Read from source (`vc4_kms.c`, `vc4_atomic_commit_tail` line 388): it runs
  `drm_atomic_helper_commit_planes`, `..._commit_modeset_enables`,
  `drm_atomic_helper_fake_vblank` (line 488; only events of CRTCs with
  `no_vblank`), `..._commit_hw_done` and `..._wait_for_flip_done`. The
  fence is signalled by the interrupt path above, not by the tail.
- Inferred: because the event is sent only from the interrupt, the fence
  cannot signal before the commit's display list is live on the CRTC.

### STM32 LTDC, mainline `v6.6.129`

- Read from source (`drivers/gpu/drm/stm/ltdc.c`, `ltdc_crtc_atomic_flush`
  line 1033): it takes `crtc->state->event`, clears it, and under
  `ddev->event_lock` calls `drm_crtc_arm_vblank_event` when
  `drm_crtc_vblank_get(crtc)` returns 0, else `drm_crtc_send_vblank_event`.
  On parts without plane register shadowing it first sets `SRCR_VBR`
  (reload shadow registers at the next vertical blanking).
- Read from source (`ltdc.c`, `ltdc_irq_thread` line 708): on `ISR_LIF`
  (line interrupt) it calls `drm_crtc_handle_vblank(crtc)`, which sends every
  armed event whose sequence has passed through `send_vblank_event` and so
  signals the fence. `ltdc_crtc_enable_vblank` (line 1123) enables `IER_LIE`
  and returns `-EPERM` when the CRTC state is not enabled; in that case the
  event goes out at once from the flush.
- Inferred: the armed event carries sequence `vblank count + 1`
  (`drm_crtc_arm_vblank_event`, `drm_vblank.c` line 1098), so the fence
  signals at the first line interrupt after the flush, whether or not the
  hardware has latched the shadow registers at that blanking. Whether
  `SRCR_VBR` takes effect before that interrupt is hardware behaviour, not
  in the source read: **unknown**.
- The `v6.12` text of the same function was read in
  [`stm32mp257-ltdc-source.md`](stm32mp257-ltdc-source.md) (section 3) and
  matches.

## (b) Does a commit that changes no plane still signal?

- Read from source (`v6.12.62`, `drm_atomic_uapi.c`, `prepare_signaling`
  line 1197 and following): the event and the fence are created for every
  CRTC in the commit state that carries `OUT_FENCE_PTR`, with no look at the
  planes. Inferred: setting `OUT_FENCE_PTR` on a CRTC puts that CRTC in the
  commit state (the property is set through the CRTC property setter,
  `drm_atomic_crtc_set_property`, which runs on a CRTC state obtained with
  `drm_atomic_get_crtc_state`, line 972).
- Read from source (`drm_atomic_helper.c`, `drm_atomic_helper_commit_planes`
  line 2762, loop at lines 2836 to 2848): `atomic_flush` is called for every
  CRTC in the state that has the hook, skipping only inactive CRTCs when the
  flag `DRM_PLANE_COMMIT_ACTIVE_ONLY` is given. Both drivers use it that way
  (`vc4_atomic_commit_tail` passes the flag; `ltdc` uses the default commit
  tail).
- vc4: read from source (`vc4_hvs_atomic_flush` line 1343): under
  `crtc->state->active && old_state->active` it installs and updates the
  display list unconditionally, which also takes the event; no plane change
  is tested. So an active CRTC signals on the next display-list flip
  interrupt even if no plane differs. Inferred.
- STM32: read from source (`ltdc_crtc_atomic_flush`): no plane test; the
  event is armed whenever it exists. Inferred: signals at the next line
  interrupt.
- Read from source (`drm_atomic_helper.c`, `drm_atomic_helper_setup_commit`
  line 2333): when the CRTC is inactive before and after (`!old.active &&
  !new.active`) the commit's `flip_done` is completed at once and no event
  is created from the helper. Whether a user-requested event of such a CRTC
  is ever sent is not determined here: **unknown**. This matters only for a
  harness that commits on a disabled CRTC; the release path commits on a
  connected output.
- Consequence for the harness (**inferred**): a replacing commit that
  changes no plane still returns a fence that signals; the fence tells
  "this commit took effect", not "this plane changed".

## (c) One out-fence per CRTC, shared by every plane, and "no buffer given two fences"

**Why shared.** Read from source (`drm_atomic_uapi.c`, `prepare_signaling`):
the only per-commit fence is created per CRTC (line 1238) and hung on the
CRTC's single pending event. There is no plane-level out-fence in this file
and none in `ltdc.c` or the vc4 files read above. Read from source
(`drm_atomic_uapi.c`, the `DOC: explicit fencing properties` comment, lines
1106 to 1152): the property holds "the CRTC fence that will be signaled when all
framebuffers present on the Atomic Commit request for that given CRTC are
scanned out on the screen", and out-fences have no special driver interface. So every plane of the CRTC's
commit, and every buffer that commit takes off any of those planes, shares
one fence, and a driver cannot make it plane-specific. A single signalling
therefore says nothing about which plane's scan-out finished earlier.

**What it means for a release.** Inferred: the fence of the replacing commit
signals when the replacing frame is on the CRTC, which is not before the old
buffer left every plane that the commit replaced on this CRTC. For a buffer
on a plane, "released" is the same instant as for the others of the commit:
the harness cannot see a plane released earlier than its neighbours, and
need not.

**Can one buffer be given two fences?** Read from source
(`crates/composition-drm/src/releasefence.rs`, as of commit `544243a2`), by
function:

- `ReleaseFences::committed` (line 90) first drops any release the buffers
  of the new commit hold (`self.releases.retain(...)`, line 92), so a buffer
  shown again starts without a release. It then calls `assign` only for
  buffers that leave the output, are used by no other output and are not in
  the new frame.
- `ReleaseFences::assign` (line 234) pushes only `if !self.has_release(buffer)`.
  `has_release` is true for a stored fence and for the `Taken` marker alike.
  So a second commit that also takes the same buffer off screen finds the
  release already present and assigns nothing: the first fence stays.
- `ReleaseFences::latched` (line 128) assigns only when
  `!self.in_use(buffer, None) && !self.has_release(buffer)`, so a latch also
  cannot add a second fence to a buffer that has one or has had it taken.
- `ReleaseFences::take` (line 151) replaces the stored state with `Taken` in
  one step (`std::mem::replace`, line 155). A second `take` finds `Taken`
  and returns `Ok(None)`. The `Taken` marker stays until `committed` shows
  the buffer again and removes it.
- When the fence is shared by several buffers (an `Arc`), `take` hands each
  buffer its own duplicate (`try_clone`, line 160) or the original if it is
  the last holder (`Arc::try_unwrap`, line 159). The descriptors differ but
  all refer to the same kernel fence.

Inferred conclusion: under these semantics a buffer gets at most one fence
per release, and the same fence object may be handed to many buffers. That is
the expected relation of the counts in a run: fences sent equal buffers
released with a fence, not CRTC commits, and fences that refer to the same
kernel fence are not "two fences for one buffer". A buffer shown again after
its release is a new release and may legitimately get a new fence. If a run
shows a buffer receiving a second fence without having been shown again in
between, that contradicts this reading and would be a finding.

Two limits, both **inferred**: a buffer released while another output still
shows it gets its fence only at the latch that frees it (`latched`), so on
a single-output board such as these two it gets it at the replacing commit;
and a commit without an out-fence (`OUT_FENCE_PTR` missing, or a dropped
submission or lost device) gives the buffers it releases `None`, which the
module comment says means "free at its `Released` event", not "free now".

## (d) What bounds the signal latency

- Read from source (section (a)): the fence signals from the event send, and
  the event send is tied to a vertical-blanking interrupt: the pixel-valve
  `PV_INT_VFP_START` interrupt on vc4 and the `ISR_LIF` line interrupt on
  LTDC, in both cases not from the commit call. So the earliest signal is the
  next such interrupt after the flush and, inferred, the latest in the
  steady state is the one after it: **inferred** bound of about one frame at
  the mode's refresh, for a commit that is not blocked. On vc4 the event is
  held until the active display list equals the committed one
  (`vc4_crtc_handle_page_flip`), which can take one more interrupt if the
  list switch misses a frame: **inferred**, not read from a hardware
  description. The size of the bound for any mode is **not measured**: no
  figure is given here.
- Read from source (`drm_vblank.c`, `drm_crtc_send_vblank_event` line 1123):
  when vblank cannot be used (LTDC, `drm_crtc_vblank_get` fails) the event,
  and so the fence, goes out inside the flush, which is earlier than the
  hardware shows the frame. A release fence taken from such a path would
  signal before the old buffer is off screen: **inferred**, and it is the
  reason the harness's own check that every fence signals before the
  redraw cannot show that the display no longer reads the buffer.
- Read from source (`drm_atomic_helper.c`, `drm_atomic_helper_commit_hw_done`
  line 2519 and `drm_atomic_helper_wait_for_flip_done` line 1733): the commit
  tail waits for the same event, so a blocking commit does not return before
  the fence signals; a non-blocking commit does. The producer's wait of at
  most one second in the harness is a bound set by the harness, not the
  kernel: nothing in the sources read caps a missing vblank.
- Not determined by this reading: latency under load, with a CRTC that stops
  (an `Err`/underrun state), or a long-running non-blocking queue: **unknown**.
  The board runs will give a figure, with its date, on their own pages.

## What the runs take from this page

Expectations, all **inferred**, to be compared with the observed counts:
every fence of a replacing commit signals at about the next vblank after the
commit; fences equal released buffers one for one, with several buffers
sharing one kernel fence on a multi-plane frame; and no buffer receives a
second fence without being shown again. A difference is a finding for the
run page, not a defect of this reading until the sources above are
re-checked.
