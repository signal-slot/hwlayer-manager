# Board regression run: NanoPC-T6 (RK3588, rockchip VOP2), KVM capture, observed 2026-12-12

This is the second X-05 board regression run on the FriendlyElec NanoPC-T6, a rerun at
the tip of `main` (`bc39696`) after the first run of 2026-12-11 at `17c16d2`
([`board-regression-nanopc-t6-2026-12-11.md`](board-regression-nanopc-t6-2026-12-11.md),
not edited). It was made with [`scripts/board-regression.sh`](../scripts/board-regression.sh)
(method and pass rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md), with
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board. Pictures came
from the leased NanoKVM on the HDMI output, taken from the host at the board's markers.
The wrapper judged the fetched result on the host.

**Every leg of every row passed, and the compare against the 2026-12-11 baseline printed
`SAME`.** So there is no CHANGED line to explain (see "Compared with the 2026-12-11
baseline"). The new baseline has no known not-PASS leg.

## Portability evidence only

This run is portability evidence (SoW §5.4: the RK3588 VOP2 backend is a portability
target; SoW §10: hardware integration scenarios, structured traces and camera
verification). These runs never count toward M1, M2 or M3. M1 is the i.MX95 Linux run, M2
the i.MX95 Zephyr comparison and M3 the AM62P run. No row of this page satisfies an
acceptance condition of those milestones, and none should be cited as doing so.

Tags: **observed 2026-12-12** (seen in this run; board `date -u` and host `date -u`
agreed to the second at the end of the run), **observed 2026-12-11** (quoted from the
named earlier page), **read from source** (file or diff named), **inferred** (a
conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `bc39696` (`bc39696a6fed`, tip of `main` that this item started from; 136 commits after `17c16d2`) | observed 2026-12-12 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1743624 bytes (1640960 on 2026-12-11), sha256 `a73b1687bac1...` ; `file` printed "ELF 64-bit LSB executable, ARM aarch64 ... statically linked". The copy on the board had the same sha256 | observed 2026-12-12 |
| Board | `FriendlyElec NanoPC-T6`, Armbian, same image as on 2026-12-11 (uptime 3 h 30 min at the first ssh, so no reboot since the earlier run's day) | observed 2026-12-12 |
| Kernel | `6.18.55-current-rockchip64` (`uname -r` on the board), the same as on 2026-12-11 | observed 2026-12-12 |
| DRM device | `/dev/dri/card0`, driver `rockchip` (harness `session ... driver=rockchip profile=generic`); `card1` is `panthor` (GPU only), not used | observed 2026-12-12 |
| Output | connector 84 `HDMI-A-1`, CRTC 81, 1920x1080@60 (`clock_khz=148500`), 19 modes listed | observed 2026-12-12 |
| Planes | every two-planes, rotate, revoke and recovery run used planes 57 (bottom) and 63 (top). The kernel lease held primary 33 and overlays 45, 51, 57, 63, 69, 75 (`objects=9`) | observed 2026-12-12 |
| User | root over ssh (the lease gives root) | observed 2026-12-12 |
| Capture | the leased NanoKVM on HDMI-A-1, two screenshots back to back through its MCP tool at JPEG quality 51 then 52, the second kept and judged, 1920x1080 | observed 2026-12-12 |
| Board time of the run of record | 13:14:04 (guard stop) to 13:33:26 UTC (work directory removed); rows 13:14:07 to 13:32:56 | observed 2026-12-12 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh` and a marker hook were copied to one `mktemp -d` directory under `/tmp` and removed with it. See "Notes" for a directory of an earlier attempt that was found there and left alone ([`board-after.txt`](board-regression/nanopc-t6-2026-12-12/board-after.txt)) | observed 2026-12-12 |

No package was installed and no module was loaded. The board was not rebooted and the
power plug and the serial console were not used (they were leased but not needed: the
board stayed up and answered ssh throughout). No DRM, udev, seat or boot configuration
was changed, on the board or on any farm node, and vkms was not loaded.
— observed 2026-12-12 (the commands of this run, listed under "Method").

## Display state before and after

As on 2026-12-11 the board runs no display manager or compositor; the kernel console is
on HDMI-A-1. `display-guard.sh detect` printed nothing (exit 0), `stop` found nothing
to stop and `restore` had nothing to restore. Verbatim, observed 2026-12-12
([`display-stop.txt`](board-regression/nanopc-t6-2026-12-12/display-stop.txt),
[`display-restore.txt`](board-regression/nanopc-t6-2026-12-12/display-restore.txt)):

```
Sat Dec 12 01:14:04 PM UTC 2026
DISPLAY-GUARD none
stop exit 0
```

```
Sat Dec 12 01:32:58 PM UTC 2026
DISPLAY-GUARD none
restore exit 0
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**. No unit
was stopped (the state file was empty), so there is no `DISPLAY-GUARD restored <unit>
active` line. After the restore `systemctl is-active` showed all 16 candidate units
(display-manager, gdm, gdm3, lightdm, sddm, lxdm, xdm, greetd, weston-graphical-session,
weston, cage, cog, sway, plasma-kiosk, kiosk, seatd-weston) inactive, which is how they
were found, and the tty1 getty active; no harness process was left (`pgrep -c` 0). The
display manager is therefore "back up" in the only sense that applies here: there is none
on this board. `scripts/display-guard.sh` now also lists `weston-graphical-session` and
`seatd-weston` (commit `fca5547d`); both were inactive. The display state after the run
matches the state as found. — observed 2026-12-12. A screenshot after the restore was not
taken; the last screenshot was the A6 after-recovery frame. — not measured.

## Method

Read from source: `scripts/board-regression-README.md` (including the 2026-12-12 note
that `bundle --out` must exist and that `RUNDIR/kernel` holds the kernel line),
`scripts/board-scenarios.sh`, `scripts/display-guard-README.md`,
`scripts/picture-hook-README.md`, and the 2026-12-11 page's method. The commands, with
the ssh destination written as `<board>` and the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'          # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh mark-hook.sh <board>:$W/
ssh <board> -- 'sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'cd $W; setsid -f sh -c "sh ./board-scenarios.sh --out $W/scen --trace \
    --hold 100 --seconds 100 --pause 10 --modeset-compare drawing --device /dev/dri/card0 \
    --hook $W/mark-hook.sh $W/drm-harness > runner.txt 2>&1; ..."'
# host, at each SHOOT marker: two KVM screenshots back to back, the second kept as
#   pictures/ROW-PHASE-K.jpg and one pictures.log line written (picture-hook format)
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; ls -la /tmp'
sh scripts/board-regression.sh judge RUNDIR --board nanopc-t6 --commit bc39696 --date 2026-12-12 \
    --source board --capture kvm --width 1920 --height 1080 --evidence EV --out summary.txt
BOARD_RUN_BUNDLE_DATE=2026-12-12 sh scripts/board-regression.sh bundle RUNDIR --soc rk3588 \
    --name regression-rk3588 --hostname <name> --out docs/board-regression/nanopc-t6-2026-12-12/
sh scripts/board-regression.sh compare summary.txt docs/board-regression/nanopc-t6-2026-12-11.baseline
```

- **Marker hook.** `mark-hook.sh` (not committed; the same few lines as on 2026-12-11)
  only appended `MARK <utc> ROW PHASE [LABEL]` to `marks.log` and, at `hold-start` and
  `restart-start`, a `SHOOT` line written by a background `sleep 50`
  ([`marks.log`](board-regression/nanopc-t6-2026-12-12/marks.log)). The host polled over
  ssh for each `SHOOT` line and then took the two screenshots. — observed 2026-12-12.
- **Holds and KVM timing.** Every hold was 100 s (A2 `--hold 100`, 6000 frames; A3 (observed 2026-12-12)
  `--pause 10`). The `pictures.log` times are 55-59 s after the matching `MARK` (the
  `SHOOT` line is at +50 s, then two screenshots and the copy), as
  [`board-regression.md`](board-regression.md) §3 asks (hold 60 s or more, picture about
  50 s in, two shots, judge the second). — observed 2026-12-12.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`
  (`pre_revoke_hold ms=3000 frames=181`); the hook ignored `before-revoke`, so the judged (observed 2026-12-12)
  A4 picture is the `hold-start` one after the revoke, as on 2026-12-11. — read from
  source (`scripts/board-scenarios.sh`) and observed 2026-12-12.
- **No failed start this time.** The run of record was the first start of this run, at
  13:14:07Z. — observed 2026-12-12.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/nanopc-t6-2026-12-12/summary.txt). Picture distances are
from the camera-check output in
[`pictures/`](board-regression/nanopc-t6-2026-12-12/pictures/).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 57,63 (bottom,top)`, 1 commit / 1 latched; lease evidence `lessee=1 connector=84 crtc=81 primary=33 ... objects=9`, observed 2026-12-12 | PASS: 2 pictures (two-planes frame with yellow border); blue distance 3.2, red 21.4, tolerance 40, observed 2026-12-12 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-12 | PASS (observed 2026-12-12) |
| A2 steady-state | PASS: 6000 frames, 3 buffers per plane, 11998 releases in order, 0 dropped, 6 missed vblanks, observed 2026-12-12 | PASS: 1 picture, rotate scene with the white bar near the left of the top plane; blue distance 3.2, red 21.3, tolerance 48, observed 2026-12-12 | PASS: 1 trace file, 35999 lines, commit 6000 latched 6000 released 11998, observed 2026-12-12 | PASS (observed 2026-12-12) |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-12 | PASS: 4 pictures (TERM and KILL holds, two restarts); blue 3.2, red 21.4 each, observed 2026-12-12 | PASS: 4 trace files ok; all four have 5 lines, commit 1 latched 1 (KILL included), observed 2026-12-12 | PASS (observed 2026-12-12) |
| A4 lease-loss | PASS: 60 frames on planes 57,63, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 1,4 released, `still_busy=-`, outputs/planes after 0, no commit after `before_revoke`, observed 2026-12-12 | PASS: 1 picture, frozen revoke frame with the bar at the left edge; blue 19.9, red 21.4, "no white frame" 3.2 and "no yellow frame" 22.3 edge checks PASS, tolerance 48, observed 2026-12-12 | PASS: 1 trace file, 1451 lines, commit 241 latched 241 released 482 device_lost 1, observed 2026-12-12 | PASS (observed 2026-12-12) |
| A5 modeset | PASS: `1920x1080@60 -> 1920x1080@50: 60 commits latched before, 5001 after the switch; 1920x1080@60 restored`, 19 modes listed, observed 2026-12-12 | PASS: 1 picture (two-planes drawing, `--modeset-compare drawing` EXPECT); blue 3.2, red 21.4, observed 2026-12-12 | PASS: 1 trace file, 30363 lines, commit 5061 latched 5061, observed 2026-12-12 | PASS (observed 2026-12-12) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=6001`, `crtc_active_end=true`, observed 2026-12-12 | PASS: 2 pictures, before (blue 3.2, red 21.4) and after the recovery (green bottom 33.5, yellow top 15.7, tolerance 40), observed 2026-12-12 | PASS: 1 trace file, 72014 lines, commit 12002 latched 12002 released 24000, observed 2026-12-12 | PASS (observed 2026-12-12) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-12:

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=PASS trace=PASS row=PASS
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=PASS trace=PASS row=PASS
ROW A5 log=PASS picture=PASS trace=PASS row=PASS
ROW A6 log=PASS picture=PASS trace=PASS row=PASS
judge exit 0
```

The runner summary, verbatim
([`runner.txt`](board-regression/nanopc-t6-2026-12-12/runner.txt)), observed 2026-12-12:

```
A1 startup PASS host_start=2026-12-12T13:14:07Z host_end=2026-12-12T13:17:27Z host_seconds=200
A2 steady-state PASS host_start=2026-12-12T13:17:27Z host_end=2026-12-12T13:19:08Z host_seconds=101
A3 stop-restart PASS host_start=2026-12-12T13:19:08Z host_end=2026-12-12T13:26:09Z host_seconds=421
A4 lease-loss PASS host_start=2026-12-12T13:26:09Z host_end=2026-12-12T13:27:53Z host_seconds=104
A5 modeset PASS host_start=2026-12-12T13:27:53Z host_end=2026-12-12T13:29:35Z host_seconds=102
A6 display-recovery PASS host_start=2026-12-12T13:29:35Z host_end=2026-12-12T13:32:56Z host_seconds=201
runner exit status: 0
```

### Compared with the 2026-12-11 baseline

Verbatim, observed 2026-12-12:

```
$ sh scripts/board-regression.sh compare docs/board-regression/nanopc-t6-2026-12-12/summary.txt docs/board-regression/nanopc-t6-2026-12-11.baseline
SAME: the summary matches the baseline
compare exit 0
```

[`nanopc-t6-2026-12-12.baseline`](board-regression/nanopc-t6-2026-12-12.baseline) is this
run's summary with a header of notes (the same notes as the 2026-12-11 baseline, which
all still hold). It compares `SAME` with the old baseline and with itself. Known
not-PASS legs: **none**.

## Compared with the 2026-12-11 baseline: commits since `17c16d2`

The compare printed no CHANGED line, so no verdict needs a cause. The 136 commits of
`git log 17c16d2..HEAD` are still listed by what they could do to A1-A6, as the plan
asked. Whether `board-scenarios.sh`, `board-regression.sh` and `scenario-report.py`
changed: no commit since `17c16d2` touches them (`git diff --stat 17c16d2..HEAD --
scripts/board-scenarios.sh scripts/board-regression.sh scripts/scenario-report.py`
printed nothing). — read from source, observed 2026-12-12 (the SAME compare agrees).

| Commit | What it touches | Effect on A1-A6 | Tag |
| --- | --- | --- | --- |
| `e138d6f6`, `7829dc43`, `476a7b53`, `bfe6b44e` | drm-harness fence scenarios F1-F4, bad-fd cases, verdict logic, source decision rule, plus option parsing in `tools/drm-harness/src/main.rs` and a one-line change in `trace.rs`. This is why the harness binary grew from 1640960 to 1743624 bytes | none seen: F1-F4 are not run by `all` or by A1-A6; rows A1-A6 passed with the same legs and the same counts of events | read from source (diffs), observed 2026-12-12 (rows PASS, SAME) |
| `fda237d4` | accepts `--soc rk3572` in `board-regression.sh bundle`, `board-run-bundle.sh`, `drm-dmesg-scan.py` | none for a judge; the bundle step with `--soc rk3588` ran as before | read from source, observed 2026-12-12 |
| `6fa57650`, `fca5547d` | `display-guard.sh`: no-systemd record, `weston-graphical-session` and `seatd-weston` in the list, restore order reversed | none: this board has systemd and no listed unit was active (`DISPLAY-GUARD none` both ways) | observed 2026-12-12 |
| `5ebeee4d`, `ac919e20` and other doc, test-comment and checker commits (`check-*`, Zephyr, AM62P, RPi5, STM32 pages) | docs, comments, host checks, other boards' tooling | none; they do not build into the harness | read from source (file lists) |

`release-fence-host` (the `OUT_FENCE_PTR` release-fd handoff in `crates/composition-drm`
and `tools/drm-harness`) had not landed in the tip this run started from. This run
therefore says nothing about it. — read from source (`git log 17c16d2..HEAD -- tools/drm-harness
crates/composition-drm` lists only the six commits above).

Small differences in counts, none of them a verdict change and none seen by `compare`
(which compares only the PASS/FAIL lines):

| Item | 2026-12-11 (observed 2026-12-11) | 2026-12-12 (observed 2026-12-12) | Reading |
| --- | --- | --- | --- |
| missed vblanks in A2 | 0 | 6 | the row passes with 6 of 6000 frames; the harness reports the count and does not judge it. Cause not measured; timing noise on the board's scheduling is the likely cause (inferred) |
| commits before the A5 switch | 61 | 60 | the count depends on when the switch fires within the 100 s hold (inferred); `after the switch` is 5001 on both days |
| trace lines of A5 and A6 | 30369, 72014 | 30363, 72014 | A5 follows from 60 against 61 commits, six lines per commit (inferred from the trace counts) |
| judged picture of A2 | bar near the middle | bar left of the top plane's middle | the bars move; the picture depends on when the shot is taken, as the baseline notes say |
| first screenshot after a `SHOOT`, A1 | not recorded | the first shot of the first pair (before the A1 master hold) showed the kernel console; the second was live. On every later pair the two shots were the same frame | observed 2026-12-12; this is the stale-frame behaviour of this KVM named in `picture-hook-README.md` |

Everything else of A1-A6 (buffer ids, plane ids, A4 buffers 1 and 4, A6 `still_busy=5,6`,
`relatched=6001`, picture distances 3.2/21.4, A6-after 33.5/15.7) is identical to
2026-12-11. — observed 2026-12-12 compared with observed 2026-12-11.

## Notes

- **A directory of an earlier attempt was on the board.** At the first ssh `/tmp` held
  `rg.mfAvAO` (created 12:49 UTC, files `drm-harness` of the same size, `board-scenarios.sh`,
  `display-guard.sh`, `mark-hook.sh`, `marks.log`, `runner.txt`, `scen/`). Its `runner.txt`
  shows A1-A6 `PASS` at the runner level with host times 12:49:37Z-13:08:26Z and exit
  status 0. Its host side (pictures, judge) is not in any file available to this run, so
  it is **not judged and not part of this page**; it was neither used nor removed (it is
  not this run's) and is still there. It is an earlier run of this item on the same board,
  not another project's, judging by its contents; that is inferred. — observed 2026-12-12.
- **Stale pictures can still pass.** As on 2026-12-11, the two-planes, modeset-drawing and
  A6-before scenes share the blue and red colours and their judged screenshots are
  byte-identical (same sha256 in
  [`omitted-files.sha256.txt`](board-regression/nanopc-t6-2026-12-12/omitted-files.sha256.txt)),
  and are byte-identical to the 2026-12-11 ones too. So the A1, A3, A5 and A6-before
  picture PASS verdicts say the colours were right, not that the frame was this row's own.
  The A2 (rotate bars), A4 (frozen revoke frame, bar at the left edge) and A6-after
  (green/yellow) screenshots show scenes of their own row. — observed 2026-12-12.
- **Smallest picture margin: A6-after green**, distance 33.5 against tolerance 40, the
  same value as on 2026-12-11. — observed 2026-12-12.
- **KVM frame border.** The two-planes and A6 screenshots show a light grey border about
  8 px wide; the A2 and A4 ones do not. Cause not measured. — observed 2026-12-12.
- **A6 passes the log leg with `still_busy=5,6`.** The row judges buffer release by
  `not_released` (read from source, `scripts/board-scenarios.sh`); the two on-screen
  buffers are still reported busy after the master loss, the behaviour plan #454 is
  about. — observed 2026-12-12.
- **A4 `VERDICT` and trace counts differ by the pre-revoke hold:** `VERDICT revoke PASS
  60 frames` against 241 commits (60 plus the 181 frames of the 3000 ms hold). — observed (observed 2026-12-12)
  2026-12-12.
- **dmesg.** The kernel log had 887 lines after the run; it was not counted before it, so
  no growth can be stated. — observed 2026-12-12 (after); before not measured.

## Result directory

[`board-regression/nanopc-t6-2026-12-12/`](board-regression/nanopc-t6-2026-12-12/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the
  (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary), `runner.txt`, `marks.log`;
- `display-stop.txt`, `display-restore.txt`, `board-after.txt` (`/tmp` after cleanup);
- `pictures/pictures.log` and the camera-check output of each picture (`*.check.txt`);
- the bundle
  [`scenarios-2026-12-12-regression-rk3588.txt`](board-regression/nanopc-t6-2026-12-12/scenarios-2026-12-12-regression-rk3588.txt),
  kernel `6.18.55-current-rockchip64` (`board-regression.sh bundle --soc rk3588`, exit 0;
  its own scrub and secrets check passed).

Not committed because of their size: `A2/rotate.trace`, `A5/modeset.log`,
`A5/modeset.trace`, `A6/recovery.log` and `A6/recovery.trace` (each over 300 kB), and the
11 judged KVM JPEGs. Their sha256, sizes and line counts are in
`omitted-files.sha256.txt`. The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/nanopc-t6-2026-12-12/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. Every file, committed or
omitted, was passed through `scripts/redact-board-log.sh` and came out unchanged, and
`scripts/check-no-board-secrets.sh` over the folder printed clean. — observed 2026-12-12.

## Defects seen (described, not fixed)

- None in the board, the harness or the scripts in this run. — observed 2026-12-12.
- **A host-side `pictures.log` is still hand-made.** `picture-hook.sh` runs on the board
  and cannot reach the KVM, so the pictures were taken from the host at `SHOOT` markers
  and the `pictures.log` lines written by a host helper that is not in the repository
  (as on 2026-12-11). — observed 2026-12-12; read from source
  (`scripts/picture-hook-README.md`, `scripts/board-regression-README.md`).
- **The A2 `missed vblanks` count is reported but not judged by any leg.** Six on this
  run, zero on 2026-12-11, both PASS. Reported for the planner, not changed.
  — read from source (`scripts/board-scenarios.sh` A2 verdict), observed 2026-12-12.
