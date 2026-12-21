# `dropped reason=replaced` on the Raspberry Pi 4 (vc4, HDMI-A-1), observed 2026-12-16

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #463, item board-rpi4. `scripts/replaced-drop-run.sh` on the RPi4: the old
`--provoke replaced two-planes` route and the new `replaced-gate` scenario, both with
`--trace`. No code, config, kernel, module or boot-chain change. Portability evidence only;
it counts toward none of M1, M2, M3. Raw redacted files:
`replaced-drop-rpi4-2026-12-16/`.

Tags: **observed 2026-12-16**, **read from source**, **inferred**.

## Answer

- **The drop occurred.** `replaced-gate` gave `VERDICT replaced-gate PASS dropped_replaced=2`:
  two `ev=dropped ... reason=replaced` lines, each followed by a `released` line for the gated
  buffer, then a last frame that latched. — observed 2026-12-16.
- **The old route gave no drop.** `provoke-replaced` gave `outcome=commit_err_busy`
  (`second_error=Backend(Busy)`), `dropped 0`. — observed 2026-12-16.
- **Limit.** The drop is made by the engine from a harness-supplied gate and token
  (`reached_drm=no` for both gated frames). It is not a driver replacing a pending commit; vc4
  refused that with EBUSY. See "Limits" in [`replaced-drop-route-source.md`](replaced-drop-route-source.md).
  — read from source, observed 2026-12-16.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Commit | `1c7cc5c8` (tip of `main` at the start, clean tree) | observed 2026-12-16 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl, sha256 `02bcd3b8c3c7bf7a29968b52e6b1f889244a88904d7574dd7ed2d0dc5fcd2806` on the host and on the board | observed 2026-12-16 |
| Host harness | `cargo build --locked --release -p composition-drm-harness --bin drm-harness` at the same commit, used for the host `trace-check` | observed 2026-12-16 |
| Board | Raspberry Pi 4 Model B Rev 1.4, kernel `6.12.62+rpt-rpi-v8`, `/dev/dri/card1` = vc4 (`card0` is also present), connector `HDMI-A-1` (CRTC 100, 1080x1080), planes 89 (bottom) and 125 (top), ordinary user, no sudo | observed 2026-12-16 |
| Board times (UTC) | run script 03:28:01 to 03:28:11 (about 10 s) | observed 2026-12-16 |
| Scratch directory | one `mktemp -d` under `/tmp` on the board, removed at the end (no such file afterwards; `/tmp` held 4 entries besides it before and after; `pgrep drm-harness` found nothing) | observed 2026-12-16 |

Serial console not used; no KVM or camera on this board, so no picture; board not rebooted.

## Display state

`display-guard.sh detect` printed nothing (exit 0). `stop` printed `DISPLAY-GUARD none`
(exit 0), `restore` printed `DISPLAY-GUARD none` (exit 0). No display unit was active, so none was
stopped or restored. `HDMI-A-1` was `connected` before and after. — observed 2026-12-16.

## Invocation

```
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
scp drm-harness scripts/replaced-drop-run.sh scripts/display-guard.sh <board>:$W/   # W = mktemp -d /tmp/rd.XXXXXX
sh display-guard.sh detect; sh display-guard.sh stop $W/ds
sh replaced-drop-run.sh --device /dev/dri/card1 --connector HDMI-A-1 --seconds 3 ./drm-harness out
./drm-harness trace-check out/<name>.trace            # on the board (board-trace-check.txt)
drm-harness trace-check <fetched trace>               # host build: identical to the .trace-check files
sh display-guard.sh restore $W/ds; rm -rf $W
```

`.log`, `.trace` and `result.txt` were passed through `scripts/redact-board-log.sh`.
`grep` for IPv4 addresses and `/dev/tty` in the directory finds nothing.

## VERDICT lines (observed 2026-12-16)

```
VERDICT provoke-replaced PASS outcome=commit_err_busy
VERDICT replaced-gate PASS dropped_replaced=2
```

Harness verdicts in the logs: `VERDICT two-planes PASS ... provoke replaced: the backend refused
the second commit while the first was pending: commit_err busy`, and `VERDICT replaced-gate PASS
timeout and failure each dropped the gated frame (reason=replaced); the next frame latched`.
Both logs end `trace lines=N failed=0`. `exit-status.txt`: both 0.

## Provoke and gate records

```
provoke trigger=replaced outcome=commit_err_busy claim=harness-injected first=2 second=- second_error=Backend(Busy) wait_error=-
replaced_gate route=timeout outcome=dropped_replaced token=harness sub=2 buffer=2 reached_drm=no late_error=-
replaced_gate route=failed outcome=dropped_replaced token=harness sub=3 buffer=2 reached_drm=no late_error=-
```

## trace-check counts (board and host agree)

| run | lines | hdr | check | validate | commit (ok/err) | latched | released | dropped | dropped_replaced | dropped_device_lost | failed |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| provoke-replaced | 14 | 1 | 3 | 3 | 3 (2/1) | 2 | 2 | 0 | 0 | 0 | 0 |
| replaced-gate | 20 | 1 | 4 | 4 | 4 (4/0) | 2 | 3 | 2 | 2 | 0 | 0 |

`failed=0` is the harness's own `trace lines=N failed=0` record in each log.

## The dropped lines (`replaced-gate.trace`)

```
CETRACE v=1 ev=commit seq=7 t=7299469649714 at=3045 out=100 result=ok sub=2
CETRACE v=1 ev=dropped seq=8 t=7299570189732 at=3146 out=100 sub=2 reason=replaced
CETRACE v=1 ev=released seq=9 t=7299570230250 at=3146 buf=2 sub=2
CETRACE v=1 ev=commit seq=12 t=7299570547877 at=3146 out=100 result=ok sub=3
CETRACE v=1 ev=dropped seq=13 t=7299570567914 at=3146 out=100 sub=3 reason=replaced
CETRACE v=1 ev=released seq=14 t=7299570578728 at=3146 buf=2 sub=3
CETRACE v=1 ev=commit seq=17 t=7299570933299 at=3146 out=100 result=ok sub=4
CETRACE v=1 ev=latched seq=18 t=7299579997179 at=3155 out=100 sub=4
```

The `check` lines in this trace carry `assign=` content, e.g.
`ev=check ... n=1 assign=0:89:0:0:0,0,1080,1080:0,0,1080,1080 result=ok`. — observed 2026-12-16.
