# reTerminal (CM4, vc4, DSI-1): replaced-drop trace run, observed 2026-12-16

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #463, item board-reterminal. SoW §10-4e, open-issues X-03. Route and
limits: [`replaced-drop-route-source.md`](replaced-drop-route-source.md);
script: [`scripts/replaced-drop-run-README.md`](../scripts/replaced-drop-run-README.md).
Raw redacted files: `replaced-drop-reterminal-2026-12-16/raw/`.

Tags: **observed 2026-12-16** (seen in this run), **read from source**,
**inferred**. This is portability evidence only; it counts toward no
milestone (M1, M2, M3).

## Result

**A non-zero `dropped` event with `reason=replaced` was seen on this board,
from the new `replaced-gate` scenario (2 lines). The old route
(`--provoke replaced`) gave no drop: `commit_err_busy`, `dropped=0`.**
The drop is made by the engine from a harness-supplied gate and token (the
readiness timeout, then a declared failure); the frame never reached DRM
(`reached_drm=no`). It is not a driver replacing a commit. A replacing
commit is still not shown on any DRM driver (read from the route page's
"Limits"). — observed 2026-12-16

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Commit | `09e989eaed49` (tip of `main` at the start; tree clean) | observed 2026-12-16 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, sha256 `02bcd3b8c3c7bf7a29968b52e6b1f889244a88904d7574dd7ed2d0dc5fcd2806` (same on the board) | observed 2026-12-16 |
| Board | Raspberry Pi CM4 Rev 1.0 in a reTerminal, kernel `6.12.47+rpt-rpi-v8`, driver `vc4` on `card0` (`card1` is v3d) | observed 2026-12-16 |
| Output | `--connector DSI-1` (built-in 720x1280 panel), plane 79 (bottom) and 127 (top). No `--profile` (session `profile=generic`) | observed 2026-12-16 |
| Invocation | on the board, in a `mktemp -d` scratch directory: `sh replaced-drop-run.sh --device /dev/dri/card0 --connector DSI-1 --seconds 3 ./drm-harness out` (exit 0) | observed 2026-12-16 |
| Time | 00:58:50 to 00:59:00 UTC (board `date -u`) | observed 2026-12-16 |
| Display guard | `display-guard.sh detect` printed nothing (rc 0): no display unit was active, so nothing was stopped and nothing needed restoring. The Slint launcher was already disabled by its owner | observed 2026-12-16 |
| Scratch | the board directory was removed; `/tmp` held 6 entries before the copy and 5 after the removal (the 6th was the scratch directory itself) | observed 2026-12-16 |
| Picture | none: no KVM leased, and the panel is not captured. The screen colours were not checked | observed 2026-12-16 |

Nothing was reflashed, installed or rebooted; no boot chain or config was changed.

## VERDICT lines (script, `raw/result.txt`)

```
RUN provoke-replaced outcome=commit_err_busy commit_ok=2 commit_err=1 latched=2 released=2 dropped=0 dropped_replaced=0 dropped_device_lost=0
VERDICT provoke-replaced PASS outcome=commit_err_busy
RUN replaced-gate commit_ok=4 commit_err=0 latched=2 released=3 dropped=2 dropped_replaced=2 dropped_device_lost=0
VERDICT replaced-gate PASS dropped_replaced=2
```

Harness VERDICT lines (`raw/*.log`):

```
VERDICT two-planes PASS 2 buffers on planes 79,127 (bottom,top); provoke replaced: the backend refused the second commit while the first was pending: commit_err busy
VERDICT replaced-gate PASS timeout and failure each dropped the gated frame (reason=replaced); the next frame latched
```

## Provoke records

```
provoke trigger=replaced outcome=commit_err_busy claim=harness-injected first=2 second=- second_error=Backend(Busy) wait_error=-
replaced_gate route=timeout outcome=dropped_replaced token=harness sub=2 buffer=2 reached_drm=no late_error=-
replaced_gate route=failed outcome=dropped_replaced token=harness sub=3 buffer=2 reached_drm=no late_error=-
```

## trace-check

`drm-harness trace-check` was run on the board (`*.trace-check`, made by the
script) and again on the host on the same redacted trace files
(`*.trace-check.host`); the outputs are identical. Harness record in each
log: `trace lines=14 failed=0` (provoke-replaced) and
`trace lines=20 failed=0` (replaced-gate). The `.trace-check.err` files are
empty (no parse error).

| count | provoke-replaced | replaced-gate |
| --- | --- | --- |
| lines | 14 | 20 |
| check / validate / commit | 3 / 3 / 3 | 4 / 4 / 4 |
| commit_ok / commit_err | 2 / 1 | 4 / 0 |
| latched / released | 2 / 2 | 2 / 3 |
| dropped / dropped_replaced / dropped_device_lost | 0 / 0 / 0 | 2 / 2 / 0 |
| latch_timeout / device_lost / caps_changed | 0 / 0 / 0 | 0 / 0 / 0 |

`check`/`validate` lines carry `assign=` (6 lines in the provoke trace, 8 in
the gate trace), for example
`CETRACE v=1 ev=check seq=1 ... out=90 n=1 assign=0:79:0:0:0,0,720,1280:0,0,720,1280 result=ok`.

## The dropped lines and their released lines (`raw/replaced-gate.trace`)

```
CETRACE v=1 ev=dropped seq=8 t=5999162824827 at=3133 out=90 sub=2 reason=replaced
CETRACE v=1 ev=released seq=9 t=5999162843086 at=3133 buf=2 sub=2
CETRACE v=1 ev=dropped seq=13 t=5999162989863 at=3133 out=90 sub=3 reason=replaced
CETRACE v=1 ev=released seq=14 t=5999162994011 at=3133 buf=2 sub=3
```

The last `released` (seq 19, `buf=1 sub=1`) is the normal release of the
first frame after the final frame latched. — observed 2026-12-16

## Redaction

`scripts/redact-board-log.sh` was run on every `.log` and `.trace` file. The
directory holds no IPv4 address and no `/dev/tty` path (grep, empty). The
logs keep the DRM device path `/dev/dri/card0` and connector name, which are
not secrets.
