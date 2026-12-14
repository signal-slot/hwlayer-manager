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

```sh
... | sh scripts/fence-step-snap.sh -d STILLDIR [-m MANIFEST] [--baseline LABEL] [-l 'LABEL=DELAY ...'] OUTDIR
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

## Offline mode (`-d`)

For machines with no HTTP access to the KVM: stills were already captured
(for example by the leased display-observation tool) and are only labelled.
`-d STILLDIR` replaces the snapshot command; nothing is run or fetched, and
`-n`, `HWL_KVM_SNAPSHOT` and the delays in the label list are ignored (the
label list still selects which labels count). Stills must be JPEG, because
the readers want `.jpg` names.

- Stdin is read as usual and passed through. For each `step label=L` record
  with `L` in the list, the still for `L` is copied to
  `OUTDIR/<seq>-L.jpg` (`<seq>` counts the listed records, as in HTTP mode),
  so the output layout, `snaps.log` format and file names are the ones
  `scripts/fence-frame-colour.py` and `scripts/fence-screen-page-skeleton.py`
  read. `t_ns` is the harness time of the step; `start` and `end` are the
  time of the copy, not of the capture.
- The still for `L` is `STILLDIR/L.jpg` (or `.jpeg`, any case), so
  `implicit-hold-start.jpg`, `implicit-hold-signalled.jpg` and any `-l` label
  work. A manifest `-m FILE` can map labels to other file names inside
  STILLDIR, one `LABEL=FILE` per line (`#` comments allowed); a manifest entry
  wins over the name rule, and a file name that is not a plain name is
  refused.
- A listed record without a still gets a `snaps.log` line with `status=1
  file=-` and no picture.
- With no `step` record on stdin (for example `</dev/null`), the stills found
  for the labels in the list are labelled in list order with `t_ns=-`; labels
  without a still are skipped.
- `--baseline LABEL` copies the still for `LABEL` as `000-LABEL.jpg`.
- `-m` without `-d`, or a `-d` that is not a directory, is a usage error
  (exit 2).

The timing caveat above applies more strongly: which moment a still shows is
decided by whoever captured it, not by this script.
