# Out-fence (`OUT_FENCE_PTR`) in `composition-drm`

What the merged out-fence code does, as of commit 9119f6fedb22 (2026-11-30).
Line numbers are for that commit on `main`. It is the code behind
[`../sync-fences.md`](../sync-fences.md) §3.2 and follows design (d) of
[`out-fence-request.md`](out-fence-request.md). It changes no other document.

Evidence tags: **host** is a claim from the code and its `cargo test` on the
development host, with no kernel DRM device (read from source). Every claim
below is **host** unless it says otherwise. No claim is **vkms**: no recorded
`scripts/vkms-vm-test.sh` run of an out-fence is cited here. Nothing here is a
hardware result, and none of it claims M1 to M3.

## When `OUT_FENCE_PTR` is requested

- **host.** Only on a real commit, only on a CRTC that lists the property.
  `OutFences::request` returns `None` for `Purpose::Check` and for a CRTC with
  no recorded property id; otherwise it builds one `OutFenceRequest`
  (`crates/composition-drm/src/outfence.rs:121-141`).
- **host.** The property id comes from the CRTC's property list, recorded by
  `FenceTable::set_output` and read by `FenceTable::output_out_fence`
  (`crates/composition-drm/src/fence.rs:235`, `fence.rs:251`; lookup at
  `fence.rs:484`). `DrmBackend::output_out_fence_supported` tells a caller
  whether it is there (`fence.rs:497`).
- **host.** `check` calls `attach_out_fence` with `Purpose::Check`, so a
  `TEST_ONLY` commit never carries the property (`lib.rs:1320`); `commit`
  calls it with `Purpose::Commit` (`lib.rs:1360`). The reason, from the
  module comment: a successful `TEST_ONLY` would install a descriptor too
  (`outfence.rs:11-13`).
- **host.** The request is one `OUT_FENCE_PTR` entry on the output's CRTC,
  whose value is the address of a boxed `OutFenceSlot`
  (`outfence.rs:65-73`, `outfence.rs:135-139`). `FenceTable::in_fences` never
  adds it (`fence.rs:73`).
- **host.** Where the CRTC lists the property it is requested whether or not
  the caller asked; `require_out_fence` only changes what happens where the
  property is absent (`outfence.rs:192-198`).

Tests: `crates/composition-drm/tests/fence_out_request.rs` (host, recorded
topologies), for example
`a_real_commit_requests_out_fence_ptr_on_every_crtc_that_lists_it` (line 237)
and `a_check_never_requests_out_fence_ptr` (line 295).

## Refusal where the property is absent

- **host.** `require_out_fence(output, true)` marks the output as needing an
  out-fence (`outfence.rs:196-198`; `OutFences::set_required` at
  `outfence.rs:104`). The default is off.
- **host.** If the output is required and its CRTC has no `OUT_FENCE_PTR`,
  `OutFences::request` returns `BackendError::Rejected`, for both purposes
  (`outfence.rs:127-132`). `attach_out_fence` passes the error up with `?`
  (`outfence.rs:225-227`), so `check` and `commit` return it before the
  atomic ioctl is called (`lib.rs:1320`, `lib.rs:1360`).
- **host.** If the output is not required, a CRTC without the property gets no
  entry and the request is the same as before (`outfence.rs:127-131`).
- **host.** No new `BackendError` variant exists (`outfence.rs:28-29`).

Tests, both in `fence_out_request.rs`:
`a_required_out_fence_on_a_crtc_without_the_property_is_rejected` (line 387)
and `a_required_out_fence_refuses_the_whole_planned_frame_and_keeps_its_in_fences`
(line 434).

## Descriptor ownership

- **host.** The slot is `OutFenceSlot`, an `AtomicI32` armed with `-1`. Its
  address is the property value (`crates/composition-fd/src/lib.rs:45`,
  `lib.rs:55`). The one `unsafe` adoption of the descriptor number is in
  `OutFenceSlot::take_after_ok_commit`, which swaps the cell back to `-1` so a
  number is never adopted twice (`composition-fd/src/lib.rs:79-92`).
  `composition-drm` itself stays free of `unsafe`.
- **host.** After a successful commit, `OutFences::committed` takes the
  descriptor into an `OwnedFd`, closes one kept before for that output, and
  keeps the new one (`outfence.rs:145-155`); `commit` calls it once the ioctl
  has succeeded (`lib.rs:1389`).
- **host.** After a failed commit, `OutFences::failed` discards the slot; the
  kernel installed nothing (`outfence.rs:158-162`, `lib.rs:1375`;
  `composition-fd/src/lib.rs:97`).
- **host.** So at most one descriptor per output is held (`outfence.rs:91-95`,
  `OutFences::held` at `outfence.rs:186`).
- **host.** It is closed when the page-flip event is read: the event loop
  calls `OutFences::latched` for the output, which drops the `OwnedFd`
  (`lib.rs:1055`, `outfence.rs:166-168`).
- **host.** The caller may look at it with `DrmBackend::out_fence` (a
  `BorrowedFd`, `outfence.rs:202`) or keep it with
  `DrmBackend::take_out_fence`, which moves the `OwnedFd` out so the latch no
  longer closes it (`outfence.rs:209-211`; `OutFences::take` at
  `outfence.rs:180-183`). The take must happen before the event is read;
  afterwards there is nothing to take.

Tests of the stand-in cell: `each_commit_has_its_own_cell_and_keeps_nothing_the_kernel_did_not_write`
(line 498, `fence_out_request.rs`) and the unit tests in
`composition-fd/src/lib.rs` from line 123. No host test shows that the real
kernel installs the descriptor as the code assumes.

## Relation to latched and released

Terms are those of [`../sync-fences.md`](../sync-fences.md) §7.

- **host.** The out-fence does not replace the latch. `BackendEvent::Latched`
  still comes from the page-flip event (`lib.rs:1036-1065`); the held
  descriptor is closed at the line that records the latch (`lib.rs:1055`).
  The code comment says the out-fence signals at the same point and is for
  export to a producer (`outfence.rs:31-32`).
- **host.** The engine's `Released` is raised from the latch of the replacing
  submission, not from the out-fence (`../sync-fences.md` lines 37-41). A
  caller that wants to tell a producer that a scanout ended can pass the
  taken descriptor on itself (`take_out_fence` doc, `outfence.rs:206-208`);
  the engine does not do this.
- **host.** Nothing reads the out-fence to produce an event, so no separate
  event exists for it. That the kernel signals it at the same moment as the
  page-flip event is a kernel property this note does not assert; see
  [`drm-core-atomic-helper.md`](drm-core-atomic-helper.md).
