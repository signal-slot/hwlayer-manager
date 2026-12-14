# Board regression run: Raspberry Pi 5 (BCM2712, vc4), KVM capture, observed 2026-12-14

This is the fourth X-05 board regression run on the Raspberry Pi 5. It reruns rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md) at the tip of `main` and compares
the result with the latest RPi5 baseline,
[`rpi5-2026-12-12.baseline`](board-regression/rpi5-2026-12-12.baseline) (page
[`board-regression-rpi5-2026-12-12.md`](board-regression-rpi5-2026-12-12.md): A1-A6 all
PASS, capture kvm, at `47a3064`). The method is the same as on 2026-12-12:
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board, pictures
from the KVM on the HDMI output at the board's markers, and the wrapper
[`scripts/board-regression.sh`](../scripts/board-regression.sh) judging the fetched run
on the host (method and pass rule: [`board-regression.md`](board-regression.md);
wrapper: [`scripts/board-regression-README.md`](../scripts/board-regression-README.md)).

**Result: every leg of A1-A6 PASS, and `compare` against the 2026-12-12 baseline prints
`SAME`.** No verdict changed. One picture needed a third KVM shot (A5, see "KVM
deviations"). — observed 2026-12-14.

## Portability evidence only

This run is portability evidence (SoW §5.4: the HVS backend is a portability target;
SoW §10: hardware integration scenarios, structured traces and camera verification).
These runs never count toward M1, M2 or M3. M1 is the i.MX95 Linux run, M2 the i.MX95
Zephyr comparison and M3 the AM62P run. No row of this page satisfies an acceptance
condition of those milestones.

Tags: **observed 2026-12-14** (seen in this run; the board's `date -u`, which agreed
with the host's `date -u` to within a second), **observed 2026-12-12** (quoted from the
2026-12-12 page or its directory), **read from source** (file or commit named),
**inferred** (a conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `f8f5f753` (`f8f5f753b65f27f66258bfd63d5bb571278373a6`, tip of `main` this item started from) | observed 2026-12-14 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit (rustc 1.100.1), static `aarch64-unknown-linux-musl` ELF, 1902232 bytes, sha256 `364bbd5f6b48a2f63c7163caae6125d2f492b56d743a0acf1e1592be38c99b0a` on the host and the same on the board (`sha256sum` after the copy). The sha256 depends on the checkout path, so another build need not match it | observed 2026-12-14 |
| Board | Raspberry Pi 5 Model B, Raspberry Pi OS Lite (Debian 13) (the tty1 banner) | observed 2026-12-14 |
| Kernel | `6.18.50+rpt-rpi-2712` (`uname -r` on the board), the same kernel as on 2026-12-12 | observed 2026-12-14 |
| DRM device | `/dev/dri/card1`, `vc4`; `card0` and `renderD128` present (not used) | observed 2026-12-14 |
| Output | connector 35 `HDMI-A-1` (connected; `HDMI-A-2` disconnected), CRTC 94, 1920x1080@60, 20 modes listed | observed 2026-12-14 |
| Planes | primary 83, overlays 107-272 (step 11). Every two-planes, rotate, revoke and recovery run used planes 83 (bottom) and 107 (top), as on 2026-12-12 | observed 2026-12-14 |
| User | an ordinary user; no sudo was used | observed 2026-12-14 |
| Capture | the NanoKVM on the HDMI output, screenshots through its MCP tool, JPEG quality 51 then 52 (two shots back to back, the second judged), 1920x1080. A test picture before the run returned the tty1 login console | observed 2026-12-14 |
| Board time of the run | 12:06:12 (guard stop, first row) to 12:24:59 UTC (last row ended); work directory removed by 12:25 | observed 2026-12-14 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh` and `board-hook-marker.sh` copied to one `mktemp -d` directory under `/tmp`, removed at the end. `/tmp` listed before the `mktemp` ([`board-before.txt`](board-regression/rpi5-2026-12-14/board-before.txt)) and after the removal ([`board-after.txt`](board-regression/rpi5-2026-12-14/board-after.txt)); the entries are the same | observed 2026-12-14 |

No package was installed and no module was loaded. The board was not rebooted. No
DRM, udev, seat or boot configuration was changed, and no process was left running
(`pgrep drm-harness` counted 0 after the run). The serial console was not used. —
observed 2026-12-14.

## Display state before and after

The board runs no display manager or compositor. All 14 candidate units were inactive
before; `display-guard.sh detect` printed nothing (exit 0), `stop` printed
`DISPLAY-GUARD none` (exit 0) and `restore` printed `DISPLAY-GUARD none` (exit 0), so
no unit was stopped and none needed restoring. `dmesg` had 588 lines before and after
(no new kernel message). `HDMI-A-1` was `connected` before and after, and a KVM
screenshot after the restore showed the tty1 login console again. Files:
[`display-stop.txt`](board-regression/rpi5-2026-12-14/display-stop.txt),
[`display-restore.txt`](board-regression/rpi5-2026-12-14/display-restore.txt) (short
transcripts written from the command output; the unit list of the restore was
shortened to five units). — observed 2026-12-14.

## Method

Read from source: `scripts/board-regression-README.md`, `scripts/board-scenarios.sh`,
`scripts/board-hook-marker-README.md`, `scripts/display-guard-README.md`. Commands, with
the ssh destination written as `<board>` and the board work directory as `$W`:

```
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'date -u; ls -la /tmp'                               # board-before.txt
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                            # -> $W
scp drm-harness board-scenarios.sh display-guard.sh board-hook-marker.sh <board>:$W/
ssh <board> -- 'sh ./display-guard.sh detect; sh ./display-guard.sh stop $W/display.state'
ssh <board> -- 'cd $W; HWL_MARKER_FILE=$W/m.log setsid -f sh -c "sh ./board-scenarios.sh \
    --out $W/scen --trace --hold 100 --seconds 100 --pause 10 --device /dev/dri/card1 \
    --hook \"sh $W/board-hook-marker.sh\" ./drm-harness > runner.txt 2>&1; ..."'
# host: poll m.log; 48 s after each hold-start / restart-start line take two KVM
#   screenshots (quality 51, 52) and keep the second as pictures/ROW-PHASE-K.jpg
ssh <board> -- 'sh ./display-guard.sh restore $W/display.state'
scp -r <board>:$W/scen RUNDIR/scenarios; scp <board>:$W/runner.txt <board>:$W/m.log RUNDIR/
ssh <board> -- 'rm -rf $W; date -u; ls -la /tmp'                     # board-after.txt
sh scripts/board-regression.sh judge RUNDIR --board rpi5 --commit f8f5f753 --date 2026-12-14 \
    --source board --capture kvm --evidence EV --out RUNDIR/summary.txt
sh scripts/board-regression.sh compare RUNDIR/summary.txt docs/board-regression/rpi5-2026-12-12.baseline
BOARD_RUN_BUNDLE_DATE=2026-12-14 sh scripts/board-regression.sh bundle RUNDIR --soc bcm2712 \
    --out docs/board-regression/rpi5-2026-12-14/ --hostname <name>
```

- **Judged on the full tree.** `judge` ran on the whole fetched run directory (all logs
  and traces, including the five large files not committed, and all eleven judged
  JPEGs) before the files to commit were chosen. — observed 2026-12-14.
- **Marker hook.** `board-hook-marker.sh` only appended `UTC ROW PHASE LABEL` lines
  ([`marks.log`](board-regression/rpi5-2026-12-14/marks.log)); it took no picture and
  judged nothing. The host polled that file over ssh and took the screenshots by hand
  through the KVM tool (no KVM URL or credential is held on this machine, so
  `kvm-marker-watch.sh` could not be used). — observed 2026-12-14.
- **Holds and timing.** Every hold was 100 s (`--seconds 100`; A2 `--hold 100`, 6000
  frames). The shots were taken 48-60 s after the matching hold-start line
  (`pictures.log` times are 53-56 s after it, except A5, below), as `board-regression.md`
  §3 asks (hold 60 s or more, picture about 50 s in, two shots, judge the second). —
  observed 2026-12-14.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`; the hook
  has no `before-revoke` action, so the judged A4 picture is the `hold-start` one after
  the revoke (A4 trace commit count 240 = 60 frames plus the 180 of the hold). — read
  from source (`scripts/board-scenarios.sh`) and observed 2026-12-14.
- **One run.** The run was started once with `setsid -f`; there is no run that is not of
  record. One picture-handling slip of mine (a file-name counter that overwrote the first
  A1 picture file) was found before judging and corrected from the saved screenshots; it
  did not change what was judged. — observed 2026-12-14.

## KVM deviations

- **A5 picture (the one deviation from "two shots, judge the second").** The first A5
  shot, at 12:20:46 (48 s into the hold), failed: `NanoKVM kvm-rpi5 request failed ...
  operation timed out`. The next two shots (12:21:0x and 12:21:1x) returned the
  A4 frozen revoke frame (white bar near the left edge), 49852 and 47502 bytes: stale
  frames, the KVM lagging behind the output. A third shot at 12:21:18 (80 s into the
  100 s hold, `A5-hold-start-1.jpg`, sha256 `c2fcf913...`, 51538 bytes) showed the
  two-planes drawing with the yellow border and is the picture judged for A5. The two
  stale shots are kept in the omitted-files list only. Had the stale frame been judged,
  A5 would have shown a revoke frame, not its own scene; the wrapper's A5 EXPECT is the
  two-planes drawing, so the stale frame would probably have failed it. — observed
  2026-12-14; the "probably" is inferred.
- **First A1 shot** still showed the tty1 console (the run had started 48 s before);
  every other first shot already showed its row's scene. In A2 the bar had moved between
  the two shots. The KVM lag was therefore below 48 s for all rows except the A5 case
  above. — observed 2026-12-14.
- **Not measured:** the KVM lag itself, and why the A5 shots were stale (a mode switch
  to 1920x1080@50 and back happens in this row; a link re-sync on the capture side is a
  guess, not seen).

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/rpi5-2026-12-14/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top)`, 1 commit / 1 latched; lease `lessee=1 connector=35 crtc=94 primary=83 objects=19`, observed 2026-12-14 | PASS: 2 pictures (two-planes frame with yellow border), blue distance 21.1, red 32.0, tolerance 40.0, observed 2026-12-14 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-14 | PASS (observed 2026-12-14) |
| A2 steady-state | PASS: 6000 frames, 3 buffers per plane, 11998 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-14 | PASS: 1 picture, rotate scene with a white bar at x about 0.07-0.09, inside the blue sample region (x 0.02-0.24); blue distance 38.9, red 35.4, tolerance 48.0, observed 2026-12-14 | PASS: 1 trace file, 35999 lines, commit 6000 latched 6000 released 11998, observed 2026-12-14 | PASS (observed 2026-12-14) |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-14 | PASS: 4 pictures (two TERM/KILL holds, two restarts), observed 2026-12-14 | PASS: 4 trace files ok, all 5 lines, commit 1 latched 1 (KILL included), observed 2026-12-14 | PASS (observed 2026-12-14) |
| A4 lease-loss | PASS: 60 frames on planes 83,107, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 3,6 released, `still_busy=-`, outputs/planes after 0, observed 2026-12-14 | PASS: 1 picture, frozen revoke frame with the bar near the left edge; blue distance 38.9, red 32.0, "no white frame" 21.1 and "no yellow frame" 31.1 edge checks PASS, tolerance 48.0, observed 2026-12-14 | PASS: 1 trace file, 1445 lines, commit 240 latched 240 released 480 device_lost 1, observed 2026-12-14 | PASS (observed 2026-12-14) |
| A5 modeset | PASS: `1920x1080@60 -> 1920x1080@50: 61 commits latched before, 5001 after the switch; 1920x1080@60 restored`, 20 modes listed, observed 2026-12-14 | PASS: 1 picture (two-planes drawing, `--modeset-compare drawing`), a third shot after two stale ones (see "KVM deviations"), blue distance 21.1, red 32.0, tolerance 40.0, observed 2026-12-14 | PASS: 1 trace file, 30369 lines, commit 5062 latched 5062, observed 2026-12-14 | PASS (observed 2026-12-14) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=6001`, `crtc_active_end=true`, observed 2026-12-14 | PASS: 2 pictures, before (blue/red, 21.1/32.0) and after the recovery (green bottom distance 30.2, yellow top 29.3, tolerance 40.0), observed 2026-12-14 | PASS: 1 trace file, 72014 lines, commit 12002 latched 12002 released 24000, observed 2026-12-14 | PASS (observed 2026-12-14) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-14:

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
([`runner.txt`](board-regression/rpi5-2026-12-14/runner.txt)), observed 2026-12-14:

```
A1 startup PASS host_start=2026-12-14T12:06:12Z host_end=2026-12-14T12:09:33Z host_seconds=201
A2 steady-state PASS host_start=2026-12-14T12:09:33Z host_end=2026-12-14T12:11:13Z host_seconds=100
A3 stop-restart PASS host_start=2026-12-14T12:11:13Z host_end=2026-12-14T12:18:14Z host_seconds=421
A4 lease-loss PASS host_start=2026-12-14T12:18:14Z host_end=2026-12-14T12:19:58Z host_seconds=104
A5 modeset PASS host_start=2026-12-14T12:19:58Z host_end=2026-12-14T12:21:39Z host_seconds=101
A6 display-recovery PASS host_start=2026-12-14T12:21:39Z host_end=2026-12-14T12:24:59Z host_seconds=200
runner exit status: 0
```

### Compare against the 2026-12-12 baseline

Verbatim ([`compare-2026-12-12.txt`](board-regression/rpi5-2026-12-14/compare-2026-12-12.txt)),
observed 2026-12-14:

```
$ sh scripts/board-regression.sh compare docs/board-regression/rpi5-2026-12-14/summary.txt docs/board-regression/rpi5-2026-12-12.baseline
SAME: the summary matches the baseline
compare exit 0
```

**There was no change.** No `CHANGED` line was printed. `BOARD rpi5`, `CAPTURE kvm`,
`SOURCE board` and all 24 legs of A1-A6 match the 2026-12-12 baseline. — observed
2026-12-14.

### The new baseline

[`rpi5-2026-12-14.baseline`](board-regression/rpi5-2026-12-14.baseline) is this run's
summary with a header of notes; it replaces nothing. `compare` of the summary against
it prints `SAME: the summary matches the baseline`. Known not-PASS legs: **none**. —
observed 2026-12-14.

## Commits since `47a3064` and why no verdict moved

`git log --oneline 47a3064..HEAD -- crates/composition-drm tools/drm-harness
scripts/board-scenarios.sh scripts/board-regression.sh scripts/display-guard.sh
scripts/board-hook-marker.sh` lists eleven commits. Read from source (subjects only;
the files were not diffed line by line here): in-fence and implicit-sync additions to
`drm-harness` (`ece6c6e9`, `decdc7df`, `bdb5ed9e`, `e2fd51c6`), library changes for the
fence release path and the plane blend/alpha properties (`544243a2`, `ad5a1e3c`,
`7f4583e4`), a VM test (`a7c4246f`, `b845ca6f`), a metrics rerun on another board
(`f48bd84a`), the AM62P R5F path of the wrapper (`cf245db1`) and a display-guard unit
list change (`fca5547d`; the board has none of those units). `board-scenarios.sh` is not
among them. The run agrees: the harness counts that do not depend on the hold length are
the same as on 2026-12-12 (A1/A3 `commit=1 latched=1 lines=5`, A2 `35999` trace lines,
A4 `commit=240 ... lines=1445`, A5 `commit=5062 ... lines=30369`, A6
`commit=12002 ... lines=72014`, `still_busy=5,6 not_released=-`). The harness binary
grew from 1743624 to 1902232 bytes. — read from source (commit subjects) and observed
2026-12-14 compared with observed 2026-12-12; that none of the library commits changes
the A1-A6 behaviour is inferred from the identical counts.

## Compared with 2026-12-12, beyond the verdicts

| Item | 2026-12-12 at `47a3064` (observed 2026-12-12) | 2026-12-14 at `f8f5f753` (observed 2026-12-14) | Note |
| --- | --- | --- | --- |
| Picture of A2 | bar inside the blue region, blue 39.0, red 37.0 | bar inside the blue region, blue 38.9, red 35.4; tolerance 48.0 on both dates | same verdict, margin 9.1. A capture-timing effect, as on 2026-12-12 (inferred) |
| Judged picture of A4 | sha256 `5898d93c...`, 47819 bytes | the same sha256 and size | frozen revoke frame byte-identical |
| After-recovery picture of A6 | sha256 `4f6e3a2c...`, 49951 bytes | the same sha256 and size | byte-identical |
| Pictures of A1, A3, A6-before | all `3e47760d...`, 49632 bytes | all `3e47760d...`, 49632 bytes | the same two-planes frame |
| Picture of A5 | `3e47760d...`, 49632 bytes (a first-pair shot) | `c2fcf913...`, 51538 bytes (a third shot) | different bytes, same measured colours (21.1 / 32.0); the file difference is JPEG or capture-side only (inferred; not examined further) |
| Runner time of A1..A6 | 200, 100, 421, 104, 101, 201 s | 201, 100, 421, 104, 101, 200 s | — |
| dmesg lines before/after | 589 / 589 | 588 / 588 | no kernel message during the run |

## Notes

- **Stale pictures can still pass.** The two-planes, modeset-drawing and A6-before
  scenes share the blue bottom and red top colours of the scene before them, so the A1,
  A3, A5 and A6-before PASS verdicts say the colours were right, not that the frame was
  this row's. The A5 episode above shows a stale frame does occur on this KVM. A2
  (bars), A4 (edge strips) and A6-after (green/yellow) show their own row. — observed
  2026-12-14; inferred for the weak-evidence reading.
- **A6 still passes with `still_busy=5,6`** (the behaviour plan #454 is about); the
  runner judges `not_released=-`. Unchanged since 2026-11-29. — observed 2026-12-14.
- **Trace `commit=` counts only committed frames.** In A6 one refused commit after the
  loss is counted as `commit_err`. — observed 2026-12-14.

## Result directory

[`board-regression/rpi5-2026-12-14/`](board-regression/rpi5-2026-12-14/) holds, for
each row, `result.txt`, the harness logs, traces, `*.trace-check` and `*.trace-check.err`;
`summary.txt`, `compare-2026-12-12.txt`, `runner.txt`, `marks.log`, `display-stop.txt`,
`display-restore.txt`, `board-before.txt`, `board-after.txt`; `pictures/pictures.log` and
the camera-check output of each judged picture (`*.check.txt`); and the bundle
[`scenarios-2026-12-14-regression-bcm2712.txt`](board-regression/rpi5-2026-12-14/scenarios-2026-12-14-regression-bcm2712.txt)
(kernel `6.18.50+rpt-rpi-2712`, `board-regression.sh bundle --soc bcm2712`, exit 0).

Not committed for size: `A2/rotate.trace`, `A5/modeset.log`, `A5/modeset.trace`,
`A6/recovery.log` and `A6/recovery.trace` (each over 300 kB), the judged KVM JPEGs, the
first shots and the two stale A5 shots. Their sha256, sizes and line counts are in
[`omitted-files.sha256.txt`](board-regression/rpi5-2026-12-14/omitted-files.sha256.txt).
The first shot of A1 shows the tty1 console, which prints the board's address; it is not
committed for that reason too. The first and last 40 lines of the A6 log are in
`A6/recovery.log.excerpt.txt`. The five omitted files pass through
`scripts/redact-board-log.sh` unchanged. — observed 2026-12-14.

## Defects seen (described, not fixed)

- **KVM frame lag / timeout during A5** (see "KVM deviations"): one MCP screenshot call
  timed out and the following two returned stale frames. Not a defect of the engine;
  it is a risk for the weak-evidence legs. — observed 2026-12-14.
- **`kvm-marker-watch.sh` needs a KVM URL** this task machine does not hold, so the
  pictures were taken by hand from the marker file. — observed 2026-12-14.

## Not measured

- The KVM lag itself and the cause of the A5 stale frames.
- Whether the A2 picture would pass at other moments of the hold.
- Any fence scenario (F1-F4): `board-scenarios.sh` does not run them.
