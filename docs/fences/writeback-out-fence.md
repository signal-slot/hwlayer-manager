# Writeback out-fence as evidence of a complete scanout on vkms

A design note for a later vkms test: pair an in-fenced commit with a
writeback capture, to show that the captured frame holds the complete buffer
and not a partially rendered one (SoW §7, "no scanout of a partially
rendered/unready buffer"). It builds on
[vkms-source.md](vkms-source.md) and [property-presence.md](property-presence.md).

Nothing here was run. No vkms module was loaded, no DRM, udev or seat setting
was touched, and nothing was measured. Nothing is claimed on hardware: vkms <!-- claims-ok -->
is a virtual device, and M1 to M3 stay open (see
[../sync-fences.md](../sync-fences.md) §7).

Evidence tags: **read from source** is a statement about a function in the
kernel tree at the tag named, given as `file:function`. **inferred** is a
conclusion drawn from source or from this repository's files and not seen to
happen. Line numbers are not given for the kernel files (see "Method").

## Method

- Kernel files read: `drivers/gpu/drm/drm_writeback.c`,
  `drivers/gpu/drm/vkms/vkms_writeback.c` and
  `drivers/gpu/drm/vkms/vkms_composer.c`, at the tags `v6.6` and `v7.3.6` of
  the stable tree (the two tags that
  [vkms-source.md](vkms-source.md) pins), read 2026-11-29 from the GitHub
  mirror `gregkh/linux` (`raw.githubusercontent.com/gregkh/linux/<tag>/...`).
  They were read through a fetch helper that returns text without line
  numbers, so this note cites function names, not lines. Functions of those
  files only; `vkms_crtc.c`, `drm_atomic_uapi.c` and `vkms_drv.c` are taken
  from [vkms-source.md](vkms-source.md) and were not re-read.
- Repository files read: `crates/composition-drm/examples/writeback.rs`
  (at the commit this note was written on), `docs/fences/vkms-source.md`, the
  recorded probes under `crates/composition-drm/tests/data`.
- Where a statement holds at both tags it is written once; differences are
  named.

## 1. What `examples/writeback.rs` does today

| Fact | Tag |
| --- | --- |
| It finds writeback connectors with the `WRITEBACK_CONNECTORS` client capability (set before the backend takes the descriptor) and reads `WRITEBACK_FB_ID` and `WRITEBACK_PIXEL_FORMATS` from the connector. | read from source (the example) |
| Each step presents a frame through `Engine` over `DrmBackend`, waits for the latch event, and then makes a second, blocking atomic commit on `DrmBackend::card` that sets `WRITEBACK_FB_ID` and the connector's `CRTC_ID` and leaves the planes as they are. | read from source (the example) |
| It does not use `WRITEBACK_OUT_FENCE_PTR`. Its module doc says why: the property value is a user-space address, which safe code cannot give. Completion is found by filling the writeback buffer with a sentinel colour first, committing one more blocking frame, and polling the buffer until the sentinel is gone (timeout constant `TIMEOUT`). | read from source (the example) |
| No fence of any kind is used in the example, in-fence or out-fence. (`composition_fd::OutFenceSlot` now exists for the CRTC `OUT_FENCE_PTR` in `composition-drm`; the example still does not use it or `WRITEBACK_OUT_FENCE_PTR`.) The example's frames are presented without `IN_FENCE_FD`. | read from source (the example) |
| So today the sentinel poll is the only evidence that the capture finished, and the example's verdict says "writeback evidence": the CRTC's composition as the writeback connector sees it, not a panel. | read from source (the example) |

`tests/vkms_fence.rs` says the same about fence sources: vkms writeback and
`OUT_FENCE_PTR` return a raw descriptor number whose ownership needs
`unsafe`, so the safe-Rust test there uses a DRM syncobj exported as a
`sync_file` (read from source, the header comment of that test). The
out-fence ownership question belongs to the item "outfence-safe-fd", not to
this note.

## 2. What the kernel does with a writeback job

### 2.1 Core (`drm_writeback.c`)

| Fact | Source | Tag |
| --- | --- | --- |
| `WRITEBACK_OUT_FENCE_PTR` is a range property (0 to `U64_MAX`, `DRM_MODE_PROP_ATOMIC`) created once per device and attached to each writeback connector with value 0. | `drm_writeback.c:create_writeback_properties`; the attach is in `drm_writeback_connector_init_with_encoder` at v6.6 and in `__drm_writeback_connector_init` at v7.3.6 | read from source |
| Kernel-doc: user space passes the address of a 32-bit signed integer; the kernel fills it with a `sync_file` fd "which will signal once the writeback is finished"; user space must wait for it before another commit affecting the same CRTCs, planes or connectors, "failure to do so will result in undefined behaviour"; it always reads as zero. | `drm_writeback.c`, `DOC: overview` | read from source |
| The fence belongs to a per-connector timeline (`fence_context`, `fence_seqno`, `timeline_name` "CONNECTOR:id-name") and is made by `drm_writeback_get_out_fence`. | `drm_writeback.c:drm_writeback_get_out_fence`, `drm_writeback_fence_ops` | read from source |
| `drm_writeback_queue_job` moves the job from the connector state to a per-connector FIFO. Drivers must queue jobs in the order the hardware completes them, and there must be exactly one `drm_writeback_signal_completion` per queued job. | `drm_writeback.c:drm_writeback_queue_job` (comment) | read from source |
| `drm_writeback_signal_completion(connector, status)` pops the oldest job of the FIFO; if the job has an out-fence it applies `dma_fence_set_error(fence, status)` when `status` is non-zero, then `dma_fence_signal`s it and drops the reference. The job's framebuffer is released later from a workqueue. So the fence is signalled both on success and on error; the error is carried in the fence status. | `drm_writeback.c:drm_writeback_signal_completion` | read from source |
| The comment says the driver should call it "as soon as possible after the hardware has finished writing". | same | read from source (comment) |
| v7.3.6 adds to the `WRITEBACK_FB_ID` doc: if the driver cannot fill the framebuffer exactly (scaler limits, odd width of a sub-sampled format) "the writeback must fail instead of partially filling the buffer". v6.6 has no such sentence. | `drm_writeback.c`, `DOC: overview` | read from source |

The fd is created and written to the user pointer in the atomic uapi
(`drm_atomic_uapi.c`), which this note did not re-read. From
[vkms-source.md](vkms-source.md) the out-fence pointer of the connector is
handled like the CRTC one: -1 written first, an fd on success (read from
source there for the CRTC; the connector variant not traced here, inferred).

### 2.2 vkms (`vkms_writeback.c`, `vkms_composer.c`)

| Fact | Source | Tag |
| --- | --- | --- |
| vkms accepts a writeback framebuffer only if its size equals the CRTC mode (`hdisplay` x `vdisplay`), else `-EINVAL`. At v6.6 this is the encoder helper `vkms_wb_encoder_atomic_check`; at v7.3.6 it is the connector helper `vkms_wb_atomic_check`. | `vkms_writeback.c:vkms_wb_encoder_atomic_check` (v6.6), `vkms_wb_atomic_check` (v7.3.6) | read from source |
| Formats offered: ARGB8888, XRGB8888, XRGB16161616, ARGB16161616, RGB565; v7.3.6 adds ABGR8888. | `vkms_writeback.c:vkms_wb_formats` | read from source |
| `vkms_wb_prepare_job` maps the buffer (`drm_gem_fb_vmap`) and takes a reference on it. | `vkms_writeback.c:vkms_wb_prepare_job` | read from source |
| `vkms_wb_atomic_commit` turns the composer on (`vkms_set_composer(.., true)`), sets `active_writeback` and `wb_pending = true` under `composer_lock`, then calls `drm_writeback_queue_job`. | `vkms_writeback.c:vkms_wb_atomic_commit` | read from source |
| The composer worker reads `wb_pending`, `crc_pending` and the frame counters under `composer_lock`. If `crc_pending` is false it returns without composing. Otherwise it calls `compose_active_planes` with the writeback job (when `wb_pending`) or without it. | `vkms_composer.c:vkms_composer_worker` | read from source |
| Only if `compose_active_planes` succeeded, and `wb_pending` was set, it calls `drm_writeback_signal_completion(&out->wb_connector, 0)` and then clears `wb_pending`. The status is always 0. If `compose_active_planes` fails the worker returns before the call, so the fence is not signalled by this path and `wb_pending` stays set. | `vkms_composer.c:vkms_composer_worker` | read from source |
| Composition goes row by row over the planes of the CRTC state the work item is embedded in (`active_planes`, `num_active_planes`, the mode), computes the CRC of each output row and, when a writeback job is active, writes the row into the writeback buffer (`vkms_writeback_row`). The writeback buffer and the CRC are therefore made by the same loop from the same plane state. | `vkms_composer.c:compose_active_planes`, `blend` | read from source |
| The composer runs from the vblank timer (queued after each simulated vblank) and `vkms_atomic_commit_tail` flushes it before returning. | `vkms_composer.c:vkms_composer_worker` (kernel-doc), `vkms_drv.c:vkms_atomic_commit_tail` | read from source (kernel-doc); the flush is from [vkms-source.md](vkms-source.md) §4.2 |
| Consequence: the writeback fence signals one composer run after the commit that queued the job, which is after the next simulated vblank. | rows above and vkms-source.md §5 | inferred |
| Consequence: the buffer content when the fence has signalled is whatever `compose_active_planes` read from the plane buffers during that composer run. | `blend` reads the plane buffers at that time | inferred |

## 3. Pairing an in-fenced commit with a writeback capture

Goal: show, on vkms, that a frame committed with `IN_FENCE_FD` is composed
and captured only once its buffer is complete, and, as a control, show where
vkms does not give that guarantee. Everything below is a design, not a result.

### 3.1 Setup (inferred)

1. A producer buffer: a dumb buffer on the vkms device (the example's
   layers use dumb buffers), filled with a recognisable pattern A of the full
   size (sentinel-free, e.g. a per-row counter colour so a partial fill is
   visible row by row).
2. A fence the test controls: `sw_sync` if the VM kernel has `CONFIG_SW_SYNC`
   ([vkms-source.md](vkms-source.md) §5 and §6; whether the node's kernel has
   it is not known). Without it, only the short-lived sources of
   vkms-source.md §5 exist (CRTC out-fence, writeback out-fence) and the
   "pending" cases have to be skipped.
3. A capture buffer: a dumb buffer of the CRTC mode size in a format both
   listed for the writeback connector (`WRITEBACK_PIXEL_FORMATS`) and linear
   32-bit RGB, which the example already looks for. Prefill it with a
   sentinel pattern that differs from A in every pixel.

### 3.2 The paired commit (inferred)

Put the in-fence on the plane and `WRITEBACK_FB_ID` plus the connector's
`CRTC_ID` plus `WRITEBACK_OUT_FENCE_PTR` in the same atomic commit. One
commit means one composer run composes the new plane state into the CRC and
the writeback buffer together (section 2.2, last composition row). The
example today captures in a second commit after the latch; that captures the
frame already on screen and does not relate the capture to the fence. The
single-commit form is what ties the capture to the in-fenced update. This
needs the plane update, the writeback attach and the out-fence pointer in
one request; `WRITEBACK_OUT_FENCE_PTR` needs the unsafe-free fd ownership
that "outfence-safe-fd" investigates. Until that is settled, completion can
be found with the example's sentinel poll instead, at the cost of section 4's
last row.

Two arms:

| Arm | Commit | Producer | Expected on vkms | Why | Tag |
| --- | --- | --- | --- | --- | --- |
| Blocking, in-fence pending | no `DRM_MODE_ATOMIC_NONBLOCK`, `IN_FENCE_FD` = `sw_sync` fence | a second thread fills the rest of the buffer, then advances the timeline after a delay | the ioctl returns only after the signal (time at least the delay); the capture equals pattern A in full | the core waits for the fence before the state swap; the composer then reads a complete buffer | read from source (the wait, vkms-source.md §4.1); the full capture is inferred |
| Nonblocking, in-fence pending (control) | `DRM_MODE_ATOMIC_NONBLOCK`, same fence | same, with the second fill after the commit returned | the ioctl returns at once; the event and the writeback fence arrive after about a frame, without waiting for the timeline; the capture may hold the buffer as it was at that composer run, partially filled | `vkms_atomic_commit_tail` has no fence wait (vkms-source.md §4.1) | read from source (no wait); the partial capture is inferred and timing-dependent |

The control arm is the useful half: it shows that the capture can see an
unready buffer when the driver does not wait, so the blocking arm's full
capture means something. vkms-source.md §1 already states that vkms does not
enforce readiness for nonblocking commits, so a nonblocking arm is expected to
fail the "complete" check, and the test has to treat that as the expected
outcome, not a defect of the engine. The engine's own guarantee has to come
from the readiness token (sync-fences §3.1: a pending token refuses submit),
not from the driver.

### 3.3 What the test would assert (inferred)

- Blocking arm: elapsed time of the commit at least the producer delay; the
  writeback fence becomes readable (poll on the fd) within about two frame
  periods after the commit returns; every sampled pixel of the capture equals
  pattern A within the example's tolerance; no pixel equals the sentinel.
- Control arm: the commit returns before the producer finished; the capture is
  compared, but the result is recorded and reported, not asserted equal to A.
- Both: after the fence has signalled and before the next commit touching the
  same objects, as the property doc requires (section 2.1).
- A signalled in-fence at commit time behaves like no fence
  ([vkms-source.md](vkms-source.md) §4.1, inferred); a test with an
  already-signalled fence is the no-wait baseline.

### 3.4 Where this would live

Not in this note's scope. The ignored vkms tests live in
`crates/composition-drm/tests/vkms_fence.rs` and run through
`scripts/vkms-vm-test.sh` in a throwaway VM (the header of that test and
[vkms-source.md](vkms-source.md) §6). This note changes neither.

## 4. What the writeback fence signal does and does not prove

| Statement | Holds? | Tag |
| --- | --- | --- |
| The signal means the vkms composer finished `compose_active_planes` for that run and called `drm_writeback_signal_completion`, so the writeback buffer holds every row that run wrote. | Proves | read from source (call order); "every row" inferred |
| A successful signal means the buffer holds a frame composed from the plane state of the commit that queued the job. | Proves, with the one-commit form of section 3.2 | inferred |
| A signal with fence status 0 means composition succeeded. | Proves on vkms: the status is always 0, and a failed composition never signals. A failure is a missing signal, not an error status. | read from source |
| A test that waits on the fence therefore needs a timeout; an absent signal is the failure mode, and `drm_writeback_signal_completion`'s error path is never taken by vkms. | Does not prove an error path; the generic core error path is untested on vkms. | read from source |
| The capture equals the producer's complete buffer. | Does not prove. The signal says the copy finished, not that the source was complete when read. Only a pixel comparison against the known pattern shows completeness. | inferred |
| The driver waited for the in-fence. | Does not prove. The writeback fence signals after composition whether or not a wait happened; only the commit's elapsed time (blocking arm) or the control arm shows the wait. | inferred |
| The buffer reached a panel or a cable. | Does not prove. The writeback connector receives the CRTC composition; vkms has no scanout. This is also the example's own caveat ("writeback evidence"). | read from source (the example) |
| Anything about timing on a real display engine, or fence handling of the i.MX95 DPU or any SoC. | Does not prove. vkms timing is a software timer (hrtimer at the frame period, vkms-source.md §4.2). | read from source (timer); consequence inferred |
| The writeback fence stands in for the CRTC out-fence's meaning ("new state is latched/on screen"). | Does not prove. It signals after composition, one composer run after the vblank, so it is later than the CRTC out-fence. Do not map it to SoW §7 "latched". | inferred |
| The v6.6 and v7.3.6 sources are the same on this point. | Holds for `drm_writeback_signal_completion` and the worker's call; the v7.3.6 size-fail wording for `WRITEBACK_FB_ID` is new. | read from source |

What it adds over the example's sentinel poll: an event the kernel
raises at the end of the job instead of a poll that infers it from pixels,
and a defined moment after which the buffer may be read. What it does not
remove: the pixel comparison, which still carries the completeness claim.

## 5. Recorded probes that list writeback connectors

Searched `crates/composition-drm/tests/data` (three directories: `bcm2711`,
`bcm2712`, `rk3588`) for the word "writeback", case-insensitive, 2026-11-29.

| Probe file | Writeback connectors listed | Tag |
| --- | --- | --- |
| `bcm2711/debugfs-2026-11-28-state.txt` (vc4 / BCM2711 HVS5, kernel 6.12.47+rpt-rpi-v8) | `connector[65]: Writeback-1`, `crtc=(null)` (unattached when recorded) | read from source (the recording) |
| `bcm2712/debugfs-2026-11-28-state.txt` (vc4 / BCM2712 HVS, kernel 6.18.50+rpt-rpi-2712) | `connector[61]: Writeback-1` and `connector[80]: Writeback-2`, both `crtc=(null)` | read from source (the recording) |
| `rk3588/*` | none | read from source (the recording) |
| `probe-raw-*`, `props-*`, `verify-*`, `sweep-*`, `scale-probe-*` of all three | none; the `probe-raw` lists show only HDMI-A and DSI connectors (3 on bcm2711, 2 on bcm2712) | read from source (the recordings) |

What follows from that:

- The two Raspberry Pi recordings list writeback connectors only as entries of
  a kernel state dump, with no properties. They do not list
  `WRITEBACK_OUT_FENCE_PTR` or `WRITEBACK_FB_ID`, so they cannot tell whether
  the connector offers an out-fence. (read from source: the dump has no
  properties of the connector.)
- The probe-raw lists have no writeback connector, probably because the
  recording tool does not set `WRITEBACK_CONNECTORS` and the kernel hides
  writeback connectors from clients that did not ask. The vc4 behaviour is not
  in this note's source reading. (inferred)
- No vkms recording exists in `tests/data`; vkms facts in this note come from
  kernel source only.
- `tests/reach_cut_vc4.rs` says the TXP overlays reach no probed output
  because "the writeback CRTC is not an output" (read from source, comment in
  that test). The vc4 writeback path is the TXP; vc4 and vkms share the
  writeback core (`drm_writeback.c`) but not the hardware, so nothing in
  section 2.2 transfers to vc4. (inferred)
- The Raspberry Pi recordings were taken on boards, but no writeback or fence
  fact in this note comes from a board run, and none is claimed.

## 6. Not covered

- Whether the kernel behind `VKMS_KERNEL` has `CONFIG_SW_SYNC`. The blocking
  arm needs it to hold the fence pending (see vkms-source.md §8).
- The out-fence fd ownership in safe Rust (item "outfence-safe-fd").
- The uapi path that creates the connector's out-fence fd
  (`drm_atomic_uapi.c`), and `vkms_crtc.c`; not re-read here.
- Behaviour when the writeback buffer size or format is refused (vkms returns
  `-EINVAL` from its check; the commit then fails and no job is queued; the
  unwind was not traced).
- Whether vkms composes the writeback buffer when `crc_pending` is false
  (the worker returns before composing in that case; when `crc_pending` is
  cleared for a commit was not traced, so a writeback-only commit with no CRC
  consumer is not assumed to work).
- Any hardware, including the vc4 TXP, the i.MX95 DPU and every board of M1
  to M3.
