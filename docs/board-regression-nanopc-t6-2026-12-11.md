# Board regression run: NanoPC-T6 (RK3588, rockchip VOP2), KVM capture, observed 2026-12-11

This is the first X-05 board regression run on the FriendlyElec NanoPC-T6. It was made
with [`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass
rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md). The run used
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board. Pictures came
from the leased NanoKVM on the HDMI output, taken from the host at the board's markers.
The wrapper judged the fetched result on the host.

**Every leg of every row passed.** The baseline has no known not-PASS leg. Its header
keeps notes on weak picture evidence and on the A6 busy buffers (see "Notes").

## Portability evidence only

This run is portability evidence (SoW §5.4: the RK3588 VOP2 backend is a portability
target; SoW §10: hardware integration scenarios, structured traces and camera
verification). These runs never count toward M1, M2 or M3. M1 is the i.MX95 Linux run, M2
the i.MX95 Zephyr comparison and M3 the AM62P run. No row of this page satisfies an
acceptance condition of those milestones, and none should be cited as doing so.

Tags: **observed 2026-12-11** (seen in this run; board `date -u`, which agreed with the
host to the second), **observed 2026-12-07 / 2026-12-08** (quoted from the named earlier
page), **read from source** (file named), **inferred** (a conclusion, not seen), **not
measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `17c16d2` (`17c16d233d78`, tip of `main` that this item started from; `board-regression.sh bundle` accepts `--soc rk3588` there) | observed 2026-12-11 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1640960 bytes; `file` printed "ELF 64-bit LSB executable, ARM aarch64 ... statically linked". The copy on the board had the same sha256 | observed 2026-12-11 |
| Board | `FriendlyElec NanoPC-T6` (`/proc/device-tree/model`), Armbian 26.8.10 trixie | observed 2026-12-11 |
| Kernel | `6.18.55-current-rockchip64` (`uname -r` on the board), the same as in the RK3588 sessions of 2026-11-28 to 2026-12-08 | observed 2026-12-11 |
| DRM device | `/dev/dri/card0`, driver `rockchip` (harness `session ... driver=rockchip profile=generic`; by-path `platform-display-subsystem-card`); `card1` is `panthor` (GPU only), not used | observed 2026-12-11 |
| Output | connector 84 `HDMI-A-1`, CRTC 81, 1920x1080@60 (`clock_khz=148500`), 19 modes listed; HDMI-A-2 disconnected | observed 2026-12-11 |
| Planes | every two-planes, rotate, revoke and recovery run used planes 57 (bottom) and 63 (top), the Esmart planes, as on 2026-12-07. The kernel lease held primary 33 and overlays 45, 51, 57, 63, 69, 75 (`objects=9`) | observed 2026-12-11 |
| User | root over ssh (the lease gives root); no sudo | observed 2026-12-11 |
| Capture | the leased NanoKVM on HDMI-A-1, screenshots through its MCP tool at JPEG quality 51 then 52 (two shots back to back, the second judged), 1920x1080 | observed 2026-12-11 |
| Board time of the run of record | 22:01:00 (guard stop) to 22:20:22 UTC (work directory removed); rows 22:01:17 to 22:20:06. The board had been up 9 minutes at the first ssh | observed 2026-12-11 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh` and a marker hook were copied to one `mktemp -d` directory under `/tmp` and removed with it at the end. `/tmp` was listed before the run; afterwards it held exactly the same entries, including a directory of another project that was not touched ([`board-after.txt`](board-regression/nanopc-t6-2026-12-11/board-after.txt)) | observed 2026-12-11 |

No package was installed and no module was loaded. The board was not rebooted. No DRM,
udev, seat or boot configuration was changed, on the board or on any farm node, and vkms
was not loaded. — observed 2026-12-11 (the commands of this run, listed under "Method").

## Display state before and after

The board runs no display manager or compositor; the kernel console is on HDMI-A-1.
`display-guard.sh detect` printed nothing (exit 0); `stop` found nothing to stop and
`restore` had nothing to restore. Verbatim except that the 14 unit lines are folded
(noted in brackets) and the getty unit name is written out, observed 2026-12-11
([`display-stop.txt`](board-regression/nanopc-t6-2026-12-11/display-stop.txt),
[`display-restore.txt`](board-regression/nanopc-t6-2026-12-11/display-restore.txt)):

```
Fri Dec 11 10:01:00 PM UTC 2026
before: display-manager inactive   (and lightdm, gdm, gdm3, sddm, lxdm, xdm, greetd,
                                    weston, cage, cog, sway, plasma-kiosk, kiosk: inactive)
DISPLAY-GUARD none
stop exit 0
state file bytes: 0
HDMI-A-1 connected
modes: 19
dmesg lines: 909
```

```
Fri Dec 11 10:20:11 PM UTC 2026
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive    (and the other 13 units: inactive)
(tty1 getty unit) active
HDMI-A-1 connected
modes: 19
harness processes: 0
dmesg lines: 909
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**. No unit
was stopped (the state file was empty), so there is no `DISPLAY-GUARD restored <unit>
active` line. `systemctl is-active` showed all 14 candidate units inactive before and
after, and the tty1 getty active after. dmesg had 909 lines before and after (the run
added no kernel message). A KVM screenshot after the restore showed the tty1 console
again, as before the run. The display state after the run matches the state as found.
— observed 2026-12-11.

## Method

Read from source: `scripts/board-regression-README.md`, `scripts/board-scenarios.sh`,
`scripts/display-guard-README.md`, `scripts/picture-hook-README.md`,
[`rk3588-session-steps.md`](rk3588-session-steps.md). The commands, with the ssh
destination written as `<board>` and the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'ls -la /tmp; ...'                  # before
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'          # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh mark-hook.sh <board>:$W/
ssh <board> -- 'sh $W/display-guard.sh detect'
ssh <board> -- 'systemctl is-active ...; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'cd $W; setsid -f sh -c "sh ./board-scenarios.sh --out $W/scen --trace \
    --hold 100 --seconds 100 --pause 10 --modeset-compare drawing --device /dev/dri/card0 \
    --hook $W/mark-hook.sh $W/drm-harness > runner.txt 2>&1; ..."'
# host, at each SHOOT marker: two KVM screenshots back to back, the second kept as
#   pictures/ROW-PHASE-K.jpg and one pictures.log line written (picture-hook format)
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; ls -la /tmp'
sh scripts/board-regression.sh judge RUNDIR --board nanopc-t6 --commit 17c16d2 --date 2026-12-11 \
    --source board --capture kvm --width 1920 --height 1080 --evidence EV --out summary.txt
BOARD_RUN_BUNDLE_DATE=2026-12-11 sh scripts/board-regression.sh bundle RUNDIR --soc rk3588 \
    --name regression-rk3588 --hostname <name> --out docs/board-regression/nanopc-t6-2026-12-11/
sh scripts/board-regression.sh compare summary.txt docs/board-regression/nanopc-t6-2026-12-11.baseline
# every committed file through scripts/redact-board-log.sh (no file changed)
```

- **Marker hook.** `mark-hook.sh` (not committed; a few lines) only appended `MARK <utc>
  ROW PHASE [LABEL]` to `marks.log` and, at `hold-start` and `restart-start`, a `SHOOT
  <utc> ...` line written by a background `sleep 50`
  ([`marks.log`](board-regression/nanopc-t6-2026-12-11/marks.log)). It took no picture and
  judged nothing. The host waited for each `SHOOT` line over ssh and then took the two
  screenshots. — observed 2026-12-11.
- **Holds and KVM timing.** Every hold was 100 s (`--seconds 100`; A2 `--hold 100`, 6000
  frames; A3 `--pause 10`). The judged pictures were taken 52-54 s after their `MARK`
  (compare the `pictures.log` times with `marks.log`), as
  [`board-regression.md`](board-regression.md) §3 asks (hold 60 s or more, picture about
  50 s in, two shots, judge the second). — observed 2026-12-11.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000` (default of
  `A4_PRE_REVOKE_MS`; the log has `pre_revoke_hold ms=3000 frames=181`). The hook ignored (observed 2026-12-11)
  the `before-revoke` phase, so the judged A4 picture is the `hold-start` one after the
  revoke. — read from source (`scripts/board-scenarios.sh`) and observed 2026-12-11.
- **A first start, not of record.** The first start at 22:01Z failed at once because
  the hook file was copied without its execute bit (`mark-hook.sh: Permission denied`).
  Stopping that runner with `pkill -f` also matched the ssh command itself. The A1 master
  harness it had started (11 s in) was ended with SIGTERM, printed `VERDICT two-planes
  PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released` and exited.
  Its output was deleted, the hook was made executable, and the run of record started at
  22:01:17Z with no harness process left. It was not judged. This was an operator
  mistake, not a fault of the board or the scripts. — observed 2026-12-11.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/nanopc-t6-2026-12-11/summary.txt). Picture distances are
from the camera-check output in
[`pictures/`](board-regression/nanopc-t6-2026-12-11/pictures/).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 57,63 (bottom,top)`, 1 commit / 1 latched; lease evidence `lessee=1 connector=84 crtc=81 primary=33 ... objects=9`, observed 2026-12-11 | PASS: 2 pictures (two-planes frame with yellow border); blue distance 3.2, red 21.4, tolerance 40, observed 2026-12-11 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-11 | PASS (observed 2026-12-11) |
| A2 steady-state | PASS: 6000 frames, 3 buffers per plane, 11998 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-11 | PASS: 1 picture, rotate scene with the white bar near the middle; blue distance 3.2, red 16.9, tolerance 48, observed 2026-12-11 | PASS: 1 trace file, 35999 lines, commit 6000 latched 6000 released 11998, observed 2026-12-11 | PASS (observed 2026-12-11) |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-11 | PASS: 4 pictures (TERM and KILL holds, two restarts); blue 3.2, red 21.4 each, observed 2026-12-11 | PASS: 4 trace files ok; all four have 5 lines, commit 1 latched 1 (KILL included), observed 2026-12-11 | PASS (observed 2026-12-11) |
| A4 lease-loss | PASS: 60 frames on planes 57,63, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 1,4 released, `still_busy=-`, outputs/planes after 0, no commit after `before_revoke`, observed 2026-12-11 | PASS: 1 picture, frozen revoke frame with the bar at the left edge; blue 19.9, red 21.4, "no white frame" 3.2 and "no yellow frame" 22.3 edge checks PASS, tolerance 48, observed 2026-12-11 | PASS: 1 trace file, 1451 lines, commit 241 latched 241 released 482 device_lost 1, observed 2026-12-11 | PASS (observed 2026-12-11) |
| A5 modeset | PASS: `1920x1080@60 -> 1920x1080@50: 61 commits latched before, 5001 after the switch; 1920x1080@60 restored`, 19 modes listed, observed 2026-12-11 | PASS: 1 picture (two-planes drawing, `--modeset-compare drawing` EXPECT); blue 3.2, red 21.4, observed 2026-12-11 | PASS: 1 trace file, 30369 lines, commit 5062 latched 5062, observed 2026-12-11 | PASS (observed 2026-12-11) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=6001`, `crtc_active_end=true`, observed 2026-12-11 | PASS: 2 pictures, before (blue 3.2, red 21.4) and after the recovery (green bottom 33.5, yellow top 15.7, tolerance 40), observed 2026-12-11 | PASS: 1 trace file, 72014 lines, commit 12003 (ok 12002, err 1), latched 12002, released 24000, observed 2026-12-11 | PASS (observed 2026-12-11) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-11:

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
([`runner.txt`](board-regression/nanopc-t6-2026-12-11/runner.txt)), observed 2026-12-11:

```
A1 startup PASS host_start=2026-12-11T22:01:17Z host_end=2026-12-11T22:04:37Z host_seconds=200
A2 steady-state PASS host_start=2026-12-11T22:04:37Z host_end=2026-12-11T22:06:17Z host_seconds=100
A3 stop-restart PASS host_start=2026-12-11T22:06:17Z host_end=2026-12-11T22:13:19Z host_seconds=422
A4 lease-loss PASS host_start=2026-12-11T22:13:19Z host_end=2026-12-11T22:15:03Z host_seconds=104
A5 modeset PASS host_start=2026-12-11T22:15:03Z host_end=2026-12-11T22:16:44Z host_seconds=101
A6 display-recovery PASS host_start=2026-12-11T22:16:44Z host_end=2026-12-11T22:20:06Z host_seconds=202
runner exit status: 0
```

### Compare against the baseline

[`nanopc-t6-2026-12-11.baseline`](board-regression/nanopc-t6-2026-12-11.baseline) is the
first NanoPC-T6 baseline. It is this run's summary with a header of notes. Verbatim,
observed 2026-12-11:

```
$ sh scripts/board-regression.sh compare docs/board-regression/nanopc-t6-2026-12-11/summary.txt docs/board-regression/nanopc-t6-2026-12-11.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known not-PASS legs in the baseline: **none**. There is no earlier NanoPC-T6 baseline to
compare with.

## Compared with the earlier NanoPC-T6 scenario run

The earlier run is in [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md),
section "Board: NanoPC-T6". It was made on 2026-12-07 at commit `77e04e8f`, with 30 s
holds and pictures taken by hand 21-22 s into each hold, without the wrapper. A4 was
re-run on 2026-12-08 at `70eb9fd8`.

| Row | 2026-12-07 (observed 2026-12-07; A4 re-run observed 2026-12-08) | 2026-12-11 at `17c16d2` (observed 2026-12-11) | Difference |
| --- | --- | --- | --- |
| row A1 | PASS; master picture FAIL (kernel console shown), kernel-lease picture PASS | PASS / PASS / PASS | both pictures now show the two-planes frame. The shots were taken about 52 s in instead of 21 s. The KVM lag explains the old FAIL: inferred, not measured |
| row A2 | PASS, 1800 frames, picture PASS | PASS, 6000 frames (longer hold), picture PASS | hold length only (observed 2026-12-07 and 2026-12-11) |
| row A3 | PASS; restart pictures FAIL (console shown); KILL trace header only | PASS; all 4 pictures PASS; KILL trace 5 lines (commit 1, latched 1) | pictures as for A1. The KILL trace now holds the commit made before the kill, as on the RPi4 (2026-12-08) and RPi5 (2026-12-11); cause not measured |
| row A4 | FAIL on 2026-12-07 (revoke release check); PASS on the 2026-12-08 re-run (60 commits, buffers 3 and 6 released, no picture verdict) | PASS; 241 commits including the 3000 ms pre-revoke hold; buffers 1 and 4 released; picture PASS | the 2026-12-08 page reads the 2026-12-07 FAIL as a harness regression fixed by `70eb9fd8`. Which buffer ids are released depends on the frame count at the revoke (inferred) |
| row A5 | PASS, 1501 after the switch, picture PASS | PASS, 5001 after the switch, picture PASS | hold length only; same mode pair |
| row A6 | PASS; after-picture FAIL (old picture still shown) | PASS; after-picture PASS (green/yellow) | the after-recovery scene is now seen 52 s into its hold. KVM lag is the likely cause of the old FAIL: inferred |

Kernel, connector, CRTC, planes 57/63 and the A5 mode pair are the same on both dates.
Under this page's capture timing, none of the 2026-12-07 picture FAILs came back.
— observed 2026-12-11 compared with observed 2026-12-07.

## Notes

- **Stale pictures can still pass.** The two-planes, modeset-drawing and A6-before
  scenes share the blue bottom and red top colours, and their judged screenshots are
  byte-identical (same sha256 in
  [`omitted-files.sha256.txt`](board-regression/nanopc-t6-2026-12-11/omitted-files.sha256.txt)).
  So the A1, A3, A5 and A6-before picture PASS verdicts say the colours were right, not
  that the frame was this row's own. The A2 (rotate bars), A4 (frozen revoke frame with
  the bar at the left edge, after the A3 restart drew no bars) and A6-after (green/yellow)
  pictures show scenes of their own row, 52-54 s after their marker, so the KVM lag was
  below about 52 s on those holds. — observed 2026-12-11; the weak-evidence reading is
  inferred, as on the RPi5 page of 2026-12-11.
- **Smallest picture margin: A6-after green**, distance 33.5 against tolerance 40. The
  KVM measured (26, 224, 17) against the EXPECT (16, 192, 16). The red top plane reads
  (210, 0, 14) in every two-planes picture, about 14 below full scale, as the 2026-11-30
  commit session saw on this KVM. — observed 2026-12-11; the 2026-11-30 reading is from
  [`rk3588-vop2-session-commit-2026-11-30.md`](rk3588-vop2-session-commit-2026-11-30.md).
- **KVM frame border.** Each two-planes and A6 screenshot has a light grey border about
  8 px wide around the edge. The A2 and A4 screenshots do not. Camera-check samples
  regions inside the frame and is not affected. The cause is not measured. — observed
  2026-12-11.
- **A6 passes the log leg with `still_busy=5,6`.** The row judges buffer release by
  `not_released`, and `not_released=-` (read from source, `scripts/board-scenarios.sh`).
  The engine still reports the two on-screen buffers busy after the master loss, which
  is the behaviour plan #454 is about. — observed 2026-12-11.
- **A4 `VERDICT` and trace counts differ by the pre-revoke hold.** `VERDICT revoke PASS 60
  frames ...` while the trace has 241 commits (60 before `before_revoke` plus the 181
  frames of the hold). The runner's comparison accounts for the hold. — observed
  2026-12-11; read from source (`scripts/board-scenarios.sh` header).

## Result directory

[`board-regression/nanopc-t6-2026-12-11/`](board-regression/nanopc-t6-2026-12-11/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the
  (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary);
- `runner.txt` (runner stdout and exit status), `marks.log` (the marker hook's lines);
- `display-stop.txt`, `display-restore.txt`, `board-after.txt` (`/tmp` after cleanup);
- `pictures/pictures.log` (picture-hook format, one line per judged picture) and the
  camera-check output of each picture (`*.check.txt`);
- the bundle
  [`scenarios-2026-12-11-regression-rk3588.txt`](board-regression/nanopc-t6-2026-12-11/scenarios-2026-12-11-regression-rk3588.txt),
  with every row's `result.txt`, kernel `6.18.55-current-rockchip64` and a relative
  command line (`board-regression.sh bundle --soc rk3588`, exit 0; its own scrub and
  secrets check passed).

These files were not committed because of their size: `A2/rotate.trace`,
`A5/modeset.log`, `A5/modeset.trace`, `A6/recovery.log` and `A6/recovery.trace` (each
over 300 kB), and the 11 judged KVM JPEGs. Their sha256, sizes and line counts are in
[`omitted-files.sha256.txt`](board-regression/nanopc-t6-2026-12-11/omitted-files.sha256.txt).
The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/nanopc-t6-2026-12-11/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. Every committed file passed
through `scripts/redact-board-log.sh` unchanged, and `scripts/check-no-board-secrets.sh`
over the files of the directory printed clean. — observed 2026-12-11.

## Defects seen (described, not fixed)

- None in the board, the harness or the scripts in this run. The one failed start was an
  operator mistake (see "Method"). — observed 2026-12-11.
- **`--capture kvm` with a host-side capture still needs a hand-made `pictures.log`.**
  `picture-hook.sh` runs on the board and cannot reach the KVM, so the pictures were
  taken from the host at `SHOOT` markers, as on the RPi5 on 2026-12-11. A host-side
  marker-follower is not in the repository. — observed 2026-12-11; read from source
  (`scripts/picture-hook-README.md`, `scripts/board-regression-README.md`).
