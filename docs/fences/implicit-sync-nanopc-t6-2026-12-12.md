# Implicit-sync board run on NanoPC-T6 (RK3588, VOP2), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One `drm-harness implicit` session (scenarios `implicit-hold` and
`implicit-override`, built from [`implicit-sync.md`](implicit-sync.md)) on the
NanoPC-T6 with a connected output, plan #424 item `board-nanopc-t6`, plus the
`out-fence-timing` re-run with the kernel's own fence timestamp (see "Out-fence
re-run"). All results below are observed 2026-12-12 (board `date -u`, run
18:20Z) unless tagged otherwise. This is portability evidence only: it never
counts toward M1, M2 or M3.

**Short result.** Both implicit scenarios are BLOCKED `no fence source`: the
kernel has no `sw_sync` (`CONFIG_SW_SYNC` is not set), so no write fence could
be put on the exported dma-bufs. That is a real result, not a failure: this
board's VOP2 `prepare_fb` behaviour was not observed. The out-fence re-run PASSED
(300 frames, observed 2026-12-12) and measured the kernel's
fence signal time (observed 2026-12-12): `kernel_fence_minus_flip_ns` median 538 ns, min 9, max 991
over 299 frames (observed 2026-12-12).

Evidence directory: `implicit-sync-nanopc-t6-2026-12-12/`.

| File | What |
| --- | --- |
| `source-facts.txt` | read-only fence-source and board facts |
| `run-output.txt` | ssh output of the whole session: display-guard lines and exit codes, `fence-caps`, exit codes of the harness runs |
| `harness.log`, `trace.log`, `trace-check.txt` | the `implicit` run (scrubbed), its `--trace` file (header only) and `trace-check` on the board |
| `out-fence-timing.log` | the `out-fence-timing --frames 300` log (scrubbed) |
| `out-fence-timing-summary.txt` | `python3 -I scripts/out-fence-timing-summary.py` on that log, run on the host, exit 0 |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` on the board before and after |
| `after.txt` | state after the run |

## Build and board

- Commit: `4dde8034298a58322b34a752120b02d7ef7bd9cb` (tip of `main`), built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes, sha256
  `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`).
- Board: FriendlyElec NanoPC-T6, Armbian, kernel `6.18.55-current-rockchip64`.
  Card `/dev/dri/card0`, driver `rockchip-drm`, `master=yes`; `HDMI-A-1`
  connected, CRTC 81, 1920x1080, `refresh_mhz=60000`. `fence-caps` exit 0:
  all eight planes `IN_FENCE_FD yes`, CRTCs 81 and 82 `OUT_FENCE_PTR yes`.
- Same session and work directory as
  [`in-fence-nanopc-t6-2026-12-12.md`](in-fence-nanopc-t6-2026-12-12.md).

## Fence source

Read-only: debugfs mounted, `/sys/kernel/debug/sync/` absent (also with
`sudo -n`), `CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`
(`source-facts.txt`). Nothing mounted or loaded.

```
FENCE-SOURCE none reason=node-missing
```

## Command

```
sh ./display-guard.sh stop <dir>/guard.state
./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace-implicit.log --hold-ms 5000 implicit
sh ./display-guard.sh restore <dir>/guard.state
```

Harness exit status 3 (no FAIL, some BLOCKED).

## Verdicts

```
VERDICT implicit-hold BLOCKED no fence source
VERDICT implicit-override BLOCKED no fence source
SUMMARY passed=0 failed=0 blocked=2
```

No commit was made: the trace holds only its header (`trace lines=1
failed=0`; `trace-check`: every count 0, exit 0). The page for the OK3572-C,
[`implicit-sync-ok3572-c-2026-12-12.md`](implicit-sync-ok3572-c-2026-12-12.md),
had a `sw_sync` and observed the hold and the override there; this board
cannot repeat that without a fence source on the dma-buf. Expectation from
[`implicit-sync-prepare-fb-source.md`](implicit-sync-prepare-fb-source.md)
(read from source, not run here): mainline VOP2 takes the `dma_resv` write
fence in `prepare_fb`; not confirmed on this kernel.

## Out-fence re-run with the kernel timestamp

`out-fence-nanopc-t6-2026-12-12.md` already exists and is not touched, so the
re-run is kept here. Same session, `./drm-harness out-fence-timing --device
/dev/dri/card0 --frames 300`, exit 0, after the display-guard stop. The build
prints `t_fence_kernel_ns` and `kernel_fence_minus_flip_ns` (from
`SYNC_IOC_FILE_INFO`, commit bdb5ed9e). Summary line of the harness:

```
out_fence_timing_summary frames=300 flips=300 fences=300 fence_at_commit=1 same_wakeup=299 fence_after_flip=1 fence_before_flip=0 release_fences=299 release_missing=0 fence_minus_flip_ns_min=0 fence_minus_flip_ns_median=0 fence_minus_flip_ns_max=16916 kernel_fence_minus_flip_ns_min=9 kernel_fence_minus_flip_ns_median=539 kernel_fence_minus_flip_ns_max=991
```

`scripts/out-fence-timing-summary.py` output (`out-fence-timing-summary.txt`):

```
log implicit-sync-nanopc-t6-2026-12-12/out-fence-timing.log
frames 299 (excluding frame 0, the modeset)
same_wakeup yes=299
fence_minus_flip_ns n=299 min=0 median=0 p99=0 max=0
release_missing 0
kernel_fence_minus_flip_ns n=299 min=9 median=538 p99=985 max=991
kernel_fence_minus_flip_ns frames_with_value 299
VERDICT out-fence-timing PASS 300 frames: flip, out-fence and release fences seen (times reported, not judged)
```

(The `log` line of the tool names the file and is kept in the raw file.)

Figures, all observed 2026-12-12 on this board and kernel:

- `kernel_fence_minus_flip_ns` n=299: min 9, median 538, p99 985, max 991
  (frame 0, the modeset, is excluded by the tool; the harness line includes it
  and gives median 539, observed 2026-12-12). Frame 0 itself had
  `kernel_fence_minus_flip_ns=734` (observed 2026-12-12). So the kernel's
  fence signal followed the kernel's flip timestamp by under a microsecond on
  every frame (observed 2026-12-12). This is the kernel's own timestamp, a
  different measure from the userspace-read `fence_minus_flip_ns`, which was
  0 on all 299 frames (observed 2026-12-12; `same_wakeup yes=299`).
- Release fences present on all frames (`release_missing 0`, observed 2026-12-12).
- The harness verdict (observed 2026-12-12) is quoted in the block above as PASS;
  nothing is judged.

Not measured: other frame counts or a loaded system; the vendor-kernel value
of the earlier page's 6.18.55 run (it predates the kernel timestamp).

## Screen and console

The KVM was looked at once after the runs (observed 2026-12-12): a text
console with boot-time kernel lines, no picture of a test frame; nothing was
committed by the implicit scenarios anyway. During the out-fence run the
screen was not watched. The serial console was not used; `dmesg` line count
was 916 before and after, with no new line.

## Leaving the board as found

- `display-guard.sh detect` printed nothing (exit 0), `stop` printed
  `DISPLAY-GUARD none` (exit 0), `restore` printed `DISPLAY-GUARD none`
  (exit 0): no display unit was active. `getty@tty1` `active` and `HDMI-A-1`
  `connected` afterwards.
- `/tmp` before and after: identical except the mtime of `/tmp` itself.
- Nothing mounted, no module loaded, no reboot, no power control used.

## What this does not show

The implicit hold or override on this kernel, a read-fence case, any
producer, and any picture during a hold: not measured. The out-fence figures
are one 300-frame series (n=1).
