# Implicit-sync board run on STM32MP257F-DK (LTDC, `stm32-display`), observed 2026-12-12

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

One `drm-harness implicit` session (scenarios `implicit-hold` and
`implicit-override`, built from [`implicit-sync.md`](implicit-sync.md)) on the
STM32MP257F-DK (STM32MP257, ST `stm` LTDC), plan #425 item
`board-stm32mp257f-dk`, X-10 item (2). All results below are observed
2026-12-12 (board `date -u` read `Wed Dec 9 13:54 UTC 2026`, an unsynchronised
clock three days behind the host) unless tagged otherwise. This is
portability evidence only: it never counts toward M1, M2 or M3.

**Short result.** Both scenarios are BLOCKED `no fence source`. The running
kernel has no `sw_sync` (`# CONFIG_SW_SYNC is not set`, no
`/sys/kernel/debug/sync/` directory), so the harness cannot put an unsignalled
write fence on a dma-buf, and neither the implicit hold nor the override could
be tried. That is a result about this kernel image, not a failure of LTDC or the
harness. The same session re-ran `out-fence-timing` with the kernel's own fence
timestamp (`kernel_fence_minus_flip_ns`): 120 frames, the kernel timestamp on
all 120, median 472 ns over frames 1 to 119 (observed 2026-12-12). The screen
was not observed.

Evidence directory: `implicit-sync-stm32mp257f-dk-2026-12-12/`.

| File | What |
| --- | --- |
| `harness.log` | the `implicit` run, with `exit=3` on its last line (work-directory name replaced by `<dir>`) |
| `trace.log`, `trace-check.txt` | the `--trace` file (header only, 1 line) and `trace-check` on the board |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` output and `exit=0` |
| `source-facts.txt` | read-only board and fence-source facts |
| `out-fence-timing.txt` | `drm-harness out-fence-timing --device /dev/dri/card0 --frames 120` log, with `exit=0` |
| `out-fence-timing-summary.txt` | `python3 -I scripts/out-fence-timing-summary.py out-fence-timing.txt` output (run on the host, exit 0) |
| `run-output.txt` | the ssh output of the session: display-guard lines, exit codes, unit states |
| `dmesg.txt` | kernel messages around the run |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls -la /tmp` on the board before the copy and after removing the work directory |

The in-fence group of the same session is on
[`in-fence-stm32mp257f-dk-2026-12-12.md`](in-fence-stm32mp257f-dk-2026-12-12.md);
the earlier out-fence run on this board (without the kernel timestamp) is
[`out-fence-stm32mp257f-dk-2026-12-12.md`](out-fence-stm32mp257f-dk-2026-12-12.md),
left as it was.

## Build and board

- Commit: `d57ef408cb99d2feb866513f8222bc5def8893d7` (tip of `main`), built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes, sha256
  `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`, checked
  again on the board after the copy). `fence_chain` was not re-run.
- Board: STMicroelectronics STM32MP257F-DK Discovery Board, kernel `6.6.129`
  (ST OpenSTLinux). Card `/dev/dri/card0`, driver `stm`, `master=yes`.
  Output: connector `HDMI-A-1`, CRTC 41, 1920x1080, `refresh_mhz=60000`,
  `clock_khz=148500`.
- `fence-caps` (exit 0): planes 34, 42 and 49 `IN_FENCE_FD yes`, CRTC 41
  `OUT_FENCE_PTR yes`.
- User: root. Work directory: one `mktemp -d` under `/tmp`, removed afterwards.

## Fence source

Read-only facts (`source-facts.txt`): debugfs mounted at `/sys/kernel/debug`;
`/sys/kernel/debug/sync/sw_sync` does not exist; `/proc/config.gz`:
`CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`, `CONFIG_DEBUG_FS=y`.
Nothing was mounted, no module loaded, no configuration changed. The harness
line:

```
FENCE-SOURCE none reason=node-missing
```

Had `sw_sync` existed, any PASS would be from a software timeline, **not a
producer**; here there is no PASS.

## Command

```
./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace-implicit.log implicit
```

Run after `display-guard.sh stop`. Exit 3 (none failed, both BLOCKED). One run
only.

## Verdicts

```
VERDICT implicit-hold BLOCKED no fence source
VERDICT implicit-override BLOCKED no fence source
SUMMARY passed=0 failed=0 blocked=2
```

The harness printed `trace lines=1 failed=0`; the trace holds only its header
(`trace-check`: every count 0, exit 0). No `implicit_fence`, `commit` or
`implicit_hold` record exists, since nothing was committed.

Open, not observed: whether the LTDC commit (STM32MP257) takes the `dma_resv`
write fence of a dma-buf into its commit when no `IN_FENCE_FD` is given (hold),
and whether a given `IN_FENCE_FD` overrides it (override).

## out-fence-timing with the kernel timestamp (observed 2026-12-12)

`out-fence-timing --device /dev/dri/card0 --frames 120`, exit 0. The page
`out-fence-stm32mp257f-dk-2026-12-12.md` already exists and was not touched, so
this re-run is kept here; its log is `out-fence-timing.txt`.

```
VERDICT out-fence-timing PASS 120 frames: flip, out-fence and release fences seen (times reported, not judged)
```

The harness summary line, verbatim:

```
out_fence_timing_summary frames=120 flips=120 fences=120 fence_at_commit=1 same_wakeup=119 fence_after_flip=1 fence_before_flip=0 release_fences=119 release_missing=0 fence_minus_flip_ns_min=0 fence_minus_flip_ns_median=0 fence_minus_flip_ns_max=16300 kernel_fence_minus_flip_ns_min=22 kernel_fence_minus_flip_ns_median=472 kernel_fence_minus_flip_ns_max=997
```

`out-fence-timing-summary.py` output (frame 0, the modeset commit, excluded from
the first block):

```
frames 119 (excluding frame 0, the modeset)
same_wakeup yes=119
fence_minus_flip_ns n=119 min=0 median=0 p99=0 max=0
release_missing 0
kernel_fence_minus_flip_ns n=119 min=22 median=472 p99=972 max=997
kernel_fence_minus_flip_ns frames_with_value 119
```

| Figure (observed 2026-12-12) | Value |
| --- | --- |
| `kernel_fence_minus_flip_ns`, all 120 frames, min / median / max | 22 / 472 / 997 ns (harness summary) |
| `kernel_fence_minus_flip_ns`, frames 1 to 119, min / median / p99 / max | 22 / 472 / 972 / 997 ns (summary script) |
| `kernel_fence_minus_flip_ns`, frame 0 | 382 ns |
| `kernel_fence_minus_flip_ns` present | on every record (120 of 120) |
| `fence_minus_flip_ns` (user-space read), frames 1 to 119 | 0 on all (`same_wakeup=yes`) |
| `fence_minus_flip_ns`, frame 0 | 16300 ns (`fence_at_commit=yes`, `same_wakeup=no`) |

Reading, limited to what the log shows: in user space the out-fence and the
flip event were seen at the same poll return on 119 of 120 frames, so the user
space difference is 0 and hides the order. The kernel's own signal time of the
out-fence is 22 to 997 ns after the kernel flip-event timestamp
(`t_flip_kernel_ns`) on every frame, never before it. The earlier run on this
board recorded a user-space maximum of 15925 ns on frame 0 (observed
2026-12-12, in `out-fence-stm32mp257f-dk-2026-12-12.md`); this run's frame 0
gave 16300 ns. Each is one run, so no spread between runs is claimed. This is a
sub-microsecond figure from a single board and kernel and is not compared with
any target.

## Screen and console

Screen not observed. The KVM and the serial console were leased but not used:
no screenshot was taken, so there is no picture verdict. Kernel messages were
taken over ssh (`dmesg.txt`): the tail holds only unrelated network notices
(addresses omitted), none from DRM. ssh held throughout; the reset line was not
used.

## Leaving the board as found

- display-guard (observed 2026-12-12): `detect` listed `display-manager`,
  `weston-graphical-session`, `seatd-weston` (exit 0); `stop` stopped all three
  (exit 0); `restore` exit 0 printed
  `DISPLAY-GUARD restored seatd-weston.service active`,
  `DISPLAY-GUARD restored weston-graphical-session.service active`,
  `DISPLAY-GUARD restored display-manager.service active`. All three read
  `inactive` after stop and `active` after restore.
- `/tmp`: entries before and after are identical; only the timestamp of
  `demo_launcher.lock` changed (Weston recreated it). Work directory removed,
  no `drm-harness` process left.
- Nothing mounted, no module loaded, the board was not rebooted.

## What this does not show

Not measured: both implicit scenarios on LTDC (no fence source); the read-fence
case; a real producer fence; the picture on the screen; the order of out-fence
and flip-event signalling beyond the single nanosecond-scale timestamps above;
any other kernel or board. A kernel with `CONFIG_SW_SYNC=y` would be the
minimum to run `implicit-hold` and `implicit-override` here.
