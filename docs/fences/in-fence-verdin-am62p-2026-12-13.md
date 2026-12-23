# In-fence board run on verdin-am62p (AM62P, tidss, Torizon), observed 2026-12-13

One `drm-harness fences` session (scenarios F1 to F4 of
[`imx95-board-check-design.md`](imx95-board-check-design.md) §4, plus F3b bad
descriptors) on the Toradex Verdin AM62P under Torizon OS, plan #428 item
`board-verdin-am62p-fences`. This is the A53 Linux `tidss` display driver on
`/dev/dri/card0`. It is not the R5F firmware, not yakogl and not the M3-03
display path. All results below are observed 2026-12-13 (board `date -u`,
03:02Z) unless tagged otherwise. This is portability evidence only: it claims
nothing about M1, M2 or M3.

**Short result (observed 2026-12-13).** No fence was taken. The Torizon
kernel is built without `sw_sync` (`/proc/config.gz`: `# CONFIG_SW_SYNC is
not set`), so F1, F2, F3a and F4 are BLOCKED `no fence source`, the valid
outcome of the source rule. F3b (bad descriptors, which needs no fence source)
PASSED: a negative, a closed and a non-`sync_file` descriptor were each
refused with `EINVAL` before any commit, and frame A stayed. `fence-caps`
lists `IN_FENCE_FD` on both tidss planes and `OUT_FENCE_PTR` on the CRTC. The
board stayed on its Torizon boot chain (same boot id before and after), and
`am62p-torizon-check.sh` printed `TORIZON UP` after the session.

Evidence directory: `3ec4792b:docs/fences/in-fence-verdin-am62p-2026-12-13/` (the run's files were removed from the repository on 2026-12-21; only [`fence-caps.txt`](in-fence-verdin-am62p-2026-12-13/fence-caps.txt) is still here).
It holds no address, host name, serial number or credential; the work
directory's name is replaced by `<dir>`.

| File | What |
| --- | --- |
| `build.txt` | commit, toolchain, sizes, sha256 |
| `source-facts.txt` | read-only board and fence-source facts |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` output and exit code |
| `harness.log` | the `fences` run inside `display-guard.sh run --drm-master`, guard lines and `exit=3` last |
| `trace.log`, `trace-check.txt` | the `--trace` file (13 lines) and `drm-harness trace-check` on the board |
| `check-fence-order.txt` | `scripts/check-fence-order.sh harness.log trace.log` on the host and its exit code |
| `run-output.txt` | the whole session: commands, times, guard lines and exit codes of every step |
| `dmesg.txt` | the kernel lines that were new during the session (7) |
| `container-before.txt`, `container-stop.txt`, `container-after.txt` | `docker ps`, the processes holding `card0`, `display-guard.sh detect`, and the `docker stop` / `docker start` results |
| `torizon-check-before.txt`, `torizon-check-after.txt` | `scripts/am62p-torizon-check.sh` over ssh before and after, `rc=` last |
| `state-snapshot-before.txt`, `state-snapshot-after.txt`, `state-snapshot-compare.txt` | `scripts/am62p-state-snapshot.sh` snapshots and their comparison (`SAME`) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the work directory was made and after it was removed |

The same session produced
[`implicit-sync-verdin-am62p-2026-12-13.md`](implicit-sync-verdin-am62p-2026-12-13.md)
and [`out-fence-verdin-am62p-2026-12-13.md`](out-fence-verdin-am62p-2026-12-13.md);
the session files (`run-output.txt`, `container-*`, `torizon-check-*`,
`state-snapshot-*`, `board-tmp-*`, `dmesg.txt`, `source-facts.txt`,
`fence-caps.txt`, `build.txt`) are the same in all three raw directories.

## Build and board

- Commit `88355a06582ca8ea50030b9564629a9f545ddf31` (tip of `main`), built
  with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness
  --bin drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes,
  sha256 `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`,
  checked again on the board after the copy) and `... -p composition-drm
  --example fence_chain` (814152 bytes, sha256
  `c0b7ccdc903540ba0e776130d844eba167872dc18c4a01ed504489b805c2102b`, checked
  again).
- Board: Toradex Verdin AM62P WB on Dahlia Board (`/proc/device-tree/model`),
  Torizon OS 7.6.1+build.38 (scarthgap), variant Docker, systemd `running`;
  kernel `6.6.138-7.6.1` (Toradex vendor kernel, not mainline), observed
  2026-12-13.
- Card `/dev/dri/card0`, driver `tidss` (harness `session ... driver=tidss
  master=yes`); `card1` is `pvrsrvkm` (the GPU). Output: connector `LVDS-1`
  (the only connector, `connected`), CRTC 38, 1024x600,
  `refresh_mhz=58843`, `clock_khz=51200`. Frame A used planes 31 (primary,
  1024x600) and 41 (overlay, 512x300 at 256,150).
- `fence-caps` (exit 0, observed 2026-12-13), verbatim:

  ```
  plane 31: IN_FENCE_FD yes
  plane 41: IN_FENCE_FD yes
  crtc 38: OUT_FENCE_PTR yes
  ```

  The same set as the release-producer run of earlier the same day
  ([`release-producer-verdin-am62p-2026-12-13.md`](release-producer-verdin-am62p-2026-12-13.md)).
- User: the ordinary lease user (groups `video` and `docker`), over ssh. sudo
  was used only to read which processes held `card0` open (`/proc/*/fd`,
  read-only). Work directory: one `mktemp -d` under `/tmp`, removed afterwards.

## Fence source

Read-only facts (`source-facts.txt`, observed 2026-12-13): `/proc/config.gz`
is readable and says `CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`,
`CONFIG_DEBUG_FS=y`, `CONFIG_DEBUG_FS_ALLOW_ALL=y`, `# CONFIG_UDMABUF is not
set`. debugfs is mounted at `/sys/kernel/debug`, but its top directory is
`drwx------ root`, so the lease user cannot look inside; it was not looked at
with sudo. With `CONFIG_SW_SYNC` not set, `/sys/kernel/debug/sync/sw_sync`
cannot exist on this kernel whoever looks (inferred from the config). Nothing
was mounted, no module loaded, no configuration changed. The harness lines,
verbatim:

```
FENCE-SOURCE none reason=permission-denied
FENCE-WRITEBACK absent (not used)
```

The harness's reason is `permission-denied` because it ran as the lease user
and could not enter the root-only debugfs directory. The deciding fact is the
kernel config: running the harness as root would have given no fence source
either (inferred, not tried). Had `sw_sync` existed, any PASS would be from a
software timeline, **not a producer**; here there is no PASS on F1 or F2.

## Command

On the board, in the work directory, after `docker stop slint-fx-demo` (see
"Leaving the board as found"):

```
sh ./display-guard.sh run --drm-master <dir>/g-fences.state -- \
  ./drm-harness --device /dev/dri/card0 --connector LVDS-1 --profile generic \
  --trace <dir>/trace.log fences
```

Exit 3 (none failed, four BLOCKED), observed 2026-12-13. Default `--hold-ms`
and `--repeats` were never used, since the fenced scenarios were BLOCKED.

## Verdicts

Every VERDICT and SUMMARY line, verbatim from `harness.log` (observed 2026-12-13):

```
VERDICT fence-hold BLOCKED no fence source
VERDICT fence-signal BLOCKED no fence source
VERDICT fence-error BLOCKED no fence source
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout BLOCKED no fence source
SUMMARY passed=1 failed=0 blocked=4
```

- **F1, F2, F3a, F4.** BLOCKED `no fence source`: no `fence_hold`,
  `fence_signal` or `fence_timeout` record, so no F2 latency and no F4 fields
  exist for this board.
- **F3b (fence-badfd)**, verbatim (observed 2026-12-13):

  ```
  fence_badfd case=negative value=-2 path=test-only refused=true result=EINVAL
  fence_badfd case=closed value=7 path=test-only refused=true result=EINVAL
  fence_badfd_engine error=Backend(Platform(22))
  fence_badfd case=not-sync-file value=7 path=engine refused=true result=EINVAL
  fence_badfd_result a_stayed=true b_usable=yes
  ```

  As on the Raspberry Pi 4 and the OK3572-C
  ([`in-fence-ok3572-c-2026-12-12.md`](in-fence-ok3572-c-2026-12-12.md)),
  a closed descriptor gives `EINVAL`, not `EBADF`. That matches DRM core's
  `IN_FENCE_FD` handling read from source (v6.18) in
  [`drm-core-atomic-uapi.md`](drm-core-atomic-uapi.md); the match with this
  6.6 vendor kernel is inferred. After the refusals frame B was committed
  unfenced and latched (`b_usable=yes`).
- **Trace:** 13 lines; `drm-harness trace-check` on the board: `hdr 1`,
  `check 3`, `validate 3`, `commit 2`, `commit_ok 2`, `commit_err 0`,
  `latched 2`, `released 2`, `dropped 0`, `latch_timeout 0`,
  `device_lost 0`, `caps_changed 0`, `tc-exit=0`. Harness: `trace lines=13
  failed=0` (observed 2026-12-13).
- **check-fence-order** (host, `check-fence-order.txt`): run as on the other
  in-fence pages, it printed `FENCE-ORDER malformed trace.log:0: no
  FENCE-SIGNAL line` and `FENCE-ORDER total=0 violations=0`, exit 1. No fence
  was signalled, so there is no order to check; the exit 1 is the script's
  answer to a log without signals, not a finding about tidss.

## Compared with am62p-tidss-source.md

[`am62p-tidss-source.md`](am62p-tidss-source.md) read mainline v6.12 and
left question 1 (does a tidss commit wait for `IN_FENCE_FD`?) open. This run
does not answer it: with no fence source no fenced commit was made (observed
2026-12-13). The property is listed and a bad descriptor is refused in DRM
core before the driver sees the commit; neither says anything about the wait.

## §7 cause for each FAIL

No scenario FAILED, so no §7 cause applies.

## Screen and console

Screen not observed: no camera or KVM is attached to this board, so the
verdicts come from the log and trace only. The harness's "frame A stayed"
means the engine saw no latch of a refused commit, not that the panel was
looked at. Serial console not used; kernel messages were taken over ssh
(`dmesg.txt`): 7 new lines during the session, six from the container network
going down at `docker stop` and one `memfd_create() called without MFD_EXEC or
MFD_NOEXEC_SEAL set` note for `drm-harness`. No line came from `tidss`, the
DSS or remoteproc, and none is a WARNING, BUG or error.

## Torizon boot chain and leaving the board as found

The board never left its Torizon boot chain. The session made no U-Boot
environment change, no ostree change, no kernel, device-tree, firmware or
remoteproc change and no driver unbind, installed no package and did not
reboot. Observed 2026-12-13:

- `scripts/am62p-torizon-check.sh` over ssh before (03:01:54Z) and after
  (03:03:00Z) both end with `TORIZON UP`, `rc=0`: Torizon OS 7.6.1+build.38,
  kernel `6.6.138-7.6.1`, the same booted ostree deployment, `SYSTEMD
  running`, R5F remoteproc `offline` with firmware `am62p-mcu-r5f0_0-fw`.
- Boot id the same before and after (`3b95f296-0ad8-4a7f-ab92-6d3c09c68bf4`;
  `PROC_UPTIME` 371 s before, 437 s after), so no reboot happened.
- `scripts/am62p-state-snapshot.sh compare` of the snapshots taken before the
  container stop and after its restart printed `SAME`
  (`state-snapshot-compare.txt`): `tidss` bound to `dss`, `docker.service`
  active, containers `slint-fx-demo` and `tailscale`, `LVDS-1` connected, the
  same `ostree=` boot word.
- Display container: before, `slint-fx-demo` was `Up 5 minutes` and its
  `shader-effects` process held `card0`. `docker stop` (exit 0) left `card0`
  held by nobody. `docker start` ran from the session script's EXIT trap (so it
  would also have run on failure), exit 0; 5 s later `docker ps` showed
  `slint-fx-demo Up 5 seconds`, `.State.Running` `true`, and a new
  `shader-effects` process held `card0` (`container-after.txt`). Its
  configuration was not changed.
- `display-guard.sh detect` printed no unit (exit 0); every guard line was
  `DISPLAY-GUARD none` (no systemd display unit on its list was active), so the
  guard stopped and restored nothing.
- After the work directory was removed: no `drm-harness` process, and `ls /tmp`
  was the same as before the session (`board-tmp-before.txt`,
  `board-tmp-after.txt`: the five `systemd-private-*` entries).

Final verdict line of `am62p-torizon-check.sh`, verbatim (observed 2026-12-13):

```
TORIZON UP
```

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
  It is Linux tidss on the A53 cores, not the R5F, yakogl or the M3-03 scenes.
- Not measured: F1, F2, F3a and F4 (no fence source; they need a kernel with
  `CONFIG_SW_SYNC=y`, or a producer fence), so whether tidss on this kernel
  holds a commit until its `IN_FENCE_FD` signals is not observed.
- Not measured: the picture on the screen, any output other than `LVDS-1`,
  any other kernel than the vendor `6.6.138-7.6.1`.
