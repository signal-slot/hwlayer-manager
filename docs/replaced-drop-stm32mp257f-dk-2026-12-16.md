# `dropped reason=replaced` on the STM32MP257F-DK (LTDC, HDMI-A-1), observed 2026-12-16

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #463, item board-stm32. `scripts/replaced-drop-run.sh` on the STM32MP257F-DK: the old
`--provoke replaced two-planes` route and the new `replaced-gate` scenario, both with `--trace`.
No code, config, kernel, module or boot-chain change. Portability evidence only; it counts toward
none of M1, M2, M3. Raw redacted files:
`replaced-drop-stm32mp257f-dk-2026-12-16/`.

Tags: **observed 2026-12-16**, **read from source**, **inferred**.

## Answer

- **The drop occurred.** `replaced-gate` gave `VERDICT replaced-gate PASS dropped_replaced=2`: two
  `ev=dropped ... reason=replaced` lines, each followed by a `released` line for the gated buffer,
  then a last frame that latched. — observed 2026-12-16.
- **LTDC refused the second commit on the old route.** `provoke-replaced` gave
  `outcome=commit_err_busy` (`second_error=Backend(Busy)`), `dropped 0`. LTDC does not take a
  second nonblocking commit while the first is pending (same as the three earlier runs in
  [`provoke-replaced-ltdc-2026-12-16.md`](provoke-replaced-ltdc-2026-12-16.md)). — observed 2026-12-16.
- **Limit.** The drop is made by the engine from a harness-supplied gate and token
  (`reached_drm=no` for both gated frames). It is not a driver replacing a pending commit; LTDC
  refused that with EBUSY. See "Limits" in [`replaced-drop-route-source.md`](replaced-drop-route-source.md).
  — read from source, observed 2026-12-16.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Commit | `1d0290aa` (tip of `main` at the start, clean tree) | observed 2026-12-16 |
| Harness | `scripts/cross-aarch64.sh`, static aarch64 musl, sha256 `02bcd3b8c3c7bf7a29968b52e6b1f889244a88904d7574dd7ed2d0dc5fcd2806` on the host and on the board | observed 2026-12-16 |
| Host harness | `cargo build --locked --release -p composition-drm-harness --bin drm-harness` at the same commit, used for the host `trace-check` | observed 2026-12-16 |
| Board | STM32MP257F-DK, ST OpenSTLinux, kernel `6.6.129`, `/dev/dri/card0` = `driver=stm`, connector `HDMI-A-1` (CRTC 41), profile `generic`, planes 34 and 42 used by the old route, root login | observed 2026-12-16 |
| Host times (UTC) | display stop and run script 02:39:10 to 02:39:21 (about 11 s); display restored 02:39:24 | observed 2026-12-16 |
| Board clock | not NTP-synchronised (it read `Sat Dec 12` before the run); the trace `t=` values are monotonic, not wall time | observed 2026-12-16 |
| Reset, console | **No reset was used.** The serial console was not used; ssh stayed up; the board was not rebooted | observed 2026-12-16 |
| Scratch directory | one `mktemp -d` under `/tmp` on the board, removed at the end (`ls` of it: no such file; `pgrep drm-harness` 0) | observed 2026-12-16 |

## Display state

`display-guard.sh detect` printed `display-manager.service`, `weston-graphical-session.service`,
`seatd-weston.service` (exit 0). `stop` stopped those three. `restore` started them again; all
three were `active` afterwards. — observed 2026-12-16. Picture not taken.

## Invocation

```
scripts/cross-aarch64.sh
scp drm-harness scripts/replaced-drop-run.sh scripts/display-guard.sh <board>:$W/   # W = mktemp -d /tmp/rd.XXXXXX
sh display-guard.sh detect; sh display-guard.sh stop $W/ds
sh replaced-drop-run.sh --device /dev/dri/card0 --connector HDMI-A-1 --seconds 3 ./drm-harness out
./drm-harness trace-check out/<name>.trace            # on the board (board-trace-check.txt)
drm-harness trace-check <fetched trace>               # host build: identical to the .trace-check files
sh display-guard.sh restore $W/ds; rm -rf $W
```

Files were passed through `scripts/redact-board-log.sh` (`.log`, `.trace`, `result.txt`). `grep` for
IPv4 addresses and `/dev/tty` in the directory finds nothing. The `/dev/dri/card0` path stays.

## VERDICT lines (observed 2026-12-16)

```
VERDICT provoke-replaced PASS outcome=commit_err_busy
VERDICT replaced-gate PASS dropped_replaced=2
```

Harness verdicts in the logs: `VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top);
provoke replaced: the backend refused the second commit while the first was pending: commit_err
busy`, and `VERDICT replaced-gate PASS timeout and failure each dropped the gated frame
(reason=replaced); the next frame latched`. Both logs end `trace lines=N failed=0`.
`exit-status.txt`: both 0; runner exit 0.

## Provoke and gate records

```
provoke trigger=replaced outcome=commit_err_busy claim=harness-injected first=2 second=- second_error=Backend(Busy) wait_error=-
replaced_gate route=timeout outcome=dropped_replaced token=harness sub=2 buffer=2 reached_drm=no late_error=-
replaced_gate route=failed outcome=dropped_replaced token=harness sub=3 buffer=2 reached_drm=no late_error=-
```

## trace-check counts (board and host agree; exit 0, `failed=0`)

| run | lines | hdr | check | validate | commit (ok/err) | latched | released | dropped | dropped_replaced | dropped_device_lost | failed |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| provoke-replaced | 14 | 1 | 3 | 3 | 3 (2/1) | 2 | 2 | 0 | 0 | 0 | 0 |
| replaced-gate | 20 | 1 | 4 | 4 | 4 (4/0) | 2 | 3 | 2 | 2 | 0 | 0 |

## The dropped lines (`replaced-gate.trace`)

```
CETRACE v=1 ev=commit seq=7 t=69252105535825 at=3041 out=41 result=ok sub=2
CETRACE v=1 ev=dropped seq=8 t=69252206256125 at=3142 out=41 sub=2 reason=replaced
CETRACE v=1 ev=released seq=9 t=69252206297675 at=3142 buf=2 sub=2
CETRACE v=1 ev=commit seq=12 t=69252206504600 at=3142 out=41 result=ok sub=3
CETRACE v=1 ev=dropped seq=13 t=69252206520750 at=3142 out=41 sub=3 reason=replaced
CETRACE v=1 ev=released seq=14 t=69252206529975 at=3142 buf=2 sub=3
CETRACE v=1 ev=latched seq=18 t=69252221473500 at=3158 out=41 sub=4
```

The `check` and `validate` lines in these traces carry `assign=` content (8 lines in
`replaced-gate.trace`, 6 in `provoke-replaced.trace`; see the raw files). — observed 2026-12-16.
