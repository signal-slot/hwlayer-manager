# fence-step-snap.sh

Takes KVM stills on `drm-harness` `step` records. It sits in the pipe that
carries the harness output (for example the ssh command that runs
`drm-harness ... fences`), passes every line to stdout unchanged (an
unterminated last line stays unterminated), and starts a background capture
for selected `step` labels, so the stills land while frame B is held behind an
unsignalled fence and after the fence is signalled.

```sh
HWL_KVM_URL=... sh scripts/fence-step-snap.sh [--baseline LABEL] [-l 'LABEL=DELAY ...'] [-n SHOTS] OUTDIR
```

POSIX sh. Address and login are the `HWL_KVM_*` variables of
`scripts/kvm-snapshot.sh`; they come only from the environment. The snapshot
command's output is discarded, so no URL or credential is ever printed.

## Behaviour

- A record counts when it starts `step label=L` and `L` is in the label list.
  Default list (seconds of delay after the record is read):
  `fence-hold-start=1.5 fence-hold-signalled=1.5 fence-timeout-1-start=1.5
  fence-timeout-2-start=1.5 implicit-hold-start=1.5
  implicit-hold-signalled=1.5`. `fence-hold-start` is printed after the fenced
  frame B is committed, and the F1 hold lasts `--hold-ms` (5000 by default), so
  1.5 s lands well inside it. The `fence-timeout-*` labels are the two F4 hold
  reps (`fence-timeout-<rep>-start`); F4 has no `-signalled` step.
  `implicit-hold-start` is printed after frame B is committed without
  IN_FENCE_FD, its dma-buf carrying an implicit fence; the hold lasts
  `--hold-ms` (5000 by default) and the screen should still show frame A, so
  1.5 s lands inside it. `implicit-hold-signalled` is printed right after the
  fence is signalled and the screen should show frame B (the frame stays up,
  so 1.5 s is safe). `implicit-hold-end` (printed at the end of the hold) is
  not in the default list and cannot be captured inside the hold: the signal
  follows the record immediately, so even a delay of 0 shows frame B;
  `implicit-hold-start` already covers frame A. `implicit-override-start` is
  also not default: it expects frame B, but on a kernel that waits for the
  implicit fence the screen shows A until the signal, so ask for it
  explicitly, for example `-l 'implicit-override-start=1.5'`, and judge it
  with the log. Change the list with `-l` or `HWL_SNAP_LABELS`; the delays are
  per label.
- A capture sleeps its delay, runs the snapshot command (`HWL_KVM_SNAPSHOT`,
  default `kvm-snapshot.sh` beside this script, called with `OUT.jpg` as its
  only argument) `SHOTS` times back to back (`-n` or `PICTURE_SHOTS`, default
  2) and keeps the last one, because the first KVM frame can be stale (the same
  rule as `kvm-marker-watch.sh`). The kept file is `OUTDIR/<seq>-<label>.jpg`;
  `<seq>` is 001, 002, ... in the order the records were read.
- Captures run in the background and may overlap. At EOF the script waits for
  every capture still running.
- `--baseline LABEL` takes one picture before reading stdin, named
  `000-LABEL.jpg`, with no delay and one shot.
- `OUTDIR/snaps.log` gets one line per picture:
  `label=L t_ns=N start=S end=E status=RC file=F`. `t_ns` is the harness time
  of the step (`-` for the baseline); `start`/`end` are host epoch seconds of
  the capture; `status` is the exit status of the last snapshot shot; `file`
  is `-` and no picture is left when it failed.

Exit 0 normally (a failed snapshot is recorded in snaps.log, not an error), 2
on usage.

## Timing caveat

`t_ns` is the board's clock and `start`/`end` are the host's; they are not
synchronised. A picture is placed against the hold by the delay and by the
order of the records, not by comparing the two clocks. A picture alone is not
proof: judge it together with the harness log
(`scripts/fence-frame-colour.py` gives the colour match only).
