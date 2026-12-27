# Board regression run: i.MX 8M Nano EVK (imx-drm, LCDIF) with CPU pre-composition, rows A1-A6, observed 2026-12-26, picture leg and A5 reruns observed 2026-12-27

This run repeats rows A1-A6 of [`board-regression-imx8m-nano-evk-2026-12-24.md`](board-regression-imx8m-nano-evk-2026-12-24.md)
with `--precompose` (the one-plane variants of [`board-scenarios.md`](board-scenarios.md) §6, design:
[`precomposition-design.md`](precomposition-design.md)), as the Armadillo-X2 run of
[`board-regression-armadillo-x2-precompose-2026-12-24.md`](board-regression-armadillo-x2-precompose-2026-12-24.md) did.
Plan #491, items `precompose-a1a6` (2026-12-26 run), `precompose-picture` (2026-12-27 rerun with the picture leg),
`a5-camera-picture`, `a5-kvm-mode` and `a5-camera-mode` (2026-12-27 A5-only reruns).
Method and pass rule: [`board-regression.md`](board-regression.md).

**Final verdicts (2026-12-27 rerun, judged with `--capture kvm`): A1, A2, A3, A4 and A6 PASS on log, picture and trace.
A5 is log PASS and trace PASS, but its picture leg is FAIL, so its row is FAIL.** No KVM frame exists for A5: the
NanoKVM answered "screenshot capture is temporarily unavailable" each time the board switched to 1280x720, in the full
run and in two A5-only reruns (observed 2026-12-27). The fault is in the capture path at 1280x720, not in the board,
because the board's log and trace for A5 pass (inferred). See [Picture leg, observed 2026-12-27](#picture-leg-observed-2026-12-27).

**A5 picture with the camera (observed 2026-12-27, item `a5-camera-picture`): FAIL, row stays FAIL.** Two A5-only
`--precompose` reruns were pictured by the tailvision camera that faces the board's 800x800 round HDMI panel, not the
KVM. The panel's backlight went off for the whole 1280x720 hold in all six pictures of the hold. No blue bottom plane
and no red top plane were on screen, and camera-check failed every region. Log and trace PASS again. Before the switch
(about 1 s at 800x800) and after the restore, the camera saw only a lit panel with no scene. A second sink now
shows no picture at 1280x720, after the KVM. That points at the board's 1280x720 output or the shared HDMI path rather
than one capture device (inferred, not measured). See [A5 picture with the camera](#a5-picture-with-the-camera-observed-2026-12-27).

**A5 with `--a5-mode` on the KVM (observed 2026-12-27, item `a5-kvm-mode`): FAIL at 720x480@60 and at 640x480@60,
row stays FAIL.** Two A5-only `--precompose` reruns switched to the smaller advertised modes instead of 1280x720.
Both printed `VERDICT modeset PASS` and passed the trace, but the NanoKVM gave no frame in either 200 s hold, even
after power cycles. Its picture verdict is `kvm-capture-unavailable` at both modes. The KVM has so far given frames on
this board only at 800x800 (inferred from 2026-12-27 runs at four modes). See
[A5 with --a5-mode on the KVM](#a5-with---a5-mode-on-the-kvm-observed-2026-12-27).

**A5 with `--a5-mode` on the camera (observed 2026-12-27, item `a5-camera-mode`): FAIL at 720x480@60 and at
640x480@60, row stays FAIL.** The same two A5-only reruns were made again, this time pictured by the tailvision camera
on the round 800x800 panel. Both runs gave `VERDICT modeset PASS` and trace PASS. In each 200 s hold the panel went
dark within about 10 s of the switch and stayed dark, so camera-check failed every region of all 10 judged pictures.
After each restore to 800x800 it lit again. The panel and the KVM now show a picture only at 800x800, among the four
modes tried (inferred from the 2026-12-27 runs). See
[A5 with --a5-mode on the camera](#a5-with---a5-mode-on-the-camera-observed-2026-12-27).

The 2026-12-26 run had log and trace PASS in all six rows. Every row met the two composed-evidence checks of
board-scenarios.md §6.5, and the runner printed PASS for every row (exit 0). On 2026-12-24 the same rows had stopped at
`Plan(NoPlane { layer: 1, .. })` before their first commit. The picture leg did not run on 2026-12-26. Every
`cube_screenshot` call failed, and the sink was an 800x800 display (EDID monitor name `WSD034`). So the judge printed
picture and row NOT-RUN for every row (judge exit 3). Both runs used 800x800, not the 1920x1080 of 2026-12-24.

## Portability evidence only

This run is SoW §5.3 / §10 portability evidence. It never counts toward M1, M2 or M3; no row of this page satisfies
an acceptance condition of those milestones. **A composed frame is a CPU-flattened framebuffer, not hardware
composition.** The LCDIF scanned out one plane (primary 33). The engine had already blended the upper layer into that
plane's buffer on the CPU. SoW §9 M1 criterion 3 says a flattened or composited single framebuffer does not count (read
from source: board-scenarios.md §6.1). Nothing here shows that the LCDIF composes two planes.

Tags: **observed 2026-12-26** and **observed 2026-12-27** (seen in that session; board `date -u`, host UTC for KVM
shots), **read from source** (file named),
**inferred** (reasoned from observed values), **not measured**. Board identifiers (host name, addresses, serial
numbers, UART path, machine and boot ids) are not written here.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `179e25262cef` (tip of `main` this item started from); no code or script changed | observed 2026-12-26 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (exit 0, 75 s; `toolchain: rustup, target: aarch64-unknown-linux-musl`, rustc 1.100.1, `rust-lld`), with `CARGO_PROFILE_RELEASE_OPT_LEVEL=z`, `_LTO=true`, `_CODEGEN_UNITS=1`, `_STRIP=symbols` in the environment to shorten the console transfer (no repository file changed); static aarch64 musl, stripped, 1257496 bytes, sha256 `6bd10e42…dad621d`, the same on the board ([`binaries.sha256`](board-regression/imx8m-nano-evk-precompose-2026-12-26/binaries.sha256)) | observed 2026-12-26 |
| Board scripts | `board-scenarios.sh` (sha256 `aaa3dfb0…5f3912`) and `display-guard.sh` (`1c56835a…fe518`) of the same commit, plus two helpers that are not repository files (`mark-hook.sh`, `run.sh`, text in [`board-helpers.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/board-helpers.txt)); `sha256sum -c` on the board printed `OK` for all five | observed 2026-12-26 |
| Access, transfer | serial console only (no ssh). The five files went to one `mktemp -d /tmp/pc.XXXXXX` directory (`<W>`) as one tar, `xz -9e`, base64 stream (732891 bytes) typed into `cat > x.b64` with echo off, paced at 9000 bytes/s (81.4 s); archive and file sha256 equal on host and board. The results came back as one `tar \| xz -9` archive printed as base64 on the console (81584 bytes, sha256 equal on both sides) | observed 2026-12-26 |
| Board / kernel | NXP i.MX Distro with Wayland and XWayland `6.18-wrynose`, `Linux 6.18.20-2.0.0-gb096ce610e95 aarch64` (`uname -srm`) | observed 2026-12-26 |
| Boot | The board booted once at about 07:17 UTC, after the lease began and before this session typed anything. The console showed U-Boot and the kernel boot, and uptime was 225 s at 07:21:06. This session did not call the power switch; its tool server did not connect in this session. What restarted the board is not known (not measured). No further reboot: uptime rose steadily to 1568 s at 07:43:29 | observed 2026-12-26 |
| Clock | `systemd-journald` logged `Time jumped backwards` at uptime 1213 s (about 07:37), before the run. All run times below are after that step | observed 2026-12-26 |
| DRM device | `/dev/dri/card1` (`imx-drm`, `driver=imx-drm profile=generic`); `card0` is galcore's node and was not used | observed 2026-12-26 |
| Output | `HDMI-A-1` connector 37, CRTC 35, plane 33 (primary, zpos fixed 0, no alpha, no scaling), no overlay (`overlays=- objects=3` in the A1 lease). Mode **800x800@60** (59400 kHz), 6 modes: `800x800 1280x720 1280x720 720x480 720x480 640x480` | observed 2026-12-26 |
| Sink | EDID 256 bytes, monitor name descriptor `WSD034`; the boot log also named a `Waveshare-034-HD` USB input device. On 2026-12-24 the same connector listed 14 modes with 1920x1080 first (the NanoKVM). That the HDMI cable now goes to a 3.4-inch 800x800 HDMI display and not to the NanoKVM is inferred from the EDID, the mode list and the KVM's failures ([`kvm-attempts.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/kvm-attempts.txt)) | observed 2026-12-26 (EDID, modes); inferred (cabling) |
| Capture | NanoKVM `cube_screenshot`, five calls from about 07:18 to 07:43 UTC: one connect timeout, then `failed to capture screenshot` every time. No picture, so no `pictures.log`. The KVM lag of 2026-12-24 could not be seen or measured | observed 2026-12-26 |
| Command | `board-scenarios.sh --out <W>/scen --precompose --trace --seconds 10 --frames 600 --pause 10 --modeset-compare drawing --device /dev/dri/card1 --connector HDMI-A-1 --hook <W>/mark-hook.sh <W>/drm-harness`, started with `setsid` from `run.sh`. The hook appended `MARK <utc> ROW PHASE [LABEL]` to `marks.log` and echoed it to the console. The holds were kept short (`--seconds 10`) because with no picture path there was nothing to wait for | observed 2026-12-26 |
| Run | board time 07:38:57 to 07:41:50 UTC (173 s); `runner exit status: 0` | observed 2026-12-26 |
| cpufreq | governor `ondemand`, 1400000 kHz just before the run (not changed) | observed 2026-12-26 |

No package installed, no module loaded, no reboot or power cycle by this session, no boot-chain, command-line, DRM,
udev or seat configuration changed, no connector forced, no mode forced. — observed 2026-12-26.

## Display service (display-guard)

- Before the stop, `weston.service` and `weston.socket` were active, and `weston` and `seatd` held `/dev/dri/card1`
  (`/proc/*/fd`). — observed 2026-12-26.
- Stop line (`guard-stop.txt`), 07:38:50 UTC:

  ```
  Stopping 'weston.service', but its triggering units are still active:
  weston.socket
  DISPLAY-GUARD stopped weston.service
  stop exit=0
  ```

  Afterwards `weston.service` was `inactive`, `weston.socket` `active`, and no process held `card1`. — observed 2026-12-26.
- Restore line (`guard-restore.txt`), 07:42:00 UTC, after the run:

  ```
  DISPLAY-GUARD restored weston.service active
  restore exit=0
  active
  ```

  Afterwards `weston` and `seatd` hold `card1` again, `weston`, `weston-keyboard` and `weston-desktop-shell` run, and
  debugfs shows plane 33 scanning out a framebuffer (`fb=44`, `crtc-pos=800x800+0+0`). `weston.service` was still
  `active` at 07:43:29. **Weston could not be confirmed on the KVM**, because the KVM had no picture (above). — observed 2026-12-26.

## Results

This section is the 2026-12-26 run. Its final verdicts were replaced by the 2026-12-27 rerun
([below](#picture-leg-observed-2026-12-27)). The 2026-12-26 judge (`sh scripts/board-regression.sh judge RUNDIR --board
imx8m-nano-evk --commit 179e25262cef --date 2026-12-26 --source board --capture kvm --width 800 --height 800 --out
summary.txt`) printed `log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN` for each of A1-A6, with judge exit 3
(`judge.txt`, verbatim there). Observed 2026-12-26.

`summary.txt` gives the reason `WHY A<n> picture no pictures.log` for every row. The recorded run is the
`--capture kvm` one, because the board's capture path is the KVM and its reason text is accurate. The `--capture none`
judge (`judge-capture-none.txt`, `summary-capture-none.txt`) prints the same ROW lines and exit 3, with the reason "no
capture path on this board". — observed 2026-12-26.

The runner summary, verbatim (`runner.txt`), observed 2026-12-26:

```
A1 startup PASS host_start=2026-12-26T07:38:57Z host_end=2026-12-26T07:39:18Z host_seconds=21
A2 steady-state PASS host_start=2026-12-26T07:39:18Z host_end=2026-12-26T07:39:58Z host_seconds=40
A3 stop-restart PASS host_start=2026-12-26T07:39:58Z host_end=2026-12-26T07:41:00Z host_seconds=62
A4 lease-loss PASS host_start=2026-12-26T07:41:00Z host_end=2026-12-26T07:41:18Z host_seconds=18
A5 modeset PASS host_start=2026-12-26T07:41:18Z host_end=2026-12-26T07:41:29Z host_seconds=11
A6 display-recovery PASS host_start=2026-12-26T07:41:29Z host_end=2026-12-26T07:41:50Z host_seconds=21
runner exit status: 0
```

`runner.err` holds one line, the shell's `Killed` notice for A3's SIGKILLed run (expected). — observed 2026-12-26.

### Per row, with the §6.5 composed evidence

The VERDICT lines are quoted from each row's `result.txt`. `precompose: composed=N` and `trace: compose=N` are the
runner's §6.5 checks. Every successful `validate` line of the ten traces names one plane for two layers
(`layers=2 n=1`, 1149 lines, `assign=0:33:...` only). The three `validate` lines without an assignment are the expected
loss lines of A4 (`backend.device_lost`, `plan.unknown_output`) and A6 (`backend.platform errno=13`). All observed 2026-12-26.

| Row | log (VERDICT) | §6.5 evidence | picture (2026-12-26 / final, 2026-12-27) | trace (trace-check) | row (2026-12-26 / final, 2026-12-27) |
| --- | --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 33 (bottom,top); composed 1 (layer 1 into layer 0, 160000 pixels)`; the lease held connector 37, CRTC 35, primary 33, `overlays=- objects=3` | composed=1 and compose=1 for each run | NOT-RUN: no pictures.log (KVM had no picture) / PASS | PASS: 2 files, 7 lines each: commit 1, compose 1, latched 1, released 1 | NOT-RUN / PASS |
| A2 steady-state | PASS: `VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 1794 missed vblanks; composed 600 (layer 1 into layer 0, 96000000 pixels)` | composed=600 = presented 600; `composed=600 blend_releases=600`; trace compose=600 | NOT-RUN: as A1 / PASS | PASS: 4200 lines: commit 600, compose 600, latched 600, released 1199 | NOT-RUN / PASS |
| A3 stop-restart | PASS: TERM exit 0 `stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1 (...)`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS ...; composed 1 (...)` | composed=1 on TERM and both restarts; compose=1 in all four traces, the KILL one included | NOT-RUN: as A1 / PASS | PASS: 4 files, 7 lines each | NOT-RUN / PASS |
| A4 lease-loss | PASS: `VERDICT revoke PASS 60 frames on planes 33, then revoked: DeviceLost once, buffers 1 released; composed 106 (...)`; `lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0`, `commit-like records after before_revoke=0` | composed=106 = commits 106 (60 frames plus the frames of the `--pre-revoke-ms 3000` hold, inferred); compose=106 | NOT-RUN: as A1 / PASS | PASS: 747 lines: commit 106, compose 106, latched 106, released 212, device_lost 1 | NOT-RUN / PASS |
| A5 modeset | PASS: `VERDICT modeset PASS 800x800@60 -> 1280x720@60: 16 commits latched before, 120 after the switch; 800x800@60 restored; composed 136 (...)`, `modes=6` | composed=136 = commits 136; compose=136 | NOT-RUN: as A1 / FAIL (no KVM frame at 1280x720) | PASS: 951 lines: commit 136, compose 136, latched 136, released 270 | NOT-RUN / FAIL |
| A6 display-recovery | PASS: `VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (7); a new run latched 150 commits; composed 300 (...)`; `second=error:commit:Backend(Rejected)`, `relatched=150 crtc_active_end=true` | composed=300 (150 before and 150 after); compose=300 | NOT-RUN: as A1 / PASS | PASS: 2105 lines: commit 300, compose 300, latched 300, released 599 | NOT-RUN / PASS |

- **A6, the commit that failed after its blend (board-scenarios.md §6.4).** The harness log has 301 `compose` records.
  One of them is `compose submission=- destination=0 destination_buffer=3 blended=1 pixels=160000 blend_us=47590 result=Backend(Rejected)`:
  the blend ran, then the commit was refused while the display was lost. The trace has 300 `compose` lines, as on the
  X2 (1200 there), and the VERDICT's `composed 300` leaves this blend out too. — observed 2026-12-26.
- **No `AlreadyBlended`, no blended destination reused.** No row printed `AlreadyBlended`. A2 releases are 1199 =
  599 + 600 `blend_releases`, as the runner's `--precompose` count expects. — observed 2026-12-26.
- **A5 had a mode to switch to.** The 800x800 sink offers 1280x720@60, and the harness switched to it, latched 120
  commits there and restored 800x800@60. — observed 2026-12-26.
- **The scene is smaller than on 2026-12-24.** At 800x800 the upper layer covers 400x400 = 160000 pixels (640x360 =
  230400 after A5's switch to 1280x720), against 960x540 on a 1920x1080 output. The per-pixel cost below can be
  compared with the bench, but the frame rate cannot be compared with a 1920x1080 run (inferred).
- **Frame rate.** A2's 600 frames took 40 s, about 67 ms per frame (15 fps), with 1794 missed vblanks, 3 per frame.
  A blend of about 48 ms plus the wait for the next vblank covers 4 periods of 16.7 ms (inferred from the
  `blend_us` values and the miss count).

### Per-frame blend time inside the rows

`blend_us` from the harness's `compose` records. It times the whole `DrmBlender` call around `commit_with_blender` on dumb
buffers, so a CPU map per blend is included (as the X2 page describes the same harness record). The
overlay is XRGB8888, `Opaque`. The CETRACE `compose` lines carry `blend_dur=0` (the engine has no clock). — observed 2026-12-26.

| Row run | compose records | covered pixels | blend_us min | blend_us median | blend_us max | median per covered pixel |
| --- | --- | --- | --- | --- | --- | --- |
| A1 master | 1 | 160000 | 48394 | 48394 | 48394 | 302.5 ns |
| A1 kernel-lease | 1 | 160000 | 48362 | 48362 | 48362 | 302.3 ns |
| A2 rotate | 600 | 160000 | 47722 | 48480 | 55974 | 303.0 ns |
| A3 TERM / KILL | 1 / 1 | 160000 | 48037 / 47913 | — | — | 300.2 / 299.5 ns |
| A4 revoke | 106 | 160000 | 47902 | 48747 | 52027 | 304.7 ns |
| A5 before the switch | 16 | 160000 | 48172 | 48374 | 50325 | 302.3 ns |
| A5 after the switch (1280x720) | 120 | 230400 | 69271 | 69903 | 70458 | 303.4 ns |
| A6 recovery (incl. the rejected one) | 301 | 160000 | 47590 | 48608 | 51670 | 303.8 ns |

The rows' opaque blends cost 300-305 ns per covered pixel. That matches the 304 ns of the 256x256 opaque cases of
[`precompose-bench-imx8m-nano-evk-2026-12-24.md`](precompose-bench-imx8m-nano-evk-2026-12-24.md), and stays below
its 364 ns for the 1920-wide overlays (inferred comparison: separate builds and sessions, one run each).

### Compare against the 2026-12-24 baseline

```
$ sh scripts/board-regression.sh compare docs/board-regression/imx8m-nano-evk-precompose-2026-12-26/summary.txt docs/board-regression/imx8m-nano-evk-2026-12-24.baseline
CHANGED CAPTURE: baseline=none run=kvm
CHANGED A1 log: baseline=FAIL run=PASS
CHANGED A1 trace: baseline=FAIL run=PASS
CHANGED A1 row: baseline=FAIL run=NOT-RUN
...  (the same three lines for A2-A6)
DIFFERENT: 19 change(s) against the baseline
compare exit 1
```

Observed 2026-12-26 (`compare.txt` has every line). The changes are the expected effect of `--precompose`. The rows now
commit, so the log and trace legs run and pass. The picture leg stays NOT-RUN, now for a different reason (no picture
from the KVM, not "no commit"). No leg got worse. The 2026-12-24 baseline stays as it is, because a run without
`--precompose` would still stop at NoPlane (inferred). No new baseline is written: with the picture leg NOT-RUN, this
run is not the reference a later precompose run should be compared against (inferred).

## Picture leg, observed 2026-12-27

Plan #491, item `precompose-picture`. The same six rows were run again with `--precompose`, this time with KVM
pictures. Holds were 200 s (`--seconds 200`), and A2 drew 3000 frames. The pictures were judged with `--capture kvm`.
Evidence: [`board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27/`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27/).
`board-scenarios.sh` has no capture option. Its `--hook` marks the holds, and the pictures were taken by hand with
`cube_screenshot`, as on the X2 page.

### Session, 2026-12-27

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `538d475a9fb5` (tip of `main` this item started from); no code or script changed | observed 2026-12-27 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` with the same four `CARGO_PROFILE_RELEASE_*` variables as on 2026-12-26 (rustc 1.100.1); static aarch64 musl, stripped, 1296472 bytes, sha256 `5400bf8f…02aefc` on host and board ([`binaries.sha256`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27/binaries.sha256)) | observed 2026-12-27 |
| Board scripts | `board-scenarios.sh` (sha256 `8a382116…10cf0`) and `display-guard.sh` (`1c56835a…e518`) of that commit; `mark-hook.sh` and `run.sh` with the text of [`board-helpers.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/board-helpers.txt); all five equal on host and board | observed 2026-12-27 |
| Transfer | serial console only (no ssh). In: one tar, `xz -9e`, base64 stream (755861 bytes) typed into `cat` in one `mktemp -d /tmp/pc.XXXXXX` directory, paced at 9000 bytes/s (171 s); archive sha256 equal on both sides. Out: one `tar \| xz -9` archive (1359302 bytes of base64). Printed in one piece at full speed, most of it was lost on the way (117208 bytes arrived; a second try with 0.7 s pauses still lost about half). It came back whole as 664 numbered 2048-byte chunks, each with its md5, and missing chunks were asked for again (3 rounds: 664, 159, 13). sha256 `0b3075f2…d25c` equal on both sides | observed 2026-12-27 |
| Board / kernel | `Linux 6.18.20-2.0.0-gb096ce610e95 aarch64`; up 44 min at 03:39:49 UTC, so booted about 02:55 UTC, before this lease (03:29 UTC). Not rebooted or power-cycled by this session | observed 2026-12-27 |
| State found | `weston.service` active, a `weston-simple-egl -f` client drawing a turning triangle (the KVM showed it), and a `sleep 100000` shell. Four files in `/tmp` from 02:56 to 03:05 UTC (`h.py`, `h.log`, `p.py`, `mt.log`): an I2C reader for the HDMI bridge and a `/dev/mem` register reader/writer. None of them is this session's. They were left in place, and whether registers were written is not known (not measured) | observed 2026-12-27 |
| Output | `card1` `HDMI-A-1` `connected`, 800x800@60, the same 6 modes as on 2026-12-26; EDID name still `WSD034`. The KVM returned 800x800 frames of the board's picture, so the KVM sees the board's output while the EDID is the 800x800 display's. How it is cabled (splitter or pass-through) was not looked at (inferred from the frames, not measured) | observed 2026-12-27 |
| Command | `board-scenarios.sh --out <W>/scen --precompose --trace --seconds 200 --frames 3000 --pause 10 --modeset-compare drawing --device /dev/dri/card1 --connector HDMI-A-1 --hook <W>/mark-hook.sh <W>/drm-harness` (`run.sh <W> 200 3000`, started with `setsid`). Then twice `--rows A5` with the same options (`runner-a5-rerun1.txt`, `-rerun2.txt`) | observed 2026-12-27 |
| Run | board time 03:41:28 to 04:18:42 UTC, `runner exit status: 0`, all six rows PASS ([`runner.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27/runner.txt)). A5 reruns 04:18:52-04:22:14 and 04:23:08-04:26:30, both PASS, exit 0 | observed 2026-12-27 |
| Display service | `display-guard.sh stop` at 03:39:56 (`DISPLAY-GUARD stopped weston.service`, `stop exit=0`, then `weston.service` inactive, `weston.socket` active). `restore` at 04:26:52 (`DISPLAY-GUARD restored weston.service active`, `restore exit=0`). The KVM showed the Weston desktop (GoPoint panel) at 05:03:10 UTC | observed 2026-12-27 |
| Capture | NanoKVM `cube_screenshot`, about 45 calls; every call with its result is in [`kvm-timeline.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27/kvm-timeline.txt). The KVM's USB power (`kvm-imx8m-nano-power`) was cycled four times: 04:14:11, 04:19:51, 04:23:14 and about 05:01:40. Its tool server failed some calls ("connection reset") and answered on retry | observed 2026-12-27 |

### The KVM on this board, 2026-12-27

- **Lag.** The KVM's picture runs late, and the delay changes. A2 began at 03:48:09 and its moving bars appeared between
  03:48:46 and 03:49:28 (37-79 s late). A2 ended at 03:51:29, but its bars were still moving on the KVM at 03:54:29
  and gone at 03:55:13 (180-224 s late). A4's bars, drawn from 04:05:11, appeared between 04:06:27 and 04:07:12
  (69-121 s late). The lag grew while every frame changed (A2) and shrank during the static A3 holds (inferred from those
  bounds). After Weston stopped, the old picture stayed until 03:41:23, and A1's scene first appeared at 03:44:42, 194 s
  after A1 began. — observed 2026-12-27.
- **No frame at 1280x720.** A5 switches to 1280x720 about 1 s after its first commit (`16 commits latched before`).
  From 04:10:00 every `cube_screenshot` answered "screenshot capture is temporarily unavailable". That did not change
  after 800x800 came back at 04:12:00 (still unavailable at 04:13:56). A KVM power cycle at 04:14:11, with the board at
  800x800, gave a frame at 04:15:06. Power cycles during the two A5 reruns, with the board at 1280x720, gave no frame
  for 127 s and 208 s. After the second rerun the KVM stayed unavailable even with Weston at 800x800, until the power
  cycle at about 05:01:40. So the KVM did not capture this board's 1280x720 signal, and after a mode change it needed a
  power cycle. — observed 2026-12-27. Why (KVM firmware, the cabling, or the bridge's 1280x720 timing) is not measured.

### Results, 2026-12-27

The judge's per-row verdicts, verbatim ([`judge.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27/judge.txt)),
observed 2026-12-27:

```
$ sh scripts/board-regression.sh judge RUNDIR --board imx8m-nano-evk --commit 538d475a9fb5 --date 2026-12-27 \
    --source board --capture kvm --width 800 --height 800 --evidence EV --out summary.txt
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=PASS trace=PASS row=PASS
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=PASS trace=PASS row=PASS
ROW A5 log=PASS picture=FAIL trace=PASS row=FAIL   (current: --a5-mode 720x480@60 and 640x480@60, KVM, observed 2026-12-27; see "A5 with --a5-mode on the KVM")
ROW A6 log=PASS picture=PASS trace=PASS row=PASS
judge exit 1
```

`summary.txt` gives `WHY A5 picture hold-start-1: kvm-capture-unavailable`: `pictures.log` names no
file for A5's hold, only that verdict, because no frame of the 1280x720 mode exists. The other rows give `N pictures
PASS`. — observed 2026-12-27.

The A5 line above is the current one for A5. This judge printed it for the 1280x720 target with the same four
verdicts and no annotation ([`judge.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27/judge.txt)).
The later `--a5-mode` reruns at 720x480@60 and 640x480@60 printed the same verdicts again, on the KVM
([below](#a5-with---a5-mode-on-the-kvm-observed-2026-12-27)) and with the camera
([below](#a5-with---a5-mode-on-the-camera-observed-2026-12-27), `camera-check FAIL`, panel dark). — observed 2026-12-27.

**Portability evidence only (SoW §5.3 / §10); never M1, M2 or M3.** A PASS picture shows a CPU-flattened frame on
one plane (33), and a KVM picture of it looks the same as a two-plane picture. It does not show that the LCDIF composes
two planes (inferred, board-scenarios.md §6.2).

| Row | log (VERDICT, 2026-12-27) | §6.5 evidence | picture (KVM, camera-check distance / tolerance) | trace | row | tag |
| --- | --- | --- | --- | --- | --- | --- |
| A1 startup | master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 33 (bottom,top); composed 1 (layer 1 into layer 0, 160000 pixels)` | composed=1, compose=1 each | PASS, 2 pictures (03:44:42 master, 03:47:55 kernel-lease): two-planes scene, blue 21.1, red 32.3 / 40 | PASS, 7 lines each | PASS | observed 2026-12-27 |
| A2 steady-state | `VERDICT rotate PASS 3000 frames, 3 buffers per plane, 5999 releases in order, 0 dropped, 8994 missed vblanks; composed 3000 (...)` | composed=3000, `blend_releases=3000`, compose=3000 | PASS, 1 picture (03:49:28): rotate scene, two white bars (layer 0's and layer 1's); blue 21.1, red 32.3 / 86, median | PASS, 21000 lines: commit 3000, latched 3000, released 5999 | PASS | observed 2026-12-27 |
| A3 stop-restart | TERM exit 0 `stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1`; KILL after 1 commit (`Killed` in `runner.err`); both restarts `VERDICT two-planes PASS ...; composed 1` | composed=1, compose=1 in all four traces | PASS, 4 pictures (03:56:35, 03:59:54, 04:02:50, 04:05:40): two-planes scene each; blue 21.1, red 32.3 / 40 | PASS, 4 files, 7 lines each | PASS | observed 2026-12-27 |
| A4 lease-loss | `VERDICT revoke PASS 60 frames on planes 33, then revoked: DeviceLost once, buffers 3 released; composed 105 (...)` | composed=105, compose=105 | PASS, 1 picture after the revoke (04:07:57, the same frame as 04:07:12): bars, no borders; blue 77.0 (a white bar lies in the region), red 39.5, "no white frame" 39.4, "no yellow frame" 37.5 / 86 | PASS, 740 lines: commit 105, device_lost 1 | PASS | observed 2026-12-27 |
| A5 modeset | `VERDICT modeset PASS 800x800@60 -> 1280x720@60: 16 commits latched before, 2398 after the switch; 800x800@60 restored; composed 2414 (...)`; reruns 1 and 2: the same with 2397 after, composed 2413 | composed=2414, compose=2414 | **FAIL: no frame.** The KVM was unavailable from 04:10:00 (and in both reruns). **Camera (tailvision, not the KVM), observed 2026-12-27: FAIL.** The round 800x800 panel was dark (backlight off) in all 6 pictures of the 1280x720 hold of two more A5 runs; red top plane 177.8-196.7 / 40, no blue ([below](#a5-picture-with-the-camera-observed-2026-12-27)). **KVM with `--a5-mode` 720x480@60 and 640x480@60, observed 2026-12-27: FAIL**, no frame in either hold ([below](#a5-with---a5-mode-on-the-kvm-observed-2026-12-27)). **Camera with `--a5-mode` 720x480@60 and 640x480@60, observed 2026-12-27: FAIL**, panel dark in 9 of 10 hold pictures and fading with no scene in the first of run 2; red top plane 180.6-211.9 / 40 ([below](#a5-with---a5-mode-on-the-camera-observed-2026-12-27)) | PASS, 16897 lines: commit 2414, latched 2414, released 4826 | **FAIL** (picture leg only, KVM and camera) | observed 2026-12-27 |
| A6 display-recovery | `VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5); a new run latched 3000 commits; composed 6001 (...)` | composed=6001, compose=6001 | PASS, 2 pictures: before the loss (04:15:06, two-planes, blue 21.1, red 32.3) and after the recovery (04:17:30, `RECOVERED`: green 33.5, yellow 29.5) / 40 | PASS, 42012 lines: commit 6001, latched 6001, released 12001 | PASS | observed 2026-12-27 |

Distances from `pictures/*.check.txt`. Which phase each picture belongs to is inferred from
the lag bounds above:

- A2, A4 and A6-after are certain: their scenes differ from everything around them.
- A6-before: the KVM had been power-cycled at 04:14:11, so the 04:15:06 frame is from after that, inside the hold
  before the loss (04:12:01-04:15:21).
- A1: the first two-planes frames after the grey screen, before A2's bars.
- A3: the four pictures lie between the last A2 frame and the first A4 frame. With a lag of 69-224 s, the 04:02:50
  frame is from KILL's hold and the 04:05:40 frame from KILL's restart. The 03:56:35 frame is from TERM's hold or its
  restart, and the 03:59:54 frame from TERM's restart or KILL's hold. All four are the same scene, so the row's verdict
  does not depend on this.
- The post-stop screens (10 s each) were not seen.

### Compare, 2026-12-27

Against the 2026-12-24 baseline ([`compare.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27/compare.txt)):
24 changes, compare exit 1. CAPTURE becomes kvm, and log and trace go from FAIL to PASS in every row. Picture goes from
NOT-RUN to PASS in A1-A4 and A6, and from NOT-RUN to FAIL in A5. Row goes from FAIL to PASS in A1-A4 and A6. A5's row
stays FAIL, but now only on the picture leg. Against the 2026-12-26 run (`compare-2026-12-26.txt`): 12 changes, picture
and row in each row, as just listed. No log or trace leg changed. No new baseline is written: A5's picture leg failed
in the capture path, so this run is not the reference for a later precompose run (inferred). — observed 2026-12-27.

### State after, 2026-12-27

At 05:01:12 UTC: `weston.service` and `weston.socket` `active`, 3 weston processes, no `drm-harness` process,
`card1-HDMI-A-1` `connected`, up 2:06 (no reboot). The work directory was removed. `ls -a /tmp` lists the system
entries and the four files found at the start (not this session's). The KVM showed the Weston desktop at 05:03:10
UTC. — observed 2026-12-27.

## A5 picture with the camera, observed 2026-12-27

Plan #491, item `a5-camera-picture`. Only row A5 ran again, twice, with `--precompose`. Its picture leg was taken
with the tailvision camera, which looks at the board's round 800x800 HDMI panel (the `WSD034` sink), and not with the
NanoKVM. The capture source of this section is the camera.
Evidence: [`board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27/`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27/),
with every camera call and board event in [`camera-timeline.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27/camera-timeline.txt).
**Portability evidence only (SoW §5.3 / §10); never M1, M2 or M3.**

### Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `bf2e128b4ff2` (tip of `main` this item started from); no code or script changed | observed 2026-12-27 |
| Harness and scripts | built as on 2026-12-26 (`scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` with the same four `CARGO_PROFILE_RELEASE_*` variables). sha256 `5400bf8f…02aefc`, the same binary as the 2026-12-27 KVM rerun. `board-scenarios.sh` `8a382116…10cf0`, `display-guard.sh` `1c56835a…e518`, `mark-hook.sh` as in [`board-helpers.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/board-helpers.txt). `run.sh` is the same with `--rows A5` added. `sha256sum -c` printed `OK` for all five on the board ([`binaries.sha256`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27/binaries.sha256)) | observed 2026-12-27 |
| Transfer | serial console only (no ssh). In: one tar, `xz -9e`, base64 stream (755910 bytes), typed into `cat` in one `mktemp -d /tmp/a5.XXXXXX` directory at 9000 bytes/s (86 s); archive sha256 equal on both sides. Out: one `tar \| xz -9` archive (182084 bytes), fetched as 119 base64 chunks of 2048 bytes, each checked by its md5; all arrived in the first round. sha256 `2507859f…8fec` equal on both sides | observed 2026-12-27 |
| Board | `Linux 6.18.20-2.0.0-gb096ce610e95`, up 19 min at 06:51:17 UTC. It was not rebooted or power-cycled by this session, and the power switch was not used. `weston.service` was active, and `/tmp` held only system entries | observed 2026-12-27 |
| Output | `card1` `HDMI-A-1`, 800x800@60, the same 6 modes (`800x800 1280x720 1280x720 720x480 720x480 640x480`) | observed 2026-12-27 |
| Display service | `display-guard.sh stop` at 06:55:10 (`DISPLAY-GUARD stopped weston.service`, `stop exit=0`; `weston.service` inactive, `weston.socket` active). `restore` at 07:04:52 (`DISPLAY-GUARD restored weston.service active`, `restore exit=0`, `active`) | observed 2026-12-27 |
| Command | `board-scenarios.sh --out <W>/scen --rows A5 --precompose --trace --seconds S --frames 3000 --pause 10 --modeset-compare drawing --device /dev/dri/card1 --connector HDMI-A-1 --hook <W>/mark-hook.sh <W>/drm-harness` (via `run.sh`, started with `setsid`). Run 1: `S=180`, 06:56:52-06:59:55 UTC. Run 2: `S=30`, 07:01:50-07:02:22 UTC. Both `runner exit status: 0`, `runner.err` empty | observed 2026-12-27 |
| Camera | tailvision `take_screenshot`: 10 raw frames and 11 perspective-corrected crops of the panel's bounding square (manual corners, 800 px wide), plus one 20 s `record`. `calibrate_camera` locked focus and exposure from 07:01:29 to about 07:05:30 (lens 3.01 dpt, shutter 32.7 ms, gain 16); before that it was automatic. The panel fills about 17% of the frame | observed 2026-12-27 |

### Results

The harness verdicts, from `run1/result.txt` and `run2/result.txt`, observed 2026-12-27:

- Run 1: `VERDICT modeset PASS 800x800@60 -> 1280x720@60: 16 commits latched before, 2158 after the switch; 800x800@60 restored; composed 2174 (layer 1 into layer 0, 499763200 pixels)`; trace PASS: commit 2174, compose 2174, latched 2174, released 4346, dropped 0.
- Run 2: `VERDICT modeset PASS 800x800@60 -> 1280x720@60: 16 commits latched before, 360 after the switch; 800x800@60 restored; composed 376 (layer 1 into layer 0, 85504000 pixels)`; trace PASS: commit 376, compose 376, latched 376, released 750, dropped 0.
- During run 1's hold, debugfs showed the CRTC at `"1280x720": 60 74250` and the plane scanning out a 1280x720 framebuffer (06:57:25).

The judge, with the capture source camera, printed for run 2 (5 pictures of the hold) and run 1 (1 picture), observed 2026-12-27
([`run2/judge.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27/run2/judge.txt),
[`run1/judge.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27/run1/judge.txt); the other rows print NOT-RUN because they were not run):

  ```
  $ sh scripts/board-regression.sh judge RUNDIR --board imx8m-nano-evk --commit bf2e128b4ff2 --date 2026-12-27 \
      --source board --capture camera --width 800 --height 800 --evidence EV --out summary.txt
  ROW A5 log=PASS picture=FAIL trace=PASS row=FAIL      (run 2; WHY A5 picture hold-start-1: camera-check FAIL)
  ROW A5 log=PASS picture=FAIL trace=PASS row=FAIL      (run 1; the same)
  judge exit 1
  ```

The EXPECT is hand-written ([`A5-hold-start.expect.json`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27/A5-hold-start.expect.json)),
because the panel is round. The generated two-planes regions put the blue sample at (0.06-0.20, 0.06-0.20), outside
the visible circle. The hand-written one samples blue left and right of the middle (x 0.08-0.18 and 0.82-0.92,
y 0.42-0.58) and red in the centre (0.35-0.65), harness palette, tolerance 40, panel `full` (the crop is the panel's
bounding square). The judge's camera rotation of 180 degrees swaps the two blue regions and leaves red in place, so it
does not change the verdict.

| Phase | Pictures (camera) | What the camera shows | camera-check (red top plane distance / 40) | Verdict |
| --- | --- | --- | --- | --- |
| Before the switch (800x800, about 1 s after hold-start) | `run2-070153-hold-start.jpg` | Lit panel, uniform blue-grey, centre the same as the edges, no red. It looks like the panel before the run (`run2-070140-weston-stopped-before.jpg`) | not judged | **not resolved.** The frame lies within about 2 s of the first commit. Whether it shows the harness's first frames or the panel's state before them is not known. A 1 s phase cannot be caught reliably at about one picture per 4-5 s |
| During the 1280x720 hold | run 1: `run1-065836-hold-1280x720.jpg` (and raw 06:57:44, 06:58:15). Run 2: `run2-070158-hold.jpg` … `run2-070217-hold.jpg` (5) | The panel is dark in every picture: backlight off, the neutral grey of the glass (about 55-90 per channel, R≈G≈B) instead of the lit blue-grey (about 85/110/160). No blue bottom plane and no red top plane | run 1: 196.7; run 2: 183.3, 178.9, 177.8, 178.7, 179.6; every blue region FAIL too | **FAIL** |
| After the restore (800x800) | raw 07:00:16 (dark), raw 07:00:46 (lit); `run2-070319-after-exit-800x800.jpg` (lit) | The panel lights again at 800x800, uniform, with no scene. The harness had exited, and the CRTC scanned out another framebuffer (`fb=40`) | not judged (the harness's restore frame is gone before the panel lights) | — |
| Weston back | `after-070526-weston-locked.jpg`, `after-070546-weston-auto.jpg` | Lit. Saturated with the locked exposure, overexposed and blurred with auto exposure. No Weston content can be read | — | — |

**A5 picture, final (camera, observed 2026-12-27): FAIL.** The panel showed no picture during the 1280x720 hold of
two runs, so the two-planes scene the row expects was not on screen. That needs only the dark-or-lit distinction, which
the camera clearly makes. The camera did not show that it can resolve the scene's colours on this panel either. It saw
no scene at any time, and Weston's bright picture saturates it, so a PASS could not have been judged from it. Both
hold judgements give `row=FAIL` on the picture leg alone.

What this adds to the KVM result (inferred, not measured):

- On 2026-12-27 the NanoKVM, which sees the same picture as this panel, had no frame at 1280x720.
- The panel, whose EDID offers 1280x720, turns its backlight off at 1280x720 and lights again at 800x800.
- The board latches every 1280x720 commit.

So the fault is downstream of the DRM commit: the HDMI bridge's 1280x720 output, or the HDMI path shared by both sinks,
not one capture device. The bridge's output timing, the cabling and the panel's mode support were not looked at.

### State after

At 07:06:00 UTC the work directory had been removed, and `ls -a /tmp` listed only system entries. No `drm-harness`
process was left. `weston.service` and `weston.socket` were `active` with 3 weston processes, up 34 min (no reboot).
At 07:06:09 the console printed `active` for `weston.service`. The console was left at a root shell with echo on, and
the devices were given back. — observed 2026-12-27.

### Files

In [`A5/camera-2026-12-27/`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27/):
`camera-timeline.txt`, `A5-hold-start.expect.json`, `binaries.sha256`, `guard-stop.txt`, `guard-restore.txt`; per run
(`run1/`, `run2/`): `runner.txt`, `marks.log`, `result.txt`, `modeset.trace-check`, `summary.txt`, `judge.txt`,
`pictures/pictures.log` and `pictures/*.check.txt`. Also the 11 perspective-corrected camera pictures (JPEG,
2.8 MB together), each named after its host UTC time. They are committed as the picture evidence of this row, as
the 2026-12-24 page did with its four KVM pictures. Not committed (same rule as above): the 10 raw camera frames, the
harness logs and traces of both runs, and the 20 s recording, which stayed on the camera. Their sha256 and sizes are in
`omitted-files.sha256.txt`.

## A5 with --a5-mode on the KVM, observed 2026-12-27

Plan #491, item `a5-kvm-mode`. Only row A5 ran again, twice, with `--precompose` and the new `--a5-mode` option of
`board-scenarios.sh` (harness `--mode`), so that A5's modeset target was a smaller mode than 1280x720. Run 1 used
**720x480@60**. It gave no KVM frame, so run 2 used **640x480@60**, as the item asked. The pictures were to be taken
with the NanoKVM, which sees the same picture as the 800x800 panel (as in the 2026-12-27 picture leg).
Evidence: [`board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27-a5-mode/`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27-a5-mode/),
with every KVM call and board event in [`kvm-timeline.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27-a5-mode/kvm-timeline.txt).
**Portability evidence only (SoW §5.3 / §10); never M1, M2 or M3.**

### Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `aa53b14c616c` (tip of `main` this item started from, with `--a5-mode` merged); no code or script changed | observed 2026-12-27 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (run with `bash`; under `sh` it stops at `set -o pipefail`), with the same four `CARGO_PROFILE_RELEASE_*` variables as on 2026-12-26; static aarch64 musl, stripped, 1299352 bytes, sha256 `f33110be…1fc2ea` | observed 2026-12-27 |
| Board scripts | `board-scenarios.sh` (`2f4a2c3b…0e576`) and `display-guard.sh` (`1c56835a…e518`) of that commit, `mark-hook.sh` as before, and a `run.sh` with `--rows A5 --a5-mode MODE` ([`board-helpers.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27-a5-mode/board-helpers.txt)). `sha256sum -c` printed `OK` for all five on the board ([`binaries.sha256`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27-a5-mode/binaries.sha256)) | observed 2026-12-27 |
| Transfer | serial console only (no ssh). In: one tar, `xz -9e`, base64 stream (757737 bytes) typed into `cat` in one `mktemp -d /tmp/a5m.XXXXXX` directory with echo off, paced at 9000 bytes/s (87 s); archive sha256 `76ba373f…f4a37b` equal on both sides. Out: one `tar \| xz -9` archive (774912 bytes) printed as base64 in one piece over a raw console connection (92 s), sha256 `071edd13…01ecaf` equal on both sides | observed 2026-12-27 |
| Board | `Linux 6.18.20-2.0.0-gb096ce610e95 aarch64`, up 2:24 at 08:56:30 UTC ([`before.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27-a5-mode/before.txt)). Not rebooted or power-cycled by this session; the board's power switch was not used. `weston.service` and `weston.socket` active, `/tmp` held only system entries, the KVM showed the Weston desktop (800x800) | observed 2026-12-27 |
| Output | `card1` `HDMI-A-1` `connected`, 800x800@60, EDID name `WSD034`. The `connector_modes` record of the first A5 log: `connector_modes connector=HDMI-A-1 current=800x800@60 count=6 modes=800x800@60,1280x720@60,1280x720@50,720x480@60,720x480@60,640x480@60` | observed 2026-12-27 |
| Display service | `display-guard.sh stop` at 08:56:38 (`DISPLAY-GUARD stopped weston.service`, `stop exit=0`; `weston.service` inactive, `weston.socket` active, no process held `card1`). `restore` at 09:05:20 (`DISPLAY-GUARD restored weston.service active`, `restore exit=0`, `active`) | observed 2026-12-27 |
| Command | `board-scenarios.sh --out <W>/scen --precompose --trace --seconds 200 --frames 3000 --pause 10 --modeset-compare drawing --device /dev/dri/card1 --connector HDMI-A-1 --rows A5 --a5-mode MODE --hook <W>/mark-hook.sh <W>/drm-harness` (via `run.sh`, started with `setsid`). Run 1: `MODE=720x480@60`, hold 08:56:42-09:00:04 UTC. Run 2: `MODE=640x480@60`, hold 09:01:26-09:04:48 UTC. Both `runner exit status: 0`, `runner.err` empty | observed 2026-12-27 |
| Capture | NanoKVM `cube_screenshot`, 9 calls during the two holds, all "screenshot capture is temporarily unavailable". The KVM's USB power (`kvm-imx8m-nano-power`) was cycled twice in each hold, the first time a few seconds after the switch, and the first call came 50-55 s after each cycle | observed 2026-12-27 |

### Results

The harness verdicts, from `720x480/A5/result.txt` and `640x480/A5/result.txt`, observed 2026-12-27:

- Run 1: `mode_candidate index=3 mode=720x480@60 name=720x480 test_only=ok`, `modeset step=switch mode=720x480@60 mode_name=720x480 commit_us=204693 result=ok crtc_mode=720x480@60`, then

  ```
  VERDICT modeset PASS 800x800@60 -> 720x480@60: 16 commits latched before, 5994 after the switch; 800x800@60 restored; composed 6010 (layer 1 into layer 0, 520441600 pixels)
  ```

  §6.5: `precompose: composed=6010`, `trace: compose=6010`; trace PASS: commit 6010, latched 6010, released 12018, dropped 0.
- Run 2: `mode_candidate index=5 mode=640x480@60 name=640x480 test_only=ok`, `modeset step=switch mode=640x480@60 ... result=ok crtc_mode=640x480@60`, then

  ```
  VERDICT modeset PASS 800x800@60 -> 640x480@60: 16 commits latched before, 6000 after the switch; 800x800@60 restored; composed 6016 (layer 1 into layer 0, 463360000 pixels)
  ```

  §6.5: `precompose: composed=6016`, `trace: compose=6016`; trace PASS: commit 6016, latched 6016, released 12030, dropped 0.

The judge, with the capture source kvm and the target size of each run, printed (observed 2026-12-27;
[`720x480/judge.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27-a5-mode/720x480/judge.txt),
[`640x480/judge.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27-a5-mode/640x480/judge.txt);
the other rows print NOT-RUN because they were not run):

  ```
  $ sh scripts/board-regression.sh judge RUNDIR --board imx8m-nano-evk --commit aa53b14c616c --date 2026-12-27 \
      --source board --capture kvm --width 720 --height 480 --evidence EV --out summary.txt
  ROW A5 log=PASS picture=FAIL trace=PASS row=FAIL      (720x480@60; WHY A5 picture hold-start-1: kvm-capture-unavailable)
  judge exit 1
  $ ... the same with --width 640 --height 480
  ROW A5 log=PASS picture=FAIL trace=PASS row=FAIL      (640x480@60; the same WHY)
  judge exit 1
  ```

`pictures.log` lists each unavailable call as `A5 hold-start UTC - kvm-capture-unavailable` (5 calls at 720x480, 4 at
640x480), as the 2026-12-27 picture leg did for 1280x720. No picture was judged, so the target size the judge got
(`--width`/`--height`) did not decide anything.

**A5 picture, final (KVM, `--a5-mode` 720x480@60 and 640x480@60, observed 2026-12-27): FAIL; row FAIL on the picture
leg alone.** At both modes the board latched every commit (log and trace PASS), and the NanoKVM gave no frame for the
whole 200 s hold, even after two power cycles in each hold. A power cycle with the board back at 800x800 gave a frame
55 s later (09:01:21, dark, no client), and after the restore the KVM showed the Weston desktop again (09:08:34).

What this adds (inferred, not measured): the NanoKVM on this board has now given frames only at 800x800. It gave none
at 1280x720, 720x480 or 640x480, three modes that the sink's EDID offers and that the board latches. So the missing
A5 picture does not depend on which advertised target A5 picks. It lies in the HDMI path after the DRM commit or in how
the KVM takes a mode other than the one it started with. That the panel (camera, 1280x720 only) and the KVM fail
together still points at the shared path. The HDMI bridge's output timing, the cabling and the KVM's capture of
these modes on another source were not looked at.

### State after

At 09:07:29 UTC the work directory had been removed, and `ls -a /tmp` listed only system entries. No `drm-harness`
process was left. `weston.service` and `weston.socket` were `active` with 3 weston processes, `card1-HDMI-A-1`
`connected`, up 2:35 (no reboot). The KVM was powered and showed the Weston desktop at 09:08:34. The console was
left at a root shell prompt with echo on, and the devices were given back. — observed 2026-12-27.

### Files

In [`2026-12-27-a5-mode/`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27-a5-mode/):
`kvm-timeline.txt`, `before.txt`, `binaries.sha256`, `board-helpers.txt`, `guard-stop.txt`, `guard-restore.txt`; per
run (`720x480/`, `640x480/`): `runner.txt`, `runner.err`, `marks.log`, `A5/result.txt`, `A5/modeset.trace-check`,
`pictures/pictures.log`, `summary.txt`, `judge.txt`. Not committed (same rule as above): the harness logs and traces of
both runs. Their sha256, sizes and line counts are in `omitted-files.sha256.txt`. No KVM picture exists for either hold.

## A5 with --a5-mode on the camera, observed 2026-12-27

Plan #491, item `a5-camera-mode`. Only row A5 ran again, twice, with `--precompose` and `--a5-mode`: run 1 at
**720x480@60**, run 2 at **640x480@60**. These are the two modes the KVM section above could not picture. Here the
picture leg used the tailvision camera, which faces the board's round 800x800 HDMI panel (`WSD034`), as in the
[camera section](#a5-picture-with-the-camera-observed-2026-12-27). The NanoKVM was not used. The capture source of
this section is the camera.
Evidence: [`board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/),
with every camera call and board event in [`camera-timeline.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/camera-timeline.txt).
**Portability evidence only (SoW §5.3 / §10); never M1, M2 or M3.**

### Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `971421476bbc` (tip of `main` this item started from); no code or script changed | observed 2026-12-27 |
| Harness | `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` with the same four `CARGO_PROFILE_RELEASE_*` variables as on 2026-12-26 (exit 0, 38 s). Static aarch64 musl, stripped, 1299352 bytes, sha256 `f33110be…1fc2ea`. That is the same binary as the KVM `--a5-mode` session | observed 2026-12-27 |
| Board files | `board-scenarios.sh` `2f4a2c3b…0e576`, `display-guard.sh` `1c56835a…e518`, `mark-hook.sh` `f455cd85…b5d20` and `run.sh` `0d8c2178…ffd8b`. All four are byte for byte the files of the KVM `--a5-mode` session ([`board-helpers.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/board-helpers.txt)). On the board, `sha256sum` printed the same five sums as the host ([`binaries.sha256`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/binaries.sha256)) | observed 2026-12-27 |
| Transfer | Serial console only (no ssh). In: one tar, `xz -9e`, 560764 bytes, sent as a 757526-byte base64 stream. It was typed into `cat` in one `mktemp -d /tmp/a5c.XXXXXX` directory with echo off, paced at 9000 bytes/s (84 s), and the archive sha256 `9fc91729…dc72` was the same on both sides. A first attempt failed: the console bridge still held the previous connection, so it refused the `cat` command, and the base64 lines reached the shell as commands. They were rejected (`command not found`, `No such file or directory`), and no file was written. Out: one `tar \| xz -9` archive (845460 bytes) printed as base64 in one piece. Its sha256 `b81dba76…8a51` was the same on both sides | observed 2026-12-27 |
| Board | `Linux 6.18.20-2.0.0-gb096ce610e95 aarch64`, up 18 min at 11:43:41 UTC ([`before.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/before.txt)). This session did not reboot or power-cycle the board, and did not use its power switch. `weston.service` and `weston.socket` were active, and `/tmp` held only system entries | observed 2026-12-27 |
| Output | `card1` `HDMI-A-1` `connected`, 800x800@60, EDID name `WSD034`, the same 6 modes. Each run's log: `connector_modes connector=HDMI-A-1 current=800x800@60 count=6 modes=800x800@60,1280x720@60,1280x720@50,720x480@60,720x480@60,640x480@60` | observed 2026-12-27 |
| Display service | `display-guard.sh stop` at 11:43:47 (`DISPLAY-GUARD stopped weston.service`, `stop exit=0`). `weston.service` inactive, `weston.socket` active, no process held `card1`. `restore` at 11:53:55 (`DISPLAY-GUARD restored weston.service active`, `restore exit=0`, `active`) | observed 2026-12-27 |
| Command | `board-scenarios.sh --out <W>/scen --precompose --trace --seconds 200 --frames 3000 --pause 10 --modeset-compare drawing --device /dev/dri/card1 --connector HDMI-A-1 --rows A5 --a5-mode MODE --hook <W>/mark-hook.sh <W>/drm-harness`, via `run.sh` and started with `setsid`. Run 1: `MODE=720x480@60`, hold 11:45:58-11:49:20 UTC. Run 2: `MODE=640x480@60`, hold 11:49:57-11:53:18 UTC. Both printed `runner exit status: 0` with `runner.err` empty | observed 2026-12-27 |
| Aborted starts | Before run 1, two starts at 720x480 did not count ([`aborted/`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/aborted/)). Attempt 1 (11:44:55) had no hold-start mark because `mark-hook.sh` was packed without its execute bit (`Permission denied`). The harness still switched to 720x480 and ran until it was stopped with SIGTERM at about 11:45:38 (`VERDICT modeset PASS ... 1288 after the switch; ... stopped by SIGTERM`). Attempt 2 (11:45:33) started while attempt 1 still held the device, and failed at once with `not DRM master (Resource busy (os error 16))`. Run 1 started only after no `drm-harness` process was left | observed 2026-12-27 |
| Camera | tailvision `take_screenshot`: 18 perspective-corrected 800x800 crops of the panel's bounding square (manual corners) and 3 raw frames. `calibrate_camera` locked focus and exposure on the lit, blank panel from 11:44:23 (lens -2.80 dpt, shutter 32.7 ms, gain 16) to 11:54:3x, so every hold picture used the same exposure. The panel fills about 21% of the frame. Pictures came about every 10-70 s | observed 2026-12-27 |

### Results

The harness verdicts, from `720x480/A5/result.txt` and `640x480/A5/result.txt`, observed 2026-12-27:

- Run 1: `mode_candidate index=3 mode=720x480@60 name=720x480 test_only=ok`, `modeset step=switch mode=720x480@60 mode_name=720x480 commit_us=114880 result=ok crtc_mode=720x480@60`, then
  `VERDICT modeset PASS 800x800@60 -> 720x480@60: 16 commits latched before, 5994 after the switch; 800x800@60 restored; composed 6010 (layer 1 into layer 0, 520441600 pixels)`.
  Trace PASS: commit 6010, compose 6010, latched 6010, released 12018, dropped 0. At 11:46:26 debugfs showed the
  CRTC at `"720x480": 60 27000 720 736 798 858 480 489 495 525` and the plane at `size=720x480`.
- Run 2: `mode_candidate index=5 mode=640x480@60 name=640x480 test_only=ok`, `modeset step=switch mode=640x480@60 mode_name=640x480 commit_us=110378 result=ok crtc_mode=640x480@60`, then
  `VERDICT modeset PASS 800x800@60 -> 640x480@60: 16 commits latched before, 6000 after the switch; 800x800@60 restored; composed 6016 (layer 1 into layer 0, 463360000 pixels)`.
  Trace PASS: commit 6016, compose 6016, latched 6016, released 12030, dropped 0. At about 11:50:2x debugfs showed
  the CRTC at `"640x480": 60 25200 640 656 752 800 480 490 492 525` and the plane at `size=640x480`.

The judge used the capture source camera and each run's target size. It got the hand-written round-panel EXPECT of
the camera section
([`A5-hold-start.expect.json`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/A5-hold-start.expect.json),
the same file) in `RUNDIR/expect/`, so `--width`/`--height` did not change the regions. It judged the 5 hold pictures
of each run. It printed, observed 2026-12-27
([`720x480/judge.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/720x480/judge.txt),
[`640x480/judge.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/640x480/judge.txt);
the other rows print NOT-RUN because they were not run):

  ```
  $ sh scripts/board-regression.sh judge RUNDIR --board imx8m-nano-evk --commit 971421476bbc --date 2026-12-27 \
      --source board --capture camera --width 720 --height 480 --evidence EV --out summary.txt
  ROW A5 log=PASS picture=FAIL trace=PASS row=FAIL      (720x480@60; WHY A5 picture hold-start-1: camera-check FAIL)
  judge exit 1
  $ ... the same with --width 640 --height 480
  ROW A5 log=PASS picture=FAIL trace=PASS row=FAIL      (640x480@60; the same WHY)
  judge exit 1
  ```

In the committed tree, `pictures/pictures.log` of each run names JPEGs that sit one directory up. The judge found
them in its `RUNDIR/pictures/`.

| Phase | Pictures (camera) | What the camera shows | camera-check (red top plane distance / 40) | Verdict |
| --- | --- | --- | --- | --- |
| Before, 800x800, Weston stopped | `before-114428-weston-stopped-locked.jpg` | Lit panel, uniform grey, no scene; red region about (74,74,71) | 169.7 (reference, not judged) | — |
| Run 1, 720x480 hold | `m720-114608-hold.jpg` … `m720-114909-hold.jpg` (5, from 10 s to 191 s into the hold) | Dark in every picture: backlight off, the region at about (13,3,2), or (21-24,16-25,23-28) where the sensor noise is coloured. No blue bottom plane, no red top plane. A raw frame (11:46:19) shows the dark panel while the desk around it is lit | 201.5, 211.4, 211.7, 202.9, 200.1; every blue region FAIL too | **FAIL** |
| Aborted attempt 1, 720x480 | `aborted-114503-720x480-hold.jpg` | Dark | 212.3 (not judged) | — |
| After run 1, 800x800 | `m720-114950-after-exit-800x800.jpg` (29 s after the restore) | Lit again, uniform, no scene | 169.0 (reference) | — |
| Run 2, 640x480 hold | `m640-115001-hold-start.jpg` (4 s into the hold, about 3 s after the switch), `m640-115011-hold.jpg` … `m640-115250-hold.jpg` (4 more, to 173 s) | First picture: lit but dimmer than the reference (red region about (47,43,41)), no scene. 10 s in: dimmer still (about (38,26,26)). Then dark like run 1 | 180.6, 186.3, 211.9, 200.0, 211.7; every blue region FAIL too | **FAIL** |
| After run 2, 800x800 | `m640-115348-after-exit-800x800.jpg` (30 s after the restore) | Lit again, uniform, no scene | 174.8 (reference) | — |
| Weston back | `after-115423-weston-restored-locked.jpg`, `after-115438-weston-restored-auto.jpg` | Lit, saturated (locked) or overexposed (auto). The Weston panel's flat top edge shows, as in `before-114333-weston.jpg` | — | — |

**A5 picture with `--a5-mode` on the camera, final (observed 2026-12-27): FAIL at 720x480@60 and at 640x480@60; row
FAIL on the picture leg alone.** The board latched every commit at both modes (log and trace PASS). The panel was dark
in every judged picture except the first of run 2, which was taken while the backlight was still fading, and that one
shows no scene either. The camera saw no scene at any time, at any mode. This needs only the dark-or-lit distinction,
and the camera makes it clearly (red region about 13 dark against about 74 lit with the locked exposure).

What this adds (observed 2026-12-27 unless tagged):

- The round panel lit only at 800x800 in this item's runs and in the camera section's: dark at 720x480 and 640x480
  (this section) and at 1280x720 (camera section). It lit again within about 30 s of each restore to 800x800.
- The NanoKVM gave frames only at 800x800, and none at the same three modes (KVM sections above).
- So both sinks lose the picture at every advertised mode other than 800x800 that A5 has tried, while the board's
  CRTC runs the requested timing (debugfs) and latches every commit (inferred from the two observations).
- So the missing A5 picture is not about which advertised target A5 picks, and not about one capture device. It lies
  downstream of the DRM commit, in the HDMI output at non-800x800 timings (the LCDIF, DSI host and HDMI bridge path)
  or in both sinks (inferred). The bridge's output was not measured: no HDMI analyser or second sink was used, and the
  source reading of that path is a separate item (plan #491 `hdmi-mode-change-src`), not cited here.

### State after

At 11:58:59 UTC ([`after.txt`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/after.txt)):
the work directory had been removed, and `ls -a /tmp` listed only system entries. No `drm-harness` process was left.
`weston.service` and `weston.socket` were `active` with 3 weston processes, `card1-HDMI-A-1` `connected`, up 33 min
(no reboot, no power cycle). The camera was back on automatic exposure. The console was left at a root shell prompt
with echo on, and the devices were given back. — observed 2026-12-27.

### Files

In [`A5/camera-2026-12-27-a5-mode/`](board-regression/imx8m-nano-evk-precompose-2026-12-26/A5/camera-2026-12-27-a5-mode/):
`camera-timeline.txt`, `A5-hold-start.expect.json`, `before.txt`, `after.txt`, `binaries.sha256`, `board-helpers.txt`,
`guard-stop.txt`, `guard-restore.txt` and `pictures.sha256`. Per run (`720x480/`, `640x480/`): `runner.txt`,
`runner.err`, `marks.log`, `A5/result.txt`, `A5/modeset.trace-check`, `pictures/pictures.log`,
`pictures/*.check.txt`, `summary.txt` and `judge.txt`. `reference/*.check.txt` holds camera-check of the lit and
aborted pictures. `aborted/attempt1/` and `aborted/attempt2/` hold the runner output of the two false starts. Also
the 18 perspective-corrected camera pictures (JPEG, 2.4 MB together), each named after its host UTC time, committed
as the picture evidence of this row, as in the camera section. Not committed (same rule as above): the 3 raw camera
frames, the harness logs and traces of both runs and both false starts, and the two transfer archives. Their sha256
and sizes are in `omitted-files.sha256.txt`.

## State after, 2026-12-26

At 07:42:10 UTC (`board-after.txt`): `weston.service` and `weston.socket` `active`, `card1-HDMI-A-1` `connected` /
`enabled` with the same 6 modes, no `drm-harness` process, the same kernel; the kernel log had 548 lines and no DRM or
display line after boot (the `dmesg` tail shows boot-time lines, one `rc rc0` line at uptime 763 s and the journald
clock-step line at 1213 s, all before the run). The work directory (64 files) was removed; `ls -a /tmp` afterwards lists only system entries. The serial console
was left at a root shell prompt. The devices were given back at about 07:44 UTC. — observed 2026-12-26.

## Files

[`board-regression/imx8m-nano-evk-precompose-2026-12-26/`](board-regression/imx8m-nano-evk-precompose-2026-12-26/):
`summary.txt`, `judge.txt` (the `--capture kvm` judge), `summary-capture-none.txt`, `judge-capture-none.txt`,
`compare.txt`, `runner.txt`, `runner.err`, `marks.log`, `palette`, `guard-stop.txt`, `guard-restore.txt`, `board-after.txt`,
`binaries.sha256`, `board-helpers.txt`, `kvm-attempts.txt`, and per row `A1`…`A6/result.txt` and `*.trace-check`.

**No KVM pictures on 2026-12-26:** none could be taken (`kvm-attempts.txt`). Not committed, under the 2026-12-21 rule that keeps raw
board evidence out of `docs/` ([`README.md`](README.md), "Removed material"), as on the X2 precompose page: the harness
logs and traces of every row. Their sha256 and line counts are in `omitted-files.sha256.txt`. No `bundle` was made,
because `board-regression.sh bundle --soc` has no `imx8mn` value (read from source: its usage line).

2026-12-27, in [`2026-12-27/`](board-regression/imx8m-nano-evk-precompose-2026-12-26/2026-12-27/): `summary.txt`,
`judge.txt`, `compare.txt` (against the 2026-12-24 baseline), `compare-2026-12-26.txt`, `runner.txt`, `runner.err`,
`runner-a5-rerun1.txt`, `runner-a5-rerun2.txt`, `marks.log`, `palette`, `guard-stop.txt`, `guard-restore.txt`,
`before.txt`, `binaries.sha256`, `kvm-timeline.txt`, `pictures/pictures.log` and the camera-check output of each
picture (`pictures/*.check.txt`), per row `A1`…`A6/result.txt` and `*.trace-check`, and `A5-rerun1/`, `A5-rerun2/`
`result.txt`. Not committed (same rule): the harness logs and traces and the 27 KVM JPEGs that were saved (shots before the run, failed calls and a few repeats were not saved). Their sha256 and sizes
are in `2026-12-27/omitted-files.sha256.txt`.

## Open

- **A5's picture.** Neither capture path gives it at any mode A5 has switched to. The NanoKVM had no frame at
  1280x720, 720x480@60 or 640x480@60 (observed 2026-12-27,
  [above](#a5-with---a5-mode-on-the-kvm-observed-2026-12-27)). The camera saw the round panel dark for the hold at
  each of the same three modes (observed 2026-12-27, [1280x720](#a5-picture-with-the-camera-observed-2026-12-27),
  [720x480 and 640x480](#a5-with---a5-mode-on-the-camera-observed-2026-12-27)). Both sinks show a picture only at
  800x800 (inferred). A5's row stays FAIL on the picture leg alone. Left: measure or read the HDMI output (LCDIF, DSI
  host, HDMI bridge) at a non-800x800 timing, for example by reading that path's source (plan #491
  `hdmi-mode-change-src`, in review when this was written), or try a sink that is neither of these two. Not done.
- **The KVM lag on this board** (37-224 s on 2026-12-27, growing while the picture moves) makes it uncertain which
  phase a picture belongs to whenever phases share a scene. Holds of 200 s were enough for every judged row.
- **The 800x800 display.** The sink's EDID is still the 800x800 display's (`WSD034`), while the KVM shows the same
  picture. Who changed the cabling on 2026-12-26, and whether that display is meant to stay, is not known.
- Whether the rows pass at 1920x1080 is not measured. The cost per pixel suggests a 960x540 overlay takes about 157 ms
  per frame (518400 px at about 303 ns), close to the X2's 124 ms (inferred).
