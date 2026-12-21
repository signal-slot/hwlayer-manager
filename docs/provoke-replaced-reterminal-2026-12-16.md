# Existing `--provoke` routes with trace, baseline: Seeed reTerminal (CM4, BCM2711, vc4), DSI-1, 2026-12-16

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Baseline for open-issues X-03 / SoW §10-4 (an engine `CETRACE v=1 ev=dropped ... reason=replaced` line, DropReason::Replaced, in a board trace). This page records what the harness can do **today, with no code change**, on the reTerminal: the existing `--provoke replaced` route, plus the existing `latch-timeout` and `pending-loss` triggers. A new route is added by a separate plan item. This page does not cover that route.

**Result: no run wrote `ev=dropped ... reason=replaced`.** In all six `--provoke replaced` runs, vc4 refused the second back-to-back commit with EBUSY (`outcome=commit_err_busy`). Only one `dropped` line appeared in the whole session. It came from the scripted pending-loss run (`reason=device_lost`).

This page is portability evidence only. It counts toward none of M1, M2 or M3.

Raw files (all passed through `scripts/redact-board-log.sh`) are in `provoke-replaced-reterminal-2026-12-16/`:
- `run1.stdout`, `run1.stderr` (empty), `run1.exit`: the `board-scenarios.sh` invocation;
- `out/PROVOKE-{pending-loss,latch-timeout,replaced}/`: that script's per-run `result.txt`, harness `.log`, `.trace`, `.trace-check` and `.trace-check.err` (empty);
- `extra/`: the direct harness runs (`pending-loss-recovery`, `replaced-1` … `replaced-5`), each with `.log`, `.trace`, `.trace-check`, `.trace-check.err` (empty), `.exit` (harness and trace-check exit codes) and `.time` (board UTC start and end).

## Session (observed 2026-12-16)

| Item | Value |
| --- | --- |
| Harness commit | `998cf007` (tip of `main`, tree clean); no code or script changed |
| Harness build | `scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1; sha256 `745705100e3a91c7c95219ab2f58ccbc01625c4f69d9ced8599adecf807e3ffd`, the same on host and board |
| Board | Seeed reTerminal, Compute Module 4 Rev 1.0, Raspberry Pi OS arm64 (trixie) |
| Kernel | `6.12.47+rpt-rpi-v8` (`uname -r`) |
| DRM | `vc4` on `/dev/dri/card0`, `--source master`, run as the board user through the `video` group (no sudo) |
| Output | connector DSI-1, CRTC/output id 90, 720x1280@60 (`selected=yes` in the logs); planes 79 (bottom) and 127 (top). HDMI-A-1 was also connected but not selected. |
| sw_sync | absent (`/sys/kernel/debug/sync` does not exist) |
| Display state | `slint-launcher.service` inactive before and after; no compositor; nothing was stopped or started |
| Window | board UTC 2026-12-16T00:38:31Z to 00:40:01Z; the host clock matched it to the second |
| Work dir | a directory under the board user's home, removed afterwards (checked gone) |

## Commands

Run 1 is the repository's board runner, `--provoke-only` (no A rows), with the existing provoke triggers:

```
sh board-scenarios.sh --out <workdir>/out --trace --device /dev/dri/card0 --connector DSI-1 \
   --seconds 10 --provoke-only --provoke --provoke-replaced ./drm-harness
```

The harness invocations it made, from the `args=` line of each log (the board path of `--trace` is shown here as `F`):
- pending-loss: `--device /dev/dri/card0 --connector DSI-1 --source kernel-lease --frames 60 --buffers 3 --seconds 10 --provoke pending-loss --trace F revoke`
- latch-timeout: `--device /dev/dri/card0 --connector DSI-1 --source master --seconds 10 --provoke latch-timeout --trace F recovery`
- replaced: `--device /dev/dri/card0 --connector DSI-1 --source master --seconds 10 --provoke replaced --trace F two-planes`

The extra runs call the harness directly with `C="--device /dev/dri/card0 --connector DSI-1 --source master --seconds 5"`:

```
drm-harness $C --trace pending-loss-recovery.trace --provoke pending-loss recovery
drm-harness $C --trace replaced-N.trace --provoke replaced two-planes      # N = 1..5
drm-harness trace-check <file>.trace                                         # on each trace
```

Every trace was checked on the board with `drm-harness trace-check`. The same files were checked again after redaction with a host-built `drm-harness trace-check` from the same commit, and all counts matched.

## Runner verdict lines (run 1, `run1.stdout`, exit 0)

```
PROVOKE pending-loss PASS host_start=2026-12-16T00:38:31Z host_end=2026-12-16T00:38:42Z host_seconds=11
VERDICT provoke-pending-loss PASS dropped_device_lost=1
PROVOKE latch-timeout PASS host_start=2026-12-16T00:38:42Z host_end=2026-12-16T00:39:03Z host_seconds=21
VERDICT provoke-latch-timeout PASS latch_timeout=2
PROVOKE replaced PASS host_start=2026-12-16T00:39:03Z host_end=2026-12-16T00:39:13Z host_seconds=10
VERDICT provoke-replaced PASS commit_err=1
```

`out/PROVOKE-replaced/result.txt` also says `note: observed: commit_err Busy instead of dropped(replaced)`.

## Per-run outcome and trace-check counts (observed 2026-12-16)

The outcome is `commit_err_busy`, `dropped` (with its reason), or `neither`. Each trace-check row is the verbatim output with the `TRACE ` prefix removed. Every trace-check exited 0, and every harness log ends with `trace lines=N failed=0`.

| Run | Board UTC | Harness VERDICT / provoke record | Outcome | trace-check |
| --- | --- | --- | --- | --- |
| script pending-loss (`revoke`) | 00:38:31-00:38:42 | `VERDICT revoke PASS 60 frames on planes 79,127, then revoked: DeviceLost once, buffers 3,6 released`; `pending_commit submission=61` | **dropped, reason=device_lost** (`ev=dropped ... out=90 sub=61 reason=device_lost`) | lines 371, hdr 1, check 62, validate 63, commit 61, commit_ok 61, commit_err 0, latched 60, released 122, dropped 1, dropped_replaced 0, dropped_device_lost 1, latch_timeout 0, device_lost 1, caps_changed 0 |
| script latch-timeout (`recovery`) | 00:38:42-00:39:03 | `VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; ... a new run latched 599 commits` | neither (2 `latch_timeout`, `sub=2`, both later latched) | lines 7186, hdr 1, check 1199, validate 1199, commit 1198, commit_ok 1197, commit_err 1, latched 1197, released 2390, dropped 0, dropped_replaced 0, dropped_device_lost 0, latch_timeout 2, device_lost 0, caps_changed 0 |
| script replaced (`two-planes`) | 00:39:03-00:39:13 | `provoke trigger=replaced outcome=commit_err_busy claim=harness-injected first=2 second=- second_error=Backend(Busy) wait_error=-` | **commit_err_busy** | lines 14, hdr 1, check 3, validate 3, commit 3, commit_ok 2, commit_err 1, latched 2, released 2, dropped 0, dropped_replaced 0, dropped_device_lost 0, latch_timeout 0, device_lost 0, caps_changed 0 |
| extra pending-loss-recovery | 00:39:25-00:39:36 | `VERDICT recovery PASS ...; the frame pending at the loss latched before the loss was seen (the flip won the race; no dropped event)`; `pending_commit submission=300` | neither (`pending_at_loss=latched`) | lines 3602, hdr 1, check 602, validate 602, commit 601, commit_ok 600, commit_err 1, latched 600, released 1196, dropped 0, dropped_replaced 0, dropped_device_lost 0, latch_timeout 0, device_lost 0, caps_changed 0 |
| extra replaced-1 | 00:39:36-00:39:41 | `outcome=commit_err_busy ... second_error=Backend(Busy)` | commit_err_busy | lines 14, hdr 1, check 3, validate 3, commit 3, commit_ok 2, commit_err 1, latched 2, released 2, dropped 0, dropped_replaced 0, dropped_device_lost 0, latch_timeout 0, device_lost 0, caps_changed 0 |
| extra replaced-2 | 00:39:41-00:39:46 | same | commit_err_busy | same as replaced-1 |
| extra replaced-3 | 00:39:46-00:39:51 | same | commit_err_busy | same as replaced-1 |
| extra replaced-4 | 00:39:51-00:39:56 | same | commit_err_busy | same as replaced-1 |
| extra replaced-5 | 00:39:56-00:40:01 | same | commit_err_busy | same as replaced-1 |

Totals across the nine traces: `dropped` 1 (`dropped_replaced` **0**, `dropped_device_lost` 1), `latch_timeout` 2, `commit_err` 8.

## The replaced route on vc4

This excerpt is from `out/PROVOKE-replaced/two-planes.trace` (verbatim). The two `commit` lines that follow the hold show the result:

```
CETRACE v=1 ev=commit seq=9 t=4815543075761 at=10040 out=90 result=ok sub=2
CETRACE v=1 ev=commit seq=10 t=4815543194999 at=10040 out=90 result=backend.busy
CETRACE v=1 ev=latched seq=11 t=4815546819333 at=10045 out=90 sub=2
```

The second commit never became a submission (vc4 rejected it with EBUSY while submission 2 was pending). The engine therefore had nothing to replace, and no `dropped` line was written. All six replaced runs behaved this way.

The latch-timeout trigger lets the clock pass the timeout once. The frame that then times out (`ev=latch_timeout ... sub=2`) still latches afterwards, so it is not withdrawn and no `dropped` line follows. The pending-loss trigger gives `reason=device_lost` when the revoke wins (the script's `revoke` run). On `recovery` the flip won the race (`pending_at_loss=latched`), so that run had no `dropped` line. Neither trigger produced `reason=replaced` on this board.

## Side observation: `assign=` is present

The `check` and `validate` lines of these traces carry `assign=` content, for example (`two-planes.trace`, seq 1):

```
CETRACE v=1 ev=check seq=1 t=4805510141445 at=8 out=90 n=2 assign=0:79:0:0:0,0,720,1280:0,0,720,1280;1:127:2:1:0,0,360,640:180,320,360,640 result=ok
```

## Board state

Before and after the session, `slint-launcher.service` was inactive and no `drm-harness` process was left running. The work directory was removed and checked to be gone. The board was not rebooted, reflashed or reconfigured.
