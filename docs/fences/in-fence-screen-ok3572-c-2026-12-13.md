# In-fence screen run on OK3572-C (RK3572, VOP2), observed 2026-12-13

Two `drm-harness` runs on the Forlinx OK3572-C (Rockchip RK3572, VOP2, Forlinx
vendor kernel 6.12.58) on output `HDMI-A-1`, with KVM stills taken while a
`sw_sync` fence was held and after it was signalled (plan #429 item
`ok3572-screen-run`). It repeats
[`in-fence-ok3572-c-2026-12-12.md`](in-fence-ok3572-c-2026-12-12.md), which
had no screen observation. All figures below are observed 2026-12-13 (board
`date -u`, 12:26Z to 12:29Z) unless tagged `not measured`. This is portability
evidence only: it claims nothing about M1, M2 or M3. A picture alone is not
proof. Every screen line below is judged together with the harness log (the
`step` records, `FENCE-SIGNAL`, the `fence_hold` record and the VERDICT
lines).

**Which run gives what.**

1. **Run 1, the verdicts.** It is the whole `fences` group with the default
   `--hold-ms 5000` and default latch timeouts. Its output is in
   `run-output.txt` and its exit status in `exit-status.txt`. The five VERDICT
   lines below come from this run.
2. **Run 2, the stills.** It is F1 alone (scenario `fence-hold`) with
   `--hold-ms 30000`, and its output is in `run-output-long-hold.txt`. Both
   kept stills come from this run. The 5000 ms hold of run 1 is too short for
   this KVM: one still takes about 1 s, and the first still of a series shows
   an older picture (see "How the stills were taken").

**Short result (observed 2026-12-13).**

- Run 1 gave the same verdicts as on 2026-12-12: F1, F2, F3b and F4 PASS, F3a
  BLOCKED.
- Run 2 PASSED F1 with a 30000 ms hold.
- About 20 s into the 30 s hold, the KVM showed frame A: a red rectangle over
  green. The colour judge read the still as `frame-a`. At that time the harness
  log had frame B committed behind the unsignalled fence, and B had not
  latched.
- No still of frame B exists. The harness exits right after the signal, so B
  was on `HDMI-A-1` for less than 0.25 s. The KVM showed a uniform dark picture
  after that.
- So the signalled screen verdict is NO-PICTURE. This is not evidence against
  B. The harness log records `b_presented_after_signal=true`.

The fence source is a software timeline, **not a producer**.

Evidence directory: [`in-fence-screen-ok3572-c-2026-12-13/`](in-fence-screen-ok3572-c-2026-12-13/).

## Harness verdicts

The five VERDICT lines, copied from `run-output.txt` (run 1, observed
2026-12-13):

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal PASS presented after signal n=20 median_ms=16.0 max_ms=16.2 violations=0
VERDICT fence-error BLOCKED no fence source that can signal an error
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
```

`SUMMARY passed=4 failed=0 blocked=1`. The harness exit status was 3 (none
failed, one BLOCKED), passed on by `display-guard.sh` (`exit-status.txt`). The
other figures from run 1 (all observed 2026-12-13):

- `fence_hold hold_ms=5000 b_latched_in_hold=false a_released_in_hold=false
  b_dropped=false b_presented_after_signal=true`.
- `fence_cleanup signalled_to=23 result=ok`.
- `trace lines=290 failed=0`.
- On-board `drm-harness trace-check`: `latched 48`, `dropped 0`,
  `latch_timeout 1` (the F4 run below the hold, as on 2026-12-12), exit 0.

Run 2 (from `run-output-long-hold.txt`, observed 2026-12-13):

```
fence_hold hold_ms=30000 b_latched_in_hold=false a_released_in_hold=false b_dropped=false b_presented_after_signal=true
```

and its F1 verdict, quoted here inside a sentence so it is not counted as a
sixth verdict line: "fence-hold PASS no latch for 30000 ms (observed 2026-12-13), frame A kept on its
planes" (the full line is in `run-output-long-hold.txt`). Also
`display-guard.sh` exit 0, `fence_cleanup signalled_to=1 result=ok`,
`trace-check` `commit 2`, `latched 2`, `released 2`, `dropped 0`,
`latch_timeout 0`, exit 0. Run 2's VERDICT line is not one of the page's five
verdicts. It is the harness-side record that goes with the stills.

## Fence source

```
FENCE-SOURCE sw_sync reason=opened
```

Run 2 printed the same line. The fence source is a software timeline, not a
producer: these results say how this kernel's display driver treats
`IN_FENCE_FD`, nothing about a GPU, decoder or camera. `fence-caps.txt`
(`drm-harness fence-caps --device /dev/dri/card0`, exit 0) lists the same
planes and CRTCs as on 2026-12-12: planes 59, 77, 106, 124, 149, 167, 184 and
203 with `IN_FENCE_FD yes`, and CRTCs 94 and 141 with `OUT_FENCE_PTR yes`.

## Harness steps

Step records for the hold from the run 1 harness log, the verdict run
(observed 2026-12-13):

| Step | Expect | t_ns |
| --- | --- | --- |
| `fence-hold-start` | frame A: red rectangle over green full screen | 82883961037215 |
| `fence-hold-end` | frame A: red rectangle over green full screen | 82888961139808 |
| `fence-hold-signalled` | frame B: blue rectangle over yellow full screen | 82888961215184 |

Hold from `fence-hold-start` to `fence-hold-end`: 5000.1 ms (observed 2026-12-13).

Step records from the run 2 harness log, the run of the stills (observed
2026-12-13). A watcher on the board polled the harness log every 0.1 s and
printed the board UTC time when each step line appeared. These times are in
`run-output-long-hold.txt` as `board-utc ... seen` lines.

| Step | t_ns (board monotonic) | Board UTC when the line was seen |
| --- | --- | --- |
| `fence-hold-start` | 82918144216458 | 12:27:17.79 |
| `fence-hold-end` | 82948144320394 | (same instant as the signal) |
| `FENCE-SIGNAL ... submission=2` | 82948144355936 | |
| `fence-hold-signalled` | 82948144391686 | 12:27:47.79 |

Hold in run 2: 30000.1 ms (observed 2026-12-13). The board printed `date -u`
12:27:47 right after the harness had exited. So the harness, and with it the
DRM master and frame B, was gone less than 0.25 s after `fence-hold-signalled`
was seen (observed 2026-12-13). Weston was stopped, so nothing else drew on
`HDMI-A-1` afterwards.

## How the stills were taken

- **Tool.** The lease gave no `HWL_KVM_URL` or `HWL_KVM_TOKEN`, so
  `scripts/kvm-snapshot.sh` and `scripts/fence-step-snap.sh` were not used. The
  stills were taken with the KVM's own MCP picture tool (`cube_screenshot`,
  1920x1080 JPEG). It connected on the first attempt.
- **Files.** The tool wrote each JPEG on the host that ran the session. The
  two kept stills were copied into the raw directory and stripped with
  `scripts/strip-photo-meta.py` (one APP segment removed from each, image data
  not re-encoded).
- **Times.** Each still's time below is the host UTC time just before the call.
  The host clock was compared with the board's `date -u` once before run 2.
  The board was 0.3 to 0.7 s ahead of the host, so the times can be placed
  against the board UTC column above to within about 1 s (observed
  2026-12-13). No KVM address, token or login is in this page or its files.
- **Stale first frame.** Each series was 3 stills back to back, and the last
  one is kept. The first still of the held series was dark although frame A
  had been on screen for 19 s. The first still of the signalled series still
  showed frame A, 3 s after the harness had exited. The KVM evidently returns
  the picture it captured on the previous call, or an older one (observed
  2026-12-13; scripts/linux-board-rerun-README.md section 6 records the same
  stale-frame effect). This is why the last still of each series is the one
  that counts.

Held series, about 20 s after `fence-hold-start` (hold ends at 12:27:47.79
board UTC):

| Host UTC before the call | Colour judge (by eye: same) | Kept as |
| --- | --- | --- |
| 12:27:36.2 | none: uniform dark `16,16,16` (stale, a picture from before run 2) | not kept |
| 12:27:38.3 | A `bottom=39,209,32 top=196,10,31` | not kept |
| 2026-12-13 12:27:39.3 | A `bottom=39,209,32 top=196,10,31` | `fence-hold-start-20s.jpg` |

Signalled series, starting 3 s after `fence-hold-signalled` was seen:

| Host UTC before the call | Colour judge (by eye: same) | Kept as |
| --- | --- | --- |
| 12:27:51.0 | A (stale: the harness had exited at 12:27:47) | not kept |
| 12:27:54.9 | A (stale) | not kept |
| 2026-12-13 12:27:55.9 | none: uniform dark `16,16,16` | `fence-hold-signalled-8s.jpg` |

The colour values for the stills that were not kept come from a judge run on
the host copies before they were discarded (observed 2026-12-13). Only the two
kept stills are in `frame-judge.txt`.

Other stills, viewed only and not kept, all uniform dark:

- before any run, with weston not running;
- two during run 1, whose place in its 5000 ms hold (observed 2026-12-13) cannot be told because
  of the stale-frame effect, so no screen claim is made for run 1;
- two after weston had been started again.

## Stills

KVM stills from run 2, judged by the colour judge (observed 2026-12-13):

| File | Follows step | Judged frame | Expected frame |
| --- | --- | --- | --- |
| [`fence-hold-signalled-8s.jpg`](in-fence-screen-ok3572-c-2026-12-13/fence-hold-signalled-8s.jpg) | `fence-hold-signalled` | no-picture | frame B: blue rectangle over yellow full screen |
| [`fence-hold-start-20s.jpg`](in-fence-screen-ok3572-c-2026-12-13/fence-hold-start-20s.jpg) | `fence-hold-start` | frame-a | frame A: red rectangle over green full screen |

`frame-judge.txt` holds the verbatim output of `scripts/fence-frame-colour.py`
(as `#` lines) and below it one line per still in the page-skeleton format.
The judge's `A` is written as `frame-a` and its `none` as `no-picture`.

**Telling A from B.** Frame A came out clearly on this KVM:
`bottom=39,209,32` against the green reference `10,C0,10`, and
`top=196,10,31` against the red reference `E0,10,10` (observed 2026-12-13).
Frame B was never on screen when a still was taken, so whether this KVM tells
B from A is not measured. Nothing suggests it could not: the two frames differ
in every channel.

**What the dark still is.** After run 2 the harness had exited and weston was
stopped. With weston running again later, the KVM also showed a uniform dark
picture on `HDMI-A-1` (observed 2026-12-13). So a dark still from this KVM
cannot tell three things apart:

- no HDMI signal;
- a disabled CRTC;
- weston drawing nothing on this output.

Which one it was is not measured.

## Screen verdicts

**Held.** The still taken in the hold must be judged frame-a. It was:

- KVM: `fence-hold-start-20s.jpg`, taken at about 12:27:39 UTC on 2026-12-13, judged
  frame-a by the tool and by eye.
- Harness log for the same window: frame B was committed with an unsignalled
  `IN_FENCE_FD` (`commit step=fence-hold-b submission=2 fenced=yes`) and did not
  latch until the signal at 12:27:47.79, and A's buffers were not released
  (`b_latched_in_hold=false a_released_in_hold=false`).

Together these show that, while the fence was held, the screen kept showing the
previous frame A (observed 2026-12-13).

**Signalled.** The kept still must be judged frame-b. It shows no picture,
because frame B was on screen for less than 0.25 s before the harness exited.
The harness log says B latched after the signal
(`b_presented_after_signal=true`), but the screen did not see it. A still of B
would need the harness to keep frame B on screen for some seconds after the
signal; the `fence-hold` scenario has no option for that (read from source,
`tools/drm-harness/README.md` option table).

SCREEN-HELD FRAME-A 1 of 1 kept stills (20 s into the 30 s hold of run 2) judged frame-a, matching the harness log (B committed, not latched, A not released) (observed 2026-12-13)

SCREEN-SIGNALLED NO-PICTURE 1 of 1 kept stills (8 s after the signal of run 2) shows a uniform dark picture; the harness exited under 0.25 s after the signal, so frame B was not on screen when the still was taken (observed 2026-12-13)

## Build and board

- **Commit.** `57676de0fd0f29229c75b808acac9bea2f801c58` (tip of `main`).
- **Build.** `scripts/cross-aarch64.sh --locked -p composition-drm-harness
  --bin drm-harness`: static `aarch64-unknown-linux-musl`, 1895240 bytes,
  sha256 `c8e9de9dfa567dec476dea5f6e51984ef0eee0113e46caa89b89398d6a96057e`
  (the same sum on the board).
- **Board.** Forlinx OK3572-C, factory image Buildroot 2025.02.7, kernel
  `6.12.58`.
- **Card and outputs.** `/dev/dri/card0`, driver `rockchip`, `master=yes`.
  Output `HDMI-A-1`, CRTC 94, 1920x1080, `refresh_mhz=60000`. Every frame used
  planes 59 (primary) and 149 (overlay), as on 2026-12-12.
- **Login.** root over ssh, the only login of the factory image.
- **Start state.** Weston was not running when this session started (`pidof`
  empty; nothing in this session stopped it). How it came to be stopped was not measured
  on 2026-12-13. The KVM showed a uniform dark picture then.

## Commands

On the board, in one `mktemp -d` work directory under `/tmp`, as root.

Run 1 came after `/etc/init.d/S49weston stop` (exit 0, `weston after stop:
not-running`):

```
sh ./display-guard.sh run --drm-master <dir>/guard.state -- \
  ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --trace <dir>/trace.log fences
```

Run 2 started 16 s after run 1 ended. It ran in the background on the board,
with the step watcher described above:

```
sh ./display-guard.sh run --drm-master <dir>/guard2.state -- \
  ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --hold-ms 30000 --trace <dir>/trace2.log fence-hold
```

`DISPLAY-GUARD no-systemd: units not managed` was printed before and after
each run. The board has no systemd, so the guard restored nothing. Weston was
restored by hand (see below).

## Console

The serial console was not used.

`run-output.txt` ends with the last 40 lines of `dmesg` taken after run 1
(1717 lines before the run). The newest of them is stamped 78930 s, which is
before run 1's first step (`t_ns` 82883 s). The harness `t_ns` and the `dmesg`
stamps are taken to share a time base, which is inferred and not checked. On
that reading, run 1 added no kernel lines, so no WARNING, BUG or error line
came from this session. The `vop2_plane_atomic_check` error lines in that tail
are from earlier work on the board. The new kernel lines of run 2 were not
taken: not measured.

## Leaving the board as found

- **Weston.** It was started with `setsid /etc/init.d/S49weston start` (exit
  0), as on 2026-12-12. Afterwards `weston`, `weston-keyboard` and
  `weston-desktop-shell` were running, `DSI-1`, `HDMI-A-1` and `Writeback-1`
  reported `connected`, and no `drm-harness` process was left (observed
  2026-12-13, 12:29Z). This leaves weston running, the factory image's normal
  state, although it was not running at the start of this session.
- **Work directory.** It was removed, with the harness logs and traces in it.
  `ls -la /tmp` afterwards listed the same entries as before the run.
- **Nothing else changed.** Nothing was mounted, no module was loaded, the
  board was not rebooted and its boot configuration was not touched.

## What this does not show

- This is portability evidence only. It claims nothing about M1, M2 or M3.
- **One board, one run of each kind.** The colour judge tells two test frames
  apart. It does not say the picture is correct in any other way.
- **Not measured: frame B on screen.** See "Screen verdicts".
- **Not measured: run 1 on screen.** The run 1 stills cannot be placed in its
  5000 ms hold (not measured).
- **Not measured: timing.** This covers when the flip appeared on screen
  relative to the signal, and any output other than `HDMI-A-1`.
- **Not a producer.** The fence came from `sw_sync`, a software timeline.
  Whether this kernel honours a fence from a real producer is not tested here.

## Raw files

Directory [`in-fence-screen-ok3572-c-2026-12-13/`](in-fence-screen-ok3572-c-2026-12-13/):

| File | What |
| --- | --- |
| [`run-output.txt`](in-fence-screen-ok3572-c-2026-12-13/run-output.txt) | run 1, the `fences` group: weston stop, display-guard exit code, harness log with VERDICT and step lines, on-board `trace-check`, `dmesg` tail |
| [`exit-status.txt`](in-fence-screen-ok3572-c-2026-12-13/exit-status.txt) | exit status of run 1 |
| [`fence-caps.txt`](in-fence-screen-ok3572-c-2026-12-13/fence-caps.txt) | `drm-harness fence-caps` output (with the binary's sha256) and exit code |
| [`run-output-long-hold.txt`](in-fence-screen-ok3572-c-2026-12-13/run-output-long-hold.txt) | run 2, `fence-hold` with `--hold-ms 30000`: step-watcher times, harness log, on-board `trace-check` |
| [`frame-judge.txt`](in-fence-screen-ok3572-c-2026-12-13/frame-judge.txt) | frame judge output, one line per kept still |
| [`fence-hold-signalled-8s.jpg`](in-fence-screen-ok3572-c-2026-12-13/fence-hold-signalled-8s.jpg) | KVM still, run 2, 8 s after the signal |
| [`fence-hold-start-20s.jpg`](in-fence-screen-ok3572-c-2026-12-13/fence-hold-start-20s.jpg) | KVM still, run 2, about 21.5 s into the hold |

Exit status of the run: 3 (observed 2026-12-13).
