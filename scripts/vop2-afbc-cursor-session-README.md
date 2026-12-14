# vop2-afbc-cursor-session.sh

Board-side driver for the VOP2 AFBC / cursor runs (RK3588 NanoPC-T6, RK3572
OK3572-C). POSIX sh, also busybox ash. Modelled on `rk3588-session-run.sh`,
but it runs **on the board**. Not run on a board by the change that added it;
only host-tested (`scripts/vop2-afbc-cursor-session.test.sh`).

```sh
# host: run the display guard around it, start the marker watcher (see below)
sh display-guard.sh stop /tmp/dg.state
sh vop2-afbc-cursor-session.sh --bin-dir DIR --out OUT --soc rk3572 \
    --cluster1-layer 'plane=ID,format=AR24,...' [--hold-ms 4000] [--drm-debug 0x1e]
sh display-guard.sh restore /tmp/dg.state
```

`DIR` holds `afbc_probe`, `plane_commit`, `probe`, `props` (all four are
required, except with `--dry-run`).

## Options

`--bin-dir`, `--out`, `--soc rk3588|rk3572` (required). `--device` (default
`/dev/dri/card0`), `--connector ID`, `--hold-ms N` (default 4000, passed to the
tools, which keep the commit on screen that long), `--drm-debug VAL`,
`--cluster1-layer SPEC` (afbc_probe `--layer` SPEC for Cluster1 alone; rk3572
only; without it that step is logged as SKIPPED), `--cursor-plane ID` (default
77, the observed Cursor0 id on the OK3572-C), `--cursor-bg-layer SPEC`
(optional plane_commit layer added to each cursor run), `--mode-size WxH`
(default 1920x1080; sets the bottom right edge position), `--marker-file FILE`
(default `OUT/markers.log`), `--dry-run` (print the plan, run and write
nothing, no binaries needed).

## Fixed order (one numbered log `OUT/NN-NAME.txt` each)

1. `props-before`, 2. `probe-before`, 3. `dmesg-before`
4. `afbc-one-cluster` (`afbc_probe --preset one-cluster`) [picture]
5. rk3572 only: `afbc-cluster1-alone` (`afbc_probe --layer SPEC`, the quirk
   order: Cluster1 alone before both) [picture]
6. `afbc-two-clusters` [picture], 7. `afbc-five-planes` [picture]
8. rk3572 only, `plane_commit --allow-cursor`: `cursor-edge-topleft`
   (dst -32,-32), `cursor-edge-bottomright`, `cursor-negative-x`
   (dst -16,100), `cursor-scale-up-2x` (64x64 -> 128x128),
   `cursor-scale-down-2x` (128x128 -> 64x64) [pictures]
9. `dmesg-after`, `props-after`

Each log has a UTC header, the command line, the raw output, `# EXIT=n`.
A tool that exits non-zero (a refusal) is data, not a script failure: the
session goes on and ends with exit 0 and a `summary:` line. Exit 2 is a usage
error or a missing binary. The end prints the count of `WARN` lines in the
dmesg before and after files; the quirk warning itself is read from those
files (`dmesg-after` minus `dmesg-before`).

## Markers and stills

Before each picture step a line `MARKER UTC SNN show NAME` is printed and the
same `UTC SNN show NAME` line is appended to the marker file, the format of
`board-hook-marker.sh` (`UTC ROW PHASE LABEL`). Point
`kvm-marker-watch.sh` at that file (`HWL_BOARD_CAT` = a command printing it)
with a delay shorter than `--hold-ms`; pictures come out as
`SNN-show-NAME.jpg`. The pause is the tools' own `--hold-ms`.

## Safety

It never stops a display manager (the operator runs `display-guard.sh`), never
writes DRM, udev, seat or boot configuration, loads no module. With
`--drm-debug` it reads `/sys/module/drm/parameters/debug`, writes the new
value and restores the old one from a trap on exit, HUP, INT and TERM.
Without it the file is not touched.

## Adjusting a tool command line

One function each at the top of the script: `cmd_props`, `cmd_probe`,
`cmd_afbc`, `cmd_afbc_layer`, `cmd_cursor`. Test hooks (environment):
`VOP2_SESSION_DRM_DEBUG_FILE`, `VOP2_SESSION_DMESG`.
Run `scripts/check-no-board-secrets.sh` on the output before committing it.
