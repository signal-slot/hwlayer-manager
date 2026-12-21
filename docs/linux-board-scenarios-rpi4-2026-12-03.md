# Linux board scenarios: A1-A6 on a Raspberry Pi 4 (BCM2711, vc4), 2026-12-03

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-03 (UTC). This page records one run of rows A1-A6 of [`board-scenarios.md`](board-scenarios.md) on a Raspberry Pi 4, with [`scripts/board-scenarios.sh`](../scripts/board-scenarios.sh) over the `tools/drm-harness` binary and `--trace` (every harness run writes a trace that the harness's `trace-check` parses and the script compares with the run's own records). The method is in [`linux-board-scenarios.md`](linux-board-scenarios.md) and is not repeated here; the earlier results this page is compared with are in [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) and [`board-regression-rpi5-2026-11-29.md`](board-regression-rpi5-2026-11-29.md). The raw logs are in `linux-board-scenarios-rpi4-2026-12-03/`.

## Portability evidence only

These runs are portability evidence and never count toward M1, M2 or M3. SoW §5.4 (the HVS backend is a portability target) and §10 (hardware integration scenarios) are what they inform. M1 is the i.MX95 Linux run (plan #453), M2 the i.MX95 Zephyr comparison (plan #455) and M3 the AM62P run; a PASS here satisfies no acceptance condition of those milestones and is not to be cited as such.

Tags: **observed 2026-12-03** (this run on the board, host clock UTC), **observed 2026-11-28 / 2026-11-29** (quoted from an earlier page, named), **read from source** (a repository file, named), **inferred** (a conclusion from the above), **not measured** (nothing was run or could be seen).

## Board facts

- observed 2026-12-03: Raspberry Pi 4 Model B Rev 1.4 (`/proc/device-tree/model`), Debian GNU/Linux 13 (trixie), kernel `6.12.62+rpt-rpi-v8` (`uname -r`). The board clock was UTC (`date -u` on the board and the host agreed to the second).
- observed 2026-12-03: `/dev/dri/card1` is the KMS device, driver `vc4` (the harness's `session ... driver=vc4`); `card0` is `v3d` (as recorded 2026-11-27 in [`vc4-plane-reach.md`](vc4-plane-reach.md)), so every run passed `--device /dev/dri/card1`.
- observed 2026-12-03: connector 33 `HDMI-A-1` connected, CRTC 100, 1080x1080, `refresh_mhz=60069`, `clock_khz=85500`; the sink offers one mode (`connector_modes ... count=1`; sysfs `modes` lists one line). The second HDMI connector is disconnected.
- observed 2026-12-03: the harness lists 17 planes on CRTC 100: primary 89, overlays 125-268 (step 11) and cursor 686, each `zpos=1..17` except the primary (`fixed:0`), none scaling (`scaling=false` in the harness record), all with the same 32 formats. Every two-planes, rotate, revoke and recovery run used planes 89 (bottom) and 125 (top).
- observed 2026-12-03: the harness ran as an ordinary user in the `video` group (no sudo).
- observed 2026-12-03: no camera or KVM is attached, so no picture was taken and no `--hook` was given.

## Run

- Tested commit: `92e6c21` (`92e6c212308bb6cbd34aaa6da3528ce271d1975d`, the integration tip). The harness was built from it with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (static aarch64 musl); `scripts/board-scenarios.sh` was copied from the same commit. observed 2026-12-03.
- Command, on the board, both files under `/tmp` (the options are those of the Raspberry Pi 5 run in [`linux-board-scenarios.md`](linux-board-scenarios.md), `--hold 30 --seconds 25`, plus `--trace`, without a hook):

  ```
  sh /tmp/board-scenarios.sh --device /dev/dri/card1 --rows A1,A2,A3,A4,A5,A6 \
      --hold 30 --seconds 25 --trace --out /tmp/board-scenarios /tmp/drm-harness
  ```

- Run time 2026-12-03T23:41:06Z-23:46:15Z (host UTC), script exit status 3 (no FAIL; A5 BLOCKED). observed 2026-12-03.
- The rows the script printed, verbatim (observed 2026-12-03; also in `board-scenarios-stdout.txt`):

  ```
  A1 startup PASS host_start=2026-12-03T23:41:06Z host_end=2026-12-03T23:41:57Z host_seconds=51
  A2 steady-state PASS host_start=2026-12-03T23:41:57Z host_end=2026-12-03T23:42:27Z host_seconds=30
  A3 stop-restart PASS host_start=2026-12-03T23:42:27Z host_end=2026-12-03T23:44:58Z host_seconds=151
  A4 lease-loss PASS host_start=2026-12-03T23:44:58Z host_end=2026-12-03T23:45:24Z host_seconds=26
  A5 modeset BLOCKED host_start=2026-12-03T23:45:24Z host_end=2026-12-03T23:45:24Z host_seconds=0
  A6 display-recovery PASS host_start=2026-12-03T23:45:24Z host_end=2026-12-03T23:46:15Z host_seconds=51
  ```

## Display state

- Before the run: `systemctl is-active` gave `inactive` for display-manager, lightdm, gdm, sddm and greetd; no weston, labwc, wayfire, Xorg, sway or cage process ran. Nothing was stopped. observed 2026-12-03.
- After the run: the same five units `inactive`, no compositor process, `getty@tty1` active, `HDMI-A-1` still connected with its one mode. Nothing needed restoring. observed 2026-12-03.
- dmesg had 509 lines before and after the run. observed 2026-12-03.
- The harness binary, the script and the result directory were removed from the board's `/tmp` after the result directory was copied back; `/tmp` afterwards held only the entries it held before the run (systemd private directories and the X11/ICE/font socket directories). observed 2026-12-03.
- No DRM, udev, seat or boot configuration was changed, no package was installed; only `--source master` and `--source kernel-lease` were used. observed 2026-12-03.

## Board: RPi4

Trace counts are `trace-check` counts of the run's trace file (the `TRACE` lines kept as `*.trace-check` beside each log). "Event types confirmed" are the `ev=` kinds present in the trace file with non-zero counts. The Verdict and Host time columns are the layout of [`scripts/check-board-results-README.md`](../scripts/check-board-results-README.md) (Host time = the row's `host_start`).

| Row | Verdict | Host time | Tag | Detail |
| --- | --- | --- | --- | --- |
| A1 | PASS | 2026-12-03T23:41:06Z | observed | startup, until 23:41:57Z (51 s). master and kernel-lease each: `VERDICT two-planes PASS 2 buffers on planes 89,125 (bottom,top)`, 1 commit / 1 latched. Trace per run: 5 lines, commit 1 (ok 1), latched 1, released 0, dropped 0, device_lost 0. Event types confirmed: hdr, check, validate, commit, latched. Lease record: 17 planes leased (89, 125-290), `leased_not_seen=290`, `objects=19`. Picture: not measured: no camera or KVM |
| A2 | PASS | 2026-12-03T23:41:57Z | observed | steady-state, until 23:42:27Z (30 s). 1800 frames, 3 buffers: presented 1800, dropped 0, missed vblanks 0, order violations 0, releases 3598. Trace: 10799 lines, commit 1800 (ok 1800), latched 1800, released 3598, dropped 0, device_lost 0. Event types confirmed: hdr, check, validate, commit, latched, released. Picture: not measured: no camera or KVM |
| A3 | PASS | 2026-12-03T23:42:27Z | observed | stop-restart, until 23:44:58Z (151 s). TERM: exit 0 after 1 commit, `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`, trace 5 lines (commit 1, latched 1). KILL: exit 137 after 1 commit, trace 1 line (hdr only). Each restart: 1 / 1, trace 5 lines (commit 1, latched 1). Released 0, dropped 0, device_lost 0 in all four. Event types confirmed: hdr, check, validate, commit, latched (KILL: hdr). Picture: not measured: no camera or KVM |
| A4 | PASS | 2026-12-03T23:44:58Z | observed | lease-loss, until 23:45:24Z (26 s). 60 frames, then `first_attempt=Err(Backend(DeviceLost))` after 8780 us, `device_lost_events=1`, `still_busy=-`, `outputs_after=0`, `planes_after=0`, buffers 3,6 released, 0 commit-like records after `before_revoke`. Trace: 365 lines, check 61, validate 62, commit 60 (ok 60), latched 60, released 120, dropped 0, device_lost 1. Event types confirmed: hdr, check, validate, commit, latched, released, device_lost. Lease: as A1. Picture: not measured: no camera or KVM |
| A5 | BLOCKED | 2026-12-03T23:45:24Z | observed | modeset, 0 s. Reason, from the harness: `the connector offers only one mode (1080x1080@60, 1 listed)`; harness exit 3. Trace: 1 line (hdr only), commit 0, latched 0. Event types confirmed: hdr. Picture: not measured: no camera or KVM |
| A6 | PASS | 2026-12-03T23:45:24Z | observed | display-recovery, until 23:46:15Z (51 s), `--loss` default (master). Before the loss 1503 / 1503 latched; loss made, `crtc_active_after_loss=false`; first frame after it refused at validate (`Backend(Platform(13))`, `NotMaster`, errno 13) after 0 ms, `reported=true`; second refused at commit (`Rejected`, errno 22); `buffers_after_loss ... 5:Scanning,6:Scanning ... busy=5,6`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run 1502 / 1502 latched, `relatched=1502`, `crtc_active_end=true`. Trace: 18032 lines, check 3007, validate 3007, commit 3006 (ok 3005, err 1), latched 3005, released 6006, dropped 0, device_lost 0. Event types confirmed: hdr, check, validate, commit (ok and err), latched, released. Picture: not measured: no camera or KVM |

### A6: what happened

The plan expected A6 to FAIL here, as on the RPi5, NanoPC-T6 and STM32MP257. It did not.

- observed 2026-12-03: the engine still does not release the two buffers that were on screen at the loss: `buffers_after_loss` shows buffers 5 and 6 `Scanning` and the `recovery_result` record has `still_busy=5,6`. This is the same state as the RPi5 A6 FAIL of 2026-11-29 (`still_busy=5,6`, [`board-regression-rpi5-2026-11-29.md`](board-regression-rpi5-2026-11-29.md)).
- read from source (`scripts/board-scenarios.sh` at `92e6c21`, A6 row, and commit `5c8ccd6`): the A6 row now judges buffer release by `not_released` (buffers busy beyond the last shown frame), as the harness's `recovery` scenario does, and no longer by `still_busy`. Here `last_shown=5,6` and `not_released=-`, so the row passes. The harness's own line is `VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 1502 commits`.
- inferred: the A6 PASS is a change of the pass rule, not a fix of the engine. The behaviour plan #454 is to change (on-screen buffers kept `Scanning` after the CRTC is lost) is unchanged on this board. No `failed:` line was written, so there is none to quote.

## Comparison with the RPi5 and CM4

Earlier values are quoted from [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) (RPi5 at `a49d6ae`, CM4, both observed 2026-11-28), the detailed RPi5 table of [`linux-board-scenarios.md`](linux-board-scenarios.md) (observed 2026-11-28) and [`board-regression-rpi5-2026-11-29.md`](board-regression-rpi5-2026-11-29.md) (RPi5 at `ea7eb76`, observed 2026-11-29).

| Row | RPi4, observed 2026-12-03 | RPi5 | reTerminal (CM4) | Difference |
| --- | --- | --- | --- | --- |
| A1 | PASS, 1/1 per source, trace commit 1 latched 1 | PASS 2026-11-28 (1/1 per source) and 2026-11-29 (trace commit 1 latched 1) | not measured (per-row table not in the 11-28 handoff) | none in the log or trace; the RPi4 leases 17 planes and leaves 290 unseen, as the RPi5 leased 17 and left 272 unseen (2026-11-28, bug 6) |
| A2 | PASS, 1800 frames, 3598 releases, 0 dropped | PASS 2026-11-28 (1800 frames, 3598 releases); log and trace PASS 2026-11-29 at 4800 frames | not measured | none in the log or trace (the RPi5 2026-11-29 row FAILs only on its picture) |
| A3 | PASS, TERM exit 0 with its own VERDICT, KILL exit 137 | PASS 2026-11-28 and 2026-11-29, same exits | not measured | none |
| A4 | PASS, DeviceLost on the first attempt after 8780 us, buffers 3,6 released | PASS 2026-11-28 (first attempt after 1278 us) and 2026-11-29 | not measured | the RPi4's first attempt took 8780 us against 1278 us on the RPi5 (one run each; inferred: not a verdict difference) |
| A5 | BLOCKED: the sink offers one mode (1080x1080@60) | PASS 2026-11-28 and 2026-11-29 (`1920x1080@60 -> 1920x1080@50`, 20 modes) | not measured (the CM4 drives `DSI-1`, observed 2026-11-28) | sink, not driver: the RPi4's 1080x1080 sink lists a single mode (inferred) |
| A6 | PASS by the current rule; buffers 5,6 still `Scanning` after the loss | FAIL 2026-11-28 and 2026-11-29 (`failed: buffers still held after the loss: 5,6`, script before `5c8ccd6`) | not measured (only predicted FAIL, inferred, in the 11-28 page) | the verdict differs because the script's A6 rule changed between the runs (read from source, `5c8ccd6`); the engine state after the loss (5,6 busy, reported at validate with errno 13, commit then refused) is the same as the RPi5 of 2026-11-29 |

- inferred: on rows A1-A4 the BCM2711 (HVS5, kernel 6.12.62) behaves like the BCM2712 (kernel 6.18.50) for this harness; no driver difference showed up in the log or the trace.
- not measured: no row can be compared with the CM4, because [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) holds no CM4 per-row result.

## Harness and script defects seen (described, not fixed)

- observed 2026-12-03: **the summary lines carry no `ROW` prefix.** `scripts/board-scenarios-README.md` ("Host time") says each row prints `ROW name RESULT host_start=..`; the script prints `A1 startup PASS host_start=...` (read from source: `scripts/board-scenarios.sh`, the `echo "$1 $2 $st host_start=..."` line). `scripts/scenario-report-README.md` describes the form without `ROW`, so it is the board-scenarios README that is off.
- observed 2026-12-03: **`scripts/scenario-report.py` redacts the mode string.** Given this run's stdout and `result.txt` files, it turned the A5 reason into `the connector offers only one mode (<redacted>, 1 listed)`: `1080x1080@60` was taken for a `user@host`. Commit `2a90976` taught `check-no-board-secrets.sh` the `WxH@Hz` shape; the report script's redaction does not have it.
- observed 2026-12-03: **the script's `trace:` line hides the refused commit.** In A6 the trace has 3006 `commit` lines (3005 ok, 1 error), but the row's evidence line says `trace: commit=3005`, because the script reads `commit_ok` (read from source: `scripts/board-scenarios.sh`, `tc=$(tget commit_ok)`). The refused commit after `master_back` is only seen in `recovery.trace-check`.
- observed 2026-12-03: **the kernel lease holds a plane the engine never uses** (bug 6 of [`linux-board-scenarios.md`](linux-board-scenarios.md), first seen on the RPi5 2026-11-28): 17 planes leased, the engine keeps 16, `leased_not_seen=290`. The row still passes.
- observed 2026-12-03: **A6 passes with on-screen buffers still busy.** Not a script bug: the rule follows the harness (`5c8ccd6`). It means A6 no longer detects the buffer-release behaviour plan #454 is about; a reader must look at `still_busy` in the row's evidence.
- read from source (`scripts/board-scenarios.sh` header): an A3 KILL run's trace holds only what the process had written; here 1 line (hdr), which the script only parses. Expected, listed for completeness.

## Raw logs

`linux-board-scenarios-rpi4-2026-12-03/` holds the script's result directory as copied from the board: per row `result.txt`, each harness run's `.log`, `.trace` and `.trace-check`, plus `board-scenarios-stdout.txt` (the six row lines and the exit status). Scrubbing (observed 2026-12-03): the files were searched for host names, user names, addresses, tty paths and `@` forms; the only paths in them are `/dev/dri/card1` and the `/tmp/board-scenarios/...` trace paths the harness echoes, which identify nothing. The empty `*.trace-check.err` files were dropped. Two traces are cut for size: `A2/rotate.trace` (10799 lines) and `A6/recovery.trace` (18032 lines) keep their first and last 40 lines, with a comment line giving the full line count and the full file's sha256; their `.trace-check` counts are of the full files.

## Fold-in proposals

For plan #461; this page edits none of these files.

`docs/board-scenarios.md`, a results line under the A1-A6 table (portability evidence):

```
- Raspberry Pi 4 (BCM2711, vc4, kernel 6.12.62+rpt-rpi-v8), observed 2026-12-03 at 92e6c21, with --trace: A1 PASS, A2 PASS, A3 PASS, A4 PASS, A5 BLOCKED (the sink offers one mode, 1080x1080@60), A6 PASS by the not_released rule (5c8ccd6) with buffers 5,6 still Scanning after the loss. Portability evidence only; never counts toward M1, M2 or M3. See docs/linux-board-scenarios-rpi4-2026-12-03.md.
```

`docs/open-issues.md`, X-02 (board scenario runs), an evidence line:

```
- observed 2026-12-03: A1-A6 on the Raspberry Pi 4 (BCM2711, vc4) with scripts/board-scenarios.sh --trace at 92e6c21: A1-A4 and A6 PASS, A5 BLOCKED (single-mode sink); no camera or KVM, so no picture leg. docs/linux-board-scenarios-rpi4-2026-12-03.md. Portability evidence, not M1.
```

`docs/open-issues.md`, X-03 (trace and display recovery), an evidence line:

```
- observed 2026-12-03 (RPi4, 92e6c21): every harness run wrote a trace that trace-check parsed (failed=0) and whose counts matched the runs' records; event types seen: hdr, check, validate, commit (ok and err), latched, released, device_lost. A6 passes by the not_released rule, but the engine still leaves the on-screen buffers 5,6 Scanning after the CRTC is lost (still_busy=5,6), the behaviour plan #454 is to change. The script's trace: line counts commit_ok only, so the refused commit after master_back is visible only in trace-check output.
```
