# `pvr-sw` preflight on verdin-am62p (AM62P, pvrsrvkm, Torizon), observed 2026-12-22

Plan #481, item `am62p-pvr-preflight`, following §4 and §6 of
[`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md). **This page is a preflight
only.** It opens the `pvrsrvkm` render node as the `pvr-sw` fence source and runs the source's
self-test on a separate timeline. It makes no display commit, does not open a DRM card, takes no
DRM master and uses no display-guard. F1–F4 are not run here: they belong to item
`am62p-pvr-fences`, which may extend this page or write its own dated page.
This is portability evidence only: it claims nothing about M1, M2 or M3.

`pvr-sw` is a CPU-advanced software timeline inside `pvrsrvkm`, **not a producer** and not a GPU
job fence: the harness signals the fence itself (`read from source`, design §0 of
[`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md)). A `release_ms`
below is the time from the harness's INC to the fence reading signalled. It is not a GPU
completion time.

All board results are observed 2026-12-22 (board `date -u` 22:39Z) over ssh as the lease user,
on the running Torizon, unless tagged otherwise.

**Short result (observed 2026-12-22).** The render node opened and the self-test passed in all
three runs: `FENCE-SOURCE pvr-sw reason=opened`, exit 0 each time, self-test `release_ms` 0.035,
0.031 and 0.030. No new kernel line appeared, and the demo container stayed `Up`. The board stayed
on its Torizon boot chain (same boot id before and after), and `scripts/am62p-torizon-check.sh`
printed `TORIZON UP` at the end.

Evidence directory: [`in-fence-verdin-am62p-2026-12-22/`](in-fence-verdin-am62p-2026-12-22/).
It holds no address, host name, serial number or credential. The board work directory's name is
replaced by `<dir>`.

| File | What |
| --- | --- |
| `build.txt` | commit, toolchain, size, sha256 on the host and on the board, host test runs |
| `source-facts.txt` | read-only board facts: kernel, `/dev/dri` modes, DRM drivers, `pvrsrvkm` module, config symbols, `docker ps`, kernel log length |
| `preflight.txt` | the three `fence-source-check` runs with `date -u` and exit codes, `docker ps` after them, and the new kernel log lines (none) |
| `torizon-check-before.txt`, `torizon-check-after.txt` | `scripts/am62p-torizon-check.sh` over ssh before and after, `rc=` last |
| `board-tmp-before.txt`, `board-tmp-after.txt` | `ls /tmp` before the work directory was made and after it was removed (equal) |

## Build

- Commit `074c7cac34d08bb4a6558b5132286bc94d388d7f` (tip of `main` when the item started). Built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`:
  `toolchain: active, target: aarch64-unknown-linux-musl`, rustc 1.100.1, linked by `rust-lld`.
  The binary is static aarch64 musl, 2299952 bytes, sha256
  `c36f4205918e2962ef005aae5d8a5b06b82c78b51d30f314d23b2c7664359474`. The sha256 was checked again
  on the board after the copy and was equal (observed 2026-12-22).
- `cargo test -p composition-fd` and `cargo test -p composition-drm-harness` passed on the host
  before the copy (observed 2026-12-22, host only, not a board result).

## Board facts (observed 2026-12-22)

- Torizon OS 7.6.1+build.38 (scarthgap), variant Docker, systemd `running`. The kernel is
  `6.6.138-7.6.1` (Toradex vendor kernel), `aarch64`.
- `pvrsrvkm` is present: it is loaded as a module (`lsmod`: `pvrsrvkm`, 27 users), and
  `/sys/module/pvrsrvkm` exists. `card1` and `renderD128` are bound to `pvrsrvkm`, and `card0` to
  `tidss`. This matches the 2026-12-13 page and design §3.1.
- `renderD128` is `crw-rw-rw- root render`, so the lease user opens it without root.
  `card0`/`card1` are `crw-rw---- root video`.
- `/proc/config.gz`: `CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set` (no `sw_sync`, as on
  2026-12-13).
- `docker ps`: `slint-fx-demo` and `tailscale` were `Up` before and after the preflight. The demo
  container's GL client was using `pvrsrvkm` the whole time. Opening the node and the self-test
  did not disturb it as far as `docker ps` and the kernel log show (`inferred` from those two;
  the picture on the display was not looked at, `not measured`).
- The kernel log was 780 lines before the runs and 780 after (read as the lease user, no sudo).
  No new `pvrsrvkm` line appeared.

## Preflight (observed 2026-12-22)

The form used is `drm-harness fence-source-check --fence-source pvr-sw`, three runs in a row as
the lease user, with the display stack as found. This form opens no DRM card and commits nothing
(`read from source`, the command's `--help`). The output, verbatim, from `preflight.txt`:

```
FENCE-SOURCE pvr-sw reason=opened
PVR-SW-SOURCE first_point=1 release_ms=0.035
fence_source_check source=pvr-sw held=0 result=opened
exit=0

FENCE-SOURCE pvr-sw reason=opened
PVR-SW-SOURCE first_point=1 release_ms=0.031
fence_source_check source=pvr-sw held=0 result=opened
exit=0

FENCE-SOURCE pvr-sw reason=opened
PVR-SW-SOURCE first_point=1 release_ms=0.030
fence_source_check source=pvr-sw held=0 result=opened
exit=0
```

- Self-test `release_ms`: 0.035, 0.031, 0.030 (observed 2026-12-22). Each value is one INC on a
  separate self-test timeline, timed from the INC to the fence's poll reading signalled
  (`read from source`, `pvr_sw_self_test` in `tools/drm-harness/src/fence_source.rs`). It is a
  software-timeline time, not GPU completion. It is three samples of one path and no latency
  claim.
- `first_point=1`: the source's own timeline was not touched by the self-test (`read from
  source`, `PvrSwSource::self_tested`), and the board agrees (observed 2026-12-22).
- `SRVKM_INIT` and the native-sync setup worked while the demo container held the GPU (observed
  2026-12-22). Design §9 had left this open: no `pvr-sw-no-native-sync` or
  `pvr-sw-setup-failed-<step>` reason appeared.
- As the fence-source-check notes said, there is no `fence_source ... hold_limit_ms=` line for
  `pvr-sw` (observed 2026-12-22). The runbook's §4 example shows one, but `pvr-sw` sets no hold
  limit (`read from source`).
- Not done here: no `--hold` run. Holding fences across a kill, F1–F4 and the display path are
  `not measured` on this page.

## Scenario verdicts

The fence scenarios were not run in this preflight, so all five are BLOCKED with that reason.
They are placeholders for item `am62p-pvr-fences` and are not display results.

```
VERDICT fence-hold BLOCKED not run: pvr-sw preflight only, F1 belongs to item am62p-pvr-fences
VERDICT fence-signal BLOCKED not run: pvr-sw preflight only, F2 belongs to item am62p-pvr-fences
VERDICT fence-error BLOCKED not run: pvr-sw preflight only; pvr-sw cannot error a fence (read from source), so F3a is expected to stay BLOCKED
VERDICT fence-badfd BLOCKED not run: pvr-sw preflight only (F3b passed on 2026-12-13 without a fence source)
VERDICT fence-timeout BLOCKED not run: pvr-sw preflight only, F4 belongs to item am62p-pvr-fences
```

`inferred`: with `reason=opened` on this kernel, the `am62p-pvr-fences` run should be able to take
`--fence-source pvr-sw`, and F1, F2 and F4 can then run as software-timeline results instead of
BLOCKED `no fence source`. It still needs DRM master on `tidss` (the demo container is stopped as
the runbook §6 step 4 says). This is not measured yet.

## End state (observed 2026-12-22, over ssh only)

- The board work directory was removed. `ls /tmp` after equals `ls /tmp` before
  (`board-tmp-*.txt`).
- Nothing on the board was changed: no boot-chain, U-Boot, ostree, kernel, device-tree, firmware,
  remoteproc, driver bind or container change, no reboot, no sudo. `remoteproc0` (R5F) stayed
  `offline`, as before.
- `BOOT_ID` is the same in `torizon-check-before.txt` and `torizon-check-after.txt`
  (`a84bceeb-…`, no reboot). `PROC_UPTIME` was 1947.29 before and 1967.63 after.
- `scripts/am62p-torizon-check.sh` run in its plain form over ssh after the preflight printed
  `DATE 2026-12-22T22:39:49Z`, `OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)`,
  `KERNEL 6.6.138-7.6.1`, `SYSTEMD running`, and then, with `rc=0`:

```
TORIZON UP
```

TORIZON UP, observed 2026-12-22 (board `date -u` 2026-12-22T22:39:49Z), over ssh by
`scripts/am62p-torizon-check.sh` at the end of this session.
