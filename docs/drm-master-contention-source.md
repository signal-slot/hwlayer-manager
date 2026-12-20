# What a second DRM master gets (kernel source, v6.18 and v6.12.58)

Question: case (a) of the WP5-07 coexistence session on the Forlinx OK3572-C starts the factory Weston on
DSI-1 and a harness (a `composition-drm` example or `drm-harness`) on HDMI-A-1 of the same `card0`, in both
start orders. What does the second process get from the kernel? Answered from source only; no board was
touched and nothing here is observed. It is portability evidence only and counts toward no milestone.

Tags: **read from source (2026-12-20, file, tag)** or **inferred**. Everything below was written on 2026-12-20.

## 1. Pins and how the source was read

| Item | Value | Tag |
| --- | --- | --- |
| Mainline pin | `v6.18` of `torvalds/linux`, the pin of `docs/drm-lease-source.md` (commit `7d0a66e4bb9081d75c82ec4957c50034cb0ea449`) | read from source (2026-12-20, `docs/drm-lease-source.md` section 1) |
| Board kernel | `6.12.58`, Forlinx vendor kernel (Rockchip BSP), `uname -r` as recorded on 2026-12-12 and 2026-12-19 in `docs/observed/ok3572-c-2026-12-12.md` and `docs/board-regression-ok3572-c-2026-12-19.md` | read from source (2026-12-20, those two pages; their rows are observed 2026-12-12 and 2026-12-19) |
| Matching stable tag | `v6.12.58` of the stable tree (GitHub `gregkh/linux`) | read from source (2026-12-20, tag `v6.12.58`) |
| Files read | `drivers/gpu/drm/drm_auth.c` (450 lines at v6.18, 467 at v6.12.58) and `drivers/gpu/drm/drm_ioctl.c` (939 and 887 lines), both tags | read from source (2026-12-20) |
| SHA-256 of the copies | v6.18 `drm_auth.c` `cd7fe742...3970`, `drm_ioctl.c` `d64d3ab7...f7c`; v6.12.58 `drm_auth.c` `60cd5698...df8`, `drm_ioctl.c` `f5442511...1ea` | read from source (2026-12-20) |
| Vendor changes | The Forlinx/Rockchip tree may carry patches to `drm_auth.c`, `drm_ioctl.c` or the `rockchip` driver that the stable tag does not have. The vendor tree was not read; the board's `uname` string does not tell. Every kernel statement below is therefore about the stable tag, and its transfer to the board is | inferred |
| Not read | `drm_file.c` (where `drm_open_helper` calls `drm_master_open`), `drm_lease.c` beyond `docs/drm-lease-source.md`, `drm_dumb_buffers.c`, `drm_framebuffer.c`, `drm_atomic_uapi.c` bodies, the `rockchip` driver (including whether it sets `master_set`/`master_drop`), Weston and libseat | not measured |

## 2. The master rules

All line numbers are for v6.18, with v6.12.58 in brackets where they differ.

**Core diff between the two tags.** `drm_auth.c` differs only in locking style (`guard(mutex)` against
`mutex_lock`/`goto out_unlock`) and one added `#include`; the logic of `drm_master_open`,
`drm_setmaster_ioctl`, `drm_dropmaster_ioctl`, `drm_master_release` and `drm_is_current_master` is the same.
In `drm_ioctl.c` the permit check and the flags of the ioctls used here are the same; v6.18 adds two ioctls
(`GEM_CHANGE_HANDLE`, `SET_CLIENT_NAME`) that this note does not use. read from source (2026-12-20,
`drm_auth.c` and `drm_ioctl.c`, diff of `v6.12.58` against `v6.18`).

- **"Master" is a property of the device, not of an output.** `dev->master` is one pointer per `drm_device`;
  `drm_is_current_master_locked` (64 [63]) is `fpriv->is_master && drm_lease_owner(fpriv->master) ==
  fpriv->minor->dev->master`. Nothing in it names a connector or CRTC. So Weston driving only DSI-1 still
  holds the whole of `card0`, including HDMI-A-1. read from source (2026-12-20, `drm_auth.c`, v6.18 and
  v6.12.58).
- **First open becomes master.** `drm_master_open` (317 [332]): if `dev->master` is NULL the new file gets a
  new master via `drm_new_set_master` (162 [163]); otherwise `file_priv->master` is set to a reference to the
  existing `dev->master`, with `file_priv->is_master` left 0. No privilege is checked on open. read from
  source (2026-12-20, `drm_auth.c`, both tags).
- **`SET_MASTER`** is `drm_setmaster_ioctl` (245 [246]), registered with flags 0 (`drm_ioctl.c` 641 [592]), so
  no master is needed to call it. In order: (1) `drm_master_check_perm` (233 [234]) returns 0 only if the file
  `was_master` and the caller's thread group is the one that opened it, else `-EACCES` unless `capable(CAP_SYS_ADMIN)`
  (239 [240]); (2) if the file is already the current master, 0; (3) `if (dev->master) return -EBUSY` (259-260
  [260-261]); (4) `-EINVAL` if the file has no master object; (5) a non-master file gets a new master
  (`drm_new_set_master`); (6) a lessee file gets `-EINVAL` (268-273). read from source (2026-12-20,
  `drm_auth.c`, both tags).
- **`DROP_MASTER`** is `drm_dropmaster_ioctl` (288 [297]), flags 0. Same permission check, then `-EINVAL` if the
  file is not the current master, `-EINVAL` if `dev->master` is NULL, `-EINVAL` for a lessee, else
  `drm_drop_master` (280 [289]): the driver's `master_drop` hook if it has one, then `drm_master_put(&dev->master)`.
  The file keeps `is_master = 1` and its master object. read from source (2026-12-20, `drm_auth.c`, both tags).
- **The CAP_SYS_ADMIN rule.** A file that was never master may take or drop the role only with `CAP_SYS_ADMIN`
  (the comment at 189-231 calls this the "next best thing" after the old always-root rule). A file that was
  master once may do both without it, from the same process. read from source (2026-12-20, `drm_auth.c`
  233-243, both tags).
- **The ioctl gate.** `drm_ioctl_kernel` (780 [728]) calls `drm_ioctl_permit` (592 [543]) before the handler.
  For an ioctl flagged `DRM_MASTER`, `!drm_is_current_master(file_priv)` returns `-EACCES` (604-606 [555-557]).
  The check runs before any handler code, so it also applies to `TEST_ONLY` atomic commits. read from source
  (2026-12-20, `drm_ioctl.c`, both tags).
- **Release.** `drm_master_release` (337 [353]), run when the file closes: if the file is the current master,
  `drm_drop_master`; if `is_master`, `drm_lease_revoke(master)` revokes every lease below it (357 [373]).
  Dropping the master with `DROP_MASTER` does not run the revoke; closing does. read from source (2026-12-20,
  `drm_auth.c`, both tags).
- **Nobody is promoted.** Nothing in `drm_master_release` or `drm_drop_master` hands the role to another open
  file. Another file becomes master only through its own `SET_MASTER`, or by being opened while `dev->master` is
  NULL. read from source (2026-12-20, `drm_auth.c`, both tags).

## 3. Errno table for a file that is not the current master

"Non-master" is a file opened while `dev->master` was set (`is_master == 0`). The process is assumed to run as
root on the board; the non-root column is only where it differs.

| Call | Flags in `drm_ioctl.c` | Non-master gets | Where | Tag |
| --- | --- | --- | --- | --- |
| `DRM_IOCTL_MODE_ATOMIC`, including `TEST_ONLY` | `DRM_MASTER` (694 [642]) | `-EACCES` | `drm_ioctl_permit` 604-606 | read from source (2026-12-20, `drm_ioctl.c`, both tags) |
| `DRM_IOCTL_MODE_SETCRTC`, `SETPLANE`, `PAGE_FLIP`, `CURSOR`, `OBJ_SETPROPERTY` | `DRM_MASTER` (667, 669, 686, 670, 692 [615, 617, 634, 618, 640]) | `-EACCES` | same | read from source (2026-12-20, `drm_ioctl.c`, both tags) |
| `DRM_IOCTL_SET_MASTER` while another master exists | 0 | `-EBUSY` as root (check_perm passes, then `dev->master` is set); `-EACCES` as non-root (check_perm fails first) | `drm_auth.c` 239-240, 259-260 | read from source (2026-12-20, `drm_auth.c`, both tags) |
| `DRM_IOCTL_SET_MASTER` when `dev->master` is NULL | 0 | 0 as root (new master); `-EACCES` as non-root unless the file was master before | `drm_auth.c` 233-266 | read from source (2026-12-20, `drm_auth.c`, both tags) |
| `DRM_IOCTL_DROP_MASTER` | 0 | `-EINVAL` as root (not current master); `-EACCES` as non-root | `drm_auth.c` 299-300 | read from source (2026-12-20, `drm_auth.c`, both tags) |
| `DRM_IOCTL_MODE_CREATE_DUMB`, `MAP_DUMB`, `DESTROY_DUMB` | 0 (688-690 [636-638]) | no gate from the core: the call goes to the handler. Whether the handler or the `rockchip` driver adds a master check was not read | `drm_ioctl.c` 688 | read from source (2026-12-20, `drm_ioctl.c`) for the flags; the handler result is not measured |
| `DRM_IOCTL_MODE_ADDFB`, `ADDFB2`, `RMFB`, `CREATEPROPBLOB` | 0 (682-684, 695 [630-632, 643]) | no gate from the core, same limit as the line above | `drm_ioctl.c` 682-695 | read from source (2026-12-20, `drm_ioctl.c`) for the flags; the handler result is not measured |
| `SET_CLIENT_CAP` (universal planes, atomic) | 0 (633 [584]) | no master check in the permit gate; the handler can return `-EOPNOTSUPP` for a driver without atomic support | `drm_ioctl.c` 633, `drm_setclientcap` | read from source (2026-12-20, `drm_ioctl.c`, both tags) |
| `GETRESOURCES`, `GETCRTC`, `GETPLANE`, `GETCONNECTOR`, `OBJ_GETPROPERTIES` | 0 (658, 666, 668, 674, 691) | no gate from the core | `drm_ioctl.c` | read from source (2026-12-20, `drm_ioctl.c`) |
| `DRM_IOCTL_MODE_CREATE_LEASE` (drm-lease-manager's call) | `DRM_MASTER` (724 [672]) | `-EACCES`, which is the errno recorded for the compositor-first case on the CM4 | `drm_ioctl.c` 724 | read from source (2026-12-20, `drm_ioctl.c`, both tags); the CM4 record is observed 2026-12-08 in `docs/observed/bcm2711-cm4-coexistence-2026-12-08.md` |

Consequences, all **inferred** from the rows above: a non-master can enumerate the card and, if the drivers
do not add a gate, allocate dumb buffers and framebuffers, but cannot test or commit anything; the first
refusal it sees is `-EACCES` on the first atomic commit or `-EBUSY`/`-EACCES` on `SET_MASTER`.

## 4. When the first master goes away

| Event | What the kernel does | Tag |
| --- | --- | --- |
| The master process exits or is killed (for example `killall weston`) | The fd closes, `drm_master_release`: `drm_drop_master`, `dev->master` becomes NULL, and `drm_lease_revoke` runs for its leases. No other file is promoted | read from source (2026-12-20, `drm_auth.c` 337-363, both tags) |
| A file already open but not master (a harness that started while Weston ran) after that | Still `is_master == 0`, still `-EACCES` on atomic commits. Its `SET_MASTER` now passes as root: `dev->master` is NULL, and `drm_new_set_master` makes it master. Its already-created dumb buffers and framebuffers belong to its own fd | read from source (2026-12-20, `drm_auth.c` 245-266) for the ioctl; the buffers part is inferred |
| A file opened after the exit | Becomes master by `drm_master_open` with no ioctl | read from source (2026-12-20, `drm_auth.c` 317-335) |
| The master calls `DROP_MASTER` (a compositor on a VT switch does this through its launcher) | `dev->master` is NULL; the dropping file keeps `is_master`, but `drm_is_current_master_locked` is now false because `drm_lease_owner(master) != dev->master`, so its own atomic commits get `-EACCES` until it calls `SET_MASTER` again. `SET_MASTER` from it passes without `CAP_SYS_ADMIN` (`was_master`, same process). Leases are not revoked by the drop | read from source (2026-12-20, `drm_auth.c` 64-70, 235-237, 288-315) |
| What Weston 14.0.2 does at start-up and shutdown (its launcher's set/drop master, any libseat or direct-open path) | Not read here | not measured |

## 5. Which calls the harness examples make

All read from this repository on 2026-12-20; the kernel result of each is the table above.

| Binary | Opens as | First calls | Needs master | Tag |
| --- | --- | --- | --- | --- |
| `crates/composition-drm/examples/probe.rs` (`DrmBackend::open`, line 67) | `DrmBackend::open` (`lib.rs` 392, read+write, no `SET_MASTER`) then `from_fd` (405): `SET_CLIENT_CAP` universal planes and atomic, `AddFB2Modifiers` cap, then `GETRESOURCES`, `GETCONNECTOR`, `GETPLANE`, properties, `create_property_blob` | No: its header says the probe does not need to become master | read from source (2026-12-20, `probe.rs` 11, 67; `lib.rs` 391-412, 450-531) |
| `crates/composition-drm/examples/plane_commit.rs` | `OpenOptions` read+write (1169), `Card::from_fd`, caps (1187-1190), then `acquire_master_lock()` (1191), which is `DRM_IOCTL_SET_MASTER`. On failure it prints "DRM master is unavailable" and the open error, then stops. Dumb buffers (1013) and commits (1151) come after | Yes, and it asks for it up front | read from source (2026-12-20, `plane_commit.rs` 1169-1197) |
| `crates/composition-drm/examples/twoplane.rs` | `DrmBackend::open` (1391), then `acquire_master_lock()` (1414). On failure: `VERDICT twoplane: FAIL DRM master unavailable on <driver>`, exit code 2 | Yes, up front | read from source (2026-12-20, `twoplane.rs` 1391-1422) |
| `crates/composition-drm/examples/writeback.rs` | `acquire_master_lock()` (775); on failure `VERDICT writeback: FAIL DRM master unavailable`, exit code 2 | Yes, up front | read from source (2026-12-20, `writeback.rs` 775-785) |
| `drm-harness` (`tools/drm-harness`, bin `drm-harness`) | Several subcommands. Those that open a node directly use `DrmBackend::open` or `Card::from_fd` on a file they opened (`outfence_timing.rs` 253, `producer.rs` 934, `recovery.rs` 296, `fences.rs` 599, `fence_caps.rs` 124, which says it needs no master). The lessor path is the lease code in `lease.rs`; the session code (`session.rs` 278, 505) uses `DrmBackend::from_fd` on a lease descriptor | Per subcommand; the lease users get a descriptor that already passes the master gate for its leased objects | read from source (2026-12-20, `tools/drm-harness/src/*.rs`); which subcommand case (a) will run is not fixed here |
| Library error mapping | `class_of` puts `EACCES` and `EPERM` in `Permission`; `fail` turns it into `DrmFailure::NotMaster` and `BackendError::Platform(errno)` while the CRTC is still there, and into `DeviceLost` only if the objects are gone (`lib.rs` 1145-1170, 1503-1520) | A non-master commit is reported as "not master", not as a lost device | read from source (2026-12-20, `lib.rs` 1145-1170) |

The two commit examples never reach `ATOMIC`, `SETCRTC` or `ADDFB` as a non-master if `SET_MASTER` fails,
because they stop at `acquire_master_lock`. The `DrmBackend`-based paths that do not call it (`probe`, the
lease users) reach the gate only on a commit. inferred (from the call order above and section 3).

## 6. Predictions for case (a)

Assumptions behind both: the factory Weston and the harness both run as root (the vendor image runs Weston from
`/etc/init.d/S49weston`, see `docs/board-regression-ok3572-c-2026-12-19.md`); both open `/dev/dri/card0`; no
launcher or libseat arbitrates. If the harness runs as a non-root user the `-EBUSY` below is `-EACCES`. All
predictions are **inferred** from sections 2 to 5 and are not measured.

**Order 1, Weston first, harness second.**

- Weston opens `card0` while `dev->master` is NULL, so it becomes master and keeps `HDMI-A-1` as well as
  `DSI-1` inside that master. inferred.
- The harness opens `card0`: the open succeeds, `is_master == 0`. `SET_CLIENT_CAP` succeeds; read-only queries
  succeed. `probe` runs to the end and lists HDMI-A-1 and DSI-1 as connected. inferred.
- `plane_commit`, `twoplane` and `writeback` call `SET_MASTER` first: `-EBUSY`, so they print "DRM master is
  unavailable" and `twoplane` and `writeback` print a `VERDICT ... FAIL DRM master unavailable` line with exit
  code 2. inferred.
- A harness path that skips `SET_MASTER` and commits gets `-EACCES` on `TEST_ONLY` and on the real commit, which
  the backend logs as `NotMaster`. inferred.
- Weston's DSI-1 output is untouched by any of this, since the refused calls never reach the driver. inferred.
- Verdict for order 1: **the second master fails**, with `-EBUSY` on `SET_MASTER` (root) or `-EACCES` on atomic
  (any user). The harness gets no picture on HDMI-A-1. inferred.

**Order 2, harness first, Weston second.** This needs Weston stopped first (S49weston), since the vendor image
starts it at boot.

- The harness is the first open and becomes master by `drm_master_open`; `SET_MASTER` is then a no-op returning 0
  (already current master). The HDMI-A-1 run works as in the single-client regression record. inferred.
- Weston then opens `card0`: the open succeeds, `is_master == 0`. Its own `SET_MASTER` (root) gets `-EBUSY`,
  and its atomic or legacy modeset calls would get `-EACCES`. What Weston prints and whether it exits or retries
  is not read from Weston source here. inferred for the kernel side, not measured for Weston.
- DSI-1 gets no Weston picture while the harness holds master. inferred.
- If the harness exits first, `drm_master_release` drops the master; a Weston that is still running and open
  stays non-master until it calls `SET_MASTER` itself, which then passes. Whether Weston retries is not read.
  inferred.
- Verdict for order 2: **the second master (Weston) fails to become master** with `-EBUSY`/`-EACCES`; the
  harness keeps HDMI-A-1. inferred.

**Both orders:** the master gate is per device, so splitting the outputs between the two processes does not help
without a lease. The compositor-plus-drm-lease-manager case therefore has the same shape as the CM4 record:
whichever is master first wins, and the `CREATE_LEASE` call of the other gets `-EACCES` (`DRM_MASTER` flag at
`drm_ioctl.c` 724). inferred; the CM4 side was observed 2026-12-08 in
`docs/observed/bcm2711-cm4-coexistence-2026-12-08.md`.

## 7. What to record in the session, so the predictions can be checked

These are suggestions for the board session; none was done for this note.

- For each order: the exit code and the "DRM master is unavailable" text of the second process, the raw errno of
  its `SET_MASTER` (the message carries it) and, for a commit-only path, the `NotMaster` failure line with the
  errno. Compare with the table in section 3.
- Whether the first process's output (DSI-1 for Weston, HDMI-A-1 for the harness) stays intact.
- Which user each process ran as, since that decides `-EBUSY` against `-EACCES`.
- The kernel line of the vendor tree: a difference from the stable behaviour above is the first thing to suspect
  if the observed errno does not match.

## 8. Limits

- Nothing here is observed. No board was reached for this note.
- The vendor kernel tree was not read; only the stable tag with the same version number.
- The `rockchip` driver, `drm_file.c` open path, dumb-buffer and framebuffer handlers, Weston and the vendor
  init script were not read for this note (not measured).
- It is portability evidence about DRM master rules only; it says nothing about any milestone.
