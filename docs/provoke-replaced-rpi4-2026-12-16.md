# Existing provoke routes with `--trace` on the Raspberry Pi 4 (vc4), baseline, observed 2026-12-16

Plan #463, item rpi4-old-route. Goal context: open-issues X-03 / SoW §10-4 needs a board
trace with an engine `CETRACE v=1 ev=dropped ... reason=replaced` line
(`DropReason::Replaced`). This page records what the routes the harness **already has**
give on the RPi4 today, with no code change: `--provoke replaced`, `--provoke
latch-timeout` and `--provoke pending-loss`, each with `--trace`, through
`scripts/board-scenarios.sh --provoke-only`. The new harness route (item replaced-route)
has its RPi4 run in `docs/replaced-drop-rpi4-*`, not here. Same method and layout as
[`provoke-replaced-rpi5-2026-12-16.md`](provoke-replaced-rpi5-2026-12-16.md).

**Result: all three provoked runs PASS, and no trace holds `ev=dropped ... reason=replaced`
(`dropped_replaced 0` in every `trace-check`).** The `--provoke replaced` route gave
`commit_err_busy` (vc4 refuses the second atomic commit while the first is pending), as
on the RPi5. The only `dropped` line is the pending-loss run's `reason=device_lost`.
— observed 2026-12-16.

Portability evidence only (SoW §5.4, §10); no row counts toward M1, M2 or M3.

Tags: **observed 2026-12-16** (seen in this run; board `date -u`), **read from source**
(file named), **inferred** (a conclusion, not seen).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `1c7cc5c8` (`1c7cc5c8e23f8edf3fb461c3d10f6dbddafba6a6`, tip of `main` this item started from; working tree clean) | observed 2026-12-16 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (rustc 1.100.1), static `aarch64-unknown-linux-musl` ELF, 2070792 bytes, sha256 `02bcd3b8c3c7bf7a29968b52e6b1f889244a88904d7574dd7ed2d0dc5fcd2806` on the host and the same on the board after the copy (the sha256 depends on the checkout path) | observed 2026-12-16 |
| Board | Raspberry Pi 4 Model B Rev 1.4 (`/proc/device-tree/model`) | observed 2026-12-16 |
| Kernel | `6.12.62+rpt-rpi-v8` (`uname -r`), `#1 SMP PREEMPT Debian 1:6.12.62-1+rpt1 (2025-12-18)`, the same kernel as on 2026-12-12 | observed 2026-12-16 |
| Kernel fence sources | `/boot/config-6.12.62+rpt-rpi-v8`: `# CONFIG_SW_SYNC is not set`, `# CONFIG_DRM_VGEM is not set`, `CONFIG_SYNC_FILE=y`; `/sys/kernel/debug/sync` absent (no sudo used). So no held `sw_sync` in-fence route exists on this board, as [`fences/`](fences/) already records for rpi4 | observed 2026-12-16 |
| DRM device | `/dev/dri/card1`, driver `vc4`; connector `HDMI-A-1` connected (1080x1080, `refresh_mhz=60069`, harness `output id=100`), `HDMI-A-2` disconnected, `Writeback-1` unknown; planes 89 (primary) and 125 (overlay) used | observed 2026-12-16 |
| Display | an HDMI sink is connected (connector status `connected`), but no camera or KVM is attached to this board, so no picture was taken or judged | observed 2026-12-16 |
| User | the board's ordinary user (group `video`); the harness ran without sudo | observed 2026-12-16 |
| Display units | `display-guard.sh detect` printed nothing (exit 0): no display manager or compositor active; nothing stopped or started | observed 2026-12-16 |
| Board time of the run | 03:45:15Z to 03:47:17Z UTC; work directory (one `mktemp -d` under `/tmp`) removed at 03:47:21Z, `pgrep -c drm-harness` printed 0, and `/tmp` then held the same 8 entries as before the run | observed 2026-12-16 |
| Serial console | leased, not used (ssh stayed up) | observed 2026-12-16 |

Nothing was installed, loaded, reflashed or rebooted; no boot, DRM, udev or seat
configuration was changed.

## Commands

`<board>` is the lease's ssh destination, `$W` the board work directory.

```
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'mktemp -d /tmp/pr.XXXXXX'                                    # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- "cd $W; sha256sum drm-harness; sh ./display-guard.sh detect"
ssh <board> -- "cd $W; sh ./board-scenarios.sh --provoke-only --provoke --provoke-replaced \
    --trace --seconds 30 --device /dev/dri/card1 --out $W/scen ./drm-harness > runner.txt 2>&1"
scp -r <board>:$W/scen RAW/; scp <board>:$W/runner.txt RAW/
ssh <board> -- "pgrep -c drm-harness; rm -rf $W"
# host: every file through scripts/redact-board-log.sh into
#   docs/provoke-replaced-rpi4-2026-12-16/ (no file was changed by the redaction),
#   then gzip -n -9 of the two large latch-timeout files
# host: target/release/drm-harness trace-check on each raw trace (host build of the
#   same commit) gave output identical to the board's .trace-check files (diff empty)
```

The harness invocations, as `board-scenarios.sh` made them (read from source,
`scripts/board-scenarios.sh` `provoked_run`, and from the `harness ... args=` line of
each log):

| Run | Harness command (`--trace FILE` added by the script) |
| --- | --- |
| pending-loss | `drm-harness --device /dev/dri/card1 --source kernel-lease --frames 60 --buffers 3 --seconds 30 --provoke pending-loss --trace .../revoke.trace revoke` |
| latch-timeout | `drm-harness --device /dev/dri/card1 --source master --seconds 30 --provoke latch-timeout --trace .../recovery.trace recovery` |
| replaced | `drm-harness --device /dev/dri/card1 --source master --seconds 30 --provoke replaced --trace .../two-planes.trace two-planes` |

The script's output ([`runner.txt`](provoke-replaced-rpi4-2026-12-16/runner.txt)), exit
status 0:

```
PROVOKE pending-loss PASS host_start=2026-12-16T03:45:15Z host_end=2026-12-16T03:45:46Z host_seconds=31
VERDICT provoke-pending-loss PASS dropped_device_lost=1
PROVOKE latch-timeout PASS host_start=2026-12-16T03:45:46Z host_end=2026-12-16T03:46:47Z host_seconds=61
VERDICT provoke-latch-timeout PASS latch_timeout=2
PROVOKE replaced PASS host_start=2026-12-16T03:46:47Z host_end=2026-12-16T03:47:17Z host_seconds=30
VERDICT provoke-replaced PASS commit_err=1
```

## Per run

`trace-check` counts are quoted from the board's `drm-harness trace-check FILE` output
(the `.trace-check` file of each run); the harness's own record is the `trace lines=
failed=` line at the end of each log.

| Run | Outcome | What happened | trace-check (board) | `trace` record | `dropped reason=replaced` |
| --- | --- | --- | --- | --- | --- |
| pending-loss ([dir](provoke-replaced-rpi4-2026-12-16/PROVOKE-pending-loss/)) | dropped (`device_lost`) | `CETRACE v=1 ev=dropped seq=364 t=8328161372274 at=1101 out=100 sub=61 reason=device_lost`, after `ev=validate seq=363 ... result=backend.device_lost`. Log: `pending_commit submission=61`, `revoke_result first_attempt=Err(Backend(DeviceLost)) ... events=Dropped{output:OutputId(100),submission:SubmissionId(61)},Released{...7},{...8},{...3},{...6},DeviceL...`; `VERDICT revoke PASS 60 frames on planes 89,125, then revoked: DeviceLost once, buffers 3,6 released` | `TRACE lines 371`, `hdr 1`, `check 62`, `validate 63`, `commit 61`, `commit_ok 61`, `commit_err 0`, `latched 60`, `released 122`, `dropped 1`, `dropped_replaced 0`, `dropped_device_lost 1`, `latch_timeout 0`, `device_lost 1`, `caps_changed 0` | `trace lines=371 failed=0` | no |
| latch-timeout ([dir](provoke-replaced-rpi4-2026-12-16/PROVOKE-latch-timeout/)) | neither | no dropped event and no Busy refusal: two `latch_timeout` lines (`seq=8 ... at=10070 out=100 sub=2` and `seq=10830 ... at=10053 out=100 sub=2`, one per engine run, inferred) and one `commit_err` from the master loss (`check seq=10818 ... result=platform errno=13`, `validate seq=10819 ... result=backend.platform errno=13`, `commit seq=10822 ... result=backend.rejected`). `VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 1803 commits` | `TRACE lines 21640`, `hdr 1`, `check 3608`, `validate 3608`, `commit 3607`, `commit_ok 3606`, `commit_err 1`, `latched 3606`, `released 7208`, `dropped 0`, `dropped_replaced 0`, `dropped_device_lost 0`, `latch_timeout 2`, `device_lost 0`, `caps_changed 0` | `trace lines=21640 failed=0` | no |
| replaced ([dir](provoke-replaced-rpi4-2026-12-16/PROVOKE-replaced/)) | **commit_err_busy** | `provoke trigger=replaced outcome=commit_err_busy claim=harness-injected first=2 second=- second_error=Backend(Busy) wait_error=-`; trace `ev=commit seq=9 ... result=ok sub=2` then `ev=commit seq=10 ... result=backend.busy`, then `latched seq=11 ... sub=2`. `VERDICT two-planes PASS 2 buffers on planes 89,125 (bottom,top); provoke replaced: the backend refused the second commit while the first was pending: commit_err busy`; `result.txt` note `observed: commit_err Busy instead of dropped(replaced)` | `TRACE lines 14`, `hdr 1`, `check 3`, `validate 3`, `commit 3`, `commit_ok 2`, `commit_err 1`, `latched 2`, `released 2`, `dropped 0`, `dropped_replaced 0`, `dropped_device_lost 0`, `latch_timeout 0`, `device_lost 0`, `caps_changed 0` | `trace lines=14 failed=0` | no |

`grep -c 'reason=replaced'` over the three raw traces: 0, 0, 0. Event types seen across
the three traces: `hdr`, `check`, `validate`, `commit` (ok and error), `latched`,
`released`, `dropped` (device_lost only), `latch_timeout`, `device_lost`. — observed
2026-12-16.

The `check` and `validate` lines carry `assign=` content on this board, for example
(replaced run, seq 1):
`CETRACE v=1 ev=check seq=1 t=8418717856592 at=12 out=100 n=2 assign=0:89:0:0:0,0,1080,1080:0,0,1080,1080;1:125:1:1:0,0,540,540:270,270,540,540 result=ok`.
— observed 2026-12-16.

## Why none of these routes gives `dropped(replaced)` here

The same reasons as on the RPi5 ([`provoke-replaced-rpi5-2026-12-16.md`](provoke-replaced-rpi5-2026-12-16.md)
§"Why none of these routes gives `dropped(replaced)` here"):

- **replaced.** vc4 refuses the second nonblocking atomic commit with `EBUSY`
  (`Backend(Busy)`), so the engine never records a replacement. — observed 2026-12-16.
- **latch-timeout.** `report_overdue` queues only `LatchTimeout`, never a `Dropped`.
  — read from source (`crates/composition-core/src/presentation.rs` `report_overdue`,
  `crates/composition-core/src/engine.rs` `advance_time`).
- **pending-loss.** A device loss drops the pending submission as `device_lost`.
  — observed 2026-12-16.
- **readiness-failed path.** `Engine::fail_readiness` traces a withdrawn submission as
  `reason=replaced`, but needs a submission waiting on an in-fence; none of the three
  routes sets one, and this kernel has no `sw_sync` and no `vgem` (table above).
  — read from source (`engine.rs` `fail_readiness`), observed 2026-12-16 (kernel config).

## Files

[`provoke-replaced-rpi4-2026-12-16/`](provoke-replaced-rpi4-2026-12-16/): `runner.txt`
and per run `PROVOKE-<name>/` with `result.txt`, the harness log, the raw trace and the
`.trace-check` output, all passed through `scripts/redact-board-log.sh` (no byte changed).
The latch-timeout log and trace (333042 and 2284928 bytes) are kept gzipped
(`recovery.log.gz`, `recovery.trace.gz`; `zcat` gives the raw files, trace sha256
`04cbc114115f89f100d597e258502f078ceda5e5c0b8efee956027b3edbddbec`). The empty
`.trace-check.err` files are not kept. The logs name the board work directory under
`/tmp`, which no longer exists.
