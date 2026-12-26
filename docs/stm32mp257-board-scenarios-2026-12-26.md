# Board scenarios A1-A6 with `--trace` and KVM picture hooks on the STM32MP257F-DK (LTDC) at `9a10364f`: observed 2026-12-26

Rows A1-A6 of [`board-scenarios.md`](board-scenarios.md) on the STM32MP257F-DK (ST LTDC, `stm`
DRM driver, HDMI sink at 1920x1080), with a KVM picture per hold. This is plan #496, item
`scenarios-a1-a6`. It answers two open rows on the board:

- **Q-10:** does every row A1-A6 get a picture verdict from the hook? It runs
  [`scripts/picture-hook.sh`](../scripts/picture-hook.sh) with a camera-check verdict per picture.
- **Q-08:** does an LTDC underrun or transfer-error line appear in `dmesg` around A5?

It is the first A1-A6 run on this board with pictures. The earlier runs had no capture path
([`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md),
[`board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19.md`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19.md)).
Precondition met: the newest `## KVM rehearsal` section of
[`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md) (2026-12-26 06:13 UTC) says
**capture works**.

## Portability evidence only (SoW §5.3/§10), never counts toward M1, M2 or M3

This run is portability evidence only: LTDC is a portability target, and SoW §10 covers the
hardware integration scenarios and structured traces. It never counts toward M1, M2 or M3, and
it says nothing about them. M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3
the AM62P run. No row of this page meets an acceptance condition of those milestones.

Tags used on this page:

- **observed 2026-12-26**: seen in this run. Times are host UTC (`date -u` on the task
  machine), because the board clock is not synchronised.
- **read from source**: the file is named.
- **inferred**: a conclusion, not seen.
- **not measured**.

## Short result

| Row | Runner (board) | judge `ROW` line (host), verbatim | Picture verdicts (picture-hook, camera-check) | Tag |
| --- | --- | --- | --- | --- |
| A1 startup | `A1 startup PASS` | `ROW A1 log=PASS picture=PASS trace=PASS row=PASS` | 2 of 2 PASS (master, kernel-lease) | observed 2026-12-26 |
| A2 steady-state | `A2 steady-state PASS` | `ROW A2 log=PASS picture=PASS trace=PASS row=PASS` | 1 of 1 PASS | observed 2026-12-26 |
| A3 stop-restart | `A3 stop-restart PASS` | `ROW A3 log=PASS picture=PASS trace=PASS row=PASS` | 2 of 2 PASS (TERM run, KILL run) | observed 2026-12-26 |
| A4 lease-loss | `A4 lease-loss PASS` | `ROW A4 log=PASS picture=PASS trace=PASS row=PASS` | 2 of 2 PASS (before-revoke, after the revoke) | observed 2026-12-26 |
| A5 modeset | `A5 modeset PASS` (rerun, see A5) | `ROW A5 log=PASS picture=PASS trace=PASS row=PASS` | 1 of 1 PASS (`--modeset-compare drawing`) | observed 2026-12-26 |
| A6 display-recovery | `A6 display-recovery PASS` | `ROW A6 log=PASS picture=PASS trace=PASS row=PASS` | 2 of 2 PASS (before the loss, after the recovery) | observed 2026-12-26 |

- **Q-10: yes.** Every row A1-A6 got a picture verdict from the hook: 10 pictures, all PASS.
  `board-regression.sh judge` printed `judge exit 0`. — observed 2026-12-26.
- **Q-08: no LTDC error line.** No `ltdc transfer error`, `ltdc fifo underrun` or
  `ltdc fifo rotation error` line was in `dmesg` before or after either A5 run. The only new
  kernel lines in the whole session were `icmp: detected local route ...` network messages
  (see [A5](#a5-modeset)). — observed 2026-12-26.
- The display units were stopped only for the runs and restored. Weston was **active** at the
  end (see [End state](#end-state)). — observed 2026-12-26.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `9a10364f` (`9a10364f6377…`, tip of `main`, the integration tip this item started from), working tree clean | observed 2026-12-26 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (`toolchain: rustup, target: aarch64-unknown-linux-musl, rustc 1.100.1`). Static aarch64 ELF, 2508888 bytes, sha256 `57dcf363e14e0c8ebbb690509dd7671dc5a4c43679d5fe1c891d9a9c50fb150b`. `sha256sum`/`stat` on the board gave the same ([`board-harness.txt`](stm32mp257-board-scenarios-2026-12-26/board-harness.txt)). Built 11:31:54Z-11:32:28Z host UTC | observed 2026-12-26 |
| Board | STM32MP257F-DK, ST OpenSTLinux Starter Package image, kernel `6.6.129`. Same boot id at the start and the end (not rebooted) | observed 2026-12-26 |
| DRM | `/dev/dri/card0`, driver `stm`, connector 32 `HDMI-A-1`, CRTC 41, 1920x1080@60. Planes 34 (bottom), 42 (top), kernel lease `primary=34 overlays=42,49 objects=5` | observed 2026-12-26 |
| Capture | the leased NanoKVM's screenshot tool (`cube_screenshot`), reached from the host through its MCP endpoint, whose URL is in the environment only. One still per call: baseline JPEG, 1920x1080, about 0.5 s per call | observed 2026-12-26 |
| Serial console, reset | leased, **not used**: ssh worked the whole time and the board never hung | observed 2026-12-26 |
| Board clock | not synchronised: it read `Fri Dec 25 17:20:58 UTC 2026` at host 11:31:41Z on 2026-12-26, about 18 h 10 min 44 s behind (the same at the end). The `host_start=`/`host_end=` values in `result.txt` and the runner lines are therefore **board clock** (2026-12-25T17:2xZ) | observed 2026-12-26 |

### Host UTC times (2026-12-26), from [`host-times.txt`](stm32mp257-board-scenarios-2026-12-26/host-times.txt)

| Step | host UTC |
| --- | --- |
| board checked, devices leased | 11:31Z |
| work directory made, files copied | 11:34:16Z-11:34:21Z |
| display units stopped (run 1) | 11:34:26Z |
| invocation 1, rows A1-A4 | 11:34:26Z-11:39:40Z |
| `dmesg` before A5 (first A5 run) | 11:39:43Z |
| invocation 2, row A5 (first A5 run, picture lost, see A5) | 11:39:43Z-11:40:15Z |
| `dmesg` after A5 (first A5 run) | 11:40:15Z |
| invocation 3, row A6 | 11:40:18Z-11:41:20Z |
| display restored (run 1) | 11:41:36Z |
| display units stopped (A5 rerun) | 11:42:09Z |
| `dmesg` before A5 (rerun) | 11:42:09Z |
| invocation 4, row A5 (rerun) | 11:42:09Z-11:42:42Z |
| `dmesg` after A5 (rerun) | 11:42:42Z |
| display restored (A5 rerun) | 11:42:58Z |
| work directory removed, end-state check | 11:43:17Z |

## Method

Read from source: [`scripts/board-scenarios-README.md`](../scripts/board-scenarios-README.md),
[`scripts/picture-hook-README.md`](../scripts/picture-hook-README.md),
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md),
[`scripts/linux-board-rerun-README.md`](../scripts/linux-board-rerun-README.md) (the
marker-file hook) and the two earlier pages of this board. No script and no file of
`tools/drm-harness` was changed. The ssh destination is written `<board>` and the board work
directory `$W` (a `mktemp -d /tmp/rg.XXXXXX`, removed at the end).

**Where the hook runs.** `board-scenarios.sh` runs on the board, but the KVM is reachable only
from the host. So the board side used the repository's marker hook
([`scripts/board-hook-marker.sh`](../scripts/board-hook-marker.sh)), which appends
`UTC ROW PHASE LABEL` to `$W/markers` and returns at once. On the host, a relay loop read that
file over ssh (`tail -F`) and called
**`scripts/picture-hook.sh ROW PHASE`** for each line, unchanged, with:

- `PICTURE_CAPTURE` = a host command that takes one KVM still and writes it to its argument;
- `PICTURE_DIR` = the host pictures directory;
- `PICTURE_DELAY=20`, with `PICTURE_SHOTS` left at its default of 3 (the last shot is kept);
- `PICTURE_EXPECT_DIR` = the set written by `scripts/board-regression.sh expect DIR --capture kvm`
  ([`expect/`](stm32mp257-board-scenarios-2026-12-26/expect/)). For the second A6
  `hold-start` (after the recovery), the relay pointed `PICTURE_EXPECT_DIR` at a directory whose
  `A6.json` is that set's `A6-hold-start-2.json`
  ([`expect-a6-after/`](stm32mp257-board-scenarios-2026-12-26/expect-a6-after/)), so that each
  A6 hold is judged against its own picture;
- for row A5, `PICTURE_MODESET_COMPARE=drawing`, as `--modeset-compare drawing` would set it.
  The hook then writes the EXPECT itself with `scenario-expect.py --scenario modeset
  --modeset-compare drawing --panel full`.

The relay passed no LABEL: picture-hook takes exactly two arguments. The capture command and
the relay are task-local helpers, kept outside the repository; the KVM endpoint URL was in the
environment only. Every hook call and the time the relay saw it are in
[`relay.log`](stm32mp257-board-scenarios-2026-12-26/relay.log) and
[`relay-a5.log`](stm32mp257-board-scenarios-2026-12-26/relay-a5.log). The board's marker lines
(board clock) are in [`markers-run1.txt`](stm32mp257-board-scenarios-2026-12-26/markers-run1.txt)
and [`markers-a5-rerun.txt`](stm32mp257-board-scenarios-2026-12-26/markers-a5-rerun.txt).

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
sh scripts/board-regression.sh expect EXPECT --capture kvm
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                                     # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh scripts/board-hook-marker.sh <board>:$W/
# host relay: ssh <board> -- tail -F $W/markers | for each line: sh scripts/picture-hook.sh ROW PHASE
ssh <board> -- 'sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state;
    systemctl stop weston-graphical-session.service; systemctl stop seatd-weston.service'
OPTS="--trace --seconds 30 --hold 30 --pause 30 --hook 'sh $W/board-hook-marker.sh'"
ENV="HWL_MARKER_FILE=$W/markers A4_PRE_REVOKE_MS=10000"
ssh <board> -- "cd $W && $ENV sh ./board-scenarios.sh --rows A1,A2,A3,A4 $OPTS --out $W/scen1 $W/drm-harness"
ssh <board> -- 'date -u; dmesg'                                                # before A5
ssh <board> -- "cd $W && $ENV sh ./board-scenarios.sh --rows A5 --modeset-compare drawing $OPTS --out $W/scen2 $W/drm-harness"
ssh <board> -- 'date -u; dmesg'                                                # after A5
ssh <board> -- "cd $W && $ENV sh ./board-scenarios.sh --rows A6 $OPTS --out $W/scen3 $W/drm-harness"
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
# then the rerun of A5 (see A5): stop again, dmesg, --rows A5 ... --out $W/scen5, dmesg, restore
scp -r <board>:$W/scen1 <board>:$W/scen3 <board>:$W/scen5 ...; ssh <board> -- 'rm -rf $W'
# host: RUNDIR/scenarios = A1-A4 from scen1, A5 from scen5, A6 from scen3
sh scripts/board-regression.sh judge RUNDIR --board stm32mp257f-dk --commit 9a10364f \
    --date 2026-12-26 --source board --capture kvm --out summary.txt
python3 scripts/strip-photo-meta.py PICTURES; python3 scripts/strip-photo-meta.py --check PICTURES
```

- **Three invocations, not one.** `board-scenarios.sh` runs the selected rows in the fixed
  order A1..A6 (read from source, its `for r in A1 A2 A3 A4 A5 A6` loop). So A5 was run on its
  own, to read `dmesg` right before and right after it. Each invocation marks the rows it did
  not select `NOT-RUN`; all printed `runner exit status: 0`
  ([`runner.txt`](stm32mp257-board-scenarios-2026-12-26/runner.txt)).
- **Holds.** `--seconds 30 --hold 30 --pause 30`, so a picture 20 s in falls inside every hold
  (A2: 1800 frames at the assumed 60 fps). `A4_PRE_REVOKE_MS=10000` gave the before-revoke
  picture 10 s of both planes. Palette `harness` (default), A6 loss `master` (default), no
  `--provoke`.
- **Picture files.** picture-hook names every picture `*.png`, but the KVM returns JPEG, so the
  files hold **baseline JPEG** data (`file(1)`: "JPEG image data, baseline, precision 8,
  1920x1080"). `camera-check.py` reads them by content. The names were kept because
  `pictures.log` and the judge look them up by name.
- **Redaction.** Every committed text file went through `scripts/redact-board-log.sh`. In the
  four `dmesg` files the redactor missed two things, which were then masked by hand: the board's
  host name (`Hostname set to <hostname>`) and the root `PARTUUID` (`<partuuid>`). A kernel author's e-mail address in the `pps_core` boot banner was
  replaced by `<email>`, so that `scripts/check-no-board-secrets.sh` gives no false hit. The redactor
  also turned device-tree node addresses into `@<host>` and the galcore version into
  `<ip>.1058597`; those are redactor artefacts, not data.

## Rows

Each section gives the runner line (board clock), the verdict lines of the row's `result.txt`
(log and trace), and the picture verdict as `pictures.log` and the camera-check report printed
it. Full files: [`scenarios/`](stm32mp257-board-scenarios-2026-12-26/scenarios/).

### A1 startup

Runner: `A1 startup PASS host_start=2026-12-25T17:23:42Z host_end=2026-12-25T17:24:42Z host_seconds=60`.
— observed 2026-12-26.

Log and trace (`A1/result.txt`):

```
SCENARIO startup PASS
-- two-planes --source master
VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top)
trace: commit=1 latched=1 released=0 dropped=0 device_lost=0 lines=5
-- two-planes --source kernel-lease
VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top)
trace: commit=1 latched=1 released=0 dropped=0 device_lost=0 lines=5
kernel-lease: lease route=kernel device=/dev/dri/card0 lessee=1 connector=32 connector_name=HDMI-A-1 crtc=41 primary=34 overlays=42,49 objects=5
```

Pictures:
[`A1-hold-start-1.png`](stm32mp257-board-scenarios-2026-12-26/pictures/A1-hold-start-1.png)
(master) and
[`A1-hold-start-2.png`](stm32mp257-board-scenarios-2026-12-26/pictures/A1-hold-start-2.png)
(kernel-lease). Both show the two-planes picture: a blue field with a red rectangle in a yellow
frame. Each was taken 24 s into its 30 s hold (relay saw `hold-start` at 11:34:26Z and
11:34:56Z; pictures at 11:34:50Z and 11:35:19Z).

```
A1 hold-start 2026-12-26T11:34:50Z A1-hold-start-1.png PASS
A1 hold-start 2026-12-26T11:35:19Z A1-hold-start-2.png PASS
```

camera-check (both identical): `blue bottom plane measured (19.0,41.0,126.0) distance 21.1 tol 40.0`, `red top plane measured (196.0,10.0,31.0) distance 32.3 tol 40.0`, `VERDICT: PASS`.
— observed 2026-12-26.

### A2 steady-state

Runner: `A2 steady-state PASS host_start=2026-12-25T17:24:42Z host_end=2026-12-25T17:25:13Z host_seconds=31`.
— observed 2026-12-26.

```
SCENARIO steady-state PASS
hold=30s fps=60 (assumed) frames=1800 buffers=3 allow_drops=0
VERDICT rotate PASS 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 1 missed vblanks
trace: commit=1800 latched=1800 released=3598 dropped=0 device_lost=0 lines=10799
frames=1800 presented=1800 dropped=0 releases=3598 order_violations=0
```

Picture: [`A2-hold-start-3.png`](stm32mp257-board-scenarios-2026-12-26/pictures/A2-hold-start-3.png),
the rotate scene: a blue field and a red rectangle, with the white sweep bar on each plane.

```
A2 hold-start 2026-12-26T11:35:50Z A2-hold-start-3.png PASS
```

camera-check: `blue bottom plane ... distance 21.1 tol 48.0 stat median`, `red top plane ... distance 32.3 tol 48.0 stat median`, `VERDICT: PASS`.
— observed 2026-12-26.

### A3 stop-restart

Runner: `A3 stop-restart PASS host_start=2026-12-25T17:25:13Z host_end=2026-12-25T17:28:14Z host_seconds=181`.
— observed 2026-12-26.

```
SCENARIO stop-restart PASS
TERM: exit=0 after commits=1
trace: commit=1 latched=1 released=0 dropped=0 device_lost=0 lines=5
VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released
-- two-planes --source master
VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top)
trace: commit=1 latched=1 released=0 dropped=0 device_lost=0 lines=5
KILL: exit=137 after commits=1
trace: commit=1 latched=1 released=0 dropped=0 device_lost=0 lines=5
-- two-planes --source master
VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top)
trace: commit=1 latched=1 released=0 dropped=0 device_lost=0 lines=5
```

Pictures: [`A3-hold-start-4.png`](stm32mp257-board-scenarios-2026-12-26/pictures/A3-hold-start-4.png)
(the run before SIGTERM) and
[`A3-hold-start-5.png`](stm32mp257-board-scenarios-2026-12-26/pictures/A3-hold-start-5.png)
(the run before SIGKILL), both the two-planes picture. The post-stop and restart phases got no
picture, because picture-hook takes pictures only at `hold-start` unless `PICTURE_ON_PHASES`
is set, and it was not set.

```
A3 hold-start 2026-12-26T11:36:20Z A3-hold-start-4.png PASS
A3 hold-start 2026-12-26T11:37:51Z A3-hold-start-5.png PASS
```

camera-check (both): `blue bottom plane ... distance 21.1 tol 40.0`, `red top plane ... distance 32.3 tol 40.0`, `VERDICT: PASS`.
— observed 2026-12-26.

### A4 lease-loss

Runner: `A4 lease-loss PASS host_start=2026-12-25T17:28:14Z host_end=2026-12-25T17:28:55Z host_seconds=41`.
— observed 2026-12-26.

```
SCENARIO lease-loss PASS
VERDICT revoke PASS 60 frames on planes 34,42, then revoked: DeviceLost once, buffers 1,4 released
trace: commit=661 latched=661 released=1322 dropped=0 device_lost=1 lines=3971
lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0
commit-like records after before_revoke=0
```

From `A4/revoke.log`: `before_revoke frames=60 releases=118 on_screen=3,6`,
`pre_revoke_hold ms=10000 frames=601`, `revoke_result first_attempt=Err(Backend(DeviceLost))
first_attempt_us=6268 ... released=1,4 still_busy=-`. The released buffers (1,4) differ from
`on_screen=3,6` at `before_revoke`, because the 10 s pre-revoke hold committed 601 more frames
after that record. That 1,4 were the pair on screen at the revoke is inferred; the script judged
the row PASS.

Pictures:

- [`A4-before-revoke-6.png`](stm32mp257-board-scenarios-2026-12-26/pictures/A4-before-revoke-6.png):
  taken in the pre-revoke hold, with both planes up.
- [`A4-hold-start-7.png`](stm32mp257-board-scenarios-2026-12-26/pictures/A4-hold-start-7.png):
  after the revoke. The screen still shows the last rotate frame, frozen: blue and red with the
  white bars, no console. The revoke left the last frame on screen.

```
A4 before-revoke 2026-12-26T11:39:02Z A4-before-revoke-6.png PASS
A4 hold-start 2026-12-26T11:39:32Z A4-hold-start-7.png PASS
```

camera-check `A4-before-revoke-6`: 4 regions PASS (blue 21.1, red 32.3, the bottom-plane top
edge 21.1, the top-plane top edge 33.4, tol 48.0), `VERDICT: PASS`. camera-check
`A4-hold-start-7`: 4 regions PASS (21.1, 38.6, 21.1, 39.6, tol 48.0), `VERDICT: PASS`. The judge
counts only the `hold-start` picture for the row (`WHY A4 picture 1 pictures PASS`).
— observed 2026-12-26.

### A5 modeset

Two A5 runs were made. The row verdict and the picture come from the **rerun**.

- **First A5 run** (invocation 2, 11:39:43Z-11:40:15Z host UTC): runner
  `A5 modeset PASS host_start=2026-12-25T17:28:59Z ...`,
  `VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 61 commits latched before, 1501 after the switch; 1920x1080@60 restored`,
  `trace: commit=1562 latched=1562 released=3120 dropped=0 device_lost=0 lines=9369`
  ([`scenarios-a5-first-run/A5/`](stm32mp257-board-scenarios-2026-12-26/scenarios-a5-first-run/A5/)).
  **It took no picture, because of a defect in my host relay, not in a repository script.** The
  relay put `PICTURE_MODESET_COMPARE=drawing` into the command through a parameter expansion.
  The shell does not treat an expanded word as an assignment, so it ran it as a command name:
  `PICTURE_MODESET_COMPARE=drawing: command not found` (twice, for `hold-start` and
  `hold-end`). picture-hook was never called for A5. The `rc=0` that `relay.log` shows for every
  hook call of run 1 is meaningless: `$?` was read after a command substitution had reset it.
  The pictures of the other rows are unaffected (each has its `pictures.log` line and
  `.check.txt`).
- **A5 rerun** (invocation 4, 11:42:09Z-11:42:42Z host UTC): same options, with the relay fixed
  (`env NAME=value ... sh scripts/picture-hook.sh`, and the status saved before the log line).

Rerun runner: `A5 modeset PASS host_start=2026-12-25T17:31:26Z host_end=2026-12-25T17:31:57Z host_seconds=31`.
— observed 2026-12-26.

```
SCENARIO modeset PASS
modes=10 1920x1080@60 1920x1080@60 1920x1080@60 1920x1080@50 1280x720@60 1280x720@60 1280x720@60 1280x720@50 800x600@75 720x400@70
connector=HDMI-A-1 current=1920x1080@60 modes listed=10
VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 57 commits latched before, 1501 after the switch; 1920x1080@60 restored
from=1920x1080@60 to=1920x1080@50 restored=1920x1080@60
after the switch: commits=1501 latched=1501
trace: commit=1558 latched=1558 released=3112 dropped=0 device_lost=0 lines=9345
```

`A5/modeset.log`: `modeset step=switch mode=1920x1080@50 ... commit_us=62376 result=ok`,
`modeset step=restore mode=1920x1080@60 ... commit_us=68613 result=ok`.

Picture: [`A5-hold-start-10.png`](stm32mp257-board-scenarios-2026-12-26/pictures/A5-hold-start-10.png),
the two-planes picture. It was taken 23 s after `hold-start` (relay 11:42:10Z, picture
11:42:33Z), and the switch comes about 1 s after `hold-start`, so the picture is of the 50 Hz
mode. That is inferred from the timing; the two modes are both 1920x1080 and look alike. EXPECT:
[`A5-hold-start-10.expect.json`](stm32mp257-board-scenarios-2026-12-26/pictures/A5-hold-start-10.expect.json),
written by the hook (`--modeset-compare drawing`).

```
A5 hold-start 2026-12-26T11:42:33Z A5-hold-start-10.png PASS
```

camera-check: `blue bottom plane ... distance 21.1 tol 40.0`, `red top plane ... distance 32.3 tol 40.0`, `VERDICT: PASS`.
— observed 2026-12-26.

#### Q-08: `dmesg` immediately before and after A5

The reads are full `date -u; dmesg` outputs, redacted. Message strings are from
[`stm32mp257-ltdc-underrun-source.md`](stm32mp257-ltdc-underrun-source.md),
[`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md) and
[`stm32mp257-ltdc-dmesg-lines.md`](stm32mp257-ltdc-dmesg-lines.md) (read from source, ST 6.6
`ltdc.c`): `ltdc transfer error: %d`, `ltdc fifo underrun: please verify display mode` and
`ltdc fifo rotation error`. On the MP25 these are printed from `ltdc_plane_update`, not from the
IRQ handler, so a plane update must follow an error for a line to appear. A5 makes about 1560
plane updates, so an error during A5 would have been printed (inferred).

| Read | File | Lines (after the `date` line) | Board clock | LTDC error lines | Tag |
| --- | --- | --- | --- | --- | --- |
| dmesg before A5 (rerun), 11:42:09Z host UTC | [`dmesg-a5r-before.txt`](stm32mp257-board-scenarios-2026-12-26/dmesg/dmesg-a5r-before.txt) | 1219 | `Fri Dec 25 17:31:25 UTC 2026` | 0 | observed 2026-12-26 |
| dmesg after A5 (rerun), 11:42:42Z host UTC | [`dmesg-a5r-after.txt`](stm32mp257-board-scenarios-2026-12-26/dmesg/dmesg-a5r-after.txt) | 1219 | `Fri Dec 25 17:31:58 UTC 2026` | 0 | observed 2026-12-26 |
| dmesg before A5 (first run), 11:39:43Z host UTC | [`dmesg-a5-before.txt`](stm32mp257-board-scenarios-2026-12-26/dmesg/dmesg-a5-before.txt) | 1213 | `Fri Dec 25 17:28:59 UTC 2026` | 0 | observed 2026-12-26 |
| dmesg after A5 (first run), 11:40:15Z host UTC | [`dmesg-a5-after.txt`](stm32mp257-board-scenarios-2026-12-26/dmesg/dmesg-a5-after.txt) | 1215 | `Fri Dec 25 17:29:31 UTC 2026` | 0 | observed 2026-12-26 |

- **Rerun diff:** none. The before and after reads differ only in the `date` line, so A5 added
  no kernel line.
- **First-run diff:** two lines were added, both network messages (addresses redacted):

  ```
  > [21249.197121] icmp: detected local route for <ip> during ICMP sending, src <ip>
  > [21249.200593] icmp: detected local route for <ip> during ICMP sending, src <ip>
  ```

- The last lines of the rerun's before read, unchanged in its after read:

  ```
  [21320.205089] icmp: detected local route for <ip> during ICMP sending, src <ip>
  [21320.208655] icmp: detected local route for <ip> during ICMP sending, src <ip>
  [21383.212900] icmp: detected local route for <ip> during ICMP sending, src <ip>
  [21383.216336] icmp: detected local route for <ip> during ICMP sending, src <ip>
  ```

- `grep -i -E "ltdc transfer error|ltdc fifo"` over all four reads gives 0 lines. There is no
  `*ERROR*` line and no DRM warning in the whole boot log. The only `ltdc` matches are two boot
  reserved-memory node names (`ltdc-sec-layer`, `ltdc-sec-rotation`), which are not error
  lines, and the DRM line is `[drm] Initialized stm 1.0.0 20170330 for 48010000.display-controller on minor 0`.
- Over the whole session the kernel log grew from 1205 lines (11:34:21Z, before the display
  stop) to 1219 (end). Every added line is an `icmp: detected local route` network message.
  These lines were already printed before the session, about every 100 s since boot.

**Q-08 answer: no.** No LTDC underrun, transfer-error or rotation-error line appeared in `dmesg`
before or after A5 (two A5 runs), nor anywhere else in the session. — observed 2026-12-26.
Underruns that were counted but never printed are not covered: the driver prints only at the
next plane update, and debugfs `state` was not read. That stays not measured.

### A6 display-recovery

Runner: `A6 display-recovery PASS host_start=2026-12-25T17:29:35Z host_end=2026-12-25T17:30:36Z host_seconds=61`.
— observed 2026-12-26.

```
SCENARIO display-recovery PASS
VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 1797 commits
trace: commit=3598 latched=3598 released=7192 dropped=0 device_lost=0 lines=21590
loss=master made=ok crtc_active_after_loss=false
first=error:validate:Backend(Platform(13)) first_ms=0 second=error:commit:Backend(Rejected) master_back=ok
reported=true still_busy=5,6 last_shown=5,6 not_released=- relatched=1797 crtc_active_end=true
recovery-before: commits=1801 latched=1801
recovery-after: commits=1797 latched=1797
```

These are the same refusals and the same KEEP values (`still_busy=5,6 last_shown=5,6
not_released=-`) as on 2026-12-15 and 2026-12-19 (observed on those dates, pages linked
above). There are more commits because of the 30 s holds.

Pictures:

- [`A6-hold-start-8.png`](stm32mp257-board-scenarios-2026-12-26/pictures/A6-hold-start-8.png):
  before the loss, the two-planes picture; EXPECT `recovery --phase before`.
- [`A6-hold-start-9.png`](stm32mp257-board-scenarios-2026-12-26/pictures/A6-hold-start-9.png):
  after the recovery, a green field with a yellow rectangle in a blue frame; EXPECT
  `recovery --phase after`.

```
A6 hold-start 2026-12-26T11:40:42Z A6-hold-start-8.png PASS
A6 hold-start 2026-12-26T11:41:12Z A6-hold-start-9.png PASS
```

camera-check `A6-hold-start-8`: `blue bottom plane ... 21.1`, `red top plane ... 32.3`,
`VERDICT: PASS`. camera-check `A6-hold-start-9`: `green bottom plane measured (40.0,209.0,32.0)
expected (16.0,192.0,16.0) distance 33.5 tol 40.0`, `yellow top plane measured (218.0,219.0,19.0)
expected (240.0,224.0,0.0) distance 29.5 tol 40.0`, `VERDICT: PASS`. — observed 2026-12-26.

## Judge (host), verbatim

[`judge.txt`](stm32mp257-board-scenarios-2026-12-26/judge.txt), run before and again after the
metadata strip (same output), observed 2026-12-26:

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=PASS trace=PASS row=PASS
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=PASS trace=PASS row=PASS
ROW A5 log=PASS picture=PASS trace=PASS row=PASS
ROW A6 log=PASS picture=PASS trace=PASS row=PASS
judge exit 0
```

`WHY` lines ([`summary.txt`](stm32mp257-board-scenarios-2026-12-26/summary.txt)):

- picture leg: `2 pictures PASS` for A1, A3 and A6; `1 pictures PASS` for A2, A4 and A5;
- trace leg: `N trace files ok, required events seen` (A1 2, A2 1, A3 4, A4 1, A5 1, A6 1).

## trace-check counts (from the `TRACE` lines), observed 2026-12-26

| Run | lines | check | validate | commit (ok / err) | latched | released | dropped | device_lost | dropped_replaced / dropped_device_lost / latch_timeout / caps_changed |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A1 master | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 | 0 / 0 / 0 / 0 |
| A1 kernel-lease | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 | 0 / 0 / 0 / 0 |
| A2 rotate | 10799 | 1800 | 1800 | 1800 (1800 / 0) | 1800 | 3598 | 0 | 0 | 0 / 0 / 0 / 0 |
| A3 TERM | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 | 0 / 0 / 0 / 0 |
| A3 restart-after-TERM | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 | 0 / 0 / 0 / 0 |
| A3 KILL | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 | 0 / 0 / 0 / 0 |
| A3 restart-after-KILL | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 | 0 / 0 / 0 / 0 |
| A4 revoke | 3971 | 662 | 663 | 661 (661 / 0) | 661 | 1322 | 0 | 1 | 0 / 0 / 0 / 0 |
| A5 modeset (rerun) | 9345 | 1558 | 1558 | 1558 (1558 / 0) | 1558 | 3112 | 0 | 0 | 0 / 0 / 0 / 0 |
| A5 modeset (first run) | 9369 | 1562 | 1562 | 1562 (1562 / 0) | 1562 | 3120 | 0 | 0 | 0 / 0 / 0 / 0 |
| A6 recovery | 21590 | 3600 | 3600 | 3599 (3598 / 1) | 3598 | 7192 | 0 | 0 | 0 / 0 / 0 / 0 |

`compose` was 0 everywhere (no `--precompose`). Every `*.trace-check.err` is empty. As on earlier
pages, A6's `trace:` line says `commit=3598` while the trace has 3599 commits (`commit_err 1`,
the refused commit after `master_back`); this is a known reporting detail.

## Pictures and metadata

Ten pictures are committed under
[`pictures/`](stm32mp257-board-scenarios-2026-12-26/pictures/), with one `*.check.txt` each and
[`pictures.log`](stm32mp257-board-scenarios-2026-12-26/pictures/pictures.log). The host paths in
`pictures.log` were shortened to the base name, which is how the judge looks them up.
`python3 scripts/strip-photo-meta.py` removed one metadata segment from each
(`STRIPPED ... 1 removed`). `python3 scripts/strip-photo-meta.py --check` then printed `CLEAN`
for all ten:

```
CLEAN A1-hold-start-1.png
CLEAN A1-hold-start-2.png
CLEAN A2-hold-start-3.png
CLEAN A3-hold-start-4.png
CLEAN A3-hold-start-5.png
CLEAN A4-before-revoke-6.png
CLEAN A4-hold-start-7.png
CLEAN A5-hold-start-10.png
CLEAN A6-hold-start-8.png
CLEAN A6-hold-start-9.png
```

— observed 2026-12-26.

## End state

From [`display-restore-a5.txt`](stm32mp257-board-scenarios-2026-12-26/display-restore-a5.txt)
(the last restore, 11:42:58Z host UTC), verbatim:

```
DISPLAY-GUARD restored seatd-weston.service active
DISPLAY-GUARD restored weston-graphical-session.service active
DISPLAY-GUARD restored display-manager.service active
restore exit 0
after: display-manager active
after: weston-graphical-session active
after: seatd-weston active
harness processes: 0
compositor processes: 5
1219
```

The first restore (11:41:36Z, [`display-restore.txt`](stm32mp257-board-scenarios-2026-12-26/display-restore.txt))
printed the same lines with dmesg count 1217.

The final check at 11:43:17Z host UTC, after the work directory was removed
([`board-after.txt`](stm32mp257-board-scenarios-2026-12-26/board-after.txt)), showed:

- `display-manager active`, `weston-graphical-session active`, `seatd-weston active`;
- 0 `drm-harness` processes;
- `weston`, `weston-keyboard` and `weston-desktop-shell` running;
- the same boot id as at the start;
- `/tmp` with the same entries as before the run.

A KVM still taken a few seconds later showed Weston's launcher again (not committed; nothing in
it is evidence for a row). **Weston active at the end: yes.** — observed 2026-12-26.

No package was installed, no module loaded, and no unit enabled or disabled. The only units
stopped and started are the three display units, which are back as found. No DRM, udev, seat,
U-Boot or boot-chain setting was changed, no debugfs file was read or written, nothing was
flashed, and the board was not rebooted. The console and reset line were not used.

## Artefact directory

[`stm32mp257-board-scenarios-2026-12-26/`](stm32mp257-board-scenarios-2026-12-26/) holds:

- `scenarios/A1..A6/`: `result.txt`, harness logs, `*.trace-check`, `*.trace-check.err`, and the
  small traces (A1, A3);
- `scenarios-a5-first-run/A5/`: the first A5 run's `result.txt`, `modeset.log` and trace-check;
- `pictures/`: 10 stills, `*.check.txt`, `pictures.log` and the A5 EXPECT;
- `expect/`, `expect-a6-after/`: the EXPECT files the hook used;
- `dmesg/`: the four reads;
- `runner.txt`, `runner-a5.txt`, `relay.log`, `relay-a5.log`, `markers-*.txt`, `host-times.txt`;
- `judge.txt`, `summary.txt`;
- `display-stop*.txt`, `display-restore*.txt`, `board-before.txt`, `board-after.txt`,
  `board-harness.txt`.

Four traces were not committed because of their size: A2 `rotate.trace` (1130705 bytes),
A4 `revoke.trace`, A5 `modeset.trace` and A6 `recovery.trace` (2271842 bytes). Their sha256,
size and line count are in
[`omitted-files.sha256.txt`](stm32mp257-board-scenarios-2026-12-26/omitted-files.sha256.txt),
and the committed `*.trace-check` counts are those of the full files. The `/tmp/rg.*` path in
some files is the board's temporary work directory, which was removed. `BOARD stm32mp257f-dk` in
`summary.txt` is the repository's board label.

## Not measured

- Pictures of the A3 post-stop and restart phases (`PICTURE_ON_PHASES` not set).
- LTDC error counters that were counted but never printed (debugfs `state`, not read).
- Which mode the A5 picture shows: inferred from the timing, since both modes are 1920x1080.
- `--provoke`, `--provoke-replaced`, `--provoke-caps-changed`, `--precompose`, A6 with
  `--loss disable`.
