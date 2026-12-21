# `--provoke replaced` on the STM32MP257F-DK (LTDC, HDMI-A-1), observed 2026-12-16

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #463, item stm32-old-route. The existing `drm-harness --provoke replaced two-planes`
route, run through `scripts/board-scenarios.sh --trace --provoke-only --provoke-replaced`,
three times on the STM32MP257F-DK. No code, script, config, kernel or boot-chain change.
Portability evidence only; it counts toward none of M1, M2, M3.

Tags: **observed 2026-12-16**, **read from source**, **inferred**.

## Answer

**LTDC did not take a second nonblocking commit while the first was pending.** All three
runs: `provoke trigger=replaced outcome=commit_err_busy ... second_error=Backend(Busy)`,
trace `commit result=backend.busy`, and **no `ev=dropped` line** (`dropped 0`,
`dropped_replaced 0`). So the existing route gives no `Dropped(Replaced)` on this board;
it behaves as vc4 and rockchip did in
[`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md). — observed 2026-12-16.
There is therefore no `ev=dropped ... reason=replaced` line to quote.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Commit | `998cf00722d9` (integration tip, clean tree) | observed 2026-12-16 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl, 2046656 bytes, sha256 `745705100e3a91c7c95219ab2f58ccbc01625c4f69d9ced8599adecf807e3ffd`; the copy on the board has the same sha256 | observed 2026-12-16 |
| Host harness | `cargo build --locked --release -p composition-drm-harness --bin drm-harness` at the same commit, for `trace-check` | observed 2026-12-16 |
| Board | STM32MP257F-DK, ST OpenSTLinux, kernel `6.6.129`, `/dev/dri/card0`, `driver=stm`, connector `HDMI-A-1`, CRTC 41, planes 34 (primary) and 42 (overlay) used, root login | observed 2026-12-16 |
| Host times (UTC) | display stop 00:34:38; run 1 00:34:40-00:34:51; run 2 00:34:51-00:35:01; run 3 00:35:01-00:35:12; display restored shortly after | observed 2026-12-16 |
| Board clock | not NTP-synchronised: it printed `2026-12-12T12:16:20Z`..`12:16:52Z` (`host_start=`/`host_end=` in the logs) during these runs; those are the board clock's, not the day of the run | observed 2026-12-16 |
| Reset, console | **not used.** No reset was made; ssh stayed up; the board was not rebooted | observed 2026-12-16 |
| Scratch directory | one `mktemp -d` under `/tmp` on the board, removed at the end (`ls` of it: no such file) | observed 2026-12-16 |

## Invocation

```
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/     # $W = mktemp -d /tmp/pr.XXXXXX
sh $W/display-guard.sh detect        # exit 0, lists display-manager, weston-graphical-session, seatd-weston
sh $W/display-guard.sh stop $W/display.state   # exit 0, three units stopped; the two Weston units also stopped by hand
cd $W && sh ./board-scenarios.sh --trace --provoke-only --provoke-replaced \
    --device /dev/dri/card0 --connector HDMI-A-1 --seconds 10 --out $W/runN ./drm-harness    # N = 1, 2, 3
./drm-harness trace-check runN/PROVOKE-replaced/two-planes.trace                     # on the board
drm-harness trace-check <fetched trace>                                              # host build
sh $W/display-guard.sh restore $W/display.state   # exit 0; display-manager, weston, seatd all active
rm -rf $W
```

`display-guard.sh detect` (verbatim, observed 2026-12-16):
`display-manager.service`, `weston-graphical-session.service`, `seatd-weston.service`, exit 0.

## Results

Each run printed (observed 2026-12-16; the `host_start/host_end` are the board clock):

```
PROVOKE replaced PASS host_start=2026-12-12T12:16:20Z host_end=2026-12-12T12:16:30Z host_seconds=10   (run 1; run 2 12:16:31-41, run 3 12:16:42-52)
VERDICT provoke-replaced PASS commit_err=1
runner exit 0
```

The runner's note: `observed: commit_err Busy instead of dropped(replaced)`; the wrapper counts
`commit_err_busy` as PASS by design (read from source, `scripts/board-scenarios-README.md`).

| Run | `provoke` record | harness VERDICT | trace-check (board, host build) |
| --- | --- | --- | --- |
| 1 | `provoke trigger=replaced outcome=commit_err_busy claim=harness-injected first=2 second=- second_error=Backend(Busy) wait_error=-` | `VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top); provoke replaced: the backend refused the second commit while the first was pending: commit_err busy` | `trace lines=14 failed=0`; both builds print the same counts |
| 2 | same record | same VERDICT | same, `failed=0` |
| 3 | same record | same VERDICT | same, `failed=0` |

Plus `VERDICT provoke-replaced PASS commit_err=1` per run. trace-check counts, identical
in all three runs and on both builds (exit 0, `trace lines=14 failed=0`):

```
lines 14, hdr 1, check 3, validate 3, commit 3, commit_ok 2, commit_err 1,
latched 2, released 2, dropped 0, dropped_replaced 0, dropped_device_lost 0,
latch_timeout 0, device_lost 0, caps_changed 0
```

Trace of run 1 around the second commit (the other runs differ only in times):

```
ev=commit seq=9  at=10104 result=ok sub=2
ev=commit seq=10 at=10104 result=backend.busy
ev=latched seq=11 at=10113 sub=2
ev=released seq=12 buf=1 sub=1
ev=released seq=13 buf=2 sub=1
```

Reading (inferred): the harness wrapper's first replacement submission (sub=2) was committed;
the LTDC driver then refused the next commit with EBUSY while sub=2 was pending, so nothing was
replaced inside the engine and nothing was dropped. The `assign=` content is in the `check`/`validate`
lines of every trace.

## Files

`provoke-replaced-ltdc-2026-12-16/run1`, `run2`, `run3`: each has
`result.txt`, `two-planes.log`, `two-planes.trace`, `two-planes.trace-check` (+ `.err`, the board's
output), `trace-check-host.txt` (+ `.err`, host build) and `runner.txt`, all passed through
`scripts/redact-board-log.sh`. No IPv4 address or `/dev/tty` path is in the directory
(grepped, observed 2026-12-16).
