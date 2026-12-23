# Out-fence board run on STM32MP257F-DK (LTDC), observed 2026-12-12

One `drm-harness out-fence-timing` series (120 frames) and one
`fence_chain` example run on the STM32MP257F-DK (STM32MP257, ST `stm`
LTDC), plan #421 item `board-stm32`, the board check for X-10 item (4). The
mode is described in [`out-fence-request.md`](out-fence-request.md) §7. All
results below are observed 2026-12-12 unless tagged otherwise. This is
portability evidence only: it never counts toward M1, M2 or M3.

**Short result** (observed 2026-12-12). The CRTC (41, connector
`HDMI-A-1`, 1920x1080) lists `OUT_FENCE_PTR` and all three planes list
`IN_FENCE_FD` (`fence-caps`, exit 0). `out-fence-timing` PASSed and
`fence_chain` PASSed. Frame 0 was the blocking modeset; on each of the 119
later frames the out-fence and the page-flip event were readable in the same
poll wakeup (`same_wakeup=yes`, `fence_minus_flip_ns=0`) and every replaced
buffer got its release fd (`release_missing=0`). The first record of this
board for the two properties: no earlier probe of the STM32MP257 listed them
(see [`property-presence.md`](property-presence.md)).

Evidence directory: `3ec4792b:docs/fences/out-fence-stm32mp257f-dk-2026-12-12/` (the run's files were removed from the repository on 2026-12-21; only [`fence-caps.txt`](out-fence-stm32mp257f-dk-2026-12-12/fence-caps.txt) is still here).
Addresses, host names and serial numbers are not in it.

| File | What |
| --- | --- |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` output and exit code |
| `out-fence-timing.txt` | `out-fence-timing --frames 120` output (every record, summary, VERDICT) and exit code |
| `fence-chain.txt` | `fence_chain /dev/dri/card0` output and exit code |
| `run-output.txt` | display-guard detect, stop, restore with exit codes and `systemctl is-active` before restore (after stop) and after restore |
| `board-facts.txt` | model, kernel, `date -u`, connector states, card and driver |
| `dmesg.txt` | new kernel messages during the run: none |
| `console.txt` | serial console watched during the run: nothing printed |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` before the work directory and after removing it |

## Build and board

- Commit: `cc1502f3c233aa6630356334957b2ce7fcaed9ad` (tip of `main` when this
  item started), built with `scripts/cross-aarch64.sh --locked -p
  composition-drm-harness --bin drm-harness` (1833184 bytes) and
  `scripts/cross-aarch64.sh --locked -p composition-drm --example fence_chain`
  (814016 bytes), both static `aarch64-unknown-linux-musl`.
- Board: STMicroelectronics STM32MP257F-DK Discovery Board
  (`/proc/device-tree/model`), kernel `6.6.129` (ST OpenSTLinux).
- Board clock: `date -u` on the board read `Wed Dec 9 09:12 UTC 2026`, three
  days behind the host date used for this page and its file names
  (2026-12-12). The board has no synchronised clock; the monotonic times in
  the records are unaffected.
- Card: `/dev/dri/card0`, driver `stm32-display` (the only card).
  Connector (sysfs): `card0-HDMI-A-1` connected. Output used: CRTC 41,
  1920x1080 (`out_fence_timing_output output=41 width=1920 height=1080`).
- Display units: `weston-graphical-session`, `seatd-weston` and
  `display-manager` (alias) were active. `display-guard.sh stop` stopped all
  three and `restore` started them again.
- Work directory: one `mktemp -d` under `/tmp`, removed at the end; the
  `/tmp` listings before and after hold the same entries (only the
  timestamp of `demo_launcher.lock` changed, Weston recreated it).

## Property probe

`drm-harness fence-caps --device /dev/dri/card0`, exit 0 (observed
2026-12-12, `fence-caps.txt`):

```
plane 34: IN_FENCE_FD yes
plane 42: IN_FENCE_FD yes
plane 49: IN_FENCE_FD yes
crtc 41: OUT_FENCE_PTR yes
```

This is the first recorded probe of these two properties on the STM32MP257;
the row is in [`property-presence.md`](property-presence.md).

## Command

As root, on the board, after `display-guard.sh detect` and `stop` (observed
2026-12-12):

```
./drm-harness out-fence-timing --device /dev/dri/card0 --frames 120
./fence_chain /dev/dri/card0
```

Both exited 0. Then `display-guard.sh restore` exited 0:

```
DISPLAY-GUARD stopped display-manager.service
DISPLAY-GUARD stopped weston-graphical-session.service
DISPLAY-GUARD stopped seatd-weston.service
DISPLAY-GUARD restored seatd-weston.service active
DISPLAY-GUARD restored weston-graphical-session.service active
DISPLAY-GUARD restored display-manager.service active
```

`systemctl is-active` printed `active` for all three units after restore
(observed 2026-12-12).

## Verdicts and summary

Harness summary (observed 2026-12-12, `out-fence-timing.txt`):

```
out_fence_timing_summary frames=120 flips=120 fences=120 fence_at_commit=1 same_wakeup=119 fence_after_flip=1 fence_before_flip=0 release_fences=119 release_missing=0 fence_minus_flip_ns_min=0 fence_minus_flip_ns_median=0 fence_minus_flip_ns_max=15925
```

VERDICT lines (observed 2026-12-12):

VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged) (observed 2026-12-12)

VERDICT fence-chain PASS planes list IN_FENCE_FD, CRTC lists OUT_FENCE_PTR; 4 frames latched, frames 1 to 3 each held by the out-fence of the frame before (exit 0) (observed 2026-12-12)

| Figure | Value | Tag |
| --- | --- | --- |
| out_fence count | 120 of 120 flips | observed 2026-12-12 |
| release_fence count | 119 (`release_missing=0`; frame 0 replaced nothing) | observed 2026-12-12 |
| same_wakeup | 119 of 120 (the exception is frame 0) | observed 2026-12-12 |
| fence_minus_flip_ns min / median / max | 0 / 0 / 15925 ns | observed 2026-12-12 |

The 15925 ns (observed 2026-12-12) maximum is frame 0, the blocking modeset: its commit returned
after the flip, so the fence was already readable at commit
(`fence_at_commit=yes`) and the harness stamps the flip time with the commit
time. It is the time from the end of `present` to the first poll, not a
fence against flip difference. Without frame 0, min = median = max = 0
(observed 2026-12-12). As on the other boards, the loop waited about 2.0 s
between frames 0 and 1 (`t_commit_ns` 7183966598000 to 7185968573650),
because the modeset delivered no event the loop waits for (read from source
on the NanoPC-T6 page); the vblank sequence then grew by one per frame.

`same_wakeup=yes` means one `poll` return saw both fds readable, so the fd
signals at the latch within the resolution of that method; the order inside
the kernel is not visible.

## Leaving the board as found

- Display: the three units were restored and are `active` (above).
- `/tmp`: same entries before and after; work directory removed.
- Kernel messages: `dmesg` showed no new line during the run; the serial
  console showed nothing.
- No module was loaded, nothing was mounted, no kernel, DRM, udev or seat
  configuration was changed. The reset line was not used and the board did
  not hang.

## Not measured

- The kernel's own signal time of the out-fence (needs `SYNC_IOC_FILE_INFO`).
- The order of fence signal and event queueing inside one wakeup.
- The `--producers external` release path over `SCM_RIGHTS`.
- That the driver honours an in-fence for timing (`fence_chain` shows the
  chain ran and latched, not when the commit waited).
- The screen: not observed (no camera or KVM capture in this item).
