# Implicit-sync board run on Raspberry Pi 4 (BCM2711, vc4), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One `drm-harness implicit` session (scenarios `implicit-hold` and
`implicit-override`, built from [`implicit-sync.md`](implicit-sync.md)) on the
Raspberry Pi 4 (BCM2711, vc4), plan #425 item `board-rpi4`. All results below
are observed 2026-12-12 (board `date -u` 19:54Z) unless tagged otherwise.
This is portability evidence only: it never counts toward M1, M2 or M3.

**Short result.** Both scenarios are BLOCKED `no fence source`. The running
kernel has no `sw_sync` (`# CONFIG_SW_SYNC is not set`, no
`/sys/kernel/debug/sync/` directory, debugfs mounted), so the harness has no
way to put an unsignalled write fence on a dma-buf, and neither the implicit
hold nor the override could be tried. That is a real result about this kernel
image, not a failure of vc4 or of the harness. The same session also re-ran
`out-fence-timing` with the kernel's own fence timestamp
(`kernel_fence_minus_flip_ns`, from `SYNC_IOC_FILE_INFO`): 120 frames, the
kernel timestamp present on all 120, median 469 ns (observed 2026-12-12).
The screen was not observed.

Evidence directory: `implicit-sync-rpi4-2026-12-12/`.

| File | What |
| --- | --- |
| `harness.log` | the `implicit` run, with `exit=3` on its last line (work-directory name replaced by `<dir>`) |
| `trace.log`, `trace-check.txt` | the `--trace` file (header only, 1 line) and `trace-check` on the board |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card1` output and `exit=0` |
| `source-facts.txt` | read-only board and fence-source facts (model, kernel, debugfs, sw_sync, config, cards, connectors, display units) |
| `out-fence-timing.txt` | `drm-harness out-fence-timing --device /dev/dri/card1 --frames 120` log, with `exit=0` |
| `out-fence-timing-summary.txt` | `python3 -I scripts/out-fence-timing-summary.py out-fence-timing.txt` output (run on the host, exit 0) |
| `run-output.txt` | the ssh output of the session: display-guard `detect`, `stop`, `restore` lines and exit codes, unit states after |
| `dmesg.txt` | kernel messages before and after the run (no new line from the run) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` on the board before the copy and after removing the work directory |

The in-fence group was not re-run: the same board's page is
[`in-fence-rpi4-2026-12-12.md`](in-fence-rpi4-2026-12-12.md). The earlier
out-fence run (without the kernel timestamp) is
[`out-fence-rpi4-2026-12-12.md`](out-fence-rpi4-2026-12-12.md), and the
release-producer run is
[`release-producer-rpi4-2026-12-12.md`](release-producer-rpi4-2026-12-12.md);
all are left as they were.

## Build and board

- Commit: `d57ef408cb99d2feb866513f8222bc5def8893d7` (tip of `main`), built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes, sha256
  `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`, checked
  again on the board after the copy). `fence_chain` was not re-run.
- Board: Raspberry Pi 4 Model B Rev 1.4, Raspberry Pi OS, kernel
  `6.12.62+rpt-rpi-v8`. Card `/dev/dri/card1`, driver `vc4` (`vc4-drm`;
  `card0` is `v3d`). Output: connector `HDMI-A-1` (`HDMI-A-2` disconnected,
  `Writeback-1` present), 1080x1080 as the out-fence run printed it
  (`output=100 width=1080 height=1080`).
- `fence-caps` (exit 0): 60 planes all `IN_FENCE_FD yes`, 6 CRTCs all
  `OUT_FENCE_PTR yes`.
- User: the ordinary lease user, no sudo for the harness; `sudo -n` only for
  the read-only `ls` of the `sw_sync` path. Work directory: one `mktemp -d`
  under `/tmp`, removed afterwards.

## Fence source

Read-only facts (`source-facts.txt`): debugfs mounted at `/sys/kernel/debug`
(mode `drwxr-x--- root sudo`); `/sys/kernel/debug/sync/sw_sync` does not
exist, also with `sudo -n`; `/boot/config-6.12.62+rpt-rpi-v8`:
`CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`, `CONFIG_DEBUG_FS=y`;
`/proc/config.gz` absent. Nothing was mounted, no module loaded, no
configuration changed. The harness line:

```
FENCE-SOURCE none reason=node-missing
```

Had `sw_sync` existed, any PASS would be from a software timeline, **not a
producer**; here there is no PASS.

## Command

```
./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace-implicit.log implicit
```

Run after `display-guard.sh stop`, which found no display unit to stop. Exit 3
(none failed, both BLOCKED). One run only.

## Verdicts

```
VERDICT implicit-hold BLOCKED no fence source
VERDICT implicit-override BLOCKED no fence source
SUMMARY passed=0 failed=0 blocked=2
```

The harness printed `trace lines=1 failed=0`; the trace holds only its header
(`trace-check`: every count 0, exit 0). No commit record exists, since nothing
was committed.

What each scenario would have told, and what is open instead: whether vc4
(BCM2711) takes the `dma_resv` write fence of a dma-buf into its commit when no
`IN_FENCE_FD` is given (hold), and whether a given `IN_FENCE_FD` overrides it
(override), is not observed on this kernel. Nothing here is a statement about
vc4's `prepare_fb`.

## out-fence-timing with the kernel timestamp (observed 2026-12-12)

`out-fence-timing --device /dev/dri/card1 --frames 120`, exit 0. The page
`out-fence-rpi4-2026-12-12.md` already exists and was not touched, so this
re-run is kept here; its log is `out-fence-timing.txt`.

```
VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)
```

The harness summary line, verbatim:

```
out_fence_timing_summary frames=120 flips=120 fences=120 fence_at_commit=1 same_wakeup=119 fence_after_flip=1 fence_before_flip=0 release_fences=119 release_missing=0 fence_minus_flip_ns_min=0 fence_minus_flip_ns_median=0 fence_minus_flip_ns_max=9444 kernel_fence_minus_flip_ns_min=3 kernel_fence_minus_flip_ns_median=469 kernel_fence_minus_flip_ns_max=987
```

`out-fence-timing-summary.py` output (frame 0, the modeset commit, excluded
from the first block; full output in `out-fence-timing-summary.txt`):

```
frames 119 (excluding frame 0, the modeset)
same_wakeup yes=119
fence_minus_flip_ns n=119 min=0 median=0 p99=0 max=0
release_missing 0
kernel_fence_minus_flip_ns n=119 min=3 median=468 p99=976 max=987
kernel_fence_minus_flip_ns frames_with_value 119
```

| Figure (observed 2026-12-12) | Value |
| --- | --- |
| `kernel_fence_minus_flip_ns`, all 120 frames, min / median / max | 3 / 469 / 987 ns (harness summary) |
| `kernel_fence_minus_flip_ns`, frames 1 to 119, min / median / p99 / max | 3 / 468 / 976 / 987 ns (summary script) |
| `kernel_fence_minus_flip_ns`, frame 0 | 754 ns |
| `kernel_fence_minus_flip_ns` present | on every record (120 of 120) |
| `fence_minus_flip_ns` (user-space read), frames 1 to 119 | 0 on all (`same_wakeup=yes`) |
| `fence_minus_flip_ns`, frame 0 | 9444 ns (`fence_at_commit=yes`, `same_wakeup=no`) |

Reading, limited to what the log shows: in user space the out-fence and the
flip event were seen at the same poll return on 119 of 120 frames, so the user
space difference is 0 and hides the order. The kernel's own signal time of the
out-fence is 3 to 987 ns after the kernel flip-event timestamp
(`t_flip_kernel_ns`) on every frame, never before it. Frame 0 (the modeset)
had the fence at commit time and a user-space difference of 9444 ns. This is
one run on one board and kernel, a sub-microsecond figure not compared with
any target; the earlier run without the kernel timestamp is on the existing
out-fence page and was not re-read here.

## Screen and console

Screen not observed. The serial console was leased but not used, and no KVM
or camera is attached, so there is no picture verdict for either scenario
(neither could run). Kernel messages were taken over ssh (`dmesg.txt`): the
last kernel lines are the wifi driver's `-110` messages from before the run, and
no kernel line from the run appeared in the tail. ssh held throughout.

## Leaving the board as found

- display-guard: `detect` printed nothing (exit 0); `stop` printed
  `DISPLAY-GUARD none` (exit 0, state file empty); `restore` printed
  `DISPLAY-GUARD none` (exit 0). Afterwards (observed 2026-12-12):
  `getty@tty1` `active`; display-manager, lightdm, gdm, sddm, greetd and
  weston `inactive` (as before); `HDMI-A-1` `connected`; no `drm-harness`
  process left.
- `/tmp`: the entries before and after are identical; only the mtime of `/tmp`
  itself differs.
- Nothing mounted, no module loaded, the board was not rebooted.

## What this does not show

Not measured: both implicit scenarios on vc4/BCM2711 (no fence source); the
read-fence case; a real producer fence; the picture on the screen; the order
of out-fence and flip-event signalling beyond the single nanosecond-scale
timestamps above; any other kernel or board. A kernel with
`CONFIG_SW_SYNC=y` would be the minimum to run `implicit-hold` and
`implicit-override` here.
