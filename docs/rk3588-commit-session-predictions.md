# NanoPC-T6 overlay commit session: predictions written before it runs

Written 2026-11-29 (host UTC) for plan #467, item `rk-commit-predictions` (RK Q9 of
[`rk3588-backend-design.md`](rk3588-backend-design.md) section 7). **Nothing in this document is a
measurement.** No board was used and no code was run. Every row is a prediction taken from merged
source reads. The last column is empty on purpose: the T6 commit session (`t6-commit-session`)
fills it, row by row, and marks each prediction confirmed or refuted.

## Tags

- **read from source**: read in the file and revision named. The revision is the one the cited
  doc pinned: Linux `v6.18` (commit `7d0a66e4bb9081d75c82ec4957c50034cb0ea449`), the running
  kernel's stable number `v6.18.55` where named, or this repository at commit `d64342b702d6`.
  The `file:line` ranges are carried from the cited doc, not re-read here. The result a source line
  implies for the board is still a prediction.
- **inferred**: a conclusion drawn from source lines, or from a file that was not read.
- The session's own column carries no tag until the session fills it. This doc holds no result of
  any board run, so no row is tagged as a hardware result.

## Sources (all merged)

| Short name | Doc |
| --- | --- |
| FLIP | [`rk3588-vop2-flip-source.md`](rk3588-vop2-flip-source.md) |
| WAIT | [`rk3588-vop2-layer-wait-source.md`](rk3588-vop2-layer-wait-source.md) |
| HOOKS | [`drm-driver-commit-hooks-source.md`](drm-driver-commit-hooks-source.md) |
| PEND | [`drm-pending-commit-source.md`](drm-pending-commit-source.md) |
| NONBLK | [`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md) |
| ASYNC | [`kms-async-update-source.md`](kms-async-update-source.md) |
| LATCH | [`composition-drm-latch-path.md`](composition-drm-latch-path.md) |
| PROBE | `crates/composition-drm/examples/pending_probe.rs` at `d64342b702d6` (read only: cases and output lines) |

Judging tool: `scripts/pending-probe-expect.py` (see
[`../scripts/pending-probe-expect-README.md`](../scripts/pending-probe-expect-README.md)). It judges
the `--flips` run (`--expect-flips N`) and the `--replace` run (`--expect-replace accepted|ebusy`).
Its replace parser reads only `A`/`B` commit lines and `VERDICT replace_pending:`; it does **not**
read `VERDICT replace_pending_blocking:`, `C commit` or `COUNTS`, so for the blocking and cursor
cases the confirming output below is the raw `pending_probe` line.

## What the cases are

`pending_probe` has four mutually exclusive modes (PROBE, usage text at the top of the file):

| Case | Command line | What it sends |
| --- | --- | --- |
| flips | `--plane ID --flips N` | one waited-for setup commit, then N commits `NONBLOCK \| PAGE_FLIP_EVENT`, each waited for before the next |
| replace | `--plane ID --replace` | commit A, then a `TEST_ONLY \| NONBLOCK` check of B, then B `NONBLOCK \| PAGE_FLIP_EVENT`, all before A's event |
| replace-blocking | `--plane ID --replace-blocking` | as replace, no TEST_ONLY step, B without `NONBLOCK` (with `PAGE_FLIP_EVENT`) |
| cursor-move | `--plane ID --cursor-move` | commit A, then commit C that touches only a cursor plane, before A's event |

The cursor case is an **atomic** `NONBLOCK | PAGE_FLIP_EVENT` commit through `DRM_IOCTL_MODE_ATOMIC`,
**not** the legacy `DRM_IOCTL_MODE_CURSOR` ioctl (PROBE `nonblock` flag set, used for C at the
`ctx.timed_commit(nonblock, req)` call; ASYNC section 4). So it cannot reach the async cursor path
on any driver (ASYNC section 1 item 7).

Setup assumption for every row: the T6 runs the `v6.18.55` code of VOP2 (FLIP "Pinned source" and
WAIT "Sources read": inferred to match, the Armbian patch set was not read), one overlay plane on
one video port, the other video ports idle, display manager stopped for the run only.

## 1. `--flips N` (real overlay commit, flip/latch counts)

| # | Measure | Predicted result | Tag | Output that confirms or refutes | Session result |
| --- | --- | --- | --- | --- | --- |
| F1 | Setup commit | Accepted, one event: the CRTC is already active, so no modeset is needed. | inferred | `SETUP commit=ok`, `SETUP events=1`; anything else refutes | |
| F2 | Each flip commit is accepted | `commit=ok` on all N: each commit is sent after the previous event, so the previous `flip_done` is complete and `stall_checks` does not refuse. | read from source (NONBLK: `drm_atomic_helper.c:2296-2318` `stall_checks`, v6.18); consequence inferred | every `FLIP n=.. commit=ok`; `pending-probe-expect.py LOG --expect-flips N` prints `EXPECT ok` | |
| F3 | One event per commit | Events equal accepted commits: DRM core creates one `DRM_EVENT_FLIP_COMPLETE` per CRTC in the state, and an overlay-only commit pulls its CRTC into the state. | read from source (PEND 1.2 and 1.3: `drm_atomic_uapi.c: prepare_signaling`, `drm_atomic.c: drm_atomic_get_plane_state`, v6.18) | `SUMMARY flips: submitted=N events=N missed=0`; `pending-probe-expect.py` prints `PENDING commits=N flips=N latched=N missed=0` | |
| F4 | Latched count equals commit count | Every accepted commit would become one `Latched`: the backend's `read_events` pushes `Latched` for each page-flip event that finds a pending submission, and `pending_probe` has no commit without an event. | read from source (LATCH section 3 and section 7 table row `SUMMARY flips`: `lib.rs:993-1051`); mapping inferred | `latched=N` on the `PENDING` line equals `commits=N` (`latched` counts `FLIP` lines with a `seq`) | |
| F5 | No lost or duplicated event | `missed=0`; the number of events equals the number of commits, so no flip is skipped by the stored-event slot. | read from source (FLIP section 4: `vop2_crtc_atomic_flush` stores one `vp->event` after `vop2_cfg_done`; the helper's `-EBUSY` keeps a second event from overwriting it) | `missed=0`, no `FLIP` line with `seq=n/a` | |
| F6 | Event time after commit | About one to two frame periods (about 17 to 33 ms at 60 Hz): `CFG_DONE` is written in flush, the event is sent at the first frame-start interrupt at which the hardware has cleared the port's bit, and an interrupt between `vop2_cfg_done` and the event store makes it wait one more frame. | read from source (FLIP sections 1 and 2: `rockchip_drm_vop2.c: vop2_crtc_atomic_flush`, `vop2_isr`, v6.18); the frame count inferred, when the hardware clears the bit is not stated in source | `submit_to_event_us` on each `FLIP` line; values near 50 ms or more refute | |
| F7 | Sequence numbers | Event `seq` comes from the vblank counter at the frame-start interrupt that sends it, so it rises with the vblank counter; `seq_gaps=0` if every event arrives at the next frame start, a nonzero gap is possible and is **not** a refutation of one-event-per-commit. | read from source (PEND 1.4: `drm_vblank.c: drm_crtc_send_vblank_event`; FLIP section 2: the counter advances on every frame-start interrupt); gap value inferred | `seq=` per `FLIP` line; `SUMMARY ... seq_gaps=`; `mean_interval_us` | |
| F8 | Vblank counter moves | `vblank_after` is greater than `vblank_before` on each flip, or both are `n/a` if the driver does not answer the legacy `WAIT_VBLANK`. | read from source (FLIP section 2: `drm_crtc_handle_vblank` on every frame-start interrupt); answering `WAIT_VBLANK` inferred | `vblank_before=` and `vblank_after=` on `FLIP` lines | |
| F9 | The commit ioctl returns quickly | `return_us` of a nonblocking commit is small (well under one frame): the ioctl returns after `setup_commit` and queueing the work, before `atomic_begin` runs. | read from source (PEND 1.2: `drm_atomic_helper_commit` queues work for `NONBLOCK`; WAIT section 3: `atomic_begin` runs in the commit tail); size inferred | `return_us=` after `errno=0` on `FLIP` lines (see F9 caveat below) | |
| F10 | No layer-wait delay | No kernel log line `wait layer cfg done timeout` or `wait port_mux done timeout` during the run, and no flip delayed by 10 to 50 ms beyond a frame. The `v6.18.55` wait is entered only when another port's `CFG_DONE` bit is pending; the other ports are idle. | read from source (WAIT sections 1 and 4: `rockchip_vop2_reg.c:2293-2302`, v6.18.55); consequence inferred | `dmesg` capture of the run (no such string); `submit_to_event_us` without outliers | |
| F11 | Picture | The overlay shows the buffer of the last commit (`i % buffers`) after the run; the primary keeps its bars. | inferred (PROBE usage text: the overlay shows buffer `i % buffers`) | KVM picture judged by `camera-check.py`, not a `pending_probe` line | |

F9 caveat: the size of `return_us` is a prediction about the ioctl path only; the layer wait
(WAIT section 3) runs in the commit tail and so does not appear in a nonblocking `return_us`.

## 2. `--replace` (second nonblocking commit before the first event)

| # | Measure | Predicted result | Tag | Output that confirms or refutes | Session result |
| --- | --- | --- | --- | --- | --- |
| R1 | A accepted | `A commit=ok errno=0`. | inferred (A is sent after the waited-for setup commit, as in F2) | `A commit=ok fb=.. errno=0` | |
| R2 | B checked with `TEST_ONLY \| NONBLOCK` while A is pending | **`B_TEST_ONLY commit=ok`**, not `EBUSY`. `TEST_ONLY` runs `drm_atomic_check_only` and returns; `stall_checks` is in `drm_atomic_helper_setup_commit`, which a test-only commit never reaches. | read from source (PEND 1.2: `drm_atomic_uapi.c: drm_mode_atomic_ioctl`; NONBLK: `drm_atomic_uapi.c:1537-1538` and `drm_atomic_helper.c:2183` for `setup_commit`, v6.18) | `B_TEST_ONLY commit=ok errno=0`. `EBUSY` here refutes this row, and would point at a driver check hook the source reads did not show. Note: the LATCH table and the PROBE usage text show `B_TEST_ONLY commit=EBUSY` as an example; this row disagrees with that example (see report note) | |
| R3 | B real commit while A is pending | **`-EBUSY`**: `commit=EBUSY errno=16`. A is neither replaced nor cancelled. VOP2 has no `atomic_commit` override and no setup hook, so the generic `stall_checks` answers. | read from source (NONBLK: `drm_atomic_helper.c:2296-2318`; HOOKS: `rockchip_drm_fb.c:62-66`, `:27-29`, v6.18); result for the board inferred | `B commit=EBUSY fb=.. errno=16`; `pending-probe-expect.py LOG --expect-replace ebusy` prints `PENDING replace result=ebusy`, `EXPECT ok` | |
| R4 | B's call returns at once | `return_us` of B is small: the refusal happens before the state swap. | read from source (NONBLK: `setup_commit` returns before `drm_atomic_helper_swap_state`); size inferred | `return_us=` on the `B commit` line | |
| R5 | Event count | One event, A's: `EVENTS arrived=1 expected=1 a_event=yes b_event=n/a`. | read from source (HOOKS summary table, FLIP section 4, NONBLK last bullets: the pending commit "keeps its event and completes normally"); count inferred | `EVENTS arrived=1 expected=1 a_event=yes b_event=n/a` | |
| R6 | Per-commit counts | `COUNTS a_events=1 b_events=n/a c_events=n/a extra_events=0`. No extra event after the 100 ms grace wait. | inferred (PROBE `counts_line`: `b_events` is `n/a` when B was refused) | the `COUNTS` line | |
| R7 | Which buffer the plane shows | `PLANE_FB ... shows=A`: the refused B left the committed state at A. | read from source (NONBLK: refusal before `swap_state`); `FB_ID` readback inferred | `PLANE_FB plane=.. fb=.. shows=A` | |
| R8 | Verdict | `VERDICT replace_pending: refused errno=EBUSY`. | inferred (summary of R3) | the `VERDICT` line; `pending-probe-expect.py` result `ebusy` | |
| R9 | What the engine would do with R3 | With `replace_pending=false` (every profile today) the engine stops B itself with `PresentError::Busy` and never calls the kernel; with `true` the backend would return `BackendError::Busy` and keep A pending. The kernel answer R3 is what supports keeping `false`. | read from source (LATCH sections 4 to 6: `engine.rs:310-327`, `lib.rs:1094`, `caps.rs:208`) | the R3, R5 and R8 lines taken together; no extra output needed | |
| R10 | Vblank movement | `VBLANK after` is greater than or equal to `before + 1` after A's event, or both `n/a`. | inferred (FLIP section 2) | `VBLANK before=.. after=..` | |

## 3. `--replace-blocking` (second commit without NONBLOCK)

| # | Measure | Predicted result | Tag | Output that confirms or refutes | Session result |
| --- | --- | --- | --- | --- | --- |
| B1 | B accepted | `B commit=ok errno=0`: with `nonblock` false `stall_checks` and the connector and plane tests do not return `-EBUSY`; `commit_tail` waits for A's `hw_done` and `flip_done`. | read from source (NONBLK "What a blocking second commit does": `drm_atomic_helper.c:2312`, `:1955-1981`, `:2558-2585`, v6.18; HOOKS VOP2 table: `commit_tail_rpm` adds no wait of its own) | `B commit=ok fb=.. errno=0 return_us=..` | |
| B2 | B's call waits | `return_us` of B is larger than the nonblocking `return_us` in R4: it includes the wait for A's event, so about the remaining part of one frame plus any layer wait, up to a few frames. | read from source for the wait (NONBLK, as B1); the size inferred | `return_us=` on the `B commit` line against the same field on the `A commit` line of the same run | |
| B3 | Two events, in order | `EVENTS arrived=2 expected=2 a_event=yes b_event=yes`; the second event's `seq` is greater than the first's. | read from source (PEND 1.1: a blocking commit queues behind the old one, each with its own event); order inferred | `EVENTS ...`, `EVENT n=1`, `EVENT n=2` | |
| B4 | Per-commit counts | `COUNTS a_events=1 b_events=1 c_events=n/a extra_events=0`. | inferred (PROBE `counts_line`) | the `COUNTS` line | |
| B5 | Plane shows B | `PLANE_FB ... shows=B`. | inferred | `PLANE_FB` line | |
| B6 | Verdict | `VERDICT replace_pending_blocking: accepted`. This is a wait, not a replacement: both commits are shown. | read from source (HOOKS vc4 and VOP2 tables, "Blocking B waits"); verdict inferred | `VERDICT replace_pending_blocking: accepted` (raw line; the expect script does not judge it) | |

## 4. `--cursor-move` (atomic cursor-plane commit, not the legacy ioctl)

| # | Measure | Predicted result | Tag | Output that confirms or refutes | Session result |
| --- | --- | --- | --- | --- | --- |
| C1 | No cursor plane on VOP2 | The T6 has no `DRM_PLANE_TYPE_CURSOR` plane: VOP2 creates only primary and overlay planes and each CRTC has `cursor = NULL`. The probe prints `CURSOR plane=none` and `VERDICT cursor_move_pending: skipped (no cursor plane with ARGB8888)`, and the case ends without a commit C. | read from source (ASYNC section 3: `rockchip_drm_vop2.c:2389-2428`, `:2457`, v6.18; PROBE: the `CURSOR plane=none` branch) | `CURSOR plane=none` and `VERDICT cursor_move_pending: skipped ...`. A `CURSOR plane=<id> size=64x64` line refutes this row; then see C2 | |
| C2 | If a cursor plane exists | `C commit=EBUSY errno=16`: C is an ordinary atomic commit, so `stall_checks` refuses a `NONBLOCK` commit on the CRTC whose A is not flipped. No async path: VOP2 has no `atomic_async_check` or `atomic_async_update`. | read from source (ASYNC section 3: `rockchip_drm_vop2.c:1404-1408`; NONBLK "Legacy cursor updates" last bullets: no `legacy_cursor_update` in `drm_atomic_uapi.c`, v6.18); result inferred | `C commit=EBUSY plane=.. errno=16`, `VERDICT cursor_move_pending: refused errno=EBUSY`. `C commit=ok` while A is pending would refute it | |
| C3 | Events if C2 holds | `COUNTS a_events=1 b_events=n/a c_events=n/a extra_events=0` (C refused, so none for C). | inferred (PROBE `counts_line`) | the `COUNTS` line | |
| C4 | Legacy ioctl, for contrast only | `DRM_IOCTL_MODE_CURSOR` would return `-ENXIO` (set cursor) or `-EFAULT` (move) on VOP2. The probe does not call it, so this row cannot be confirmed by this session. | read from source (ASYNC section 3: `drm_plane.c:1319-1338`, v6.18) | none: no `pending_probe` output covers it | |

## 5. Not predicted here

- When the hardware clears the `CFG_DONE` bit relative to the frame boundary: FLIP section 3 says
  the source does not state it. F6 and F7 give ranges, not a point value.
- Anything about the v6.18 (not `.55`) layer wait, or the Armbian patch set (WAIT section 5).
- The picture content beyond F11: that is `camera-check.py` with `twoplane-expect.py`, outside
  `pending_probe`.

## How the session fills the last column

For each row: copy the matching output line, write `confirmed` or `refuted`, and tag the line with
the session's own date and host UTC. This doc stays as written; the session doc carries the result.
