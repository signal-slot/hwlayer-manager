# Implicit-sync board run on verdin-am62p (AM62P, tidss, Torizon), observed 2026-12-13

One `drm-harness implicit` session (scenarios `implicit-hold` and
`implicit-override`, built from [`implicit-sync.md`](implicit-sync.md)) on
the Toradex Verdin AM62P under Torizon OS, plan #428 item
`board-verdin-am62p-fences`. This is the A53 Linux `tidss` display driver on
`/dev/dri/card0`. It is not the R5F firmware, not yakogl and not the M3-03
display path. All results below are observed 2026-12-13 (board `date -u`,
03:02Z) unless tagged otherwise. This is portability evidence only: it claims
nothing about M1, M2 or M3.

**Short result (observed 2026-12-13).** Both scenarios are BLOCKED `no fence
source`. The Torizon kernel is built without `sw_sync` (`# CONFIG_SW_SYNC is
not set`), so the harness has no way to put an unsignalled write fence on a
dma-buf, and neither the implicit hold nor the override could be tried. This
is a real result about this kernel image, not a failure of `tidss` or of the
harness. No commit was made. The board stayed on its Torizon boot chain, and
`am62p-torizon-check.sh` printed `TORIZON UP` after the session.

Evidence directory: `3ec4792b:docs/fences/implicit-sync-verdin-am62p-2026-12-13/` (the run's files were removed from the repository on 2026-12-21; only [`fence-caps.txt`](implicit-sync-verdin-am62p-2026-12-13/fence-caps.txt) is still here).
It holds no address, host name, serial number or credential; the work
directory's name is replaced by `<dir>`.

| File | What |
| --- | --- |
| `build.txt` | commit, toolchain, sizes, sha256 |
| `source-facts.txt` | read-only board and fence-source facts |
| `fence-caps.txt` | `drm-harness fence-caps --device /dev/dri/card0` output and exit code |
| `harness.log` | the `implicit` run inside `display-guard.sh run --drm-master`, guard lines and `exit=3` last |
| `trace.log`, `trace-check.txt` | the `--trace` file (header only) and `drm-harness trace-check` on the board |
| `run-output.txt` | the whole session: commands, times, guard lines and exit codes of every step |
| `dmesg.txt` | the kernel lines that were new during the session (7) |
| `container-before.txt`, `container-stop.txt`, `container-after.txt` | `docker ps`, the processes holding `card0`, `display-guard.sh detect`, and the `docker stop` / `docker start` results |
| `torizon-check-before.txt`, `torizon-check-after.txt` | `scripts/am62p-torizon-check.sh` over ssh before and after, `rc=` last |
| `state-snapshot-before.txt`, `state-snapshot-after.txt`, `state-snapshot-compare.txt` | `scripts/am62p-state-snapshot.sh` snapshots and their comparison (`SAME`) |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the work directory was made and after it was removed |

The in-fence group of the same session is on
[`in-fence-verdin-am62p-2026-12-13.md`](in-fence-verdin-am62p-2026-12-13.md),
the out-fence group on
[`out-fence-verdin-am62p-2026-12-13.md`](out-fence-verdin-am62p-2026-12-13.md).

## Build and board

- Commit `88355a06582ca8ea50030b9564629a9f545ddf31` (tip of `main`), built
  with `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness
  --bin drm-harness` (static `aarch64-unknown-linux-musl`, 1880776 bytes,
  sha256 `6375043a6294c5eeba8801dd7be6afc6a810e81b0416289ac626ebb62497ad93`,
  checked again on the board after the copy).
- Board: Toradex Verdin AM62P WB on Dahlia Board, Torizon OS 7.6.1+build.38
  (scarthgap), variant Docker; kernel `6.6.138-7.6.1` (Toradex vendor kernel),
  observed 2026-12-13.
- Card `/dev/dri/card0`, driver `tidss`; `card1` is `pvrsrvkm`. Connector
  `LVDS-1` connected (the only one). `fence-caps` (exit 0): planes 31 and 41
  `IN_FENCE_FD yes`, CRTC 38 `OUT_FENCE_PTR yes` (observed 2026-12-13).
- User: the ordinary lease user, over ssh; sudo only to read which processes
  held `card0` (`/proc/*/fd`, read-only). Work directory: one `mktemp -d`
  under `/tmp`, removed afterwards.

## Fence source

Read-only facts (`source-facts.txt`, observed 2026-12-13): `/proc/config.gz`
says `CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`, `CONFIG_DEBUG_FS=y`.
debugfs is mounted at `/sys/kernel/debug`, top directory `drwx------ root`
(not entered by the lease user, not looked at with sudo). Nothing was mounted,
no module loaded, no configuration changed. The harness line, verbatim:

```
FENCE-SOURCE none reason=permission-denied
```

The harness reports `permission-denied` because, as the lease user, it could
not enter the root-only debugfs directory. The kernel config is the deciding
fact: without `CONFIG_SW_SYNC` there is no `sw_sync` node to open (inferred
from the config; running as root was not tried). Had `sw_sync` existed, any
PASS would be from a software timeline, **not a producer**; here there is no
PASS.

## Command

On the board, in the work directory, after `docker stop slint-fx-demo`:

```
sh ./display-guard.sh run --drm-master <dir>/g-implicit.state -- \
  ./drm-harness --device /dev/dri/card0 --connector LVDS-1 --profile generic \
  --trace <dir>/trace-implicit.log --hold-ms 5000 implicit
```

Exit 3 (none failed, both BLOCKED), observed 2026-12-13. One run only.
(`trace-implicit.log` on the board is `trace.log` in the raw directory.)

## Verdicts

Verbatim from `harness.log` (observed 2026-12-13):

```
VERDICT implicit-hold BLOCKED no fence source
VERDICT implicit-override BLOCKED no fence source
SUMMARY passed=0 failed=0 blocked=2
```

The trace holds only its header (`trace lines=1 failed=0`; `trace-check`:
every count 0, `tc-exit=0`); no commit was made. What each scenario would have
told, whether tidss's commit on this kernel takes the dma-buf write fence when
no `IN_FENCE_FD` is given (hold) and whether a given `IN_FENCE_FD` overrides
it (override), is not observed. [`implicit-sync.md`](implicit-sync.md) and
[`am62p-tidss-source.md`](am62p-tidss-source.md) read source only; this run
adds no observation to them.

## Screen and console

Screen not observed (no camera or KVM on this board; neither scenario could
run). Serial console not used. `dmesg.txt` holds the 7 kernel lines that were
new during the whole session: six from the container network at `docker
stop`, one `memfd_create()` note for `drm-harness`; none from `tidss`, the DSS
or remoteproc, and none is a WARNING, BUG or error (observed 2026-12-13).

## Torizon boot chain and leaving the board as found

Observed 2026-12-13, for the whole session (details on the in-fence page):

- No U-Boot environment, ostree, kernel, device-tree, firmware or remoteproc
  change, no driver unbind, no package, no reboot.
- `scripts/am62p-torizon-check.sh` over ssh before and after: both
  `TORIZON UP`, `rc=0`, same boot id `3b95f296-0ad8-4a7f-ab92-6d3c09c68bf4`
  (`PROC_UPTIME` 371 s before, 437 s after).
- `scripts/am62p-state-snapshot.sh compare`: `SAME`.
- `slint-fx-demo` stopped with `docker stop` before the runs and started again
  with `docker start` from the session script's EXIT trap (exit 0;
  `.State.Running` `true`, `shader-effects` holds `card0` again,
  `container-after.txt`). Every `display-guard.sh` line was `DISPLAY-GUARD
  none`.
- Work directory removed; no `drm-harness` process left; `ls /tmp` the same
  as before the session.

Final verdict line of `am62p-torizon-check.sh`, verbatim (observed 2026-12-13):

```
TORIZON UP
```

## What this does not show

Both implicit scenarios on tidss (no fence source); the read-fence case; a
real producer fence on the dma-buf (the GPU `pvrsrvkm` was not used); the
picture. A kernel with `CONFIG_SW_SYNC=y` would be the minimum to run them
here. It is Linux tidss on the A53 cores, not the R5F, yakogl or the M3-03
scenes, and it claims nothing about M1, M2 or M3.
