# Out-fence board run on Raspberry Pi 5 (BCM2712, vc4), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

First board run of the `OUT_FENCE_PTR` release-fence path (X-10 item (4) of
[`../open-issues.md`](../open-issues.md); request in
[`out-fence-request.md`](out-fence-request.md) §7), on the Raspberry Pi 5.
Every figure below is observed 2026-12-12 (board `date -u` 15:07Z, taken
before the run) unless tagged otherwise. This is portability evidence only
and claims none of M1 to M3.

Raw output directory: `out-fence-rpi5-2026-12-12/`.

VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)

VERDICT fence-chain PASS exit 0, all 4 frames latched, frame N out-fence used as the in-fence of frame N+1

Each run was made once; nothing was retried.

| File | What |
| --- | --- |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1`, with `exit=0` |
| `out-fence-timing.txt` | `drm-harness out-fence-timing --device /dev/dri/card1 --frames 120`, with `exit=0` |
| `fence-chain.txt` | the `fence_chain` example on the same card, with `exit=0` |
| `run-output.txt` | the ssh session output, with every DISPLAY-GUARD line |
| `dmesg.txt` | new kernel messages during the run (empty: none) |
| `board-facts.txt` | model, kernel, date, connector states |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` on the board before and after (the work directory is gone) |

## Build and board

- Commit `cc1502f3c233aa6630356334957b2ce7fcaed9ad` (tip of `main` for this
  item), built with `scripts/cross-aarch64.sh --locked -p
  composition-drm-harness --bin drm-harness` (1833184 bytes) and
  `scripts/cross-aarch64.sh --locked -p composition-drm --example fence_chain`
  (814016 bytes); both static `aarch64-unknown-linux-musl`.
- Board: Raspberry Pi 5 Model B Rev 1.1, kernel `6.18.50+rpt-rpi-2712`.
- Card: `/dev/dri/card1`, driver `vc4-drm` (`card0` is `v3d`). Connectors
  (sysfs): `HDMI-A-1` connected, `HDMI-A-2` disconnected, two writeback
  connectors `unknown`. Output used: id 94, 1920x1080.
- Work only in a fresh `mktemp -d` directory under `/tmp`, run as the
  ordinary lease user, removed afterwards. No kernel, DRM, udev or seat
  configuration was changed and no module was loaded.

## fence-caps (observed 2026-12-12)

56 planes, every one `IN_FENCE_FD yes`; 4 CRTCs, every one `OUT_FENCE_PTR
yes`; exit 0. This matches the recorded BCM2712 probe. Presence of a property
does not say the driver honours a fence.

## Display stack

`display-guard.sh detect` printed `DISPLAY-GUARD none`: no display unit was
active, so nothing was stopped (`getty@tty1` was active; display-manager,
lightdm, gdm, sddm, greetd and weston inactive). Restore printed
`DISPLAY-GUARD none` too. The state is as found.

## out-fence-timing (observed 2026-12-12)

120 frames, in a rotation of three full-output dumb buffers, one frame at a
time. Figures from the harness summary line and records:

| Figure (observed 2026-12-12) | Value |
| --- | --- |
| frames / flips presented | 120 / 120 |
| frames with `out_fence=yes` | 120 |
| `release_fence=yes` | 119 |
| `release_fence=no` | 0 |
| `release_fence=none` | 1 (frame 0, nothing replaced) |
| `same_wakeup=yes` | 119 |
| `same_wakeup=no` | 1 (frame 0) |
| `fence_at_commit=yes` | 1 (frame 0, the blocking modeset commit) |
| `fence_minus_flip_ns` min / median / max | 0 / 0 / 4203 |

Frame 0 is the only frame where the out-fence was readable at a different
wakeup than the flip event (4203 ns after it; the fence was already signalled
when the commit returned). On the other 119 frames one poll return saw the
flip event, the out-fence and the release fence together, so
`fence_minus_flip_ns` is 0. Frame spacing was about 16.7 ms, one 60 Hz
refresh.

`same_wakeup=yes` is the resolution limit of the method: the order of the two
signals inside the kernel is not visible from user space.

## fence_chain (observed 2026-12-12)

`fence_chain /dev/dri/card1` (default 4 frames): IN_FENCE_FD listed on 16 of
16 planes, `OUT_FENCE_PTR` listed on the output and requested on commits;
frames 1 to 3 were each submitted with the out-fence of the previous frame as
in-fence, and all four latched; exit 0.

## Not measured

- Whether the screen showed the frames (no screenshot taken; verdicts come
  from the logs).
- The order of out-fence and flip-event signalling inside the kernel.
- Behaviour with a real client buffer, a second plane, a modeset other than
  frame 0, or another connector (`HDMI-A-2` is disconnected).
- Writeback connectors.
- Any other kernel version or board; one run of each command only.
- Any judgement of the times: they are reported, not compared with a target.

This page is portability evidence only. It makes no claim about M1, M2 or M3.
