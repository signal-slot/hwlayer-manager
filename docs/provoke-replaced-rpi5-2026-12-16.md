# Existing provoke routes with `--trace` on the Raspberry Pi 5 (vc4), baseline, observed 2026-12-16

Plan #463, item rpi5-old-route. Goal context: open-issues X-03 / SoW §10-4 needs a board
trace with an engine `CETRACE v=1 ev=dropped ... reason=replaced` line
(`DropReason::Replaced`). This page records what the routes the harness **already has**
give on the RPi5 today, with no code change: `--provoke replaced`, `--provoke
latch-timeout` and `--provoke pending-loss`, each with `--trace`, through
`scripts/board-scenarios.sh --provoke-only`. A new harness route is a separate plan item
(replaced-route); its board run goes to `docs/replaced-drop-rpi5-*`, not here.

**Result: all three provoked runs PASS, and no trace holds `ev=dropped ... reason=replaced`
(`dropped_replaced 0` in every `trace-check`).** The `--provoke replaced` route gave
`commit_err_busy` again (vc4 refuses the second atomic commit while the first is
pending), as on 2026-12-08. The only `dropped` line is the pending-loss run's
`reason=device_lost`. — observed 2026-12-16.

Portability evidence only (SoW §5.4, §10); no row counts toward M1, M2 or M3.

Tags: **observed 2026-12-16** (seen in this run; board `date -u`), **read from source**
(file named), **inferred** (a conclusion, not seen).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `89623655` (`89623655e476038b37fdcb7cc534772377dcdd52`, tip of `main` this item started from) | observed 2026-12-16 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (rustc 1.100.1), static `aarch64-unknown-linux-musl` ELF, sha256 `745705100e3a91c7c95219ab2f58ccbc01625c4f69d9ced8599adecf807e3ffd` on the host and the same on the board after the copy (the sha256 depends on the checkout path) | observed 2026-12-16 |
| Board | Raspberry Pi 5 Model B, Raspberry Pi OS Lite (Debian 13) | observed 2026-12-16 |
| Kernel | `6.18.50+rpt-rpi-2712` (`uname -r`), `#1 SMP PREEMPT Debian 1:6.18.50-1+rpt1 (2026-09-11)` | observed 2026-12-16 |
| Kernel fence sources | `/boot/config-6.18.50+rpt-rpi-2712`: `# CONFIG_SW_SYNC is not set`, `# CONFIG_DRM_VGEM is not set`, `CONFIG_SYNC_FILE=y`; `/sys/kernel/debug/sync` absent (also under `sudo -n ls`, the only sudo use, read-only). So no held `sw_sync` in-fence route exists on this board | observed 2026-12-16 |
| DRM device | `/dev/dri/card1`, driver `vc4`; connector `HDMI-A-1` 1920x1080@60, output id 94 (the harness's `output id=94`; CRTC 94 on the 2026-12-14 page), planes 83 (primary) and 107 (overlay) used | observed 2026-12-16 |
| User | the board's ordinary user (group `video`); the harness ran without sudo | observed 2026-12-16 |
| Display units | `display-guard.sh detect` printed nothing (exit 0): no display manager or compositor active; nothing stopped or started | observed 2026-12-16 |
| Board time of the run | 00:41:04Z to 00:43:05Z UTC; work directory (one `mktemp -d` under `/tmp`) removed at 00:43:17Z, `pgrep -c drm-harness` printed 0 | observed 2026-12-16 |
| Capture / console | KVM and serial console not used (ssh stayed up; no picture is judged on this page) | observed 2026-12-16 |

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
#   docs/provoke-replaced-rpi5-2026-12-16/ (no file was changed by the redaction),
#   then gzip -n -9 of the two large latch-timeout files
# host: target/release/drm-harness trace-check on each raw trace (host build of the
#   same commit) gave the same counts as the board's trace-check
```

The harness invocations, as `board-scenarios.sh` made them (read from source,
`scripts/board-scenarios.sh` `provoked_run`, and from the `harness ... args=` line of
each log):

| Run | Harness command (`--trace FILE` added by the script) |
| --- | --- |
| pending-loss | `drm-harness --device /dev/dri/card1 --source kernel-lease --frames 60 --buffers 3 --seconds 30 --provoke pending-loss --trace .../revoke.trace revoke` |
| latch-timeout | `drm-harness --device /dev/dri/card1 --source master --seconds 30 --provoke latch-timeout --trace .../recovery.trace recovery` |
| replaced | `drm-harness --device /dev/dri/card1 --source master --seconds 30 --provoke replaced --trace .../two-planes.trace two-planes` |

The script's output ([`runner.txt`](provoke-replaced-rpi5-2026-12-16/runner.txt)), exit
status 0:

```
PROVOKE pending-loss PASS host_start=2026-12-16T00:41:04Z host_end=2026-12-16T00:41:35Z host_seconds=31
VERDICT provoke-pending-loss PASS dropped_device_lost=1
PROVOKE latch-timeout PASS host_start=2026-12-16T00:41:35Z host_end=2026-12-16T00:42:35Z host_seconds=60
VERDICT provoke-latch-timeout PASS latch_timeout=2
PROVOKE replaced PASS host_start=2026-12-16T00:42:35Z host_end=2026-12-16T00:43:05Z host_seconds=30
VERDICT provoke-replaced PASS commit_err=1
```

## Per run

`trace-check` counts are quoted from the board's `drm-harness trace-check FILE` output
(the `.trace-check` file of each run); the harness's own record is the `trace lines=
failed=` line at the end of each log.

| Run | What happened | trace-check (board) | `trace` record | `dropped reason=replaced` |
| --- | --- | --- | --- | --- |
| pending-loss ([dir](provoke-replaced-rpi5-2026-12-16/PROVOKE-pending-loss/)) | a **dropped** event, reason `device_lost`: `CETRACE v=1 ev=dropped seq=364 t=23608176222897 at=1012 out=94 sub=61 reason=device_lost`. Log: `pending_commit submission=61`, `revoke_result first_attempt=Err(Backend(DeviceLost)) ... events=Dropped{output:OutputId(94),submission:SubmissionId(61)},Released{...7},{...8},{...3},{...6},DeviceLost`; `VERDICT revoke PASS 60 frames on planes 83,107, then revoked: DeviceLost once, buffers 3,6 released` | `TRACE lines 371`, `hdr 1`, `check 62`, `validate 63`, `commit 61`, `commit_ok 61`, `commit_err 0`, `latched 60`, `released 122`, `dropped 1`, `dropped_replaced 0`, `dropped_device_lost 1`, `latch_timeout 0`, `device_lost 1`, `caps_changed 0` | `trace lines=371 failed=0` | no |
| latch-timeout ([dir](provoke-replaced-rpi5-2026-12-16/PROVOKE-latch-timeout/)) | neither a dropped event nor a Busy refusal of a second commit: two `latch_timeout` lines (`seq=8 ... at=10019 out=94 sub=2` and `seq=10818 ... at=10009 out=94 sub=2`, one per engine run, inferred) and one `commit_err` from the master loss (`check ... result=platform errno=13`, `validate ... result=backend.platform errno=13`). `VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 1801 commits` | `TRACE lines 21616`, `hdr 1`, `check 3604`, `validate 3604`, `commit 3603`, `commit_ok 3602`, `commit_err 1`, `latched 3602`, `released 7200`, `dropped 0`, `dropped_replaced 0`, `dropped_device_lost 0`, `latch_timeout 2`, `device_lost 0`, `caps_changed 0` | `trace lines=21616 failed=0` | no |
| replaced ([dir](provoke-replaced-rpi5-2026-12-16/PROVOKE-replaced/)) | **commit_err_busy**: `provoke trigger=replaced outcome=commit_err_busy claim=harness-injected first=2 second=- second_error=Backend(Busy) wait_error=-`; trace `ev=commit seq=9 ... result=ok sub=2` then `ev=commit seq=10 ... result=backend.busy`, then `latched sub=2`. `VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top); provoke replaced: the backend refused the second commit while the first was pending: commit_err busy`; `result.txt` note `observed: commit_err Busy instead of dropped(replaced)` | `TRACE lines 14`, `hdr 1`, `check 3`, `validate 3`, `commit 3`, `commit_ok 2`, `commit_err 1`, `latched 2`, `released 2`, `dropped 0`, `dropped_replaced 0`, `dropped_device_lost 0`, `latch_timeout 0`, `device_lost 0`, `caps_changed 0` | `trace lines=14 failed=0` | no |

`grep -c 'reason=replaced'` over the three raw traces: 0, 0, 0. Event types seen across
the three traces: `hdr`, `check`, `validate`, `commit` (ok and error), `latched`,
`released`, `dropped` (device_lost only), `latch_timeout`, `device_lost`. — observed
2026-12-16.

The `check` and `validate` lines carry `assign=` content on this board too, for example
(replaced run, seq 1):
`CETRACE v=1 ev=check seq=1 t=23698462110526 at=3 out=94 n=2 assign=0:83:0:0:0,0,1920,1080:0,0,1920,1080;1:107:1:1:0,0,960,540:480,270,960,540 result=ok`.
— observed 2026-12-16.

## Why none of these routes gives `dropped(replaced)` here

- **replaced.** The harness-injected trigger submits a second frame while the first is
  pending. vc4 refuses that second nonblocking atomic commit with `EBUSY`
  (`Backend(Busy)`), so the engine never records a replacement. Same outcome as the
  2026-12-08 run in [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md)
  §"Provoked runs" (RPi5 at `667115db`). — observed 2026-12-16.
- **latch-timeout.** It only reports overdue submissions (`latch_timeout`); the
  timeout path in `Engine::advance_time` traces any queued `Dropped` with
  `DropReason::Replaced`, but `report_overdue` queues only `LatchTimeout`. — read from
  source (`crates/composition-core/src/engine.rs` `advance_time`,
  `crates/composition-core/src/presentation.rs` `report_overdue`).
- **pending-loss.** A device loss drops the pending submission as `device_lost`, not
  `replaced`. — observed 2026-12-16, read from source (`engine.rs` `trace_events`).
- **readiness-failed path.** `Engine::fail_readiness` traces a withdrawn submission as
  `reason=replaced`, but it needs a submission waiting on an in-fence (readiness
  timeout or a failed fence). None of the three routes sets an in-fence, and this kernel
  has no `sw_sync` and no `vgem` (table above), so a held in-fence route is not
  available on this board. — read from source (`engine.rs` `fail_readiness`,
  `advance_time`), observed 2026-12-16 (kernel config).

## Files

[`provoke-replaced-rpi5-2026-12-16/`](provoke-replaced-rpi5-2026-12-16/): `runner.txt`
and per run `PROVOKE-<name>/` with `result.txt`, the harness log, the raw trace and the
`.trace-check` output, all passed through `scripts/redact-board-log.sh` (no byte changed).
The latch-timeout log and trace (327755 and 2289566 bytes) are kept gzipped
(`recovery.log.gz`, `recovery.trace.gz`; `zcat` gives the raw files, trace sha256
`61aad709f1ab98f1405f6853af616a65727caea170897ee72614cf6f3c37802f`). The empty
`.trace-check.err` files are not kept. The logs name the board work directory under
`/tmp`, which no longer exists.
