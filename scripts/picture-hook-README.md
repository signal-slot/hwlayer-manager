# picture-hook.sh

Hook for `board-scenarios.sh --hook`: takes a picture a while into each hold
and judges it with `camera-check.py`. It is called as `picture-hook.sh ROW
PHASE`. It contains no device name, address or credential: the capture command
comes from the environment.

```sh
PICTURE_CAPTURE='<capture command from the lease>' \
PICTURE_DIR=out/pictures PICTURE_EXPECT_DIR=out/expect \
  sh scripts/board-scenarios.sh --hook scripts/picture-hook.sh HARNESS
```

## Environment

| Variable | Meaning |
| --- | --- |
| `PICTURE_CAPTURE` | required; run as `$PICTURE_CAPTURE OUTFILE`, must write OUTFILE |
| `PICTURE_DIR` | required; pictures and `pictures.log` go here |
| `PICTURE_DELAY` | seconds into a hold before the picture (default 20) |
| `PICTURE_EXPECT_DIR` | optional; `ROW.json` there is the camera-check EXPECT file for ROW |
| `PICTURE_ON_PHASES` | optional; other phases (space or comma separated) that get an immediate picture |
| `PICTURE_SHOTS` | capture runs per picture, back to back (default 3); only the last image is kept and judged. `1` takes one shot. Not a positive integer: exit 2 |
| `PICTURE_MODESET_COMPARE` | optional, row A5 only: `changed` or `drawing`. The hook writes the EXPECT file itself with `scenario-expect.py --scenario modeset --modeset-compare VALUE --panel full` (kept as `*.expect.json` next to the picture) and judges with it instead of `A5.json`. Other rows ignore it. Any other value: exit 2 |
| `PICTURE_WAIT` | seconds `hold-end` waits for a running capture (default 120) |

### Row A5 and `--modeset-compare`

`board-scenarios.sh --modeset-compare changed|drawing` sets
`PICTURE_MODESET_COMPARE` for the hook calls of row A5 and for no other row.
Without the option the variable is not set and `A5.json` is used as before.
`drawing` suits a sink that scales both modes to the full screen: the
two-planes colours must be seen. `changed` writes an EXPECT with a `compare`
entry, which `camera-check.py` can only judge with a second picture; the hook
takes one picture per hold and passes none, so `changed` is judged `error
(camera-check status N)` until the compare is run by hand. The picture size is
scenario-expect's default (1920x1080), which only moves the margins.

## Phases

- `hold-start`: starts a background job that sleeps `PICTURE_DELAY`, captures to
  `PICTURE_DIR/ROW-hold-start-<n>.png` and judges it. Returns 0 at once.
- `hold-end`: if the job has not begun its capture, the hold was shorter than
  the delay: the job is cancelled (it can never fire later), `picture missed`
  is logged, exit 1. Otherwise it waits for the job and returns its status.
- `before-revoke` (row A4): captures and judges at once, in the foreground: no
  `PICTURE_DELAY`, no background job. The picture is taken before the hook
  returns, so before `board-scenarios.sh` revokes. With `PICTURE_SHOTS` > 1 the
  extra shots add to that time before the revoke. Exit status is the verdict
  (1 on FAIL or capture failure). It does not touch the hold-start/hold-end
  state, so the later A4 hold pictures work as before.
- Phases in `PICTURE_ON_PHASES`: immediate picture, `ROW-PHASE-<n>.png`.
- Any other phase: nothing.

A KVM can return stale frames after a pause. On 2026-12-08 the NanoPC-T6 and
RPi5 KVMs showed stale frames in the first two shots of a picture; the third
shot, kept and judged, was live every time. That is why each picture runs the
capture command three times by default (it was two before). Set
`PICTURE_SHOTS` to override. The `before-revoke` picture takes its shots at
once like the others, with no delay. If a shot fails, the picture fails (`capture failed`) and the loop
stops. The shot count is not logged: the `pictures.log` format stays as it is
for `scenario-report.py`.

## pictures.log

One line per picture, appended: `ROW PHASE UTC-TIME FILE VERDICT`. FILE is `-`
when there is no picture. VERDICT (the rest of the line) is `PASS`, `FAIL`,
`not judged` (no EXPECT file), `error (camera-check status N)`,
`capture failed (status N)` or `picture missed (...)`. The camera-check output
is kept next to the picture as `*.check.txt`.

## Exit status

0: started, or picture taken and PASS or not judged. 1: missed, capture failed,
FAIL or camera-check error (board-scenarios.sh only notes it). 2: usage or
environment error.

The picture counter is shared across rows in `PICTURE_DIR`, so rows must run one
after another. Test: `sh scripts/picture-hook.test.sh`.
