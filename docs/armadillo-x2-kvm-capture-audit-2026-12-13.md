# Armadillo X2: audit of the KVM picture capture path (2026-12-13)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Host only, no board or device was touched. This page makes no M1, M2 or M3 claim.
Every statement is tagged: read from source (repository commit 10e1c2f4), observed
(with its date, from an earlier page that this page only quotes) or inferred.

## Verdict

**Nothing in the capture path explains the symptom.** The capture path of this
repository cannot make a sink disappear, and it was not run on the X2 on 2026-12-11
or 2026-12-13. The message `failed to capture screenshot` does not occur in any
script of this repository (inferred from a search of the tree at 10e1c2f4: it occurs
only in documents quoting it). It comes from the screenshot tool of the leased KVM.
The likely cause stays the one in the task: no HDMI signal reaches the KVM
(inferred; the same runs read HDMI-A-1 as `disconnected` in sysfs, observed
2026-12-13 per `docs/fences/release-producer-armadillo-x2-2026-12-13.md`, which this
audit read and did not change).

No real defect was found, so no script, test or README is changed.

## What the earlier runs did (observed 2026-12-11)

- All three screenshot calls returned `failed to capture screenshot`; no marker
  (`hold-start`) came, no picture was taken and no `pictures.log` was written; the
  run was judged with `--capture none`. Observed 2026-12-11, from
  `docs/board-regression-armadillo-x2-2026-12-11.md`.
- The same error text is recorded for other boards when the HDMI mode was not
  capturable (reTerminal CM4 at 640x480@75 on 2026-11-28, `docs/kvm-capture-compare.md`).
  So the message is a KVM-side "no usable video input" report, not specific to
  this repository (inferred).

## Questions

### Does a KVM capture failure show as the KVM's own error, distinct from a picture mismatch?

Partly, by design. Read from source (10e1c2f4):

- `scripts/kvm-snapshot.sh` has its own exit codes: 0 ok, 2 usage, 3 HTTP error,
  4 timeout, 5 not a JPEG or truncated, 6 other curl or login failure, each with a
  message on stderr. It never writes OUT.jpg on failure (the frame goes to a temp
  file and is moved at the end).
- `scripts/picture-hook.sh` runs `$PICTURE_CAPTURE FILE >/dev/null 2>&1`, so the
  capture tool's message is dropped. It keeps only the status: the log line is
  `ROW PHASE - capture failed (status N)`, FILE `-`. A capture failure (status
  non-zero or empty file) never reaches `camera-check.py`, so it cannot become a
  picture mismatch. It is distinguishable from a mismatch, whose line carries a file
  and `FAIL`.
- The KVM's own text is therefore lost in the hook (only the status survives). For
  `kvm-snapshot.sh` the status tells the class (3, 4, 5, 6). For another capture
  command it only says non-zero. This is a diagnostic weakness, not a cause, and it
  is the documented behaviour (the hook README and test line "capture failure
  logged" expect `capture failed (status 3)`). Not changed.

### Does a missing picture become NOT-RUN rather than PASS or a misleading FAIL?

Never PASS. Read from source, `scripts/board-regression.sh` `picture_leg`:

- no `pictures.log`: `NOT-RUN` ("no pictures.log"). This is what a run with no
  marker gives, as on the X2 runs, if `--capture kvm` is used;
- `--capture none`: `NOT-RUN`, fixed reason "no capture path on this board";
- FILE `-` (capture failed or picture missed), or a listed file that is missing or
  empty: `FAIL`, with the hook's text as the reason (`capture failed (status 3)`,
  `picture missed (...)`, `picture file missing`). The README states this on purpose:
  a picture that was due and not taken fails the row.
- a row with no line in `pictures.log`: `FAIL` ("no picture of this row").

A row whose log leg fails does not get a picture verdict of its own: the picture
and trace legs copy it (`case $v_log` in `cmd_judge`). With "no connected output"
every row would therefore be log FAIL and the capture would not be judged at all
(read from source). So on a dead sink the capture path cannot add a misleading
verdict. The `FAIL` for a failed capture on a live row is a decision, not a defect;
making it `NOT-RUN` would change other boards, so it is left alone (inferred:
it would need its own README decision).

`camera-check.py` is reached only for a non-empty file. Its handling of an
unreadable picture is exit status 2 (usage or input error), which the wrapper
reports as "camera-check error" and the hook as "error (camera-check status 2)",
distinct from exit 1 FAIL (read from source: `camera-check.py` header, exit status
line).

### Is there an X2-specific setting that breaks a kvm capture at 1920x1080?

No. Read from source: the scripts contain no board name. `--capture kvm` uses
`--panel full --rotation 0`, no corners, and the default `--width 1920 --height
1080` of `board-regression.sh` and `scenario-expect.py`. These are the expected
picture size, used only after a picture exists; they are not sent to the KVM or to
the board. `kvm-snapshot.sh` reads the MJPEG stream as it comes and does not look
at the resolution. A different real resolution would make `camera-check.py` judge
the picture against the wrong layout (a FAIL or an error with a file), never a
`failed to capture screenshot` (inferred).

## Other observations (not defects, not changed)

- The leg order means the capture path sees the board only after a row has a
  passing log. On the X2, with no sink, it is never exercised; the KVM error is
  independent of it.
- The KVM runs behind the HDMI output (`board-regression-README.md`, per-capture
  table), so a first frame may be stale; `PICTURE_SHOTS` defaults to 3 for that.

## Checks run

observed 2026-12-13: on 10e1c2f4 at the host, `scripts/board-regression.test.sh`,
`scripts/kvm-snapshot.test.sh` and `scripts/picture-hook.test.sh` pass. No file
other than this page changed.

## Left for others

The host-tool audit (`tools-audit`) and the board diagnosis (`diag-board`) decide
the rest. If the board shows a connected sink and the KVM still returns no frame,
the next thing to check is the KVM's HDMI input side, not these scripts.
