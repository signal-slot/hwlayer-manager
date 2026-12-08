# Marker-file picture hook

`board-scenarios.sh --hook` runs on the board, but only the host can reach
the NanoKVM. The board writes marker lines; the host polls them and takes the
pictures.

## Board

```
HWL_MARKER_FILE=/tmp/run.markers sh scripts/board-scenarios.sh ... \
    --hook "sh scripts/board-hook-marker.sh"
```

`board-hook-marker.sh ROW PHASE [LABEL]` appends `UTC-time ROW PHASE LABEL`
(LABEL `-` when empty; other characters than `A-Za-z0-9._-` become `_`) and
returns at once. Default file: `/tmp/hwl-board-markers.log`. Remove the file
before a run and start the watcher before the run.

## Host

```
HWL_BOARD_CAT='<command that prints the marker file>' \
HWL_KVM_URL=... sh scripts/kvm-marker-watch.sh [-d DELAY] [-p POLL] OUTDIR
```

`HWL_BOARD_CAT` is run with `sh -c` (for example an ssh command that cats
the file; keep the address in your environment, never in a file). For each
new complete line the watcher waits `HWL_MARKER_DELAY` seconds (default 20,
`-d`), calls `kvm-snapshot.sh` `PICTURE_SHOTS` times (default 3, the same variable
as `picture-hook.sh`) back to back and keeps the last shot, since earlier
KVM frames can be stale (the NanoPC-T6 and RPi5 NanoKVMs lag). Files: `OUTDIR/ROW-PHASE[-LABEL].jpg`. Lines
are handled in order, so a long delay can make later pictures late.

Stale lines: lines already in the file at the watcher's first successful
read (left by an earlier run) are skipped with a note on stderr; only lines
appended afterwards count (the line count is remembered, not timestamps, as
board and host clocks differ). If the file shrinks (removed and recreated for
a new run) it is read from the top. `HWL_MARKER_ALL=1` turns this off, for a
watcher started after the run began.

It stops, exit 0, on an A6 line whose phase contains `end`, by default
without a picture. With `HWL_MARKER_A6_END_SHOT=1` it waits the delay, takes
the hold-end picture (`A6-<phase>.jpg`), then stops. It also stops on SIGTERM or SIGINT, or after `HWL_MARKER_MAX` seconds if set.
`HWL_KVM_SNAPSHOT` overrides the snapshot command. `HWL_MARKER_POLL` is the
poll interval (default 2 s). Judging the pictures (camera-check.py) is a
separate step.

Test: `sh scripts/board-hook-marker.test.sh`.
