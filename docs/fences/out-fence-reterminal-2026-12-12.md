# Out-fence board run on the reTerminal (CM4, BCM2711, vc4), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

First board run of the `OUT_FENCE_PTR` release-fence path on the Seeed
reTerminal (Raspberry Pi Compute Module 4, BCM2711, vc4), with the kernel's
own out-fence signal time (`SYNC_IOC_FILE_INFO`, `t_fence_kernel_ns` and
`kernel_fence_minus_flip_ns`, since commit `bdb5ed9e`); plan #424 item
`board-reterminal`, X-10 item (4) of [`out-fence-request.md`](out-fence-request.md)
§7. All figures are observed 2026-12-12 (board `date -u` 18:22Z). This is
portability evidence only: it claims none of the three milestones.

VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)

VERDICT fence-chain PASS 4 frames submitted and latched, frames 1 to 3 each took the previous frame's out-fence as in-fence

**Short result.** `drm-harness out-fence-timing --frames 120` on the vc4 card
committed 120 frames; every frame got a page-flip event, an out-fence and
(frames 1 to 119) a release fence, all readable within the limit. Out-fence and
flip became readable in the same poll wakeup on 119 of 120 frames. The kernel's
own out-fence signal time was read on all 120 frames: it is 3 to 997 ns after
the kernel's flip timestamp (median 456 ns), observed 2026-12-12. `fence_chain`
ran 4 frames with the out-fence of frame N as the in-fence of frame N+1 and
latched all of them. The screen was not observed.

Evidence directory: `out-fence-reterminal-2026-12-12/`.

| File | What |
| --- | --- |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0`, exit code last line |
| `out-fence-timing.txt` | the `out-fence-timing --frames 120` records, summary, VERDICT, exit code last line |
| `summary.txt` | `scripts/out-fence-timing-summary.py out-fence-timing.txt` output, run on the host |
| `fence-chain.txt` | the `fence_chain /dev/dri/card0` output, exit code last line |
| `source-facts.txt` | read-only board facts (sw_sync and debugfs: absent, not needed here) |
| `after-run.txt` | display-guard restore lines, `/tmp` after, unit and connector states, `dmesg` tail |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` before the copy and after removing the work directory |

## Build and board

- Commit `4dde8034298a58322b34a752120b02d7ef7bd9cb`. Built with
  `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (1880776 bytes, sha256
  `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`) and
  `scripts/cross-aarch64.sh --locked -p composition-drm --example fence_chain`
  (814152 bytes, sha256
  `c0b7ccdc903540ba0e776130d844eba167872dc18c4a01ed504489b805c2102b`); both
  static `aarch64-unknown-linux-musl`, `file` says ARM aarch64.
- Raspberry Pi Compute Module 4 Rev 1.0, kernel `6.12.47+rpt-rpi-v8`, card0
  `vc4-drm` (card1 is `v3d`). The harness took output 102 (`HDMI-A-1`,
  1920x1080, 60 Hz, observed 2026-12-12); `DSI-1` was connected and not selected.
- `fence-caps` (exit 0): 60 planes, all `IN_FENCE_FD yes`; CRTCs 59, 78, 90,
  102, 114, 126, all `OUT_FENCE_PTR yes`.
- The kernel has no `sw_sync` (see [`in-fence-reterminal-2026-12-12.md`](in-fence-reterminal-2026-12-12.md));
  this run needs none. Ordinary lease user, no sudo for the harness.

## Display stack

`display-guard.sh detect`, `stop` and `restore` printed `DISPLAY-GUARD none`,
exit 0 (also inside `display-guard.sh run --drm-master` around each harness
run): no display unit was active, so nothing was stopped or had to be
restored. The tty1 getty stayed `active`.

## out-fence-timing

Command: `sh ./display-guard.sh run --drm-master <state> -- ./drm-harness
out-fence-timing --device /dev/dri/card0 --frames 120`, exit 0. Figures from
`out-fence-timing.txt` and `summary.txt`, observed 2026-12-12:

| Figure | Value |
| --- | --- |
| frames / flips / fences | 120 / 120 / 120 |
| `release_fences` / `release_missing` | 119 / 0 (frame 0 replaced nothing) |
| `same_wakeup=yes` / `no` | 119 / 1 (frame 0) |
| `fence_at_commit=yes` | 1 (frame 0, the blocking modeset commit) |
| `fence_after_flip` / `fence_before_flip` | 1 / 0 |
| `fence_minus_flip_ns` min / median / max (120 frames) | 0 / 0 / 10852 (observed 2026-12-12) |
| summary, frames 1 to 119: `fence_minus_flip_ns` n / min / median / p99 / max | 119 / 0 / 0 / 0 / 0 |
| `kernel_fence_minus_flip_ns` min / median / max (120 frames) | 3 / 456 / 997 (observed 2026-12-12) |
| summary, frames 1 to 119: `kernel_fence_minus_flip_ns` n / min / median / p99 / max | 119 / 3 / 456 / 989 / 997 |

The 10852 ns maximum (observed 2026-12-12) and the single `same_wakeup=no` are frame 0, whose fence
had already signalled when the commit returned. Its kernel figure is
`kernel_fence_minus_flip_ns=366`.

**Kernel timestamp.** `kernel_fence_minus_flip_ns` is the out-fence's own
signal time from `SYNC_IOC_FILE_INFO` minus the page-flip event's kernel
timestamp. On this board it is positive on every frame (3 to 997 ns), observed 2026-12-12:
the kernel stamped the fence signal after the flip timestamp, by
under 1 µs (observed 2026-12-12). Every `t_flip_kernel_ns` value in the log ends in `000` (µs
resolution of the flip event, inferred), so differences below 1000 ns are inside that
resolution; this is read from the log and inferred, not tested. The figures
say nothing about the order inside the kernel beyond that, and they are one
run (observed 2026-12-12) of 120 frames on one kernel.

## fence_chain

`./fence_chain /dev/dri/card0` (default 4 frames), exit 0 (observed 2026-12-12),
`IN_FENCE_FD listed on 16 of 16 planes`, `OUT_FENCE_PTR listed on
output OutputId(102): true`; frame 0 with no in-fence, frames 1 to 3 with
`in-fence frame N-1 out-fence`; every frame printed `latched`. That shows the
kernel accepted a vc4 out-fence as the next commit's in-fence; it does not
show the fence held a commit back.

## Leaving the board as found

- `/tmp` before and after differ only in `/tmp`'s own modification time; the
  work directory was removed.
- Connectors after: `DSI-1` connected, `HDMI-A-1` connected, `HDMI-A-2`
  disconnected, `Writeback-1` connected (read `unknown` before the runs).
- `dmesg` over ssh after the runs ends in boot-time lines (`after-run.txt`);
  no new kernel message was seen (inferred from the tail; no line count was
  taken before).
- The KVM's MCP server failed to connect (`502`, connection refused; host name
  omitted), so the screen was not observed.
- Nothing mounted, no module loaded, nothing in kernel, DRM, udev or seat
  configuration changed, board not rebooted.

## Not measured

- Whether the fence holds a commit back (no unsignalled fence: no `sw_sync`).
- The order of fence signal and flip inside the kernel below 1 µs: not measured.
- Picture on screen; any other output, CRTC or the writeback connector.
- Latency under load, other frame counts, other kernels.
- Anything about M1, M2 or M3: this is portability evidence only.
