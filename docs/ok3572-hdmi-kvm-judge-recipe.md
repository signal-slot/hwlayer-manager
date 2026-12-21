# OK3572-C: judging the HDMI-A-1 KVM pictures in the lease-client session (recipe, 2026-12-20)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-20 on a host. No board and no KVM was used. The recipe reuses the procedure of
[`observed/ok3572-c-coexistence-2026-12-20.md`](observed/ok3572-c-coexistence-2026-12-20.md) (plan #473),
which judged HDMI-A-1 through the same `ok3572-c-kvm` with `scripts/scenario-expect.py`. This is portability
evidence only and counts toward no M1, M2 or M3 milestone. It changes no script.

Tags: **observed 2026-12-20** (seen in the #473 session), **observed 2026-12-20 frames, judged on host
2026-12-20** (committed frames of that session, re-judged here), **read from source** (file named),
**inferred**, **not measured**.

## 1. What is judged, and what is not

- Only **HDMI-A-1** is judged. The KVM sits on the HDMI-A-1 output and shows that screen edge to edge, 1920x1080,
  no surround (observed 2026-12-20, same page, "KVM pictures").
- **DSI-1 is not visible on this KVM.** No capture path and, per the KVM resource's registration, no panel
  fitted (observed 2026-12-20, same page; not measured as a picture). A DSI-1 picture is therefore never
  judged by this recipe; the lessee Weston's DSI-1 evidence is its log and the lease state. Stand-ins for a
  DSI-1 picture (writeback and others) are in
  [`rk3572-dsi1-picture-observation-source.md`](rk3572-dsi1-picture-observation-source.md) (read from
  source there; merged, none tried).
- A KVM frame shows nothing about whether the compositor on DSI-1 is a lessee. That comes from
  `scripts/coexistence-summary.py` and the lease state, not from pictures.

## 2. Harness scenarios on HDMI-A-1 and the expected picture

All run as `env DLM_RUNTIME_PATH=<workdir>/dlm ./drm-harness --source dlm --lease hdmi --seconds N <scenario>`
(form observed 2026-12-20; `docs/wp5-lease-client-runbook-ok3572.md` section 6 is the session's own text and is
not repeated here). Colours and rectangles are those of `tools/drm-harness/src/draw.rs`, as read by
`scripts/scenario-expect.py` (read from source: `scripts/scenario-expect-README.md`).

| Scenario | Picture at hold time | EXPECT generator | Judged on 2026-12-20 through this KVM |
|---|---|---|---|
| `two-planes` (the row the session needs) | blue (0,32,128) bottom plane full screen, red (224,16,16) top plane, half size, centred | `--scenario two-planes` | yes, shot `04`: PASS (observed 2026-12-20) |
| `zorder-alpha`, step `a-over-b` | red over green in the overlap; black around | `--scenario zorder-alpha --step a-over-b` | not seen (the KVM lag hid the step) (observed 2026-12-20) |
| `zorder-alpha`, step `b-over-a` | green over red in the overlap | `--step b-over-a` | yes, shot `09`: PASS (observed 2026-12-20) |
| `zorder-alpha`, step `plane-alpha-50` | red at 50 % over black (112,8,8); over green expected (120,104,16) | `--step plane-alpha-50` | shot `10`: overlap region FAIL, distance 93.0 (observed 2026-12-20; not a coexistence matter, see the note on `plane-alpha-50` in the plan) |
| `zorder-alpha`, step `pixel-alpha-premultiplied` | left half opaque red, right half premultiplied | `--step pixel-alpha-premultiplied` | not seen (observed 2026-12-20) |
| `modeset` | the two-planes picture before and after the mode switch | `--scenario modeset --modeset-compare drawing`, then judge both shots with it | not judged through the KVM (the b3 run gave harness verdicts only) (observed 2026-12-20); expected picture not measured |

Use `two-planes` as the session's required row. Add `zorder-alpha` or `modeset` only as extra rows; with
`zorder-alpha` hold each step long enough that a lagging KVM still shows it (steps were 120 s on 2026-12-20).
For `modeset`, `drawing` is the right compare mode if the sink scales both modes to the same picture; whether
this KVM does is **not measured** (read from source: `scenario-expect-README.md`).

## 3. The exact commands

Generate the EXPECT on the host (output verified here to be identical, as JSON, to the committed files of
2026-12-20, judged on host 2026-12-20):

```sh
python3 -I scripts/scenario-expect.py --scenario two-planes --width 1920 --height 1080 \
        --rotation 0 --panel full > $HOST_OUT/expect-two-planes.json
python3 -I scripts/scenario-expect.py --scenario zorder-alpha --step b-over-a --width 1920 --height 1080 \
        --rotation 0 --panel full > $HOST_OUT/expect-za-b-over-a.expect.json
```

Judge each KVM frame (the judge prints the camera-check report and takes the same arguments; the runbook names
`camera-check.py --rotation 0` for the same file, which is the same reading):

```sh
python3 -I scripts/scenario-expect.py --judge SHOT.jpg $HOST_OUT/expect-two-planes.json
echo "exit $?"
# equivalent:
python3 -I scripts/camera-check.py SHOT.jpg $HOST_OUT/expect-two-planes.json --rotation 0 --panel full
```

Pillow is not needed: baseline JPEG loads through `scripts/jpeg_decode.py` (read from source:
`camera-check-README.md`; on this host Pillow is not installed and both commands ran, 2026-12-20). The KVM's
`cube_screenshot` JPEG is baseline, quality 51, 1920x1080 (observed 2026-12-20). A progressive JPEG would exit 2.

Restored desktop against the pre-session desktop (both shots from the same KVM, taken before and after):

```sh
python3 -I scripts/camera-check.py AFTER.jpg desktop-same-as-before.expect.json --compare BEFORE.jpg --rotation 0
```

The EXPECT is the committed
`desktop-same-as-before.expect.json`;
its colours were measured from the 2026-12-20 pre-session shot of this KVM. A lessee session whose factory
desktop looks different must measure its own `BEFORE` shot and re-take the three colours (inferred).

## 4. Thresholds and printed lines

All numbers are read from the scripts (`camera-check-README.md`, "Thresholds"); none is a board limit.

| Value | Setting |
|---|---|
| region tolerance | RGB Euclidean distance 40 (`--tolerance` on the generator) |
| samples | 16 x 16 grid, mean colour per region |
| compare `same` / `changed` | threshold 30 / 60 |
| exit status | 0 `VERDICT: PASS`, 1 `VERDICT: FAIL`, 2 input error (message `error: ...` on stderr, nothing on stdout) |

Lines printed (format read from source; the values below are from the 2026-12-20 frames):

```text
PASS  <region>  measured (r,g,b) expected (r,g,b) distance   N tol  40.0
FAIL  <region>  measured (r,g,b) expected (r,g,b) distance   N tol  40.0
PASS  compare <region>  want same|changed distance N threshold 30.0|60.0  A (...) B (...)
VERDICT: PASS | VERDICT: FAIL
```

**The judge prints only PASS or FAIL. It has no `inconclusive` line** (read from source:
`camera-check.py`, exit codes 0, 1, 2). "Inconclusive" below is a verdict of this recipe, written by the
session around the judge, never by the judge.

## 5. Output of the judge on the committed 2026-12-20 frames

Tag: **observed 2026-12-20 frames, judged on host 2026-12-20**. Frames: the four JPEGs under
`docs/observed/ok3572-c-coexistence-2026-12-20/session/pictures/`; EXPECT files from `expect/` there. Run as
`python3 -I scripts/scenario-expect.py --judge <frame> <expect>`.

`04-a1L-t308s.jpg` against `two-planes.expect.json`, exit 0:

```text
PASS  blue bottom plane measured ( 20.0, 41.0,124.0) expected (  0.0, 32.0,128.0) distance   22.3 tol  40.0
PASS  red top plane    measured (196.0, 10.0, 31.0) expected (224.0, 16.0, 16.0) distance   32.3 tol  40.0
VERDICT: PASS
```

`09-b2-shot-0506.jpg` against `za-b-over-a.expect.json`, exit 0:

```text
PASS  red a only       measured (196.0, 10.0, 31.0) expected (224.0, 16.0, 16.0) distance   32.3 tol  40.0
PASS  green b only     measured ( 40.0,209.0, 32.0) expected ( 16.0,192.0, 16.0) distance   33.5 tol  40.0
PASS  overlap is green measured ( 40.0,209.0, 32.0) expected ( 16.0,192.0, 16.0) distance   33.5 tol  40.0
PASS  black outside both measured ( 16.0, 16.0, 16.0) expected (  0.0,  0.0,  0.0) distance   27.7 tol  40.0
VERDICT: PASS
```

The same frame against `two-planes.expect.json` gives `VERDICT: FAIL` (exit 1; blue distance 120.7, red 228.9):
a frame passes only against the EXPECT of the scene it shows. `10-b2-shot-0508.jpg` against
`za-plane-alpha-50.expect.json` gives FAIL on one region only:

```text
PASS  a at 50% over black measured (108.0, 12.0, 23.0) expected (112.0,  8.0,  8.0) distance   16.0 tol  40.0
PASS  green b only     measured ( 40.0,209.0, 32.0) expected ( 16.0,192.0, 16.0) distance   33.5 tol  40.0
FAIL  a at 50% over green measured (108.0, 12.0, 23.0) expected (120.0,104.0, 16.0) distance   93.0 tol  40.0
PASS  black outside both measured ( 16.0, 16.0, 16.0) expected (  0.0,  0.0,  0.0) distance   27.7 tol  40.0
VERDICT: FAIL
```

`13-after-restore-0521-desktop.jpg` against the committed `desktop-same-as-before` EXPECT (`--compare` with
itself, only to show the line format; the 2026-12-20 page compared it with the not committed shot `00`):

```text
PASS  desktop centre   measured (127.5,122.9,120.0) expected (128.0,123.0,120.0) distance    0.5 tol  40.0
PASS  left keep-ratio bar measured ( 16.0, 16.0, 16.0) expected ( 16.0, 16.0, 16.0) distance    0.0 tol  40.0
PASS  right keep-ratio bar measured ( 16.0, 16.0, 16.0) expected ( 16.0, 16.0, 16.0) distance    0.0 tol  40.0
PASS  compare desktop centre   want same    distance    0.0 threshold  30.0  A (127.5,122.9,120.0) B (127.5,122.9,120.0)
PASS  compare left keep-ratio bar want same    distance    0.0 threshold  30.0  A ( 16.0, 16.0, 16.0) B ( 16.0, 16.0, 16.0)
PASS  compare right keep-ratio bar want same    distance    0.0 threshold  30.0  A ( 16.0, 16.0, 16.0) B ( 16.0, 16.0, 16.0)
VERDICT: PASS
```

Margins seen: the worst distance of a passing region was 33.5 against tolerance 40, so the KVM's colour shift
is already most of the budget. Do not tighten the tolerance. If a real scene fails by a little (distance 40
to about 60) record the measured colour and judge again with `--tolerance 60` in the generator; say so in the
page (inferred; not measured).

The frames above are the 2026-12-20 frames only. A lessee-Weston session has produced no frame yet:
its pictures are **not measured**.

## 6. Black or no-signal frame versus a real failure

What the 2026-12-20 KVM did (observed 2026-12-20):

- Its black frame measured (16, 16, 16) in every region, not (0, 0, 0): judge distance 27.7 to black, so
  "black outside" PASSes on it. Black shots `03` and `12` failed every colour EXPECT (`03`: blue 114.3, red 208.0).
- A frame is **black** when every region of every EXPECT measures within a few units of (16,16,16). It
  appeared during the vp0-off gap (when no one drives HDMI-A-1) and 4.4 to 9 minutes late, so its time is not
  the time of capture.
- The restored desktop is not black: centre (128, 123, 120) with (16,16,16) keep-ratio bars. All scene EXPECTs
  FAIL on it, and that is expected: it is the stale or the factory frame, not a failure of the run.
- The KVM lagged 4.4 to 9 minutes, irregular; it showed the old desktop 2.5 minutes after Weston stopped
  and never showed a 90 s fence or a 120 s step. So one frame proves nothing.

Rule for the session (inferred from those observations; thresholds here are this recipe's, not measured limits):

| Frame reading | How to tell | Verdict to record |
|---|---|---|
| matches the EXPECT of the scene the harness drew | judge `VERDICT: PASS` against that scene's EXPECT only | **PASS** |
| black / no signal | all regions within distance 40 of (16,16,16) (run `two-planes` EXPECT: both regions FAIL and the measured columns are (16.0,16.0,16.0)) | **inconclusive** (KVM black, or HDMI output off at that time), never a FAIL of the lessee |
| stale: the desktop or a previous scene | measured colours equal those of an earlier shot (`--compare ... same`, distance below 30), or the desktop EXPECT passes | **inconclusive** (lag) until a later frame shows the scene |
| the wrong scene shows because of lag | another scene's EXPECT passes (as in shots `05`-`08`, `11`) | **inconclusive**: not attributable to this run |
| a picture that is neither black, stale nor another known scene | all EXPECTs FAIL and the colours are not (16,16,16) | **FAIL**, only after the harness log confirms the scene was held at that time |
| judge exit 2 | unreadable frame or EXPECT | no verdict; fix the input |

A FAIL needs the harness log (`VERDICT two-planes PASS` and the marker time) next to the frame. A harness
verdict FAIL stands on its own and does not need a picture. The session's page row reads
`KVM picture of HDMI-A-1: judged PASS|FAIL by camera-check.py (<n> shots, lag <m> min)` per
`docs/wp5-lease-client-runbook-ok3572.md`; "inconclusive" shots count in `<n>` but not as PASS or FAIL.
`scripts/fence-frame-colour.py` is for the in-fence frames A and B only; on these frames it prints
`frame=unknown` (shots `04`, `09`, `10`) and `frame=none` (the desktop), so it is not a judge for this
session (observed 2026-12-20 frames, judged on host 2026-12-20).

## 7. Before and during the run

1. Take one `BEFORE` shot of the live factory desktop, note the host time, and make one visible change (the
   Weston stop) so the lag can be measured against a known event (inferred; same idea as the #473 stale-frame
   check).
2. Keep each JPEG with its shot time and the board time of the harness marker it should show. Keep every shot
   as captured and hash it (the 2026-12-20 page kept `all-shots.sha256.txt`; observed 2026-12-20).
3. Use `--seconds` longer than the longest lag seen, at least 600 for `two-planes` (the runbook's value;
   a lag up to 9 minutes was seen, observed 2026-12-20).
4. After restore, judge one shot against `desktop-same-as-before.expect.json` with `--compare BEFORE.jpg`;
   it must be `VERDICT: PASS` and be later than the last black frame.

## 8. What remains

- Frames of the lessee-Weston session: not measured. The thresholds here have been seen on one board's KVM
  on one day.
- Whether a lessee Weston changes the HDMI-A-1 colours: not measured; the harness on its own lease is not
  expected to differ (inferred).
- The `modeset` picture and the `zorder-alpha` steps `a-over-b` and `pixel-alpha-premultiplied` through this
  KVM: not measured.
