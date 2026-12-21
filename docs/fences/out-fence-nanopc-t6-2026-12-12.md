# Out-fence board run on NanoPC-T6 (RK3588, VOP2), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Two `drm-harness out-fence-timing` series (300 and 600 frames) on the
NanoPC-T6 (RK3588, VOP2), plan #419 item `release-fence-board`, the board
check for X-10 item (4). The mode is described in
[`out-fence-request.md`](out-fence-request.md) §7. All results below are
observed 2026-12-12 (host UTC, about 13:57Z) unless tagged otherwise. This
is portability evidence only: it never counts toward M1, M2 or M3.

An out-fence comes from the kernel (the CRTC's `OUT_FENCE_PTR`), so this run
used no `sw_sync` and no in-fence. The kernel's sw_sync state was not
looked at.

**Short result** (observed 2026-12-12). Both series PASSed. CRTC 81 (the
connected `HDMI-A-1`) lists `OUT_FENCE_PTR`. Frame 0 was the blocking
modeset. On every later frame (299 + 599 = 898 frames) the out-fence
`sync_file` and the page-flip event were seen readable in the **same poll
wakeup** (`same_wakeup=yes`, `fence_minus_flip_ns=0`). With this method that
means the fd signals at the latch, within the resolution of one poll return.
Every replaced buffer got its release fd: one fd for each of the 898
replacements, `release_missing=0`. Each release fd became readable in the
same wakeup as the out-fence of the commit that replaced the buffer.

Evidence directory: `out-fence-nanopc-t6-2026-12-12/`
(every file passed through `scripts/redact-board-log.sh`, which changed
nothing).

| File | What |
| --- | --- |
| `fence-caps.txt` | `display-guard.sh detect` and `drm-harness fence-caps` output and exit codes (property probe) |
| `run-output.txt` | series 1 (300 frames): UTC start and end, display-guard exit code |
| `harness.log` | series 1: every `out_fence_timing` record, the summary, the VERDICT and the display-guard lines; kept, unchanged, as [`nanopc-t6-2026-12-12-harness.log`](../../scripts/testdata/out-fence-timing-summary/nanopc-t6-2026-12-12-harness.log), an input of `scripts/out-fence-timing-summary.test.sh` |
| `run-output-2.txt` | series 2 (600 frames): as above |
| `harness-2.log` | series 2: as above; kept, unchanged, as [`nanopc-t6-2026-12-12-harness-2.log`](../../scripts/testdata/out-fence-timing-summary/nanopc-t6-2026-12-12-harness-2.log) |
| `stats.awk` | host gawk script for the extra distributions below (frames 1 and up) |
| `stats.txt` | its output on both logs |

## Build and board

- Commit: `e4500a95dd1081259adc39518c1ff051e9fe6f58` (tip of `main` when this
  item started; it contains the release-fence-host change `544243a2`). Built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (aarch64 musl, static).
- Kernel: `6.18.55-current-rockchip64` (Armbian), as on the earlier pages of
  this board.
- Card: `/dev/dri/card0`, driver `rockchip-drm` (`card1` is `panthor`, the
  GPU).
- Connectors (sysfs `status`): `HDMI-A-1` connected, `HDMI-A-2`
  disconnected. The harness took the first output: CRTC 81, 1920x1080
  (`out_fence_timing_output output=81 width=1920 height=1080`).
- Display units: `display-guard.sh detect` printed nothing (exit 0), and each
  run printed `DISPLAY-GUARD none` before and after: no unit was stopped.
  `getty@tty1.service` was active before and after.

## Property probe

`drm-harness fence-caps --device /dev/dri/card0`, exit 0 (observed
2026-12-12, `fence-caps.txt`):

```
plane 33: IN_FENCE_FD yes
plane 39: IN_FENCE_FD yes
plane 45: IN_FENCE_FD yes
plane 51: IN_FENCE_FD yes
plane 57: IN_FENCE_FD yes
plane 63: IN_FENCE_FD yes
plane 69: IN_FENCE_FD yes
plane 75: IN_FENCE_FD yes
crtc 81: OUT_FENCE_PTR yes
crtc 82: OUT_FENCE_PTR yes
```

The CRTC that was used (81) lists `OUT_FENCE_PTR`. This agrees with
[`property-presence.md`](property-presence.md).

## Command

As root, on the board, in one `mktemp -d` work directory under `/tmp` that
held only the two copied files:

```
sh ./display-guard.sh run --drm-master <dir>/guard.state -- \
  ./drm-harness out-fence-timing --device /dev/dri/card0 --frames 300 > harness.log 2>&1
sh ./display-guard.sh run --drm-master <dir>/guard2.state -- \
  ./drm-harness out-fence-timing --device /dev/dri/card0 --frames 600 > harness-2.log 2>&1
```

Both had `display-guard.sh` exit 0, which is the harness's exit status: PASS.
Series 1 ran from 13:57:47Z to 13:57:54Z, series 2 from 13:58:04Z to
13:58:17Z (observed 2026-12-12).

## Verdicts and summaries

Verbatim from `harness.log` (series 1, observed 2026-12-12):

```
out_fence_timing_summary frames=300 flips=300 fences=300 fence_at_commit=1 same_wakeup=299 fence_after_flip=1 fence_before_flip=0 release_fences=299 release_missing=0 fence_minus_flip_ns_min=0 fence_minus_flip_ns_median=0 fence_minus_flip_ns_max=17499
VERDICT out-fence-timing PASS 300 frames: flip, out-fence and release fences seen (times reported, not judged)
```

Verbatim from `harness-2.log` (series 2, observed 2026-12-12):

```
out_fence_timing_summary frames=600 flips=600 fences=600 fence_at_commit=1 same_wakeup=599 fence_after_flip=1 fence_before_flip=0 release_fences=599 release_missing=0 fence_minus_flip_ns_min=0 fence_minus_flip_ns_median=0 fence_minus_flip_ns_max=12250
VERDICT out-fence-timing PASS 600 frames: flip, out-fence and release fences seen (times reported, not judged)
```

## Does the fd signal at the latch?

Yes, within the resolution of this method (observed 2026-12-12). On frames
1 and up the out-fence was never readable when the commit returned
(`fence_at_commit=no`), and it became readable in the same poll wakeup as
the page-flip event (`same_wakeup=yes`)
on all 299 + 599 frames (observed 2026-12-12). No frame saw the fence
before the event, and none saw it after. `same_wakeup=yes` is the limit of
the method: one `poll` return saw both, so the order inside the
kernel (fence signal compared with event queueing) is not visible. The
kernel's own signal time of the fence was **not measured**: that would need
`SYNC_IOC_FILE_INFO`, which composition-fd does not wrap.

The one `fence_after_flip` frame in each series is frame 0, the blocking
modeset. Its commit returned after the flip, so the fence was already
readable at commit (`fence_at_commit=yes`) and the harness stamps its flip
time with `t_commit_ns`. Its `fence_minus_flip_ns` (17499 in series 1, 12250
in series 2, observed 2026-12-12) is therefore the time from the end of
`present` to the first poll, not a fence-against-flip difference. It is
also the max of each summary, and leaving it out gives min = median = max =
0.

## Timing distributions

`fence_minus_flip_ns`, `t_fence_readable_ns - t_flip_readable_ns` (signed),
from the summaries:

| Series | Frames | Count | Min | Median | Max | Tag |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 0-299 | 300 | 0 ns | 0 ns | 17499 ns (frame 0) | measured 2026-12-12 |
| 2 | 0-599 | 600 | 0 ns | 0 ns | 12250 ns (frame 0) | measured 2026-12-12 |
| 1 | 1-299 | 299 | 0 ns | 0 ns | 0 ns | measured 2026-12-12 |
| 2 | 1-599 | 599 | 0 ns | 0 ns | 0 ns | measured 2026-12-12 |

Extra distributions for frames 1 and up, computed on the host from the
per-frame records with `stats.awk` (`stats.txt`):

| Quantity | Series | Count | Min | Median | Max | Tag |
| --- | --- | --- | --- | --- | --- | --- |
| flip wakeup minus the event's kernel vblank timestamp | 1 | 299 | 45387 ns | 172396 ns | 240256 ns | measured 2026-12-12 |
| flip wakeup minus the event's kernel vblank timestamp | 2 | 599 | 70010 ns | 171721 ns | 256906 ns | measured 2026-12-12 |
| commit return to flip wakeup | 1 | 299 | 14036176 ns | 16363290 ns | 16580572 ns | measured 2026-12-12 |
| commit return to flip wakeup | 2 | 599 | 14034135 ns | 16409371 ns | 16512326 ns | measured 2026-12-12 |
| release fd readable minus out-fence readable | 1 | 299 | 0 ns | 0 ns | 0 ns | measured 2026-12-12 |
| release fd readable minus out-fence readable | 2 | 599 | 0 ns | 0 ns | 0 ns | measured 2026-12-12 |

The vblank `sequence` grew by exactly one on each frame from frame 1 on, in
both series (no missed vblank, observed 2026-12-12). With the out-fence
readable in the same wakeup as the event, the event wakeup's delay after
the kernel's vblank timestamp (median about 172 µs, measured 2026-12-12) is
an upper bound for how late, after the vblank, a user-space waiter saw the
fence. The kernel's signal time itself was not measured.

Between frame 0 and frame 1 there is a gap of about 2.0 s (`t_commit_ns`
15309107652139 to 15311110244032 in series 1, measured 2026-12-12). It comes
from the harness, not the kernel: frame 0's modeset delivered no page-flip
event that the loop waits for, so the loop ran to its 2 s frame timeout
(read from source, `outfence_timing.rs`). It does not affect any value
above.

## Did the producer get each release fd exactly once?

- **At least once, observed 2026-12-12:** frames 1 and up each replaced
  one buffer, and each such `take_release_fence` call returned a fd
  (`release_fence=yes`, `release_missing=0`; 2026-12-12: 299 + 599 frames).
  Each fd became readable (`t_release_readable_ns` present on every one).
- **At most once, not checked on the board:** the mode takes each release
  once and never calls `take_release_fence` a second time for the same
  release, so the board run cannot show that a second call returns `None`.
  That property is covered by the host test "one handoff per release"
  (`crates/composition-drm/tests/release_fence.rs`, host test, not this
  board).
- Frame 0 replaced nothing (`release_fence=none`), as expected.
- In this mode the "producer" is the harness itself, taking the fd right
  after the replacing commit. The `--producers external` path, which hands
  the fd over `SCM_RIGHTS` at `Released`, was not run here.

## Leaving the board as found

- `display-guard.sh`: `DISPLAY-GUARD none` before and after both series (no
  unit was stopped, none had to be restored). `getty@tty1.service` was
  `active` after the run.
- `/tmp`: listed before the work directory was made and after it was
  removed. The two listings are identical.
- During setup a `/tmp` listing was written by mistake to a dot-file in
  root's home directory. It was removed right away (observed 2026-12-12)
  and nothing else was written outside `/tmp`.
- No package was installed, no module was loaded, nothing was mounted, and
  no DRM, udev, seat or boot configuration was changed. vkms was not used.

## Not measured

- The kernel's own signal timestamp of the out-fence (needs
  `SYNC_IOC_FILE_INFO`): not measured.
- The order of fence signal and event queueing inside one wakeup (method
  limit): not measured.
- The `--producers external` release path over `SCM_RIGHTS` on this board:
  not measured.
- The screen: not observed (no KVM capture was taken in this item).
