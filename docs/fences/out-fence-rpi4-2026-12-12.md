# Out-fence board run on Raspberry Pi 4 (BCM2711, vc4), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

First board run of the `OUT_FENCE_PTR` release-fence path (X-10 item (4),
[`out-fence-request.md`](out-fence-request.md) §7) on the Raspberry Pi 4
(BCM2711, vc4), plan #421 item `board-rpi4`. All figures below are observed
2026-12-12 (board `date -u` 15:40Z). This is portability evidence only: it
claims none of the three milestones.

VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)

VERDICT fence-chain PASS 4 frames submitted and latched, frames 1 to 3 each took the previous frame's out-fence as in-fence

**Short result.** `drm-harness out-fence-timing --frames 120` on the vc4
card committed 120 frames; every frame got a page-flip event, an out-fence and
(frames 1 to 119) a release fence for the replaced buffer, all readable
within the 2 s limit. Out-fence and flip became readable in the same poll
wakeup on 119 of 120 frames. The `fence_chain` example ran 4 frames with the
out-fence of frame N as the in-fence of frame N+1 and latched all of them.

Evidence directory: `out-fence-rpi4-2026-12-12/`.

| File | What |
| --- | --- |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` output, exit code last line |
| `out-fence-timing.txt` | the `out-fence-timing --frames 120` records, summary, VERDICT, exit code last line |
| `fence-chain.txt` | the `fence_chain /dev/dri/card1` output, exit code last line |
| `run-output.txt` | board facts, display-guard lines and exit codes of the session |
| `dmesg.txt` | new kernel messages during the run (empty) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` before the copy and after removing the work directory |

## Build and board

- Commit: `09b76d92e1b9b4a29f1e8767b78f28acc1040f5d` (tip of `main`). Built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (1833184 bytes) and `scripts/cross-aarch64.sh --locked -p
  composition-drm --example fence_chain` (814016 bytes); both static
  `aarch64-unknown-linux-musl`, `file` says ARM aarch64.
- Board: Raspberry Pi 4 Model B Rev 1.4 (`/proc/device-tree/model`), observed
  2026-12-12.
- Kernel: `6.12.62+rpt-rpi-v8`, observed 2026-12-12; the same as on the
  in-fence run ([`in-fence-rpi4-2026-12-12.md`](in-fence-rpi4-2026-12-12.md)),
  which found no `sw_sync` in this kernel. This run needs none.
- Card: `/dev/dri/card1`, driver `vc4-drm`; `card0` is `v3d`.
- Connectors (sysfs): `HDMI-A-1` connected, `HDMI-A-2` disconnected,
  `Writeback-1` unknown. The harness took output 100 (1080x1080).
- `fence-caps` (exit 0): 60 planes, all `IN_FENCE_FD yes`; CRTCs 57, 76, 88,
  100, 112 and 124, all `OUT_FENCE_PTR yes`. Observed 2026-12-12.
- Ran as the ordinary lease user without sudo for the harness. No camera or
  KVM is attached, so nothing on screen was observed.

## Display stack

`sh display-guard.sh detect` printed `DISPLAY-GUARD none`: no display unit was
active. `stop` printed `DISPLAY-GUARD none` (exit 0) and, after the runs,
`restore` printed `DISPLAY-GUARD none` (exit 0). Nothing was stopped, so
nothing had to be restored.

On 2026-12-12 the trailing NUL byte that `/proc/device-tree/model` leaves on
the model line was removed from `run-output.txt` so the file reads as text;
nothing else in the raw output changed.

## out-fence-timing

Command (on the board, in a fresh directory under `/tmp`): `./drm-harness
out-fence-timing --device /dev/dri/card1 --frames 120`, exit 0. Figures from
`out-fence-timing.txt`, observed 2026-12-12:

| Figure | Value |
| --- | --- |
| frames / flips / fences | 120 / 120 / 120 |
| `out_fence=yes` | 120 of 120 |
| `release_fence=yes` / `no` / `none` | 119 / 0 / 1 (`none` is frame 0, which replaced nothing) |
| `same_wakeup=yes` / `no` | 119 / 1 |
| `fence_at_commit=yes` | 1 (frame 0, the blocking modeset commit) |
| `fence_after_flip` / `fence_before_flip` | 1 / 0 |
| `fence_minus_flip_ns` min / median / max | 0 / 0 / 9537 |

The 9537 ns (observed 2026-12-12) maximum and the single `same_wakeup=no` are frame 0, whose fence
had already signalled when the commit returned. For frames 1 to 119 the flip
and the out-fence were readable in one poll return, so `fence_minus_flip_ns`
is 0. That is the resolution limit of the method: the order inside the kernel
is not visible from user space. The figures do not say the fence signals
before or after the flip; they say user space saw both together.

## fence_chain

`./fence_chain /dev/dri/card1` (default 4 frames, observed 2026-12-12), exit 0, observed
2026-12-12. It printed `IN_FENCE_FD listed on 16 of 16 planes` and
`OUT_FENCE_PTR listed on output OutputId(100): true`, requested the out-fence
on every commit, then submitted frames 0 to 3: frame 0 with no in-fence,
frames 1 to 3 with `in-fence frame N-1 out-fence`; every frame printed
`latched`. Because this kernel has no `sw_sync`, the example cannot make a
fence of its own on this board; it did not need one, since the previous
frame's out-fence was the in-fence. That shows the kernel accepted a vc4
out-fence as the next commit's in-fence on this board; it does not show the
fence held the commit back.

## Leaving the board as found

- `dmesg.txt` is empty: no new kernel message during the run.
- `/tmp` listing before and after differ only in the modification time of
  `/tmp` itself; the work directory was removed.
- Nothing in kernel, DRM, udev or seat configuration was changed, no module
  was loaded, the board was not rebooted.

## Not measured

- The kernel-internal order of fence signal and flip event (not visible from
  user space).
- Whether the fence holds a commit back (no unsignalled fence was made: no
  `sw_sync`).
- Any other output, CRTC or the writeback connector; one output only.
- Picture on screen; no camera or KVM.
- Latency under load, other frame counts, other kernels.
- Anything about M1, M2 or M3: this is portability evidence only.
