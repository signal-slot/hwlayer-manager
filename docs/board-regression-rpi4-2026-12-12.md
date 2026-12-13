# Board regression rerun: Raspberry Pi 4 (BCM2711, vc4), no capture, observed 2026-12-12

This is the second X-05 board regression run on the Raspberry Pi 4. It repeats
[`board-regression-rpi4-2026-12-08.md`](board-regression-rpi4-2026-12-08.md) at the
current tip of `main` and compares the result with that run's baseline,
[`rpi4-2026-12-08.baseline`](board-regression/rpi4-2026-12-08.baseline). It was made
with [`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass
rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md), with
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board. The
wrapper judged the fetched result on the host. The layout follows the 2026-12-08 page.

## Portability evidence only

This run is portability evidence (SoW §5.4: the HVS backend is a portability
target; SoW §10: hardware integration scenarios, structured traces and camera
verification), a non-milestone result. It never counts toward M1, M2 or M3. M1 is the i.MX95 Linux run,
M2 the i.MX95 Zephyr comparison and M3 the AM62P run. No row of this page
satisfies an acceptance condition of those milestones, and none should be cited
as doing so.

Tags: **observed 2026-12-12** (seen in this run; board `date -u`, which showed
2026-12-12 throughout), **observed 2026-12-08** (quoted from the 2026-12-08 page or
its files), **read from source** (file or commit named), **inferred** (a
conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `4d102c6` (`4d102c6c282d`, tip of `main` that this item started from; the working tree was clean) | observed 2026-12-12 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1743624 bytes, sha256 `a73b1687bac11ef36ddbf4730cd4d8e46da2e2134c65fc321b955b62aee474f5`. The same sha256 was printed by `sha256sum` on the board after the copy. `file(1)` reported "ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped" | observed 2026-12-12 |
| Harness against other runs | 1625416 bytes at `5d83f33` on 2026-12-08 (observed 2026-12-08). The sha256 is the one the reTerminal page records for `5d03f66` (observed 2026-12-12 there); `git log 5d03f66..4d102c6 -- tools crates Cargo.toml Cargo.lock` lists no commit, so the same binary is expected (read from source) | as stated |
| Board | Raspberry Pi 4 Model B Rev 1.4 (`/proc/device-tree/model`) | observed 2026-12-12 |
| Kernel | `6.12.62+rpt-rpi-v8` (`uname -r` on the board), the same as on 2026-12-08 | observed 2026-12-12 |
| Boot | The board had been booted again since 2026-12-08: `uptime` read 2:54 at 08:49:19 UTC (so it booted at about 05:55 UTC), and the systemd-private directory names in `/tmp` differ from those in the 2026-12-08 `board-after.txt`. This item did not reboot it | observed 2026-12-12; boot time inferred from uptime |
| DRM device | `/dev/dri/card1`, driver `vc4` (harness `session ... driver=vc4`); `card0` is also present, as on 2026-12-08 | observed 2026-12-12 |
| Output | connector 33 `HDMI-A-1`, CRTC 100, 1080x1080, `refresh_mhz=60069`; the sink offers one mode (`1080x1080`). `HDMI-A-2` disconnected, `Writeback-1` status `unknown` | observed 2026-12-12 |
| Planes | The kernel lease holds primary 89 and overlays 125-290 (step 11), 17 planes, `objects=19`; the engine uses 16 (`leased_not_seen=290`). Every two-planes, rotate, revoke and recovery run used planes 89 (bottom) and 125 (top) | observed 2026-12-12 |
| User | an ordinary user in the `video` group; no `sudo` was used | observed 2026-12-12 |
| Capture | none. No camera or KVM is attached to the Pi 4 (the lease lists ssh and a serial console only), so no picture was taken and no `--hook` was given | observed 2026-12-12 |
| Serial console | leased, not used. When the ssh link dropped after the run (see "Connection drops"), the console tool reported `unavailable: the adapter closed the connection`, so it could not be used as a fallback either | observed 2026-12-12 |
| Board time of the run | 08:50:38 (`/tmp` listed before) / 08:50:53 (guard stop) to 08:56:24 (last row ended); restore at 09:07:17; work directory removed at 09:16:47 UTC | observed 2026-12-12 |
| Board files | harness, `board-scenarios.sh` and `display-guard.sh` were copied to one `mktemp -d` directory under `/tmp` and removed at the end. `/tmp` held exactly the same 8 entries (besides `.` and `..`) before and after the run ([`board-before.txt`](board-regression/rpi4-2026-12-12/board-before.txt), [`board-after.txt`](board-regression/rpi4-2026-12-12/board-after.txt); `diff` of the two listings was empty) | observed 2026-12-12 |

No package was installed and no module was loaded. The board was not rebooted.
No DRM, udev, seat or boot configuration was changed, on the board or on any farm
node, and vkms was not loaded. — observed 2026-12-12 (the commands of this run,
listed under "Method").

## Display state before and after

The board runs no display manager or compositor. `display-guard.sh detect`
printed nothing (exit 0); `stop` found nothing to stop and `restore` had nothing to
restore. Verbatim, observed 2026-12-12
([`display-stop.txt`](board-regression/rpi4-2026-12-12/display-stop.txt),
[`display-restore.txt`](board-regression/rpi4-2026-12-12/display-restore.txt)):

```
Sat 12 Dec 08:50:53 UTC 2026
before: display-manager inactive
before: lightdm inactive
before: gdm inactive
before: sddm inactive
before: greetd inactive
before: weston inactive
pgrep exit 1
HDMI-A-1 connected
HDMI-A-2 disconnected
Writeback-1 unknown
modes: 1080x1080
dmesg lines: 522
DISPLAY-GUARD none
stop exit 0
state file bytes: 0
```

```
Sat 12 Dec 09:07:17 UTC 2026
.
..
board-scenarios.sh
display-guard.sh
display.state
drm-harness
scen
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive
after: lightdm inactive
after: gdm inactive
after: sddm inactive
after: greetd inactive
after: weston inactive
getty<at>tty1 active
HDMI-A-1 connected
HDMI-A-2 disconnected
Writeback-1 unknown
modes: 1080x1080
harness processes: 0
compositor processes: 0
dmesg lines: 522
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**.
No unit was active, so none was stopped and none had to be restarted. The lines
`.` to `scen` of the restore block are the contents of the board work directory,
listed to confirm that it was still there after the connection drops. The getty
of virtual console 1 is written `getty<at>tty1` by the command itself (the
page checker reads name-at-instance as user-at-host); the board printed it
`active`. `pgrep exit 1` before the run means no weston, labwc, wayfire, Xorg,
sway, cage or drm-harness process was running. — observed 2026-12-12.

**State as found compared with the state after the run.** Units, processes,
connectors, the single mode and `/tmp` were the same before and after. dmesg had
522 lines before and after, so the run added no kernel message. — observed
2026-12-12.

## Connection drops after the run

The runner finished at 08:56:24 UTC with exit status 3 (its output was received
in full). The next ssh call, the first restore attempt, ended with `Connection
closed by <the task machine's local forward>` (the address and port of the
forward are left out here), and for about ten minutes after that ssh and scp
calls either hung or ended with `Connection timed out during banner exchange`.
At 09:06:46 UTC ssh worked again; `uptime` then read 3:12, so the board had not
rebooted. The restore was repeated at 09:07:17 UTC (above); whether the first
attempt reached the board is not known (not measured), and with an empty state
file it had nothing to restore either way. — observed 2026-12-12.

The fetch was checked afterwards: `sha256sum` of all 46 files of the run tree on
the board and of the fetched copy listed the same 46 sums (the two lists differed
only in sort order). The board's kernel version for the bundle was taken from the
`uname -r` of 08:49:19 UTC, because the later call got no answer. — observed
2026-12-12. The drops are a link fault between the task machine and the board,
not a board or repository fault (inferred: the board stayed up and its run had
finished).

## Method

Read from source: `scripts/board-regression-README.md`,
`scripts/board-scenarios.sh`, `scripts/display-guard-README.md`. The options are
those of the 2026-12-08 run. The commands, with the ssh destination written as
`<board>` and the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'date -u; ls -a /tmp' > board-before.txt
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'   # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'sha256sum $W/drm-harness; sh $W/display-guard.sh detect'   # printed nothing, exit 0
ssh <board> -- 'date -u; systemctl is-active ...; pgrep -x ...; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'sh $W/board-scenarios.sh --device /dev/dri/card1 --rows A1,A2,A3,A4,A5,A6 \
    --hold 30 --seconds 25 --trace --out $W/scen $W/drm-harness'
ssh <board> -- 'date -u; ls -a $W; sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen/. RUNDIR/scenarios/
ssh <board> -- 'cd $W/scen; sha256sum ./*/*'      # compared with the fetched copy: same 46 sums
ssh <board> -- 'rm -rf $W; date -u; ls -a /tmp' > board-after.txt
# host: every fetched file through scripts/redact-board-log.sh (no file changed)
sh scripts/board-regression.sh judge RUNDIR --board rpi4 --commit 4d102c6 --date 2026-12-12 \
    --source board --capture none --width 1080 --height 1080 --evidence EV --out summary.txt
sh scripts/board-regression.sh compare summary.txt docs/board-regression/rpi4-2026-12-08.baseline
BOARD_RUN_BUNDLE_DATE=2026-12-12 sh scripts/board-regression.sh bundle RUNDIR --soc bcm2711 \
    --name regression-bcm2711 --hostname <name> --out docs/board-regression/rpi4-2026-12-12
```

- **Judge on the full tree.** `judge` ran on the full fetched run tree, before
  the three large files were left out of the committed folder (see "Result
  directory"). — observed 2026-12-12.
- **Bundle.** On 2026-12-08 the wrapper refused `--soc bcm2711` and the bundle was
  made by hand. Since `3d54b7bc` the wrapper accepts it (read from source), and
  this time `board-regression.sh bundle --soc bcm2711` ran and exited 0 —
  observed 2026-12-12.
- **Holds** (from the runner's output): A2 `--hold 30` (1800 frames); every other (observed 2026-12-12)
  hold `--seconds 25`, the same as on 2026-12-08. — observed 2026-12-12.
- **Picture leg.** `--capture none`, so the wrapper sets every picture leg to
  `NOT-RUN` with its fixed reason "no capture path on this board". On this page
  that leg is recorded as **not available (no camera or KVM attached)**. A row
  is PASS only if log, picture and trace all pass, and a missing leg does not
  pass. So rows A1-A4 and A6 are `NOT-RUN` and not `PASS`, although their log
  and trace legs pass. — read from source (`scripts/board-regression-README.md`)
  and observed 2026-12-12.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/rpi4-2026-12-12/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 89,125 (bottom,top)`, 1 commit / 1 latched; `result.txt` now also notes the lease record (`lessee=1 connector=33 ... crtc=100 primary=89 ... objects=19`), observed 2026-12-12 | NOT-RUN: not available (no camera or KVM attached), observed 2026-12-12 | PASS: 2 trace files ok, 5 lines each, commit 1 latched 1, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-12 | NOT-RUN: not available (no camera or KVM attached), observed 2026-12-12 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released` (now judged), KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-12 | NOT-RUN: not available (no camera or KVM attached), observed 2026-12-12 | PASS: 4 trace files ok (KILL's needs shape only); all four 5 lines, commit 1 latched 1, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A4 lease-loss | PASS: 60 frames on planes 89,125, then revoked; `first_attempt=Err(Backend(DeviceLost))` after 8909 us, DeviceLost once, buffers 3,6 released, `still_busy=-`, observed 2026-12-12 | NOT-RUN: not available (no camera or KVM attached), observed 2026-12-12 | PASS: 1 trace file, 365 lines, commit 60 latched 60 released 120 device_lost 1, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A5 modeset | BLOCKED: the connector offers only one mode (1080x1080@60, 1 listed); harness exit 3, observed 2026-12-12 | BLOCKED (row BLOCKED), observed 2026-12-12 | BLOCKED (row BLOCKED); the trace has 1 line (hdr), observed 2026-12-12 | BLOCKED (observed 2026-12-12) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=1502`, `crtc_active_end=true`, observed 2026-12-12 | NOT-RUN: not available (no camera or KVM attached), observed 2026-12-12 | PASS: 1 trace file, 18032 lines, commit 3006 (ok 3005, err 1), latched 3005, released 6006, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |

The wrapper's per-row verdicts, verbatim (stdout of `judge` on the full run tree,
[`judge.txt`](board-regression/rpi4-2026-12-12/judge.txt)), observed 2026-12-12:

```
ROW A1 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A2 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A3 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A4 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED
ROW A6 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
judge exit 3
```

Exit 3 means "no FAIL, but a row BLOCKED or NOT-RUN" (read from source,
`scripts/board-regression-README.md`). No row FAILed. The `WHY` lines of every
picture leg say `no capture path on this board`.

The runner summary, verbatim
([`runner.txt`](board-regression/rpi4-2026-12-12/runner.txt)), observed 2026-12-12:

```
A1 startup PASS host_start=2026-12-12T08:51:16Z host_end=2026-12-12T08:52:06Z host_seconds=50
A2 steady-state PASS host_start=2026-12-12T08:52:06Z host_end=2026-12-12T08:52:36Z host_seconds=30
A3 stop-restart PASS host_start=2026-12-12T08:52:36Z host_end=2026-12-12T08:55:07Z host_seconds=151
A4 lease-loss PASS host_start=2026-12-12T08:55:07Z host_end=2026-12-12T08:55:34Z host_seconds=27
A5 modeset BLOCKED host_start=2026-12-12T08:55:34Z host_end=2026-12-12T08:55:34Z host_seconds=0
A6 display-recovery PASS host_start=2026-12-12T08:55:34Z host_end=2026-12-12T08:56:24Z host_seconds=50
runner exit status: 3
```

### Compare against the 2026-12-08 baseline

Verbatim ([`compare.txt`](board-regression/rpi4-2026-12-12/compare.txt)), observed
2026-12-12:

```
$ sh scripts/board-regression.sh compare docs/board-regression/rpi4-2026-12-12/summary.txt docs/board-regression/rpi4-2026-12-08.baseline
SAME: the summary matches the baseline
compare exit 0
```

**There was no change**: no `CHANGED` line, so no verdict needs to be explained.
The new baseline
[`rpi4-2026-12-12.baseline`](board-regression/rpi4-2026-12-12.baseline) is this
run's summary with the known not-PASS legs as `#` lines; it holds the same
verdicts as the 2026-12-08 baseline, which is not edited. `compare` of the summary
against the new baseline also printed `SAME: the summary matches the baseline`
(exit 0). — observed 2026-12-12.

Known not-PASS legs (unchanged since 2026-12-08):

- **Picture NOT-RUN, A1-A4 and A6:** not available (no camera or KVM attached).
  — observed 2026-12-12.
- **A5 BLOCKED, all three legs:** the HDMI sink offers a single mode,
  1080x1080@60. The limit comes from the sink, not the driver (inferred, as on
  2026-12-03 and 2026-12-08).
- **A6 passes the log leg, but `still_busy=5,6`.** The row judges buffer release
  by `not_released` (commit `5c8ccd6`, read from source
  `scripts/board-scenarios.sh`), so it passes. The two on-screen buffers stay
  `Scanning` after the master loss, the behaviour plan #454 is about. — observed
  2026-12-12.

## Commits since the 2026-12-08 run

The 2026-12-08 page names its tested commit as `5d83f33`, an ancestor of
`4d102c6`. `git log --oneline 5d83f33..HEAD -- crates/composition-drm
tools/drm-harness scripts/board-scenarios.sh scripts/board-regression.sh
scripts/display-guard.sh` lists 21 commits. None changed a verdict (compare
SAME). What each did to rows A1-A6 (read from source: each commit's diff and
message; what the board showed: observed 2026-12-12):

| Commit | What it changed | Effect on A1-A6 in this run |
| --- | --- | --- |
| `55d77de2` board-scenarios.sh: stop-kill trace check accepts a `lines=` record at most the parsed count | the A3 KILL trace comparison | none seen: the KILL trace had 5 lines and `lines=5`, as on 2026-12-08, so the relaxed rule was not needed. A3 trace PASS both times |
| `3d54b7bc` board-regression.sh bundle: accept `--soc bcm2711` | the wrapper's `bundle` subcommand | no leg; the bundle step now ran through the wrapper instead of by hand (2026-12-08 "Defects seen", now fixed) |
| `cf01827f` drm-harness: `--provoke replaced` and `caps-changed` through a harness-owned backend wrapper | every harness session now runs the DRM backend inside `Provoked<DrmBackend>`; with its switches off it passes every call through | none seen: A1-A6 give no `--provoke`, and every count of A1-A4 matches 2026-12-08 exactly (A6 differs by one frame, below). The wrapper is in the path of every row, so this is the change most able to alter a leg; it did not |
| `c6caf860` trace-samples: recovery.log follows the harness's current `--trace` output | a host test (`tests/trace_check_samples.rs`) | none: not in the board path |
| `cef34237` board-scenarios.sh: call the picture hook in the provoked runs | provoked runs only | none: no provoked run and no hook in this run |
| `4b9f8cd3` board-scenarios.sh: A3 TERM verdict, A1 lease evidence, default rows | A3 now judges the TERM run's `VERDICT` (a TERM exit 0 with a FAIL verdict now fails the row); A1 notes the first `lease` line in `result.txt`; a test for the default rows | **changed the evidence, not the verdict.** A1 `result.txt` has one new line, `kernel-lease: lease route=kernel ... objects=19`; A3 `result.txt` has two new lines, `exit=0` and `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`. The TERM verdict was PASS, so A3 stays log PASS. On 2026-12-08 the TERM run also exited 0 but its VERDICT was not read |
| `21a468fa` board-scenarios.sh: `--provoke-replaced` and `--provoke-caps-changed` runs | new options, provoked runs only | none: not given |
| `f7ae5ed1` drm: keep the out-fence across the latch | `composition-drm` out-fence lifetime | none: `tools/drm-harness/src` requests no out-fence (no `out_fence`/`outfence` in it, read from source) and no out-fence appears in any log of this run (observed 2026-12-12) |
| `08a61ffe` drm: vkms test commits a frame whose in-fence is an earlier flip's out-fence | a vkms test only | none: not in the board path |
| `9d94e456` check-test-data: name the six unlisted data files in their READMEs | `crates/composition-drm/tests/data/*/README.md` | none: documentation |
| `80ce58e5` board-scenarios.sh: `--provoke-only` | a new option that skips A1-A6 | none: not given |
| `73af7b21` board-regression: bundle accepts rk3588, stm32mp257 and imx8mp | the `--soc` list of `bundle` | none |
| `87049bb3`, `ac919e20` downscale-ladder provenance comments | comments in `crates/composition-drm/tests/downscale_ladder_*.rs` | none: test comments |
| `bfe6b44e`, `476a7b53`, `7829dc43` drm-harness: fence-source rule, in-fence verdict logic, bad in-fence descriptor cases | new modules with host tests, not called by A1-A6 | none |
| `e138d6f6` drm-harness: in-fence scenarios F1-F4 (the X-10 in-fence and `sw_sync` work) | adds the F1-F4 scenarios and the `fences` group (`all` does not run them), `--fence-source` and friends; `trace.rs` only makes `now_ns` crate-visible | **none: it only adds the F1-F4 paths and does not touch rows A1-A6.** No row of `board-scenarios.sh` calls a fence scenario (read from source), and no `FENCE-` line appears in any log of this run (observed 2026-12-12). It made the harness larger (1625416 bytes on 2026-12-08, 1743624 now) |
| `5ebeee4d` drm-harness: fence docs say no board run yet | `tools/drm-harness/README.md` | none: documentation |
| `6fa57650` display-guard: explicit no-systemd record on stop and restore | prints `DISPLAY-GUARD no-systemd ...` on boards without `systemctl` | none: this board has `systemctl`; `stop` and `restore` printed `DISPLAY-GUARD none`, as on 2026-12-08 |
| `fda237d4` scripts: accept `--soc rk3572` | the `--soc` list of `bundle` and other scripts | none |

## Comparison with the 2026-12-08 Pi 4 run

| Row | 2026-12-08 at `5d83f33` (observed 2026-12-08) | 2026-12-12 at `4d102c6` (observed 2026-12-12) | Difference |
| --- | --- | --- | --- |
| row A1 | log/trace PASS, picture NOT-RUN; 1/1 per source, trace 5 lines each, `leased_not_seen=290` | the same verdicts and counts | `result.txt` now carries the lease line (`4b9f8cd3`); no verdict change |
| row A2 | log/trace PASS, picture NOT-RUN; 1800 frames, 3598 releases, 0 dropped, trace 10799 lines | the same, `result.txt` identical apart from the times | none |
| row A3 | log/trace PASS, picture NOT-RUN; TERM exit 0, KILL exit 137; KILL trace 5 lines | the same exits and trace lines; the TERM VERDICT is now read and is PASS | evidence only (`4b9f8cd3`); no verdict change |
| row A4 | log/trace PASS, picture NOT-RUN; DeviceLost after 8846 us, buffers 3,6 released, trace 365 lines | the same; DeviceLost after 8909 us | +63 us, one run each (inferred: timing noise); not judged by any leg |
| row A5 | BLOCKED, one mode (1080x1080@60) | BLOCKED, the same; `result.txt` identical apart from the times | none |
| row A6 | log/trace PASS, picture NOT-RUN; `still_busy=5,6`; relatched 1503; trace 18038 lines, commit 3007 (ok 3006, err 1) | the same verdicts and engine state; relatched 1502; trace 18032 lines, commit 3006 (ok 3005, err 1) | one frame fewer in the second run (the run is time-bounded, 25 s), as the 2026-12-08 page saw one frame more against 2026-12-03 (inferred: timing, not a behaviour change) |

No log, trace or row verdict changed, and the picture leg was not taken in either
run. — observed 2026-12-12 compared with observed 2026-12-08.

### Against the reTerminal page of the same day (same SoC)

[`board-regression-reterminal-2026-12-12.md`](board-regression-reterminal-2026-12-12.md)
ran the same harness binary (same sha256) on a CM4, kernel 6.12.47: rows A1-A4
and A6 have the same verdicts as here. A5 passes there (20 modes on the KVM sink)
and is BLOCKED here (one mode); the sink, not the SoC (inferred, as on 2026-12-08).
The reTerminal saw a kernel WARNING in `__vc4_hvs_stop_channel` at the start of
A5. This Pi 4 never gets that far in A5 (BLOCKED before any commit), and its dmesg
did not grow during the run. — observed 2026-12-12 here, quoted from that page.

## Result directory

[`board-regression/rpi4-2026-12-12/`](board-regression/rpi4-2026-12-12/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and
  the (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary), `judge.txt` (stdout and exit status of
  `judge`) and `compare.txt` (the compare against the 2026-12-08 baseline);
- `runner.txt` (the runner's stdout and exit status);
- `display-stop.txt` and `display-restore.txt`;
- `board-before.txt` and `board-after.txt` (`date -u` and `/tmp` before the run
  and after cleanup);
- the bundle
  [`scenarios-2026-12-12-regression-bcm2711.txt`](board-regression/rpi4-2026-12-12/scenarios-2026-12-12-regression-bcm2711.txt),
  with every row's `result.txt`, kernel `6.12.62+rpt-rpi-v8` and a relative
  command line.

Every file was passed through `scripts/redact-board-log.sh`, which changed none of
them. `sh scripts/check-no-board-secrets.sh -- <every file of the directory>`
printed `check-no-board-secrets: clean (files)`; the bundle step ran its own
secrets check and passed (exit 0). Three files are not committed because of their size:
`A2/rotate.trace` (1141487 bytes), `A6/recovery.trace` (1910887 bytes) and
`A6/recovery.log` (279864 bytes). Their sha256, sizes and line counts are in
[`omitted-files.sha256.txt`](board-regression/rpi4-2026-12-12/omitted-files.sha256.txt).
The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/rpi4-2026-12-12/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files, and `judge` ran on the
full tree. Judging the committed folder alone would fail the A2 and A6 trace legs
for the missing traces (inferred from the wrapper's rule 3, not run). — observed
2026-12-12.

## Defects seen (described, not fixed)

- **The ssh link dropped for about ten minutes after the run**, and the serial
  console's adapter had closed its connection at the same time (see "Connection
  drops after the run"). A link or farm fault; the run itself was complete. —
  observed 2026-12-12.
- **The `trace:` line of `result.txt` hides the refused commit** (already recorded
  on 2026-12-03 and 2026-12-08). In A6 it says `commit=3005`, but the trace has
  3006 commits (`commit_err 1`), because the line reads `commit_ok`. — observed
  2026-12-12.
- **A6 passes with the on-screen buffers still busy** (already recorded). The
  rule, not a script bug. — observed 2026-12-12.
- **The picture `WHY` text for `--capture none` is fixed** ("no capture path on
  this board"). — observed 2026-12-12.
- Fixed since 2026-12-08: `board-regression.sh bundle --soc bcm2711` works
  (`3d54b7bc`). — observed 2026-12-12. The getty redaction defect of 2026-12-08 was
  not exercised: this run wrote the tty1 getty as `getty<at>tty1` itself, so no
  file held the name-at-instance form (`redact-board-log.sh` now documents that
  it keeps the getty unit of a virtual console, read from source; not tested here).

## Not measured

- Every picture leg: no capture path, not measured.
- A5 on a sink with more than one mode: not measured on this board.
- `--provoke`, `--provoke-replaced`, `--provoke-caps-changed` and the in-fence
  scenarios F1-F4: not run (not part of rows A1-A6).
