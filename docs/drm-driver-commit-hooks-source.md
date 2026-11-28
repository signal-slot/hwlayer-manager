# vc4 and rockchip VOP2: commit hooks against the generic atomic helper, from source

Status: source read, written 2026-11-29. **No hardware result is claimed.** Hardware behaviour is
not measured. No board was touched.

This note asks one thing the generic-helper note left open: does either driver override the
commit path, so that the generic result of
[`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md) (nonblocking second commit
while a flip event is pending: -EBUSY; blocking second commit: waits) no longer holds? It cites
[`vc4-replace-pending-source.md`](vc4-replace-pending-source.md),
[`rk3588-vop2-flip-source.md`](rk3588-vop2-flip-source.md) and
[`composition-drm-latch-path.md`](composition-drm-latch-path.md) and does not repeat them. The
async/cursor update path (`atomic_async_check`, `atomic_async_update`) is not covered here.

## Tags and what was actually read

- **read from source**: a statement taken from a source file at a named ref, quoted from one of
  the cited notes (which carry the file and line). **inferred**: a conclusion of this note.
- Refs, as recorded in [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) and
  [`rk3588-kernel-compare.md`](rk3588-kernel-compare.md): vc4 `rpi-6.18.y` commit
  `16ae2649dcfadf9d81445b1177a3191efa3cb82e` (and `rpi-6.12.y`
  `8f5f2e15840330091c7116b2ef9454108d4bc423`, read in the cited note); rockchip mainline tag
  `v6.18` (stable `v6.18.55` is the running ref, per the compare note).
- **Fresh source fetch: failed, not retried.** The one attempt to fetch `vc4_kms.c`,
  `vc4_crtc.c` (at the commit above) and `rockchip_drm_drv.c`, `rockchip_drm_fb.c` (at `v6.18`)
  into the dependency cache was refused by the node, and the cached `rpi-linux-6.18` checkout
  holds no files. So **this note read no driver file itself.** Every "read from source" line
  below is carried from the cited notes, each of which read the file at the ref named; line
  numbers are theirs (for `rpi-6.18.y` they are approximate there, about 3 lines either way).
  What those notes did not read is listed under "Still open".

## vc4 (HVS5 and HVS6)

### Hooks it overrides

- **read from source** (`vc4_kms.c:1128-1141`, `rpi-6.12.y`, via vc4-replace-pending-source.md
  section 2.1): the vc4 and vc5 mode-config funcs both set
  `.atomic_commit = drm_atomic_helper_commit`; vc4 overrides two helper hooks:
  `.atomic_commit_setup = vc4_atomic_commit_setup` and
  `.atomic_commit_tail = vc4_atomic_commit_tail`.
- **read from source** (same note, section 2.4): `dev->mode_config.async_page_flip = true`
  unconditionally, at `vc4_kms.c:1184` (6.12) and about line 1215 at `16ae2649`. Not a commit
  hook; listed because it decides which flags the ioctl accepts.
- **inferred**: `atomic_commit` is not overridden, so the generic entry point
  `drm_atomic_helper_commit` and its `setup_commit` and `stall_checks` run unchanged. The
  overrides sit **after** the stall check (setup hook) and in the tail.

### What `vc4_atomic_commit_setup` and `vc4_atomic_commit_tail` add

- **read from source** (`vc4_kms.c:536-550`, via vc4-replace-pending-source.md 2.2):
  `vc4_atomic_commit_setup` stores `fifo_state[channel].pending_commit =
  drm_crtc_commit_get(crtc_state->commit)` for every CRTC in the state whose HVS channel is in
  use.
- **read from source** (`vc4_kms.c:524-530`, same note, 2.3): the same hook sets
  `state->legacy_cursor_update = false` unless firmware KMS is in use, "to prevent
  `drm_atomic_helper_setup_commit()` from auto-completing `commit->flip_done`". Cursor
  path detail is out of scope.
- **read from source** (`vc4_kms.c:422-439`, same note, 2.2): `vc4_atomic_commit_tail` begins by
  waiting, per in-use channel, on the previous commit with `drm_crtc_commit_wait`.
- **read from source** (same note, section 3): the gen switch touches only core-clock handling
  (gen 5 only, `vc4_kms.c:441-455`, `:496-512`), the PV mux commit (`:462-481`) and the
  active display list read in `vc4_crtc.c:845-849`. HVS5 and HVS6 therefore take the same commit
  ordering code.
- **inferred**: `drm_crtc_commit_wait` waits on the earlier commit's `hw_done`, so it orders
  hardware programming. It runs in `commit_tail`, which is after `setup_commit` has already
  accepted or refused the commit. The wait therefore cannot turn a refusal into a wait, and a
  blocking commit already waits in the generic helper; vc4's wait adds a second, per-channel
  ordering on top of it (the cited note says the blocking second commit is "delayed until the
  first has latched and then applied in order"). Which completion `drm_crtc_commit_wait` waits
  on was not read in this note (`drm_atomic_helper.c` was read in the generic-helper note, but
  this function is in another file's neighbourhood and is not quoted there).

### Does the generic behaviour for a second commit apply? Yes

| Case | Verdict for vc4 (HVS5 and HVS6) | Tag |
| --- | --- | --- |
| Nonblocking B while A's flip event is pending, same CRTC (or plane or connector) | -EBUSY at the ioctl, from `stall_checks`; A is untouched and still sends its event. | read from source (hooks: vc4-replace-pending-source.md 2.1; helper: drm-nonblock-commit-source.md); the combination is inferred |
| Blocking B | Waits for A (helper `wait_for_dependencies`), then vc4's own per-channel `drm_crtc_commit_wait` in the tail. Both commits are shown, two events, in order. No -EBUSY. | read from source for each part; combined result inferred |
| Why it still applies | `atomic_commit` is the generic function; vc4's `atomic_commit_setup` runs from inside `setup_commit` after the stall check, and its only effects found are storing the pending commit and clearing `legacy_cursor_update`. Neither returns an error. | inferred |

HVS6 is not different from HVS5 here: the gen branches in the commit code do not touch the
stall, -EBUSY or serialisation behaviour (same note, section 3).

### When the flip event is sent relative to the latch

- **read from source** (`vc4_crtc.c:832-858`, send at `:853`; `vc4_crtc.c:870-881`): the event is
  sent from `vc4_crtc_handle_page_flip`, called from the vblank interrupt handler
  `vc4_crtc_handle_vblank`, and only once the hardware's active display list equals the one
  this commit installed (`current_dlist == vc4_crtc->current_dlist`, `:851-852`). The display
  list and the stored event are set by `vc4_hvs_update_dlist` (`vc4_hvs.c:1177-1204`; event at
  `:1192`, `current_dlist` at `:1202`).
- **read from source** (`vc4_crtc.c:845-849`): the active list is read from
  `SCALER_DISPLACTX(chan)` below gen 6 and from field `LACT` of `SCALER6_DISPX_DL(chan)` from
  gen 6. This is the one HVS5/HVS6 difference on the event path.
- **inferred**: the event comes at the first vblank **after** the hardware has switched to the
  new list, so it is a latch confirmation, not a submit acknowledgement. Whether the hardware
  switches at that same vblank or one frame earlier is a hardware fact: **not measured**.
  For how the backend maps the event to `Latched`, see
  [`composition-drm-latch-path.md`](composition-drm-latch-path.md).

## rockchip VOP2 (RK3588)

### Hooks it overrides

- **read from source** (`rockchip_drm_fb.c`, `rockchip_drm_mode_config_funcs`, `v6.18`, via
  rk3588-vop2-flip-source.md section 1): `.atomic_commit = drm_atomic_helper_commit`.
- **read from source** (`rockchip_drm_fb.c`, `rockchip_mode_config_helpers`, `v6.18`, same
  note): `.atomic_commit_tail = drm_atomic_helper_commit_tail_rpm`, the stock tail with runtime
  PM; no driver-specific commit queue, work item or lock around commits.
- **read from source** (`rockchip_drm_vop2.c`, whole file searched for `EBUSY`, `nonblock`,
  `commit`, `v6.18`, same note section 4): the VOP2 driver has no -EBUSY return, pending-commit
  check or replacement logic. Its commit-related hooks are the CRTC `atomic_begin`
  (`vop2_crtc_atomic_begin`, which calls `setup_overlay`) and `atomic_flush`
  (`vop2_crtc_atomic_flush`).
- **not read**: `rockchip_drm_drv.c` (probe, helper wiring, any `atomic_commit_setup` or
  `atomic_check` hook there) was not read by any note and not by this one (fetch failed). The
  flip note quotes only `rockchip_drm_fb.c` for `mode_config`. Nothing in the read parts sets
  `.atomic_commit_setup`, but the flip note does not say it checked for it: **inferred** absent,
  not verified.

### Does the generic behaviour for a second commit apply? Yes

| Case | Verdict for VOP2 | Tag |
| --- | --- | --- |
| Nonblocking B while A's flip event is pending | -EBUSY from the generic `stall_checks`. No driver code interferes: `atomic_commit` is the helper and VOP2 has no commit handling. | read from source for each part (rk3588-vop2-flip-source.md 1 and 4; drm-nonblock-commit-source.md); combined result inferred |
| Blocking B | Waits in the generic helper (`wait_for_dependencies`), no -EBUSY; the stock `commit_tail_rpm` then runs the usual tail. | read from source (generic helper); inferred for the combination |
| Why it still applies | No override of `atomic_commit`, `atomic_commit_setup` (inferred, see above) or the tail's ordering; the pending bookkeeping is entirely the helper's. | inferred |

The flip note had left this only "inferred" because it had not read `drm_atomic_helper.c`;
[`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md) has now read it at `v6.18`
(stall check at its line 2296, -EBUSY at line 2318), which settles the generic half. The driver
half stays as above.

The driver does not guard its own event slot: `vop2_crtc_atomic_flush` overwrites `vp->event`
unconditionally when `crtc->state->event` is set (read from source, flip note section 4). The
helper's -EBUSY is the only thing preventing a lost event (inferred, as in that note).

### When the flip event is sent relative to the latch

- **read from source** (`rockchip_drm_vop2.c:vop2_crtc_atomic_flush`, `v6.18`, flip note
  section 1): the order is `vop2_post_config`, `vop2_cfg_done`, then under `event_lock` the
  event is stored in `vp->event` and `crtc->state->event` is cleared, with a vblank reference
  held.
- **read from source** (`rockchip_drm_vop2.c:vop2_isr`, `v6.18`, flip note section 2): on the
  frame-start interrupt `drm_crtc_handle_vblank` runs, and only if `vp->event` is set and the
  port's config-done bit in `RK3568_REG_CFG_DONE` is **clear** is the event sent with
  `drm_crtc_send_vblank_event`; if the bit is still set the event stays pending.
- **inferred**: the event is therefore sent on the first frame-start interrupt after the
  hardware cleared the config-done bit, i.e. after the latch, not at submit. An interrupt that
  fires between `vop2_cfg_done` and the event store finds no event and the event waits one more
  frame (flip note section 1). When the hardware clears the bit is **not measured**.
- **read from source**, noted: the VOP2 layer-config wait in `v6.18.55` differs from `v6.18`
  (kernel-compare row 13). Its effect on flip timing is not covered here; another item
  (`rk-layer-wait-source`) reads it.

## Summary per driver

| Driver | Overrides `atomic_commit`? | Other commit hooks | Generic -EBUSY (nonblocking B) / wait (blocking B) applies? | Flip event relative to latch |
| --- | --- | --- | --- | --- |
| vc4, HVS5 and HVS6 | No (`drm_atomic_helper_commit`) | `atomic_commit_setup` (stores pending commit per channel, clears `legacy_cursor_update`), `atomic_commit_tail` (waits on previous commit per channel) | Yes. Both hooks run after the stall check and return no error; the tail adds ordering only. | Sent in the vblank interrupt after the active display list equals the commit's list (after the latch). HVS6 reads the list through `LACT`. |
| rockchip VOP2 (RK3588) | No (`drm_atomic_helper_commit`) | `atomic_commit_tail = drm_atomic_helper_commit_tail_rpm`; VOP2 `atomic_begin` and `atomic_flush`; `rockchip_drm_drv.c` not read | Yes. Nothing in the VOP2 file or `rockchip_drm_fb.c` handles a pending commit. | Sent on the first frame-start interrupt after the config-done bit cleared (after the latch). |

What this means for the open questions: the expected -EBUSY for a second nonblocking commit
(HVS Q6, RK Q9) is not overridden away by either driver in the parts read. It remains a source
prediction. Only a `pending_probe` run can say what a board returns.

## Still open

- `rockchip_drm_drv.c` at `v6.18`: not read (fetch refused, not retried). Open: whether it adds an
  `atomic_commit_setup` or other commit hook.
- vc4 at `16ae2649`: no file was read afresh; line numbers are carried from the cited note and
  are approximate there. `drm_crtc_commit_wait`'s exact completion is not quoted.
- `vc4_kms.c` for `rpi-6.12.y` is cited at exact lines by the earlier note; whether the boards
  run these kernels is HVS Q7, covered by the kernel-compare notes.
- Hardware: when the latch happens relative to the event, and what the board returns for B, are
  not measured.
