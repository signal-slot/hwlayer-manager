# Board regression run: Raspberry Pi 5 (BCM2712, vc4), KVM capture, observed 2026-12-12

This is the third X-05 board regression run on the Raspberry Pi 5. It reruns rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md) at the tip of `main` and compares
the result with the latest RPi5 baseline,
[`rpi5-2026-12-11.baseline`](board-regression/rpi5-2026-12-11.baseline) (page
[`board-regression-rpi5-2026-12-11.md`](board-regression-rpi5-2026-12-11.md): A1-A6 all
PASS, capture kvm, at `a36eab4`). The method is the same as on 2026-12-11:
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board, pictures
from the KVM on the HDMI output taken from the host at the board's markers, and the
wrapper [`scripts/board-regression.sh`](../scripts/board-regression.sh) judging the
fetched result on the host (method and pass rule: [`board-regression.md`](board-regression.md);
wrapper: [`scripts/board-regression-README.md`](../scripts/board-regression-README.md)).

**Result: every leg of A1-A6 PASS, and `compare` against the 2026-12-11 baseline prints
`SAME`.** No verdict changed. — observed 2026-12-12.

## Portability evidence only

This run is portability evidence (SoW §5.4: the HVS backend is a portability target;
SoW §10: hardware integration scenarios, structured traces and camera verification).
These runs never count toward M1, M2 or M3. M1 is the i.MX95 Linux run, M2 the i.MX95
Zephyr comparison and M3 the AM62P run. No row of this page satisfies an acceptance
condition of those milestones.

Tags: **observed 2026-12-12** (seen in this run; the board's `date -u`, which agreed
with the host's `date -u` to within one second at 10:03:56 and 10:22:57 UTC),
**observed 2026-12-11** (quoted from the 2026-12-11 page or its directory), **read from
source** (file or commit named), **inferred** (a conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `47a3064` (`47a3064ec0027fd6567f94ef22089ea2996ebb1e`, tip of `main` this item started from) | observed 2026-12-12 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit (toolchain line: `rustup`, rustc 1.100.1, linker rust-lld), static `aarch64-unknown-linux-musl` ELF, 1743624 bytes, sha256 `a73b1687bac11ef36ddbf4730cd4d8e46da2e2134c65fc321b955b62aee474f5` on the host and the same on the board (`sha256sum` after the copy). The sha256 depends on the checkout path, so another build need not match it | observed 2026-12-12 |
| Board | Raspberry Pi 5 Model B Rev 1.1 (`/proc/device-tree/model`), Raspberry Pi OS Lite (Debian 13) | observed 2026-12-12 |
| Kernel | `6.18.50+rpt-rpi-2712` (`uname -r` on the board), the same kernel as on 2026-12-11 | observed 2026-12-12 |
| DRM device | `/dev/dri/card1`, `vc4`; `card0` present as well (not used) | observed 2026-12-12 |
| Output | connector 35 `HDMI-A-1`, CRTC 94, 1920x1080@60, 20 modes listed | observed 2026-12-12 |
| Planes | primary 83, overlays 107-272 (step 11). Every two-planes, rotate, revoke and recovery run used planes 83 (bottom) and 107 (top), as on 2026-12-11 | observed 2026-12-12 |
| User | an ordinary user in the `video` group; no sudo was used | observed 2026-12-12 |
| Capture | the NanoKVM on the HDMI output, screenshots through its MCP tool, JPEG quality 51 then 52 (two shots back to back, the second judged), 1920x1080. A test picture before the run returned a frame (`ok`, 1920x1080, the tty1 login console) | observed 2026-12-12 |
| Board time of the run | 10:04:03 (guard stop) to 10:23:02 UTC (work directory removed); rows 10:04:07 to 10:22:54 | observed 2026-12-12 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh` and a marker hook were copied to one `mktemp -d` directory under `/tmp` and removed at the end. `/tmp` was listed before the `mktemp` ([`board-before.txt`](board-regression/rpi5-2026-12-12/board-before.txt)) and after the removal ([`board-after.txt`](board-regression/rpi5-2026-12-12/board-after.txt)); the entries are the same | observed 2026-12-12 |

No package was installed and no module was loaded. The board was not rebooted. No
DRM, udev, seat or boot configuration was changed, on the board or on any farm node,
and vkms was not loaded. The serial console was not used. — observed 2026-12-12 (the
commands of this run, listed under "Method").

## Display state before and after

The board runs no display manager or compositor. `display-guard.sh detect` printed
nothing (exit 0); `stop` found nothing to stop and `restore` had nothing to restore.
Excerpt, with the 14 unit lines folded (noted in brackets); the full text is in
[`display-stop.txt`](board-regression/rpi5-2026-12-12/display-stop.txt) and
[`display-restore.txt`](board-regression/rpi5-2026-12-12/display-restore.txt) (the
board's `date` prints local time; the UTC times are 10:04:03 and 10:22:57). Observed
2026-12-12:

```
before: display-manager inactive   (and lightdm, gdm, gdm3, sddm, lxdm, xdm, greetd,
                                    weston, cage, cog, sway, plasma-kiosk, kiosk: inactive)
DISPLAY-GUARD none
stop exit 0
state file bytes: 0
dmesg lines: 589
HDMI-A-1 connected
```

```
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive    (and the other 13 units: inactive)
(tty1 getty unit) active
HDMI-A-1 connected
harness processes: 0
dmesg lines: 589
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**. No unit
was stopped, so there is no `DISPLAY-GUARD restored <unit> active` line: the state file
was empty. All 14 candidate units were inactive before and after, and the tty1 getty
was active after. dmesg had 589 lines before and after (no new kernel message during
the run). A KVM screenshot after the restore showed the tty1 login console again. The
display state after the run matches the state as found. — observed 2026-12-12.

The `display-guard.sh` change since the last run (commit `6fa57650`, a
`no-systemd` line when `systemctl` is missing) did not come into play: the board has
systemd, and the output is the `none` form as on 2026-12-11. — read from source
(`scripts/display-guard.sh`) and observed 2026-12-12.

## Method

Read from source: `scripts/board-regression-README.md`, `scripts/board-scenarios.sh`,
`scripts/display-guard-README.md`. The commands, with the ssh destination written as
`<board>` and the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'date -u; uname -r; ls -la /tmp'                      # board-before.txt
# KVM test picture (one screenshot through the MCP tool): a 1920x1080 frame
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                            # -> $W
scp drm-harness board-scenarios.sh display-guard.sh mark-hook.sh <board>:$W/
ssh <board> -- 'cd $W; sha256sum drm-harness'
ssh <board> -- 'systemctl is-active ...; sh ./display-guard.sh detect; sh ./display-guard.sh stop $W/display.state'
ssh <board> -- 'cd $W; setsid -f sh -c "sh ./board-scenarios.sh --out $W/scen --trace \
    --hold 100 --seconds 100 --pause 10 --device /dev/dri/card1 --hook $W/mark-hook.sh \
    ./drm-harness > runner.txt 2>&1; echo runner exit status: $? >> runner.txt; echo DONE ... >> marks.log"'
# host, at each SHOOT marker: two KVM screenshots back to back, the second kept as
#   pictures/ROW-PHASE-K.jpg and one pictures.log line written (picture-hook format)
ssh <board> -- 'sh ./display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen RUNDIR/scenarios; scp <board>:$W/runner.txt <board>:$W/marks.log RUNDIR/
ssh <board> -- 'rm -rf $W; date -u; ls -a /tmp'                      # board-after.txt
sh scripts/board-regression.sh judge RUNDIR --board rpi5 --commit 47a3064 --date 2026-12-12 \
    --source board --capture kvm --evidence EV --out RUNDIR/summary.txt
sh scripts/board-regression.sh compare RUNDIR/summary.txt docs/board-regression/rpi5-2026-12-11.baseline
BOARD_RUN_BUNDLE_DATE=2026-12-12 sh scripts/board-regression.sh bundle RUNDIR --soc bcm2712 \
    --out docs/board-regression/rpi5-2026-12-12/ --hostname <name>
# every committed text file through scripts/redact-board-log.sh (no file changed);
# scripts/check-no-board-secrets.sh -- docs/board-regression/rpi5-2026-12-12: clean
```

- **Judged on the full tree.** `judge` ran on the whole fetched run directory
  (`RUNDIR/scenarios` with every log and trace, including the five large files not
  committed, and `RUNDIR/pictures` with all eleven judged JPEGs) before the files to
  commit were chosen. — observed 2026-12-12.
- **Marker hook.** `mark-hook.sh` only appended `MARK <utc> ROW PHASE [LABEL]` to
  `marks.log` and, at `hold-start` and `restart-start`, a `SHOOT` line 50 s later and a
  `LATE` line 90 s later ([`marks.log`](board-regression/rpi5-2026-12-12/marks.log)).
  It took no picture and judged nothing. A host loop waited for each `SHOOT` time and
  then the two screenshots were taken. No `LATE` screenshot was taken. — observed
  2026-12-12.
- **Holds and KVM timing.** Every hold was 100 s (`--seconds 100`; A2 `--hold 100`, 6000
  frames). The `pictures.log` times are 53-55 s after the matching `MARK` line; they are
  the time each file was saved, 3-5 s after the `SHOOT` time, so the shots themselves
  were taken about 50-53 s into each hold, as
  [`board-regression.md`](board-regression.md) §3 asks (hold 60 s or more, picture
  about 50 s in, two shots, judge the second). — observed 2026-12-12.
- **Rows, A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`
  (default of `A4_PRE_REVOKE_MS`); the hook ignored the `before-revoke` phase, so the
  judged A4 picture is the `hold-start` one after the revoke. — read from source
  (`scripts/board-scenarios.sh`) and observed 2026-12-12 (A4 trace commit count 240 =
  60 frames plus the 180 of the hold). (observed 2026-12-12)
- **One run.** The run was started once with `setsid -f`, so the host's ssh session
  returned at once (the 2026-12-11 run 1 problem did not recur). There is no run that
  is not of record. — observed 2026-12-12.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/rpi5-2026-12-12/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top)`, 1 commit / 1 latched; lease evidence `lessee=1 connector=35 crtc=94 primary=83 objects=19`, observed 2026-12-12 | PASS: 2 pictures (two-planes frame with yellow border), blue distance 21.1, red 32.0, tolerance 40.0, observed 2026-12-12 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-12 | PASS (observed 2026-12-12) |
| A2 steady-state | PASS: 6000 frames, 3 buffers per plane, 11998 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-12 | PASS: 1 picture, rotate scene; a white bar lay inside the blue sample region (bar near x 0.14-0.16; region x 0.02-0.24); blue distance 39.0, red 37.0, tolerance 48.0, observed 2026-12-12 | PASS: 1 trace file, 35999 lines, commit 6000 latched 6000 released 11998, observed 2026-12-12 | PASS (observed 2026-12-12) |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-12 | PASS: 4 pictures (two TERM/KILL holds, two restarts), observed 2026-12-12 | PASS: 4 trace files ok; all four have 5 lines, commit 1 latched 1 (KILL included), observed 2026-12-12 | PASS (observed 2026-12-12) |
| A4 lease-loss | PASS: 60 frames on planes 83,107, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 3,6 released, `still_busy=-`, outputs/planes after 0, observed 2026-12-12 | PASS: 1 picture, frozen revoke frame with the bar near the left edge; blue distance 38.9, red 32.0, "no white frame" 21.1 and "no yellow frame" 31.1 edge checks PASS, tolerance 48.0, observed 2026-12-12 | PASS: 1 trace file, 1445 lines, commit 240 latched 240 released 480 device_lost 1, observed 2026-12-12 | PASS (observed 2026-12-12) |
| A5 modeset | PASS: `1920x1080@60 -> 1920x1080@50: 61 commits latched before, 5001 after the switch; 1920x1080@60 restored`, 20 modes listed, observed 2026-12-12 | PASS: 1 picture (two-planes drawing, `--modeset-compare drawing` EXPECT), observed 2026-12-12 | PASS: 1 trace file, 30369 lines, commit 5062 latched 5062, observed 2026-12-12 | PASS (observed 2026-12-12) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=6001`, `crtc_active_end=true`, observed 2026-12-12 | PASS: 2 pictures, before (blue/red) and after the recovery (green bottom distance 30.2, yellow top 29.3, tolerance 40.0), observed 2026-12-12 | PASS: 1 trace file, 72014 lines, commit 12002 latched 12002 released 24000, observed 2026-12-12 | PASS (observed 2026-12-12) |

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
([`runner.txt`](board-regression/rpi5-2026-12-12/runner.txt)), observed 2026-12-12:

```
A1 startup PASS host_start=2026-12-12T10:04:07Z host_end=2026-12-12T10:07:27Z host_seconds=200
A2 steady-state PASS host_start=2026-12-12T10:07:27Z host_end=2026-12-12T10:09:07Z host_seconds=100
A3 stop-restart PASS host_start=2026-12-12T10:09:07Z host_end=2026-12-12T10:16:08Z host_seconds=421
A4 lease-loss PASS host_start=2026-12-12T10:16:08Z host_end=2026-12-12T10:17:52Z host_seconds=104
A5 modeset PASS host_start=2026-12-12T10:17:52Z host_end=2026-12-12T10:19:33Z host_seconds=101
A6 display-recovery PASS host_start=2026-12-12T10:19:33Z host_end=2026-12-12T10:22:54Z host_seconds=201
runner exit status: 0
```

### Compare against the 2026-12-11 baseline

Verbatim ([`compare-2026-12-11.txt`](board-regression/rpi5-2026-12-12/compare-2026-12-11.txt)),
observed 2026-12-12:

```
$ sh scripts/board-regression.sh compare docs/board-regression/rpi5-2026-12-12/summary.txt docs/board-regression/rpi5-2026-12-11.baseline
SAME: the summary matches the baseline
compare exit 0
```

**There was no change.** No `CHANGED` line was printed, so no verdict needs
explaining. `BOARD rpi5`, `CAPTURE kvm`, `SOURCE board` and all 24 legs of A1-A6 match
the 2026-12-11 baseline. — observed 2026-12-12.

### The new baseline

[`rpi5-2026-12-12.baseline`](board-regression/rpi5-2026-12-12.baseline) is this run's
summary with a header of notes. It replaces nothing; the 2026-11-29 and 2026-12-11
baselines are unchanged. Verbatim, observed 2026-12-12:

```
$ sh scripts/board-regression.sh compare docs/board-regression/rpi5-2026-12-12/summary.txt docs/board-regression/rpi5-2026-12-12.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known not-PASS legs in the new baseline: **none**. The header keeps the three notes of
the 2026-12-11 baseline (A6 passes by `not_released` while `still_busy=5,6`; the A2
picture depends on the bar position; A1, A3, A5 and A6-before pictures are weak
evidence), updated with this run's A2 numbers.

## Commits since `a36eab4` and why no verdict moved

`git log --oneline a36eab4..HEAD -- crates/composition-drm tools/drm-harness
scripts/board-scenarios.sh scripts/board-regression.sh scripts/display-guard.sh`
lists ten commits (125 commits in all since `a36eab4`; the others touch none of these
paths). Read from source (`git show --stat` of each):

| Commit | Subject | What it changes for rows A1-A6 |
| --- | --- | --- |
| `fda237d4` | scripts: accept `--soc rk3572` in board-regression, board-run-bundle, ... | `board-regression.sh bundle` accepts one more `--soc` value. `judge` and `compare` unchanged; this run used `--soc bcm2712` |
| `6fa57650` | display-guard: explicit no-systemd record on stop and restore | a `DISPLAY-GUARD no-systemd` line when `systemctl` is missing. The board has systemd; the output was the `none` form, as on 2026-12-11 |
| `5ebeee4d` | drm-harness: fence docs say no board run yet, not no vkms run | documentation only (`tools/drm-harness/README.md`, fence design page) |
| `e138d6f6` | drm-harness: in-fence scenarios F1-F4 | **the X-10 in-fence change.** Adds the scenarios `fence-hold`, `fence-signal`, `fence-error`, `fence-badfd`, `fence-timeout` and the group `fences`, wired to `composition_fd::sw_sync`; its message says `all` does not run them, and `board-scenarios.sh` (unchanged) runs only `two-planes`, `rotate`, `revoke`, `modeset` and `recovery`. Outside the new `fences.rs`, `main.rs` gains the help text, option parsing and dispatch of the new names, and `trace.rs` makes `now_ns` `pub(crate)` (one line, no change to what a trace line holds) |
| `ac919e20` | composition-drm test: name tests/data sources in downscale_ladder provenance comments | comments in two test files of `crates/composition-drm`; the library is unchanged |
| `7829dc43` | drm-harness: bad in-fence descriptor cases | new module `fence_badfd.rs` and its test (the F3b cases) |
| `476a7b53` | drm-harness: verdict logic for the in-fence scenarios | new module `fence_judge.rs` and its test |
| `bfe6b44e` | drm-harness: fence-source decision rule | new module `fence_source.rs` and its test |
| `87049bb3` | Name tests/data/ in the downscale ladder fixture provenance comments | comments in the same two test files |
| `73af7b21` | board-regression: bundle accepts rk3588, stm32mp257 and imx8mp | `bundle` accepts more `--soc` values; `judge`/`compare` unchanged |

So the X-10 in-fence and sw_sync work (`e138d6f6` with the module commits `bfe6b44e`,
`476a7b53`, `7829dc43`, and the doc commit `5ebeee4d`) only adds the F1-F4 paths to
`drm-harness`; none of them changes a path that A1-A6 run. `scripts/board-scenarios.sh`
has no commit since `a36eab4`, and `crates/composition-drm` has only test-comment
commits. The run agrees: every harness count that does not depend on the hold length
is the same as on 2026-12-11 (A1/A3 `commit=1 latched=1 lines=5`, A2 `35999` trace
lines, A4 `commit=240 ... lines=1445`, A5 `commit=5062 ... lines=30369`, A6
`commit=12002 ... lines=72014`, `still_busy=5,6 not_released=-`). The harness binary
grew from 1640960 to 1743624 bytes, which is the new fence code. — read from source
(the commits named) and observed 2026-12-12 compared with observed 2026-12-11.

## Compared with 2026-12-11, beyond the verdicts

| Item | 2026-12-11 at `a36eab4` (observed 2026-12-11) | 2026-12-12 at `47a3064` (observed 2026-12-12) | Note |
| --- | --- | --- | --- |
| Picture of A2 | bar near x 0.46, blue distance 21.1, red 36.3 | a bar inside the blue sample region (near x 0.14-0.16), blue distance 39.0, red 37.0; tolerance 48.0 on both dates | same leg verdict (PASS); the margin was 9.0 this time. The bar position depends on when the picture is taken (as the 2026-12-11 baseline header says); a run that catches the bar more fully in that region can FAIL this leg, as on 2026-11-29 (54.0). Inferred: a capture-timing effect, not a change of the engine, since the A2 log and trace legs are the same |
| Judged picture of A4 | sha256 `5898d93c...`, 47819 bytes | the same sha256 and size | the frozen revoke frame is byte-identical on both dates |
| After-recovery picture of A6 | sha256 `4f6e3a2c...`, 49951 bytes | the same sha256 and size | byte-identical |
| Pictures of A1, A3, A5 and A6-before | all `3e47760d...`, 49632 bytes | all `3e47760d...`, 49632 bytes | the same two-planes frame (see the weak-evidence note) |
| Runner time of A5 | 102 s | 101 s | — |
| Runner time of A6 | 200 s | 201 s | — |
| First shot of each pair | — | the first A1 shot still showed the tty1 console (the run had started 50 s before); every other first shot already showed the scene of its row (in A2 the bars had moved between the two shots). First and second shots differ in bytes also because of the two JPEG qualities (51, 52) | the KVM lag was again below 50 s for the second shot (observed 2026-12-12); not measured further |

## Notes

- **Stale pictures can still pass.** The two-planes, modeset-drawing and A6-before
  scenes share the blue bottom and red top colours of the scene before them, so the A1,
  A3, A5 and A6-before picture PASS verdicts say the colours were right, not that the
  frame was this row's. Their judged screenshots are byte-identical to each other and to
  those of 2026-12-11. A2 (bars), A4 (frozen revoke frame, edge strips) and A6-after
  (green/yellow) are the pictures that show their own row. — observed 2026-12-12;
  inferred for the weak-evidence reading, as on 2026-12-11.
- **A6 still passes with `still_busy=5,6`.** The two on-screen buffers stay busy after
  the master loss (the behaviour plan #454 is about); the runner judges
  `not_released=-`. Unchanged since 2026-11-29. — observed 2026-12-12.
- **Trace `commit=` counts only committed frames.** In A6 the harness also made one
  refused commit after the loss (`second=error:commit:Backend(Rejected)`), counted as
  `commit_err` in `recovery.trace-check`. — observed 2026-12-12.

## Result directory

[`board-regression/rpi5-2026-12-12/`](board-regression/rpi5-2026-12-12/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the
  (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary), `compare-2026-12-11.txt` (the compare against
  the 2026-12-11 baseline);
- `runner.txt` (runner stdout and exit status), `marks.log` (the marker hook's lines and
  `DONE`);
- `display-stop.txt`, `display-restore.txt`, `board-before.txt` and `board-after.txt`
  (`/tmp` before the `mktemp` and after the removal; the systemd-private directory
  names are shortened to `<id>`/`<suffix>`);
- `pictures/pictures.log` (picture-hook format, one line per judged picture) and the
  camera-check output of each picture (`*.check.txt`);
- the bundle
  [`scenarios-2026-12-12-regression-bcm2712.txt`](board-regression/rpi5-2026-12-12/scenarios-2026-12-12-regression-bcm2712.txt),
  with every row's `result.txt`, kernel `6.18.50+rpt-rpi-2712` and a relative command
  line (`board-regression.sh bundle --soc bcm2712`, exit 0, its own scrub and secrets
  check passed).

Not committed for size: `A2/rotate.trace`, `A5/modeset.log`, `A5/modeset.trace`,
`A6/recovery.log` and `A6/recovery.trace` (each over 300 kB), the 11 judged KVM JPEGs
and the 11 first shots. Their sha256, sizes and line counts are in
[`omitted-files.sha256.txt`](board-regression/rpi5-2026-12-12/omitted-files.sha256.txt).
The first shot of A1 shows the tty1 console, which prints the board's address; it is
not committed for that reason too. The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/rpi5-2026-12-12/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. Every committed text file passed
through `scripts/redact-board-log.sh` unchanged (as did the five omitted files), and
`scripts/check-no-board-secrets.sh -- docs/board-regression/rpi5-2026-12-12` printed
`clean (files)`. — observed 2026-12-12.

## Defects seen (described, not fixed)

- **None new.** The 2026-12-11 defect "`board-regression.sh bundle` needs the `--out`
  directory to exist" did not show this time because the directory had been made first;
  it was not retried. The A4 `VERDICT` (60 frames) against trace (240 commits) gap and (observed 2026-12-12)
  A6 passing with busy on-screen buffers are as described on the 2026-12-11 page. —
  observed 2026-12-12.

## Not measured

- The KVM lag itself (only that the second shot of each pair showed the row's scene
  where that can be told).
- Whether the A2 picture would pass at other moments of the hold.
- Any fence scenario (F1-F4): `board-scenarios.sh` does not run them, and this item
  did not.
