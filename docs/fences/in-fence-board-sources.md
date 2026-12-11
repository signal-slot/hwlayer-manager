# sw_sync and fence waits on the NanoPC-T6 and Raspberry Pi 4 kernels, read from source

Date: 2026-12-11. Scope: what the two board runs of plan #413 (the in-fence
check of [imx95-board-check-design.md](imx95-board-check-design.md), scenarios
F1 to F4) can expect of their kernels. Nothing here was observed on a board
and no board was touched; no milestone is claimed. The runs compare their own
read-only findings (`/proc/config.gz`, mounts, the probe output) against this
note.

Tags: **read from source** (file and commit named), **inferred**, **unknown**.

Kernels of the two runs: NanoPC-T6, `6.18.55-current-rockchip64` (Armbian);
Raspberry Pi 4, `6.12.62+rpt-rpi-v8` (Raspberry Pi OS). Neither is the exact
tree read below, see the caveats under each question.

## Pins

Files were fetched by raw URL into the task's `$TMPDIR` on 2026-12-11.

| Tree | Ref | Commit | Used for |
| --- | --- | --- | --- |
| armbian/build, branch `main` | `config/kernel/linux-rockchip64-current.config` | `6a10e9c6446c59d3a575129e8a4a804b27c105b4` (last commit touching the file, 2026-11-23) | Q1 |
| raspberrypi/linux, branch `rpi-6.12.y` | `arch/arm64/configs/bcm2711_defconfig` and the files listed under Q1, Q4 | `02212865b4a1d97d139e83643b9c740ff1784458` (branch tip on 2026-12-11) | Q1, Q2, Q3, Q4 |
| torvalds/linux | tag `v6.18` | `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` (peeled; tag object `f7b88edb52c8dd01b7e576390d658ae6eef0e134`) | Q1 Kconfig, Q2, Q4 |
| systemd/systemd, branch `main` | `units/sys-kernel-debug.mount`, `units/meson.build` | `e85156a1ecff83e4247cd355e95c3b525b5cd552` (branch tip on 2026-12-11) | Q2 |

Caveats, all **read from source** as facts about the pins: the rpi tip is
later than the 6.12.62 release the Pi runs; the Armbian file is the branch's
current content, not necessarily the content the T6's installed 6.18.55 package
was built from. Both are **inferred** to match the running kernels; the board
runs' own `/proc/config.gz` settles it.

## Q1. Are `CONFIG_SW_SYNC`, `CONFIG_DEBUG_FS`, `CONFIG_SYNC_FILE` enabled?

### What the Kconfig says

Read from source (torvalds v6.18 and rpi-6.12.y `02212865`, `drivers/dma-buf/Kconfig`,
identical text in both):

```
config SYNC_FILE
	bool "Explicit Synchronization Framework"
	default n
	select DMA_SHARED_BUFFER
...
config SW_SYNC
	bool "Sync File Validation Framework"
	default n
	depends on SYNC_FILE
	depends on DEBUG_FS
```

Read from source (rpi-6.12.y `02212865`, `drivers/gpu/drm/Kconfig` lines 8 to 18):
`menuconfig DRM` has `select DMA_SHARED_BUFFER` and `select SYNC_FILE`. So
`SYNC_FILE` is on wherever `CONFIG_DRM` is on. Read from source (rpi-6.12.y
`lib/Kconfig.debug`, line 653): `config DEBUG_FS` is a plain `bool` with no
`default`, so it is off unless a config line or a `select` turns it on.
`drivers/dma-buf/Makefile` (v6.18) builds `sw_sync.o sync_debug.o` only under
`CONFIG_SW_SYNC`. Without `SW_SYNC` there is no `sw_sync` node at all.

### NanoPC-T6, Armbian rockchip64 current

File: `config/kernel/linux-rockchip64-current.config`, armbian/build `main`,
commit `6a10e9c6446c`. First line, read from source:
`# Armbian defconfig generated with 6.18`. It is a `savedefconfig` file: a
symbol at its default or selected by another symbol is not written.

- `grep` for `SW_SYNC`, `DEBUG_FS` and `SYNC_FILE` in the file returns no
  line. Read from source: neither `CONFIG_SW_SYNC` nor `CONFIG_DEBUG_FS` is
  set in the file, and `# CONFIG_... is not set` lines are not written for
  them either.
- Line 2002, read from source: `CONFIG_DRM=y`. With the `select` above,
  **inferred** `CONFIG_SYNC_FILE=y` on this kernel (absent from the file
  because selected).
- `CONFIG_SW_SYNC`: it defaults to n and nothing in the file sets it, so
  **inferred** off in the build from this file. This is the main prediction:
  **inferred** that the T6 has no `sync/sw_sync` node and F1 to F4 take the
  design's rule step 3, BLOCKED `no fence source` (the T6 has a VOP2 and, per
  the harness plan, the writeback step is not used).
- `CONFIG_DEBUG_FS`: **unknown.** It has no default, nothing in the file sets
  it, but another enabled symbol may `select` it and the file would then omit
  it. Not resolved by reading this file alone. It does not matter for the
  fence source if `SW_SYNC` is off.
- Same lines in the file, read from source: `CONFIG_DMABUF_HEAPS=y`,
  `CONFIG_DMABUF_SELFTESTS=m` (line 2767), `CONFIG_UDMABUF=y`; none of them
  gives a sync timeline.

### Raspberry Pi 4, `bcm2711_defconfig`

File: `arch/arm64/configs/bcm2711_defconfig`, raspberrypi/linux `rpi-6.12.y`,
commit `02212865b4a1`. First line: `CONFIG_LOCALVERSION="-v8"` (the `-v8`
suffix of the running `6.12.62+rpt-rpi-v8`).

- Read from source: the file contains no line matching `SW_SYNC`, `DEBUG_FS`
  or `SYNC_FILE` (the only `DEBUG`-related hit is
  `CONFIG_GENERIC_IRQ_DEBUGFS=y` on line 5, a different symbol).
- Line 1077: `CONFIG_DRM=m`, line 1097: `CONFIG_DRM_VC4=m`, line 1096:
  `CONFIG_DRM_V3D=m`. **Inferred:** `SYNC_FILE=y` as DRM selects it (a
  module selecting a `bool` makes it `y`).
- `CONFIG_SW_SYNC`: **inferred** off, same reasoning. The Pi OS kernel is
  built from this defconfig plus the packaging's own changes; those are not
  in this file. **Unknown** whether the package adds `SW_SYNC` or `DEBUG_FS`.
- `CONFIG_DEBUG_FS`: **unknown** (same reasoning as above). The repository's
  own recording of the Pi 4's DRM state is a file named
  `debugfs-2026-11-28-state.txt` ([writeback-out-fence.md](writeback-out-fence.md)
  lines 190 to 191, read from source (the recording)), which suggests debugfs
  was mounted on that kernel when it was taken; that is **inferred**, not read
  from a config, and it is a different kernel (`6.12.47`).

### What the runs do with this

Read-only checks that decide it on the board, no mount or change: whether
`/proc/config.gz` exists and what it says for the three symbols; whether
`/sys/kernel/debug/sync/sw_sync` exists in an already-mounted debugfs. The
design's decision rule still governs ([imx95-board-check-design.md](imx95-board-check-design.md) §3).
Prediction, **inferred**: both boards end with `no fence source` for F1, F2,
F3a and F4 unless the on-board config differs from the files above, and only
F3b (bad fds, no fence source needed) runs.

## Q2. Does a stock systemd mount debugfs, and what are the permissions?

- Read from source (systemd `e85156a1`, `units/sys-kernel-debug.mount`):
  the unit is `Description=Kernel Debug File System`, with
  `ConditionPathExists=/sys/kernel/debug`, `ConditionCapability=CAP_SYS_RAWIO`,
  `Before=sysinit.target`, and `[Mount]` `What=debugfs`,
  `Where=/sys/kernel/debug`, `Type=debugfs`, `Options=nosuid,nodev,noexec`.
  No `mode=` option.
- Read from source (systemd `e85156a1`, `units/meson.build`, line 248): it
  is installed with the symlink `sysinit.target.wants/`, so a stock systemd
  system mounts debugfs at boot by itself. This holds only when the directory
  `/sys/kernel/debug` exists, which needs `CONFIG_DEBUG_FS` in the kernel
  (**inferred** from the `ConditionPathExists` line; `/sys/kernel/debug` is
  created by the debugfs code). A distribution can mask the unit:
  **unknown** for Armbian and Raspberry Pi OS; the run reads the mount table,
  never mounts.
- Read from source (torvalds v6.18, `fs/debugfs/inode.c` line 33):
  `#define DEBUGFS_DEFAULT_MODE 0700`, applied to the mount root (line 320,
  `fsi->mode = DEBUGFS_DEFAULT_MODE`). So the root `/sys/kernel/debug` is
  `drwx------` owned by root unless the mount has a `mode=`, `uid=` or `gid=`
  option; the unit above has none (**inferred** result: a non-root user
  cannot traverse it).
- Read from source (torvalds v6.18 `drivers/dma-buf/sync_debug.c` lines
  110 to 119; the rpi-6.12.y file has the same calls at lines 176 to 185):
  `debugfs_create_dir("sync", NULL)`, then
  `debugfs_create_file_unsafe("info", 0444, ...)` and
  `debugfs_create_file_unsafe("sw_sync", 0644, ...)`. A debugfs directory
  gets `S_IFDIR | S_IRWXU | S_IRUGO | S_IXUGO` (v6.18 `fs/debugfs/inode.c`
  line 599), i.e. 0755. So `sync` is `drwxr-xr-x` and `sw_sync` is
  `-rw-r--r--`, root-owned (**inferred** from the creating task being root;
  the owner is not in these lines). Opening `sw_sync` for the ioctls needs a
  read-write open, so with the root's 0700 above, the harness needs to run as
  root, or the mount must have been set up differently. Whether the run's ssh
  login is root is not known from source.
- Also read from source (v6.18 `fs/debugfs/inode.c` lines 38, 290, 437): a
  `debugfs_allow` bit set, which a kernel command line option can limit;
  **unknown** whether either board uses it.

## Q3. What the repository notes already say about in-fence waits

Summaries only; they are not re-derived here.

### RK3588 / VOP2 ([rk3588-vop2-source.md](rk3588-vop2-source.md))

- Read from source (mainline v6.12): `rockchip_drm_mode_config_funcs` uses
  `drm_atomic_helper_commit`; the tail is the stock
  `drm_atomic_helper_commit_tail_rpm` (`fb.c:72-76`, `fb.c:27-29`); no file
  of the Rockchip driver contains `wait_for_fences` or reads
  `plane_state->fence`. VOP2 has no `prepare_fb`, so the core default
  applies, and an explicit fence replaces the implicit one (`gem_helper.c`).
- Inferred there: the core waits for `IN_FENCE_FD` before programming; the
  event is sent from `vop2_isr` after config-done is latched
  (`vop2.c:2602`), which reports latched, not released. The note says the
  tail body and the core were not read there.
- The recorded probe of the kernel `6.18.55-current-rockchip64` lists
  `IN_FENCE_FD` on 8 of 8 planes ([property-presence.md](property-presence.md)).

### Raspberry Pi 4 / vc4 ([vc4-source.md](vc4-source.md))

- Read from source (rpi-6.18.y `16ae2649`): `vc4_kms.c` installs a custom
  `.atomic_commit_tail` (`vc4_atomic_commit_tail`, line 422) that does not
  call `drm_atomic_helper_wait_for_fences` itself, and `vc4_mode_funcs` use
  plain `drm_atomic_helper_commit`. BCM2711 (gen 5) has no `prepare_fb`, so
  no implicit fence is collected either; the flip event comes from
  `vc4_crtc_handle_page_flip` and does not look at a fence.
- **Inferred there:** because the custom tail never calls the wait, vc4
  accepts but does not honour `IN_FENCE_FD`. The note says the core was not
  fetched and the conclusion needs a board or vkms check.

### Conflict with the core reading, and the F1 prediction

[drm-core-atomic-helper.md](drm-core-atomic-helper.md) (Linux v6.18, read from
source) says the fence wait is in the core's static `commit_tail`, line 1979,
**before** it calls `funcs->atomic_commit_tail`, and that a blocking
`drm_atomic_helper_commit` also waits before `swap_state`. This note read the
same thing in rpi-6.12.y `02212865` `drivers/gpu/drm/drm_atomic_helper.c`,
all read from source:

- line 1845, in `commit_tail` (starts line 1821):
  `drm_atomic_helper_wait_for_fences(dev, old_state, false);`, then
  `drm_atomic_helper_wait_for_dependencies`, then `funcs->atomic_commit_tail`
  if set else the default tail;
- line 2060, in `drm_atomic_helper_commit`, `if (!nonblock)`:
  `ret = drm_atomic_helper_wait_for_fences(dev, state, true);`;
- `drivers/gpu/drm/vc4/vc4_kms.c` (same commit): the custom tail is at line
  388, installed at line 1129, `.atomic_commit = drm_atomic_helper_commit` at
  lines 1134 and 1140, and the tail has no `wait_for_fences` (the grep finds
  only the core's lines above).

So vc4-source.md's inference ("a driver that replaces the tail never waits")
rests on the premise that the wait lives in the default tail; the core file
puts it in `commit_tail()`, ahead of the driver hook. That premise is
**inferred** wrong for vc4. The wait comes from the core and vc4 is a plain
`drm_atomic_helper_commit` user, so the custom tail does not bypass it.
vc4-source.md is not edited by this item; the planner should schedule a
correction (see the handoff).

F1 predictions (`fence-hold`, an unsignalled fence holds the previous frame),
a NONBLOCK commit with the fence on a plane, all **inferred**, not seen on a
board:

| Board | F1 | Basis |
| --- | --- | --- |
| NanoPC-T6 (VOP2) | PASS | the core's wait in `commit_tail`; VOP2 does no wait of its own (rk3588-vop2-source.md) |
| Raspberry Pi 4 (vc4) | PASS | same core wait before `vc4_atomic_commit_tail`, see above; this **reverses** the vc4-source.md inference, which predicts FAIL; the board is the arbiter |

Caveats on both, **read from source** unless marked: a second NONBLOCK commit
issued while the first waits on the fence gets `-EBUSY`
(drm-core-atomic-helper.md §2, `stall_checks`), so F2/F4 must not queue
commits behind a held one; a BLOCKING commit with an unsignalled fence waits
in the ioctl, so F1 must use NONBLOCK or a second thread. Whether vc4 on the
running 6.12.62 behaves like the rpi-6.12.y tip above is **inferred**.
On either board F1 is only runnable if a fence source exists (Q1); the
prediction above is for the case it does.

## Q4. Can sw_sync signal a fence with an error?

Short answer: **not through the normal ioctls, but yes through closing the
timeline.** So F3a is not always BLOCKED once `sw_sync` exists, contrary to
the design's inference in its §3 table and to
[errored-fence.md](errored-fence.md) and
[igt-kms-fence-tests.md](igt-kms-fence-tests.md), which say `sw_sync` cannot
give such a fence.

Read from source (v6.18 `drivers/dma-buf/sw_sync.c`; the same code in
rpi-6.12.y `02212865`, line numbers in brackets):

- `sw_sync_ioctl` (line 458 [480]) handles three commands only:
  `SW_SYNC_IOC_CREATE_FENCE` (`_IOWR('W', 0, struct sw_sync_create_fence_data)`),
  `SW_SYNC_IOC_INC` (`_IOW('W', 1, __u32)`) and `SW_SYNC_GET_DEADLINE`
  (`_IOWR('W', 2, ...)`); anything else returns `-ENOTTY`. Lines 71 to 77.
- `sw_sync_ioctl_inc` (line 389) only calls `sync_timeline_signal`; it takes
  a `u32` increment and no status, so an increment never marks an error.
- `sw_sync_debugfs_release` (line 325 onwards, the `.release` of
  `sw_sync_debugfs_fops`, line 476) runs when the last reference to the
  open timeline file goes away. For every point still on the timeline's list
  it calls `dma_fence_set_error(&pt->base, -ENOENT)` and then
  `dma_fence_signal_locked(&pt->base)` (line 333 [355]). So closing the
  timeline fd while a fence is unsignalled signals that fence with the error
  `-ENOENT`.
- `GET_DEADLINE` reads a deadline hint; it is not a signal path.

Inferred consequences:

1. An errored `sync_file` is obtainable on a kernel with `SW_SYNC`: create
   the fence, export its fd (the create ioctl returns one), hand it to the
   plane, close the timeline fd. The fence's fd stays valid because the
   `sync_file` holds its own reference to the fence. The signal then happens
   at close time, not on a chosen advance, and the timeline is gone
   afterwards. This needs a harness wrapper that exposes close-as-error; the
   `swsync-fd` item has to decide that.
2. It is the same kernel path on both boards, as far as the two files above
   go. This is a file comparison, not a test on either kernel; the
   `-ENOENT` line is the same text in v6.18 and rpi-6.12.y.
3. What the kernel then does with an errored fence is a separate question:
   [drm-core-atomic-helper.md](drm-core-atomic-helper.md) (v6.18, read from
   source) records that the helper never reads the fence error and only tests
   the return of `dma_fence_wait`, and that the nonblocking worker discards
   it. **Inferred** from that: frame B is shown after the error, which is the
   FAIL case of F3a in the design. Not seen on a board.
4. F3a is BLOCKED exactly when `sw_sync` is absent (Q1) or its node is not
   reachable (Q2), not because `sw_sync` cannot signal an error. The design
   rule must not fake the error by closing the fence fd itself (design F3a);
   closing the timeline fd is a real kernel-side error signal and is not that.

## Summary of predictions (all inferred or unknown, nothing observed)

| Item | NanoPC-T6, 6.18.55 | Raspberry Pi 4, 6.12.62 |
| --- | --- | --- |
| `CONFIG_SYNC_FILE` | on (selected by DRM) | on (selected by DRM) |
| `CONFIG_SW_SYNC` | off (defconfig has no line) | off (defconfig has no line) |
| `CONFIG_DEBUG_FS` | unknown | unknown |
| `sync/sw_sync` node | absent, follows from SW_SYNC off | absent, same |
| F1 if a source existed | PASS | PASS (reverses vc4-source.md) |
| F3a if `sw_sync` existed | runnable by closing the timeline; shown after error | same |
| F3b | runs | runs |
