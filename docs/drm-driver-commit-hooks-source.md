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

## Tags and what was read

- **read from source**: read in a source file at the named ref, by this note on 2026-11-29 UTC
  (line numbers exact for the file as fetched), or carried from a cited note where said.
  **inferred**: a conclusion of this note.
- Refs, as recorded in [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) and
  [`rk3588-kernel-compare.md`](rk3588-kernel-compare.md):
  - vc4: `raspberrypi/linux`, `rpi-6.18.y` commit `16ae2649dcfadf9d81445b1177a3191efa3cb82e`;
    files `drivers/gpu/drm/vc4/vc4_kms.c` and `vc4_crtc.c`, fetched from
    `https://raw.githubusercontent.com/raspberrypi/linux/16ae2649dcfadf9d81445b1177a3191efa3cb82e/drivers/gpu/drm/vc4/vc4_kms.c`
    (and `vc4_crtc.c`).
  - rockchip: stable tag `v6.18.55` (commit `5c70e682251f50354711645fd494be38495f46ec`), re-read on
    2026-11-29 UTC from `git.kernel.org` stable (shallow fetch). Line numbers in the rockchip
    sections below were first read at mainline tag `v6.18`; files `drivers/gpu/drm/rockchip/rockchip_drm_drv.c` and
    `rockchip_drm_fb.c` from `git.kernel.org` torvalds/linux with `?h=v6.18`. At `v6.18.55`
    the two files were re-read; see the rockchip section.
  - generic helper: `drivers/gpu/drm/drm_atomic_helper.c` and `drm_atomic.c` at `v6.18`, as in
    [`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md); `drm_atomic.c:68-94`
    (`drm_crtc_commit_wait`) and `drm_atomic_helper.c:1934-1950`, `:2539-2540` were read again here.
  - VOP2 behaviour in `rockchip_drm_vop2.c` is carried from
    [`rk3588-vop2-flip-source.md`](rk3588-vop2-flip-source.md) (tag `v6.18`); vc4 `vc4_hvs.c` lines
    are carried from [`vc4-replace-pending-source.md`](vc4-replace-pending-source.md).
- The source files were fetched shallow into a git object store on the node; this note holds no copy.

## vc4 (HVS5 and HVS6)

### Hooks it overrides (`rpi-6.18.y` `16ae2649`)

- **read from source** (`vc4_kms.c:1163-1166`, `:1169-1172`): both `vc4_mode_funcs` and
  `vc5_mode_funcs` have `.atomic_check = vc4_atomic_check` (line 1135) and
  `.atomic_commit = drm_atomic_helper_commit`. `atomic_commit` is **not** overridden. Gen 5 and
  gen 6 both use `vc5_mode_funcs` (`:1212`, `gen > VC4_GEN_4`).
- **read from source** (`vc4_kms.c:1158-1161`, `:1213`): the mode-config helper funcs set
  `.atomic_commit_setup = vc4_atomic_commit_setup` and
  `.atomic_commit_tail = vc4_atomic_commit_tail`.
- **read from source** (`vc4_kms.c:1215`): `async_page_flip = true`, unconditional (not a commit
  hook; it decides which ioctl flags are accepted).
- **read from source** (`drm_atomic_helper.c:2539-2540`, `v6.18`): `setup_commit` calls
  `funcs->atomic_commit_setup(state)` as its **last** step, after the CRTC loop with
  `stall_checks` (line 2456 in the generic note) and the connector and plane loops. So vc4's setup
  hook cannot pre-empt the -EBUSY decision; it runs only for a commit that was accepted.

### What the two hooks do

- **read from source** (`vc4_kms.c:545-579`, `vc4_atomic_commit_setup`): unless `firmware_kms`,
  sets `state->legacy_cursor_update = false`; then, for each CRTC in the state whose assigned HVS
  channel is not disabled and is `in_use`, stores
  `fifo_state[channel].pending_commit = drm_crtc_commit_get(crtc_state->commit)`. It returns 0, or
  `PTR_ERR` only if the global HVS state cannot be fetched. It never returns -EBUSY.
- **read from source** (`vc4_kms.c:422-475` and `:518-528`, `vc4_atomic_commit_tail`): per HVS
  channel that was in use in the old state, it takes the old state's `pending_commit` and calls
  `drm_crtc_commit_wait(commit)` (`:467`), logging "Timed out waiting for commit" on an error, then
  drops the reference. At the end of the tail it calls `drm_atomic_helper_commit_hw_done` (`:526`)
  and `drm_atomic_helper_wait_for_flip_done` (`:528`), i.e. the tail itself blocks until this
  commit's flip event has been sent.
- **read from source** (`drm_atomic.c:68-94`, `drm_crtc_commit_wait`): it waits up to 10 s for the
  earlier commit's `hw_done`, then up to 10 s for its `flip_done`; the comment says "Currently no
  support for overwriting flips, hence stall for previous one to execute completely."
- **inferred**: so vc4's per-channel wait is stricter than the generic `wait_for_dependencies`: it
  makes each commit's tail wait for the previous commit on that channel to have both reached
  hardware and sent its flip event. It orders commits; it cannot replace one.
- **read from source** (carried, vc4-replace-pending-source.md section 3): the gen switch touches
  core-clock handling (gen 5 only), the PV mux commit, and the active display list read in
  `vc4_crtc.c`. At `16ae2649` the clock block in the tail is `vc4->gen == VC4_GEN_5` (`:475`);
  one block above it is disabled with `if (0 && ...)` (`:439`). Neither changes second-commit
  behaviour.

### Does the generic behaviour for a second commit apply? Yes

| Case | Verdict for vc4 (HVS5 and HVS6) | Tag |
| --- | --- | --- |
| Nonblocking B while A's flip event is pending, same CRTC (or plane or connector) | -EBUSY at the ioctl, from the generic `stall_checks`; A is untouched and sends its event. | read from source (entry point and hook order: `vc4_kms.c:1165`, `drm_atomic_helper.c:2539`); the result is inferred |
| Blocking B | Waits in the generic helper (`wait_for_dependencies`), then vc4's tail waits again on A (`hw_done` then `flip_done`) per channel. No -EBUSY; both commits shown, two events, in order. | read from source for each part; combined result inferred |
| Why | `atomic_commit` is generic; vc4's setup hook runs after the stall check and returns no error; its tail only waits. | read from source, inferred |

HVS6 is not different from HVS5 here: nothing in `vc4_kms.c` branches on gen in a way that
touches the stall, -EBUSY or ordering path (inferred from the two functions above; the gen
branches found are the clock block and the PV mux code).

### When the flip event is sent relative to the latch

- **read from source** (`vc4_crtc.c:844-870`, `vc4_crtc_handle_page_flip`; called from
  `vc4_crtc_handle_vblank`, `:882-893`): under the event lock, if `vc4_crtc->event` is set and
  `vc4_crtc->current_dlist` equals the hardware's active display list (or the CRTC feeds the
  writeback), the event is sent with `drm_crtc_send_vblank_event` and the vblank reference is put.
- **read from source** (`vc4_crtc.c:857-861`): the active list is read from
  `SCALER6_DISPX_DL(chan)` field `LACT` when `gen >= VC4_GEN_6_C`, else from
  `SCALER_DISPLACTX(chan)`. This is the one HVS5/HVS6 difference on the event path.
- **read from source** (`vc4_crtc.c:625-635`, `vc4_crtc_send_vblank`): a second sender sends
  `crtc->state->event` at once; it is not the page-flip path. It has two callers at `16ae2649`
  (`git grep` of `drivers/gpu/drm/vc4`, read from source 2026-11-29 UTC): `vc4_crtc.c:664`, the last
  step of `vc4_crtc_atomic_disable` (`:639-666`, after `vc4_hvs_atomic_disable`, comment at `:660-663`:
  issue a vblank event after disabling the CRTC if someone was waiting), and `vc4_hvs.c:1306`, in
  `vc4_hvs_atomic_flush` (`:1282`) when `drm_dev_enter` fails (device unplugged). Both are the
  disable and unplug paths, not an overlay flip on a running CRTC (inferred).
- **inferred**: the event is sent in the first vblank interrupt at which the hardware reports the
  new list as active, so it follows the latch; it is not a submit acknowledgement. Whether the
  hardware switches in that same vblank or earlier is **not measured**. The backend side is in
  [`composition-drm-latch-path.md`](composition-drm-latch-path.md).

## rockchip VOP2 (RK3588)

### Hooks it overrides (`v6.18`, re-read at `v6.18.55`)

- **read from source** (`v6.18.55`, 2026-11-29 UTC): `rockchip_drm_fb.c` has the same hooks at the same
  lines as listed below (`:27-29`, `:62-66`, `:68-84`, `normalize_zpos = true` at `:84`), and
  `rockchip_drm_drv.c` has no commit hook: a search for `atomic_commit`, `commit_tail`,
  `commit_setup`, `atomic_check` and `.atomic_` found none. Only the lines moved: the
  `rockchip_drm_mode_config_init` call is at `:177` and the helper suspend/resume at `:249`, `:256`
  (`v6.18`: `:174`, `:246`, `:253`). So `atomic_commit_tail` and `atomic_commit` match the generic
  helper at `v6.18.55` as at `v6.18`.

- **read from source** (`rockchip_drm_fb.c:62-66`): `rockchip_drm_mode_config_funcs` has
  `.atomic_check = drm_atomic_helper_check` and `.atomic_commit = drm_atomic_helper_commit`.
  Not overridden.
- **read from source** (`rockchip_drm_fb.c:27-29`): `rockchip_mode_config_helpers` has only
  `.atomic_commit_tail = drm_atomic_helper_commit_tail_rpm`. **No `atomic_commit_setup`.**
- **read from source** (`rockchip_drm_fb.c:68-84`, `:81-82`): `rockchip_drm_mode_config_init`
  installs those two tables as `mode_config.funcs` and `helper_private`.
- **read from source** (`rockchip_drm_drv.c`, whole file searched for `atomic_commit`,
  `commit_tail`, `commit_setup`, `atomic_check`, `.atomic_`): the file sets no commit hook; it
  calls `rockchip_drm_mode_config_init` (`:174`) and uses the mode-config helper suspend/resume
  (`:246`, `:253`).
- **read from source** (`drm_atomic_helper.c:1934-1950`): `commit_tail_rpm` is: modeset disables,
  modeset enables, `commit_planes(ACTIVE_ONLY)`, `fake_vblank`, `commit_hw_done`,
  `wait_for_vblanks`, `cleanup_planes`. It has no per-CRTC commit wait.
- **read from source** (carried, rk3588-vop2-flip-source.md section 4, `rockchip_drm_vop2.c`,
  `v6.18`): VOP2 has no -EBUSY, pending-commit or replacement code; its commit-related hooks are
  `vop2_crtc_atomic_begin` and `vop2_crtc_atomic_flush`. A search of `rockchip_drm_vop2.c` for
  `commit` and `EBUSY` was repeated on 2026-11-29 on the cached `v6.18` copy and found no match.

### Does the generic behaviour for a second commit apply? Yes

| Case | Verdict for VOP2 | Tag |
| --- | --- | --- |
| Nonblocking B while A's flip event is pending | -EBUSY from the generic `stall_checks`. Nothing in the driver or its tables intercepts it. | read from source for each part; result inferred |
| Blocking B | Waits in the generic helper; `commit_tail_rpm` adds no wait of its own. No -EBUSY. | read from source, inferred |
| Why | No override of `atomic_commit`, `atomic_commit_setup`, or the stall path; pending-commit bookkeeping is wholly the helper's. | read from source |

This closes the gap the flip note left: it could only infer the helper half; the helper is now
read ([`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md)) and the driver tables
confirm there is no override. The driver does not guard its own event slot:
`vop2_crtc_atomic_flush` overwrites `vp->event` when `crtc->state->event` is set (carried from the
flip note), so the helper's -EBUSY is the only protection (inferred).

### When the flip event is sent relative to the latch

- **read from source** (carried, flip note section 1, `vop2_crtc_atomic_flush`): the order is
  `vop2_post_config`, `vop2_cfg_done`, then under `event_lock` the event is stored in `vp->event`.
- **read from source** (carried, flip note section 2, `vop2_isr`): on the frame-start interrupt
  `drm_crtc_handle_vblank` runs; the event is sent only if `vp->event` is set and the port's bit in
  `RK3568_REG_CFG_DONE` is clear; otherwise it stays pending.
- **inferred**: the event follows the latch (config-done bit cleared by hardware), at the first
  frame-start interrupt after that. An interrupt between `vop2_cfg_done` and the event store makes
  the event wait one frame. When the hardware clears the bit is **not measured**.
- `v6.18.55` changed the VOP2 layer-config wait (kernel-compare row 13); its effect on flip timing
  is not covered here (item `rk-layer-wait-source`).

## Summary per driver

| Driver | Overrides `atomic_commit`? | Other commit hooks | Generic -EBUSY (nonblocking B) / wait (blocking B) applies? | Flip event relative to latch |
| --- | --- | --- | --- | --- |
| vc4, HVS5 and HVS6 (`16ae2649`) | No (`drm_atomic_helper_commit`) | `atomic_commit_setup` (clears `legacy_cursor_update`, stores per-channel pending commit; after the stall check; returns no error), `atomic_commit_tail` (per-channel `drm_crtc_commit_wait`: `hw_done` then `flip_done`; ends with `wait_for_flip_done`) | Yes. -EBUSY for nonblocking B, wait for blocking B; the tail adds ordering only. | After the latch: vblank interrupt, once the hardware's active list (`LACT` on HVS6) equals the commit's. |
| rockchip VOP2 (`v6.18`) | No (`drm_atomic_helper_commit`) | `atomic_commit_tail = drm_atomic_helper_commit_tail_rpm` only; no setup hook | Yes. Nothing intercepts it. | After the latch: first frame-start interrupt after the config-done bit cleared. |

The expected -EBUSY for a second nonblocking commit (HVS Q6, RK Q9) is not overridden away by
either driver. It remains a source prediction; only a `pending_probe` run can say what a board
returns.

## Still open

- Closed 2026-11-29 UTC: the `v6.18.55` re-read of `rockchip_drm_fb.c` and `rockchip_drm_drv.c`
  (no change in the hooks). The HVS5/HVS6 boards' kernels versus `16ae2649` is HVS Q7
  (kernel-compare notes), and `rpi-6.12.y` was not re-read for the hooks here (the replace-pending
  note read it).
- `vc4_hvs.c` and `rockchip_drm_vop2.c` lines are carried from the cited notes, not re-read, apart
  from the `commit` / `EBUSY` search above.
- Closed 2026-11-29 UTC: the callers of `vc4_crtc_send_vblank` are `vc4_crtc.c:664` (CRTC disable)
  and `vc4_hvs.c:1306` (flush on unplug), both at `16ae2649`.
- Hardware: when the latch happens relative to the event, and what a board returns for B, are not
  measured.
