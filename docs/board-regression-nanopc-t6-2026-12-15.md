# Board regression run: NanoPC-T6 (RK3588, rockchip VOP2), KVM capture, observed 2026-12-15

This is the third X-05 board regression run on the FriendlyElec NanoPC-T6, a rerun at
the integration tip `b62f140` after the run of 2026-12-12 at `bc39696`
([`board-regression-nanopc-t6-2026-12-12.md`](board-regression-nanopc-t6-2026-12-12.md),
not edited). Its purpose is to check the commits to `crates/composition-drm` and
`crates/composition-fd` since `bc39696` (listed under "Commits checked"). It was made with
[`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass rule:
[`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md), with
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board. Pictures came
from the leased NanoKVM on the HDMI output, taken from the host at the board's markers.
The wrapper judged the fetched result on the host.

**Every leg of every row passed, and the compare against the 2026-12-12 baseline printed
`SAME`.** No log, trace or picture leg changed, so no regression is recorded and no fix
item is needed (see "Compared with the 2026-12-12 baseline"). The new baseline has no
known not-PASS leg.

## Portability evidence only

This run is portability evidence (SoW §5.4: the RK3588 VOP2 backend is a portability
target; SoW §10: hardware integration scenarios, structured traces and camera
verification). These runs never count toward M1, M2 or M3. M1 is the i.MX95 Linux run, M2
the i.MX95 Zephyr comparison and M3 the AM62P run. No row of this page satisfies an
acceptance condition of those milestones, and none should be cited as doing so.

Tags: **observed 2026-12-15** (seen in this run; board `date -u` and host `date -u`
agreed to the second at the end of the run), **observed 2026-12-12** (quoted from the
named earlier page or its bundle), **read from source** (file or diff named),
**inferred** (a conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `b62f140` (`b62f1405429b`, the integration tip this item started from; 398 commits after `bc39696`) | observed 2026-12-15 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1941632 bytes (1743624 on 2026-12-12), sha256 `35f3620dcd418f7cf6c9bd9d07bbd1e60d8a3b327d816c8dddc23abc3a5dd36e`; `file` printed "ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked". The copy on the board had the same sha256 (`sha256sum` on the board) | observed 2026-12-15 |
| Board | `FriendlyElec NanoPC-T6` (`/proc/device-tree/model`), Armbian, same image as on 2026-12-12; uptime 8 h 08 min at the first ssh (booted 2026-12-14 21:08 UTC, so rebooted since 2026-12-12, not by this run) ([`board-before.txt`](board-regression/nanopc-t6-2026-12-15/board-before.txt)) | observed 2026-12-15 |
| Kernel | `6.18.55-current-rockchip64` (`uname -r` on the board), the same as on 2026-12-12 | observed 2026-12-15 |
| DRM device | `/dev/dri/card0`, driver `rockchip-drm` (sysfs; harness `session ... driver=rockchip profile=generic`); `card1` is `panthor` (GPU only), not used. No process had `/dev/dri` open before the run | observed 2026-12-15 |
| Output | connector 84 `HDMI-A-1` connected, CRTC 81, 1920x1080@60 (`clock_khz=148500`), 19 modes listed; `HDMI-A-2` disconnected | observed 2026-12-15 |
| Planes | every two-planes, rotate, revoke and recovery run used planes 57 (bottom) and 63 (top). The kernel lease held primary 33 and overlays 45, 51, 57, 63, 69, 75 (`objects=9`). Every plane reports `zpos=0..7` (a range, not a Boolean) | observed 2026-12-15 |
| User | root over ssh (the lease gives root) | observed 2026-12-15 |
| Capture | the leased NanoKVM on HDMI-A-1, two screenshots back to back through its MCP tool (`cube_screenshot`) at JPEG quality 51 then 52, the second kept and judged, 1920x1080 | observed 2026-12-15 |
| Board time of the run of record | 10:03:03 (guard stop) to 10:22:32 UTC (work directory removed); rows 10:03:23 to 10:22:12 | observed 2026-12-15 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh` and a marker hook were copied to one `mktemp -d` directory under `/tmp` and removed with it; `/tmp` held no earlier `rg.*` directory before the run and none after ([`board-after.txt`](board-regression/nanopc-t6-2026-12-15/board-after.txt)) | observed 2026-12-15 |

No package was installed and no module was loaded. The board was not rebooted; the
serial console was leased but not used (the board answered ssh throughout) and the power
plug was not leased. No DRM, udev, seat or boot configuration was changed, on the board or
on any farm node, and vkms was not loaded. — observed 2026-12-15 (the commands of this
run, listed under "Method").

## Display state before and after

As on 2026-12-12 the board runs no display manager or compositor; the kernel console is
on HDMI-A-1 (the first screenshot before the run showed kernel log lines on the console).
`display-guard.sh detect` printed nothing (exit 0), `stop` found nothing to stop and
`restore` had nothing to restore. Verbatim, observed 2026-12-15
([`display-stop.txt`](board-regression/nanopc-t6-2026-12-15/display-stop.txt),
[`display-restore.txt`](board-regression/nanopc-t6-2026-12-15/display-restore.txt)):

```
Tue Dec 15 10:03:03 AM UTC 2026
detect exit 0 (printed nothing)
DISPLAY-GUARD none
stop exit 0
```

```
Tue Dec 15 10:22:16 AM UTC 2026
DISPLAY-GUARD none
restore exit 0
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**, with no
`restore-failed`. No unit was stopped (the state file was empty, 0 bytes), so there is no
`DISPLAY-GUARD restored <unit> active` line. After the restore `systemctl is-active`
showed all 16 candidate units (display-manager, gdm, gdm3, lightdm, sddm, lxdm, xdm,
greetd, weston-graphical-session, weston, cage, cog, sway, plasma-kiosk, kiosk,
seatd-weston) inactive, which is how they were found, and the tty1 getty active; no
harness process was left (`pgrep -c` 0). The display server is therefore "running again"
in the only sense that applies here: there is none on this board, and the console on
tty1 is back as it was. — observed 2026-12-15. A screenshot after the restore was not
taken; the last screenshot was the A6 after-recovery frame. — not measured.

`dmesg` had 1301 lines before the run (10:02:58 UTC) and 1301 after the restore: the
run added no kernel log line. — observed 2026-12-15.

## Method

Read from source: `scripts/board-regression-README.md`, `scripts/board-scenarios.sh`,
`scripts/display-guard-README.md`, `scripts/picture-hook-README.md`, and the 2026-12-12
page's method, which this run repeats. The commands, with the ssh destination written as
`<board>` and the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'          # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh mark-hook.sh <board>:$W/
ssh <board> -- 'sha256sum $W/drm-harness'
ssh <board> -- 'sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'cd $W; setsid -f sh -c "sh ./board-scenarios.sh --out $W/scen --trace \
    --hold 100 --seconds 100 --pause 10 --modeset-compare drawing --device /dev/dri/card0 \
    --hook $W/mark-hook.sh $W/drm-harness > runner.txt 2>&1; ..."'
# host, at each SHOOT marker: two KVM screenshots back to back, the second kept as
#   pictures/ROW-PHASE-K.jpg and one pictures.log line written (picture-hook format)
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; ls -la /tmp'
sh scripts/board-regression.sh judge RUNDIR --board nanopc-t6 --commit b62f140 --date 2026-12-15 \
    --source board --capture kvm --width 1920 --height 1080 --evidence EV --out summary.txt
mkdir -p docs/board-regression/nanopc-t6-2026-12-15
BOARD_RUN_BUNDLE_DATE=2026-12-15 sh scripts/board-regression.sh bundle RUNDIR --soc rk3588 \
    --name regression-rk3588 --hostname <name> --out docs/board-regression/nanopc-t6-2026-12-15/
sh scripts/board-regression.sh compare docs/board-regression/nanopc-t6-2026-12-15/summary.txt \
    docs/board-regression/nanopc-t6-2026-12-12.baseline
```

- **Corners and EXPECT.** As on 2026-12-12: capture `kvm`, so `--panel full --rotation 0`
  and the wrapper's own EXPECT set (`scenario-expect.py`, A5 with
  `--modeset-compare drawing`); no `--corners`, no `RUNDIR/expect`, no colours file.
  — read from source (`scripts/board-regression-README.md`), observed 2026-12-15.
- **Marker hook.** `mark-hook.sh` (not committed; the same few lines as on 2026-12-12)
  only appended `MARK <utc> ROW PHASE [LABEL]` to `marks.log` and, at `hold-start` and
  `restart-start`, a `SHOOT` line written by a background `sleep 50`
  ([`marks.log`](board-regression/nanopc-t6-2026-12-15/marks.log)). The host polled over
  ssh for each `SHOOT` line and then took the two screenshots. — observed 2026-12-15.
- **Holds and KVM timing.** Every hold was 100 s (A2 `--hold 100`, 6000 frames; A3
  `--pause 10`). The `pictures.log` times are 55-59 s after the matching `MARK` (the
  `SHOOT` line is at +50 s, then the ssh poll, two screenshots and the copy), as
  [`board-regression.md`](board-regression.md) §3 asks (hold 60 s or more, picture about
  50 s in, two shots, judge the second). — observed 2026-12-15.
- **KVM frames.** The KVM gave a frame on every call; no retry beyond the usual second
  shot was needed. As on 2026-12-12 only the very first shot of the run was stale (it
  showed the kernel console before the A1 master hold); on every later pair both shots
  showed the row's scene. — observed 2026-12-15.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`; the hook
  ignored `before-revoke`, so the judged A4 picture is the `hold-start` one after the
  revoke, as on 2026-12-12. — read from source (`scripts/board-scenarios.sh`) and
  observed 2026-12-15.
- **One failed start before the run of record.** The first start (10:03:05 UTC) failed
  at the first hook call: `./board-scenarios.sh: 382: .../mark-hook.sh: Permission
  denied` (the hook had been copied without the execute bit). The runner was stopped,
  and the A1 master harness, which was holding, was sent SIGTERM after 13.5 s; it ended
  with `VERDICT two-planes PASS 2 buffers on planes 57,63 (bottom,top); stopped by SIGTERM
  or SIGINT during the hold, buffers released` and `trace lines=5 failed=0`. Its files were
  moved aside, the hook made executable, and the run of record started at 10:03:23 UTC
  in a fresh `scen` directory. That aborted start is not judged and not part of the
  bundle. — observed 2026-12-15.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/nanopc-t6-2026-12-15/summary.txt). Picture distances are
from the camera-check output in
[`pictures/`](board-regression/nanopc-t6-2026-12-15/pictures/).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 57,63 (bottom,top)`, 1 commit / 1 latched; lease evidence `lessee=1 connector=84 crtc=81 primary=33 ... objects=9`, observed 2026-12-15 | PASS: 2 pictures (two-planes frame with yellow border); blue distance 3.2, red 21.4, tolerance 40, observed 2026-12-15 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-15 | PASS (observed 2026-12-15) |
| A2 steady-state | PASS: 6000 frames, 3 buffers per plane, 11998 releases in order, 0 dropped, 3 missed vblanks, `order_violations=0`, observed 2026-12-15 | PASS: 1 picture, rotate scene with the white bar right of the top plane's middle; blue distance 3.2, red 17.2, tolerance 48, observed 2026-12-15 | PASS: 1 trace file, 35999 lines, commit 6000 latched 6000 released 11998, observed 2026-12-15 | PASS (observed 2026-12-15) |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-15 | PASS: 4 pictures (TERM and KILL holds, two restarts); blue 3.2, red 21.4 each, observed 2026-12-15 | PASS: 4 trace files ok; all four have 5 lines, commit 1 latched 1 (KILL included), observed 2026-12-15 | PASS (observed 2026-12-15) |
| A4 lease-loss | PASS: 60 frames on planes 57,63, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 1,4 released, `still_busy=-`, outputs/planes after 0, no commit after `before_revoke`, observed 2026-12-15 | PASS: 1 picture, frozen revoke frame with the bar at the left edge; blue 19.9, red 21.4, "no white frame" 3.2 and "no yellow frame" 22.3 edge checks PASS, tolerance 48, observed 2026-12-15 | PASS: 1 trace file, 1451 lines, commit 241 latched 241 released 482 device_lost 1, observed 2026-12-15 | PASS (observed 2026-12-15) |
| A5 modeset | PASS: `1920x1080@60 -> 1920x1080@50: 60 commits latched before, 5001 after the switch; 1920x1080@60 restored`, 19 modes listed, observed 2026-12-15 | PASS: 1 picture (two-planes drawing, `--modeset-compare drawing` EXPECT); blue 3.2, red 21.4, observed 2026-12-15 | PASS: 1 trace file, 30363 lines, commit 5061 latched 5061, observed 2026-12-15 | PASS (observed 2026-12-15) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=7,8 last_shown=7,8 not_released=-`; new run `relatched=6002`, `crtc_active_end=true`, observed 2026-12-15 | PASS: 2 pictures, before (blue 3.2, red 21.4) and after the recovery (green bottom 33.5, yellow top 15.7, tolerance 40), observed 2026-12-15 | PASS: 1 trace file, 72026 lines, commit 12004 latched 12004 released 24004, observed 2026-12-15 | PASS (observed 2026-12-15) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-15:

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
([`runner.txt`](board-regression/nanopc-t6-2026-12-15/runner.txt)), observed 2026-12-15:

```
A1 startup PASS host_start=2026-12-15T10:03:23Z host_end=2026-12-15T10:06:43Z host_seconds=200
A2 steady-state PASS host_start=2026-12-15T10:06:43Z host_end=2026-12-15T10:08:24Z host_seconds=101
A3 stop-restart PASS host_start=2026-12-15T10:08:24Z host_end=2026-12-15T10:15:25Z host_seconds=421
A4 lease-loss PASS host_start=2026-12-15T10:15:25Z host_end=2026-12-15T10:17:09Z host_seconds=104
A5 modeset PASS host_start=2026-12-15T10:17:09Z host_end=2026-12-15T10:18:51Z host_seconds=102
A6 display-recovery PASS host_start=2026-12-15T10:18:51Z host_end=2026-12-15T10:22:12Z host_seconds=201
runner exit status: 0
```

### Compared with the 2026-12-12 baseline

Verbatim, observed 2026-12-15:

```
$ sh scripts/board-regression.sh compare docs/board-regression/nanopc-t6-2026-12-15/summary.txt docs/board-regression/nanopc-t6-2026-12-12.baseline
SAME: the summary matches the baseline
compare exit 0
```

[`nanopc-t6-2026-12-15.baseline`](board-regression/nanopc-t6-2026-12-15.baseline) is this
run's summary with a header of notes (the 2026-12-12 notes, with the A6 buffer ids
updated). It compares `SAME` with the stored summary and with the 2026-12-12 baseline.
Known not-PASS legs: **none**.

## Commits checked

`git log --oneline bc39696..HEAD -- crates/composition-drm crates/composition-fd` lists
**14** commits (the plan named 18; with `tools/drm-harness` added the list has 19, the
five extra commits being harness-only). All of them are in the harness binary this run
built, or in examples and tests that do not build into it. — read from source (`git log`,
`git show --stat`), observed 2026-12-15.

| Commit | What it touches | Effect on A1-A6 | Tag |
| --- | --- | --- | --- |
| `544243a2` | `OUT_FENCE_PTR` release sync_file handed to the producer on the `Released` path: `composition-drm` `releasefence.rs`, `outfence.rs`, `lib.rs`; harness `producer.rs`, `session.rs`, new `out-fence-timing` scenario | none seen: A2 still `11998 releases in order, 0 dropped`, `order_violations=0`, trace `released=11998`; A4 buffers 1,4 released; A6 `not_released=-`. Rows A1-A6 do not request `OUT_FENCE_PTR` (no fence option in `board-scenarios.sh`), so the new path is compiled in but its fence handoff is not exercised here | read from source (diff), observed 2026-12-15 (rows PASS, SAME); fence handoff not measured |
| `d4f871c3`, `b845ca6f`, `a7c4246f` | `DMA_BUF_IOCTL_IMPORT/EXPORT_SYNC_FILE` wrappers in `composition-fd`, engine buffer export as a dma-buf, vkms implicit-sync test | none seen; the export and implicit-sync calls are used by the `implicit-*` harness scenarios and the vkms test, not by A1-A6 | read from source (diff), observed 2026-12-15 |
| `6aaea176`, `173313e1` | sync_file signal timestamp (`SYNC_IOC_FILE_INFO`), vgem fence module | none seen; used by fence scenarios (`--fence-source vgem`, `out-fence-timing`), not by A1-A6 | read from source (diff), observed 2026-12-15 |
| `ad5a1e3c`, `c392a81c`, `cd96fd74` | `plane_commit` example: blend mode and per-pixel alpha, `--allow-cursor`, `--off PLANE_ID` | none: examples, not built into `drm-harness` | read from source (file lists) |
| `7f4583e4` | `classify_zpos`: a mutable Boolean-typed zpos (min 0, max 1) is read as `Range{0,1}` and writable | none expected and none seen: every RK3588 plane reports `zpos=0..7`, a range, so the classification is as before (the commit's host test checks rk3588 readings unchanged); plane ids, zpos assignment (`zpos=0`/`zpos=1` on 57/63) and every verdict are as on 2026-12-12 | read from source (diff), observed 2026-12-15 |
| `13554502`, `1aa2d452`, `94123a25`, `7c957ab4` | `afbc_probe` example, its AFBC encoder, README and host `--dump-buffer` mode | none: example, not built into `drm-harness` | read from source (file lists) |

Harness-only commits since `bc39696` (`695042f0` vgem fence source, `ece6c6e9`
fence-hold hold-after-signal, `decdc7df` `--early-release`, `bdb5ed9e` out-fence-timing
timestamp, `e2fd51c6` implicit-sync scenarios) add scenarios and options that A1-A6 do
not use; they are why the binary grew from 1743624 to 1941632 bytes. — read from source
(`git log bc39696..HEAD -- tools/drm-harness`), observed 2026-12-15 (size).

Whether the judging tools changed: `scripts/board-scenarios.sh`, `scenario-expect.py` and
`camera-check.py` have no commit since `bc39696`; `scripts/board-regression.sh` changed
(`cf245db1`, the AM62P R5F path, and `f48bd84a`) and `scripts/display-guard.sh` changed
(`f48bd84a`). The Linux A1-A6 path of the wrapper gave the same verdicts and the same
`WHY` lines as on 2026-12-12. — read from source (`git diff --stat bc39696..HEAD --
scripts/...`), observed 2026-12-15.

Small differences in counts, none of them a verdict change and none seen by `compare`
(which compares only the verdict lines):

| Item | 2026-12-12 (observed 2026-12-12) | 2026-12-15 (observed 2026-12-15) | Reading |
| --- | --- | --- | --- |
| missed vblanks in A2 | 6 | 3 | reported, not judged; 0 on 2026-12-11. Timing noise is the likely cause (inferred) |
| commits per A6 hold, `relatched` | 6001, 6001 | 6002, 6002 | one more commit in each 100 s hold; the trace grows by 12 lines (72014 to 72026) and released by 4 (24000 to 24004) accordingly (inferred from the counts) |
| `still_busy` / `last_shown` of A6 | 5,6 | 7,8 | the recovery run cycles buffer pairs (log: `buffers_after_loss states=1:Ready,...,6:Ready,7:Scanning,8:Scanning`); which pair is last on screen follows the commit count (inferred). `not_released=-` on both days |
| red distance of the judged A2 picture | 21.3 (bar left of the top plane's middle) | 17.2 (bar right of the middle) | the bars move; the picture depends on when the shot is taken |
| harness `peak_rss_kib` (A1 master) | 9260 | 9388 | larger binary (inferred); not judged |

Everything else of A1-A6 (plane ids, A4 buffers 1 and 4, A5 60/5001 commits, trace line
counts of A1-A5, picture distances 3.2/21.4, A4 19.9/21.4/3.2/22.3, A6-after 33.5/15.7)
is identical to 2026-12-12. The judged JPEGs of A1, A3, A4, A5, A6-before and A6-after
have the same sha256 as on 2026-12-12. — observed 2026-12-15 compared with observed
2026-12-12.

## Notes

- **Stale pictures can still pass.** As before, the two-planes, modeset-drawing and
  A6-before scenes share the blue and red colours and their judged screenshots are
  byte-identical (same sha256 in
  [`omitted-files.sha256.txt`](board-regression/nanopc-t6-2026-12-15/omitted-files.sha256.txt)),
  and identical to the 2026-12-12 ones. So the A1, A3, A5 and A6-before picture PASS
  verdicts say the colours were right, not that the frame was this row's own. The A2
  (rotate bars), A4 (frozen revoke frame, bar at the left edge) and A6-after
  (green/yellow) screenshots show scenes of their own row. — observed 2026-12-15.
- **Smallest picture margin: A6-after green**, distance 33.5 against tolerance 40, the
  same value as on 2026-12-11 and 2026-12-12. — observed 2026-12-15.
- **KVM frame border.** The two-planes and A6 screenshots show a light grey border about
  8 px wide; the A2 and A4 ones do not, as on 2026-12-12. Cause not measured.
  — observed 2026-12-15.
- **A6 passes the log leg with `still_busy=7,8`.** The row judges buffer release by
  `not_released` (read from source, `scripts/board-scenarios.sh`); the two on-screen
  buffers are still reported busy after the master loss, the behaviour plan #454 is
  about. — observed 2026-12-15.
- **A4 `VERDICT` and trace counts differ by the pre-revoke hold:** `VERDICT revoke PASS
  60 frames` against 241 commits (60 plus the 181 frames of the 3000 ms hold).
  — observed 2026-12-15.
- **The KVM's USB side is attached to the board.** The kernel log on the HDMI console
  (first screenshot) showed the NanoKVM enumerating as a USB keyboard, mice and mass
  storage on the board. Only its screenshot tool was used. — observed 2026-12-15.

## Result directory

[`board-regression/nanopc-t6-2026-12-15/`](board-regression/nanopc-t6-2026-12-15/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the
  (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary), `runner.txt`, `marks.log`;
- `board-before.txt`, `display-stop.txt`, `display-restore.txt`, `board-after.txt`
  (`/tmp` after cleanup);
- `pictures/pictures.log` and the camera-check output of each picture (`*.check.txt`);
- the bundle
  [`scenarios-2026-12-15-regression-rk3588.txt`](board-regression/nanopc-t6-2026-12-15/scenarios-2026-12-15-regression-rk3588.txt),
  kernel `6.18.55-current-rockchip64` (`board-regression.sh bundle --soc rk3588`, exit 0;
  its own scrub and secrets check passed).

Not committed because of their size: `A2/rotate.trace`, `A5/modeset.log`,
`A5/modeset.trace`, `A6/recovery.log` and `A6/recovery.trace` (each over 300 kB), and the
11 judged KVM JPEGs. Their sha256, sizes and line counts are in
`omitted-files.sha256.txt`. The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/nanopc-t6-2026-12-15/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. Every fetched file, committed or
omitted, was passed through `scripts/redact-board-log.sh` and came out unchanged, and
`scripts/check-no-board-secrets.sh` over the folder printed clean. — observed 2026-12-15.

## Defects seen (described, not fixed)

- None in the board, the harness or the library in this run; no row regressed, so no
  fix item in `crates/composition-drm` is opened and `scripts/vkms-vm-test.sh` was not
  run for this page. — observed 2026-12-15.
- **A host-side `pictures.log` is still hand-made.** `picture-hook.sh` runs on the board
  and cannot reach the KVM, so the pictures were taken from the host at `SHOOT` markers
  and the `pictures.log` lines written by a host helper that is not in the repository
  (as on 2026-12-11 and 2026-12-12). — observed 2026-12-15; read from source
  (`scripts/picture-hook-README.md`, `scripts/board-regression-README.md`).
- **The A2 `missed vblanks` count is reported but not judged by any leg** (0, 6 and 3 on
  the three runs). Reported for the planner, not changed. — read from source
  (`scripts/board-scenarios.sh` A2 verdict), observed 2026-12-15.
- **A hook without the execute bit is only noted, not refused** (see "Method").
  `board-scenarios.sh` calls `$hook ROW PHASE` directly and a hook failure is only noted
  (`runhook`), so such a run would go on with no `MARK`/`SHOOT` lines and no pictures;
  here the only sign was a `Permission denied` line in `runner.txt` while the A1
  harness kept holding, and the start was stopped by hand. Reported for the planner, not
  changed. — observed 2026-12-15, read from source (`scripts/board-scenarios.sh`
  `runhook`).
