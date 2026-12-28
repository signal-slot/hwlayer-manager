# In-fence board run on verdin-am62p with `pvr-sw` (AM62P, tidss, Torizon), observed 2026-12-23

Plan #481, item `am62p-pvr-fences`. One `drm-harness fences` session (F1 to F4 of
[`imx95-board-check-design.md`](imx95-board-check-design.md) §4, plus F3b bad descriptors) with
`--fence-source pvr-sw` on the Toradex Verdin AM62P on its running Torizon OS, following §6 of
[`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md). It repeats the session of
[`in-fence-verdin-am62p-2026-12-13.md`](in-fence-verdin-am62p-2026-12-13.md), which was BLOCKED
`no fence source`, and the preflight of
[`in-fence-verdin-am62p-2026-12-22.md`](in-fence-verdin-am62p-2026-12-22.md). The display is the A53
Linux `tidss` driver on `/dev/dri/card0`, not the R5F, not yakogl and not the M3-03 display path.
All results are observed 2026-12-23 (board `date -u`, session 04:37Z to 04:39Z) unless tagged
otherwise. This is portability evidence only: it claims nothing about M1, M2 or M3.

**What the fence is.** `pvr-sw` is a CPU-advanced software timeline inside `pvrsrvkm` (the PowerVR
driver), wrapped as a `sync_file`. It is not a GPU job fence: no GPU work takes part, and the
harness itself advances the timeline to signal the fence. So this is **not a producer** test.
F1, F2 and F4 below are **software-timeline results about how `tidss` handles an `IN_FENCE_FD`
from a foreign driver, not GPU completion** (read from source,
[`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md) §0).

**Short result (observed 2026-12-23).** The source opened (`FENCE-SOURCE pvr-sw reason=opened`).
F1 PASS (no latch for 5000 ms), F2 PASS (20 repetitions, signal to presented 13.9 to 16.6 ms,
median 16.4 ms, 0 order violations), F3a BLOCKED (`pvr-sw` has no error path, as expected), F3b
PASS, F4 PASS. No scenario FAILED, so no `tidss` or self-test fault is recorded. The board stayed on
its Torizon boot chain (same boot id before and after) and
`scripts/am62p-torizon-check.sh` printed `TORIZON UP` after the session.

Evidence directory: [`in-fence-verdin-am62p-2026-12-23/`](in-fence-verdin-am62p-2026-12-23/). It holds
no address, host name, serial number or credential; the work directory's name is replaced by `<dir>`.

| File | What |
| --- | --- |
| `build.txt` | commit, toolchain, size, sha256 on host and board |
| `source-facts.txt` | read-only board facts |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` output and exit code |
| `preflight.txt` | `fence-source-check --fence-source pvr-sw` with the demo container still running |
| `harness.log` | the `fences` run inside `display-guard.sh run --drm-master` |
| `trace.log`, `trace-check.txt` | the `--trace` file (290 lines) and `drm-harness trace-check` on the board |
| `check-fence-order.txt` | `scripts/check-fence-order.sh harness.log trace.log` on the host and its exit code |
| `run-output.txt` | the whole session script output with times and exit codes |
| `dmesg.txt` | the 12 kernel lines new during the session |
| `container-before.txt`, `container-stop.txt`, `container-after.txt` | `docker ps`, the processes holding `card0`, the `docker stop` / `docker start` results |
| `torizon-check-before.txt`, `torizon-check-after.txt` | `scripts/am62p-torizon-check.sh` over ssh before and after, `rc=` last |
| `state-snapshot-before.txt`, `state-snapshot-after.txt`, `state-snapshot-compare.txt` | `scripts/am62p-state-snapshot.sh` snapshots and their comparison (`SAME`) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the work directory was made and after it was removed (equal) |

## Build and board

- Commit `36f0dd26a649b6b7da2553722ee24da513aec9aa` (tip of `main` when the item started), built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (static
  `aarch64-unknown-linux-musl`, rustc 1.100.1, 2352792 bytes, sha256
  `59f845762891a87be987af5224564af03e94a013549b50e4924bfd754ea2fdd0`, equal on the board after the
  copy). Observed 2026-12-23. No host tests were run for this item (no code changed).
- Board: Torizon OS 7.6.1+build.38 (scarthgap), kernel `6.6.138-7.6.1` (Toradex vendor kernel),
  `aarch64`, systemd `running` (observed 2026-12-23). The board had been up 154 s at the first check
  (boot id `838ac841-…`), so it had been restarted shortly before the session; the session itself
  did not reboot it.
- `card0` is `tidss`, `card1` is `pvrsrvkm`, `renderD128` is `crw-rw-rw- root render`.
  `CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set` (so `sw_sync` still does not exist here, which is
  why `pvr-sw` is the only source). Observed 2026-12-23.
- Output: connector `LVDS-1`, CRTC 38, 1024x600, `refresh_mhz=58843`, `clock_khz=51200`. Frames used
  planes 31 (primary) and 41 (overlay). `fence-caps` exit 0: `IN_FENCE_FD` on planes 31 and 41,
  `OUT_FENCE_PTR` on CRTC 38, as on 2026-12-13.
- User: the ordinary lease user (groups `video` and `docker`) over ssh, no root for the harness.
  sudo was used only to read which processes held `card0` (`/proc/*/fd`, read-only). One `mktemp -d`
  work directory under `/tmp`, removed afterwards.

## Fence source

Harness lines, verbatim from `harness.log` (observed 2026-12-23):

```
FENCE-SOURCE pvr-sw reason=opened
PVR-SW-SOURCE first_point=1 release_ms=0.031
```

- Preflight first, with the demo container still holding the GPU and `card0`:
  `fence-source-check --fence-source pvr-sw` printed `FENCE-SOURCE pvr-sw reason=opened`,
  `PVR-SW-SOURCE first_point=1 release_ms=0.040`, exit 0 (observed 2026-12-23, `preflight.txt`).
- Self-test `release_ms` 0.040 (preflight) and 0.031 (in the run): the time from the harness's INC to
  the fence reading signalled, on a separate self-test timeline. It is a software-timeline time, not
  GPU completion (read from source). The self-test passed, so a FAIL below would be a `tidss`
  result; there is none.
- `pvr-sw` prints no `fence_source ... hold_limit_ms=` line (observed 2026-12-23: none in the log).

## Command

On the board, after `docker stop slint-fx-demo` (see "Leaving the board as found"):

```
sh ./display-guard.sh run --drm-master <dir>/g-fences.state -- \
  ./drm-harness --device /dev/dri/card0 --connector LVDS-1 --profile generic \
  --fence-source pvr-sw --hold-ms 5000 --trace <dir>/trace.log fences
```

`display-guard exit: 3` (observed 2026-12-23): the harness's status for none failed and one BLOCKED.
The guard printed `DISPLAY-GUARD none` (no display unit on its list was active), so it stopped
nothing; the container was stopped by hand, as on 2026-12-13.

## Verdicts (observed 2026-12-23)

Every VERDICT and SUMMARY line, verbatim from `harness.log` (observed 2026-12-23):

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal PASS presented after signal n=20 median_ms=16.4 max_ms=16.6 violations=0
VERDICT fence-error BLOCKED no fence source that can signal an error
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=4 failed=0 blocked=1
```

Each PASS on F1, F2 and F4 is a software-timeline result about `tidss`, **not GPU completion**; the
fence is **not a producer**. These are single runs (observed 2026-12-23).

- **F1 (fence-hold).** `fence_hold hold_ms=5000 b_latched_in_hold=false a_released_in_hold=false
  b_dropped=false b_presented_after_signal=true`: with a pending `pvr-sw` fence on frame B, `tidss`
  did not latch B for 5000 ms and A's buffers were not released, then B was presented after the
  signal. The commit itself was accepted (`commit_err 0` in the trace). The harness log shows no latch
  before the signal; which layer held the commit (driver or engine) is not separated by this run, and
  no picture was taken.
- **F2 (fence-signal).** 20 repetitions, `signal_to_presented_ms` 13.9 min, 16.4 median, 16.6 max,
  all `early=false`, `flip_from=vblank`, `order=ok`. One refresh period at `refresh_mhz=58843` is
  about 17.0 ms, so the values are within one refresh of the signal.
- **F3a (fence-error).** BLOCKED `no fence source that can signal an error`: `pvr-sw` has no error
  path (read from source), the expected outcome. Not measured: how `tidss` treats an errored fence.
- **F3b (fence-badfd)**, verbatim: `fence_badfd case=negative value=-2 ... result=EINVAL`, `case=closed
  value=33 ... result=EINVAL`, `case=not-sync-file value=33 path=engine refused=true result=EINVAL`,
  `fence_badfd_result a_stayed=true b_usable=yes`. Same as 2026-12-13; this one needs no fence source.
- **F4 (fence-timeout).** With `--hold-ms 5000` the latch timeouts were 2500 ms and 10000 ms:
  below it the engine reported the timeout and B latched after the signal, above it no timeout was
  reported and B latched after the signal; no second timeout. The `pvr-sw` fence stayed pending for
  the whole hold in both repetitions (`stayed_pending=true`).
- **Trace.** 290 lines; `drm-harness trace-check` on the board: `commit 48`, `commit_ok 48`,
  `commit_err 0`, `latched 48`, `released 94`, `dropped 0`, `latch_timeout 1`, `device_lost 0`,
  `tc-exit=0`. Harness: `trace lines=290 failed=0` (observed 2026-12-23). The one `latch_timeout`
  is F4's below-L repetition.
- **check-fence-order** (host): `FENCE-ORDER total=23 violations=0`, exit 0.

## Compared with am62p-tidss-source.md (observed 2026-12-23)

[`am62p-tidss-source.md`](am62p-tidss-source.md) left open whether a `tidss` commit waits for
`IN_FENCE_FD`. On this 6.6 vendor kernel with a `pvr-sw` fence, B did not latch for 5000 ms while the
fence was pending and was presented about one refresh after the signal (observed 2026-12-23). That is
one software-timeline fence from one foreign driver; it says nothing about a GPU job fence.

## §7 cause for each FAIL

No scenario FAILED, so no §7 cause applies.

## Screen and console

Screen not observed. The camera of `tailvision-am62p` was leased but not used, since the verdicts
come from the log and trace and the runbook makes pictures optional. "Frame A stayed" means the engine
saw no latch, not that the panel was looked at. Serial console not used. Kernel messages over ssh
(`dmesg.txt`, 12 new lines): the container network going down at `docker stop`, WLAN scan lines, the
usual `memfd_create() called without MFD_EXEC or MFD_NOEXEC_SEAL set` note for `drm-harness`, and one
`PVR_K:(Error): 1221: PVRSRVWaitForValueKM: Failed with error 351 ... Retrying` line at 198.77 s. Pid
1221 is the demo container's `shader-effects` (the `card0` holder before the stop), and the line is
timed at `docker stop`, 14 s before the harness started, so it came from the container's GL client
shutting down, not from `pvr-sw` (inferred from the pid and the timing). No `tidss`, DSS or
remoteproc line, and no WARNING or BUG.

## Torizon boot chain and leaving the board as found

The board never left its Torizon boot chain. The session made no U-Boot, ostree, kernel,
device-tree, firmware or remoteproc change, no driver unbind, no package install and no reboot
(observed 2026-12-23):

- `scripts/am62p-torizon-check.sh` over ssh before (04:37:10Z) and after (04:38:58Z) both end with
  `TORIZON UP`, `rc=0`: Torizon OS 7.6.1+build.38, kernel `6.6.138-7.6.1`, the same booted ostree
  deployment, `SYSTEMD running`, R5F remoteproc `offline`.
- Boot id equal before and after (`838ac841-…`); `PROC_UPTIME` 154.34 s before, 262.17 s after.
- `am62p-state-snapshot.sh compare` printed `SAME` (`state-snapshot-compare.txt`).
- Display container: `slint-fx-demo` was `Up 2 minutes` and `shader-effects` (pid 1221) held `card0`.
  `docker stop` exit 0 left `card0` held by nobody. `docker start` ran from the script's EXIT trap,
  exit 0; about 23 s later `docker ps` showed `slint-fx-demo Up 23 seconds`, `.State.Running`
  `true`, and a new `shader-effects` process (pid 4929) held `card0`. `tailscale` was not touched.
  The container configuration was not changed.
- Work directory removed; no `drm-harness` process; `ls /tmp` equal to `board-tmp-before.txt`.

Final verdict line of `scripts/am62p-torizon-check.sh` over ssh, run after the session
(observed 2026-12-23, board `date -u` 2026-12-23T04:38:58Z):

```
TORIZON UP
```

## What this does not show

- Portability evidence only. It claims nothing about M1, M2 or M3. It is Linux `tidss` on the A53
  cores, not the R5F, yakogl or the M3-03 scenes.
- Not measured: GPU job fences from `pvrsrvkm` (no GPU work was submitted), `tidss` handling of an
  errored fence (F3a), the picture on the panel, held fences across a kill of the harness, any
  output other than `LVDS-1`, any other kernel than `6.6.138-7.6.1`, repeat runs (one session only).
