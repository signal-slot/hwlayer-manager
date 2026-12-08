# Re-running rows A1-A6 on a Linux DRM board

The procedure the NanoPC-T6, RPi5 and reTerminal (CM4) sessions share for one
re-run of rows A1-A6 of [board-scenarios.sh](board-scenarios.sh) with trace
emission. It is written from the scripts as they are on the integration tip.
Anything marked **(planned)** does not exist on the tip yet: check with `ls`
and `--help` before relying on it, and fall back as stated.

**These runs are portability evidence. They never count toward M1, M2 or M3.**
Write that in the report too.

## Never do

- No change to DRM, udev or seat configuration (no `udevadm` rule, no
  `loginctl` seat change, no module or driver parameter, no `/etc` edit).
- No flashing, no boot-chain change, no reboot into another image.
- No package installs on the board, and no new software outside `/tmp`.
- No display manager or compositor left stopped: the only change to the
  display stack is [display-guard.sh](display-guard.sh) for the run.
- No board address, host name, IP, serial number, UART path or credential in
  any file, report or log you keep (see step 8).

## 1. Build drm-harness on the host

```sh
scripts/cross-aarch64.sh
```

[cross-aarch64.sh](cross-aarch64.sh) builds `drm-harness` (and the
composition-drm probe) with its default target: static
`aarch64-unknown-linux-musl`, linked by rust-lld. Keep that default. Do not set
`HWL_AARCH64_TARGET=gnu`: it needs an aarch64 gcc the nodes lack. The script
prints the executable paths on stdout and checks with `file` that each is an
ARM aarch64 ELF. Take the `drm-harness` path from stdout. See
[cross-aarch64-README.md](cross-aarch64-README.md).

## 2. Copy to /tmp on the board only

Copy the binary and these scripts to a new directory under `/tmp` on the
board, and nowhere else (use the access details the lease gives; do not write
them into any file):

- `drm-harness`
- [board-scenarios.sh](board-scenarios.sh)
- [display-guard.sh](display-guard.sh)
- [linux-board-preflight.sh](linux-board-preflight.sh)
- [picture-hook.sh](picture-hook.sh) and [camera-check.py](camera-check.py)
  only if the pictures are judged on the board; the usual place is the host
  (step 6), so they need not be copied.

All scripts are POSIX `sh`. Run them with `sh`. Root is not required: the
card nodes are `root:video`, and on the RPi5 `drm-harness` ran as the board's
normal user, without sudo, through the `video` group (observed 2026-12-08).
If the user is in `video`, run as that user; use root only if it is not. The
harness opens `/dev/dri/cardN` as DRM master. The
harness has no `--list` option; `drm-harness --help` lists scenarios, options
and `trace-check`, and the preflight (step 3) shows the connectors.

## 3. Preflight

```sh
sh linux-board-preflight.sh          # read-only
```

[linux-board-preflight.sh](linux-board-preflight.sh) is the
read-only check of the board before a run (DRM nodes, connectors, modes,
active display units); see
[linux-board-preflight-README.md](linux-board-preflight-README.md). If it
fails to run on a board, collect the same by hand,
read-only: the connectors and their `modes` files under `/sys/class/drm/`
(sysfs names them `cardN-<TYPE>-<n>`, for example `card0-HDMI-A-1`), and
`systemctl is-active` of the display units. Pick the card (`--device`) and
connector (`--connector`) from it; see the per-board notes. Write the display
state down: the report needs it before and after.

## 4. Stop the display stack, only if one is active

```sh
sh display-guard.sh detect                 # one active unit per line, or nothing
sh display-guard.sh stop /tmp/dg.state     # only if detect printed a unit
...                                        # step 5
sh display-guard.sh restore /tmp/dg.state  # always, even if a row failed
sh display-guard.sh detect                 # shows the units active again
```

[display-guard.sh](display-guard.sh) is the only thing that stops or starts a
display unit. `stop STATEFILE` records each active unit, then stops it and
prints `DISPLAY-GUARD stopped <unit>`; `restore STATEFILE` starts the recorded
units again and waits (`--wait N`, default 15 s) for each to be active,
printing `DISPLAY-GUARD restored <unit> active` or `restore-failed`. Exit 0
only if all are active. If `detect` prints nothing, skip `stop` and `restore`
and say in the report that no display unit was active. If `restore` reports
`restore-failed`, the run is not finished: try `restore` again, and report the
state if it still fails. Do not enable, disable, mask or edit units. See
[display-guard-README.md](display-guard-README.md) if it is present.

Run `restore` also when step 5 fails or is interrupted: the display must be
shown active again at the end. (Only `display-guard.sh run --drm-master STATEFILE -- CMD...` restores by
itself, on every exit path including SIGINT, SIGTERM and SIGHUP. The separate
`stop` and `restore` steps used here do not: a signal between them leaves the
display stopped, so run `restore` yourself.)

## 5. Run A1-A6 with traces and host times

```sh
sh board-scenarios.sh --trace --out /tmp/rerun \
    --device /dev/dri/cardN --connector NAME \
    --seconds 25 --hold 25 \
    --hook /path/to/picture-hook.sh \
    /tmp/rerun-bin/drm-harness | tee /tmp/rerun/run.log
```

Key options of [board-scenarios.sh](board-scenarios.sh) (read its header for
the rest):

| Option | Use |
| --- | --- |
| `--trace` | every harness run writes `--trace FILE`; the script runs `drm-harness trace-check FILE` and compares commit, latched, released and dropped counts with the harness's own records; a malformed line or mismatch fails the row |
| `--seconds N` | how long A1, A3, A4, A5, A6 hold each picture (default 3). A picture taken 20 s into a hold needs 25 or more |
| `--hold SECS`, `--fps`, `--frames` | A2 length (`--hold` times `--fps`, default 60, assumed); use `--hold 25` or more for a picture on A2 |
| `--pause SECS` | A3 screen hold between stop and restart (default `--seconds`) |
| `--loss master\|disable` | A6 way of losing the display (default `master`) |
| `--rows A1,A2,...` | run chosen rows only; the rest are `NOT-RUN` |
| `--device`, `--connector`, `--profile` | passed to the harness unchanged |
| `--hook CMD` | called as `CMD ROW PHASE [LABEL]` around each hold; failures are only noted |
| `--out DIR` | result directory, the only place the script writes (default `/tmp/board-scenarios`) |

Each row writes `OUT/ROW/result.txt` (first line `SCENARIO <name>
PASS|FAIL|BLOCKED|NOT-RUN`) and the raw harness log, plus `.trace` files next
to the logs. The script prints one `ROW name RESULT` line per row. Exit: 0 all
selected rows PASS, 1 a row FAILed, 2 usage, 3 BLOCKED or NOT-RUN with no
FAIL.

**Per-row host time.** The script records it itself: every row's
`result.txt` has `host_start=`, `host_end=` (UTC, ISO-8601) and
`host_seconds=`, and each `ROW name RESULT` line on stdout ends with the same
three fields. Take the per-row times from those; no `date -u` loop is needed,
and one run of all six rows is enough. The time is the clock of the machine
that runs `board-scenarios.sh`. If that is the board, its clock may be wrong:
note the host's own UTC time before and after the whole run as a cross-check.
See [board-scenarios-README.md](board-scenarios-README.md).

Row notes: A5 (modeset) is `BLOCKED` (exit 3) on a connector with one mode;
that is a result, with the harness's reason, not a failure. A3 runs a TERM
case and a KILL case; with KILL only the parse is checked, since what the
process had not written is lost.

### Which events a board can produce

A normal run on a board produces `hdr`, `check`/`validate`, `commit`,
`commit_ok`/`commit_err`, `latched`, `released`, `device_lost` and, with the
harness's provoked cases (`--provoke` in `drm-harness --help`; the re-runs do
not use them, see below), `latch_timeout`. **A board run cannot produce `dropped(replaced)`
or `caps_changed`:** the first needs a second submission replacing a pending
one on the same output, the second a change of the engine's capabilities
while it runs; no A1-A6 scenario does either. `dropped(device_lost)` comes
from the A4 and A6 loss cases only when a frame is pending at the loss
(`--provoke pending-loss`). `board-scenarios.sh --provoke` now accepts this
as an opt-in extra run per selected row A4 and A6, but it is off by default and
**the re-runs do not pass it**, so they do not produce these events. In
the report list those two as "not producible on a board", not as missing.

## Lessons from the 2026-12-08 post-fix runs

These are what the runs observed (observed 2026-12-08 on the RPi5 and the
farm hosts); they are not part of the scripts.

- **Waiting for the end of a run.** Do not poll with `pgrep -f
  board-scenarios.sh` over ssh: the pattern also matches the command line of
  the ssh shell that runs `pgrep`, so it never ends. Poll `run.log` for the A6
  summary line (`ROW A6 ...`) instead.
- **Stale first KVM frame / KVM lag.** The first, and sometimes the second,
  snapshot after a scene change can be stale. Observed 2026-12-08 on the
  NanoPC-T6 and RPi5 KVMs: three shots back to back, keeping the last, gave a
  current frame every time. `PICTURE_SHOTS` defaults to 3 (keep the last) in
  [picture-hook.sh](picture-hook.sh), so nothing needs setting; phases with an
  immediate picture, such as A4's `before-revoke`, also take three shots. This
  was observed only on those two KVMs; do not assume it for another one.
- **reTerminal (CM4): A5 is a second invocation.** Observed 2026-12-08: A1-A4
  and A6 run on `DSI-1` and A5 on `HDMI-A-1`, so one invocation cannot cover
  all rows. Run the main invocation with `--connector DSI-1` for the other
  rows, then a second one with `--rows A5 --connector HDMI-A-1`. The
  `--provoke` runs belong to the main invocation, because they ride on A4 and
  A6.
- **Time for pictures.** For pictures at least 20 s into a hold, run with
  `--seconds 45 --hold 45 --pause 45`: `--seconds` covers A1, A3, A4, A5 and
  A6, `--hold` A2 and `--pause` the A3 screen hold.
- **A4 pictures.** A4 calls the hook with `before-revoke`, `hold-start` and
  `hold-end`, in that order. `before-revoke` fires when the harness prints its
  `before_revoke` record: both planes are on screen. When `--hook` is set,
  `board-scenarios.sh` passes `--pre-revoke-ms $A4_PRE_REVOKE_MS` (default
  3000) to A4, and the harness keeps both planes on screen for that long
  before the revoke. The hook must take the picture at once, with no 20 s
  delay (a delay lands after the revoke); it then falls inside the hold and
  can get a camera-check verdict. Raise `A4_PRE_REVOKE_MS` when the KVM is
  slow to return a fresh frame (for example `A4_PRE_REVOKE_MS=8000`). The hold
  adds trace events (the frames committed during it) and that much wall time
  to the A4 row. 3000 ms is a chosen default, not a measured requirement: no
  run has measured the shortest hold that a given KVM needs. A picture 20 s
  into the pre-revoke hold needs `A4_PRE_REVOKE_MS` of about 25000 or more.
  `hold-start` fires after the revoke and shows the screen the revoke left,
  normally the console, not the planes. That is not a scenario failure; say so
  in the report. See [board-scenarios-README.md](board-scenarios-README.md).
- **JPEG verdicts.** Without Pillow, `camera-check.py` judges 8-bit PNG,
  binary PPM and baseline JPEG (through `jpeg_decode.py`), so a baseline JPEG
  KVM frame gets a real verdict. A progressive, arithmetic, CMYK or 12-bit
  JPEG, or any other format, stops with an error (exit 2): convert it to PNG
  or use a host with Pillow. Record a verdict that could not be produced as
  "not measured", never as pass or fail. The pure-Python decoder can be slow on
  a full-resolution frame
  ([camera-check-README.md](camera-check-README.md)).
- **Marker-file picture hook.** When the hook cannot reach the KVM from the
  board, use `board-scenarios.sh --hook "sh scripts/board-hook-marker.sh"`
  with `HWL_MARKER_FILE` set on the board: it appends one line per hook call.
  On the host, [kvm-marker-watch.sh](kvm-marker-watch.sh) polls that file
  (`HWL_BOARD_CAT`), waits `HWL_MARKER_DELAY` (default 20 s), takes two shots
  and keeps the second. Clear the marker file and start the watcher before
  the board run: the watcher skips marker lines already in the file when it
  starts. Set `HWL_MARKER_ALL=1` only for a watcher started late (after the
  run began), so it handles every line. The A6 hold-end picture is off by
  default; set `HWL_MARKER_A6_END_SHOT=1` to get it. Its delay is also applied to `before-revoke`, so
  the A4 before-revoke shot is taken after the `A4_PRE_REVOKE_MS` hold unless
  that variable is raised above `HWL_MARKER_DELAY` (3000 ms is a chosen
  default, not measured); and it takes no camera-check step. See
  [board-hook-marker-README.md](board-hook-marker-README.md).

## 6. Pictures from the KVM

Two pictures at least 20 s into each hold, judged by
[camera-check.py](camera-check.py) with an EXPECT JSON for the row. The
pictures are taken from the host, through the KVM of the lease, never from
the board.

1. EXPECT JSON, one file per row named `ROW.json` in a directory
   (`PICTURE_EXPECT_DIR`):
   - [twoplane-expect.py](twoplane-expect.py) where it applies: it reads a
     twoplane run's `EXPECT` lines and writes `DIR/expect-<phase>.json`
     (`--out DIR`, `--phase NAME`, `--panel full`).
   - [scenario-expect.py](scenario-expect.py) for the rest:
     `scenario-expect.py --scenario NAME [--step S] [--phase before|after]
     [--width W --height H] [--panel full]`; `--list` shows the scenarios.
     A5 uses `--scenario modeset --modeset-compare changed|drawing`:
     `changed` compares against the picture before the switch, `drawing`
     expects the two-planes colours, for a sink that scales both modes to the
     full screen so that the pictures look alike. Row A5 is wired:
     run `board-scenarios.sh --modeset-compare drawing --hook
     picture-hook.sh`; the script passes the value to the hook as
     `PICTURE_MODESET_COMPARE` (A5 only), and the hook runs
     `scenario-expect.py --scenario modeset --modeset-compare drawing --panel
     full` itself, writing `PICTURE_DIR/A5-hold-start-N.expect.json` (picture
     size is `scenario-expect.py`'s default 1920x1080). Without the option the
     hook uses `A5.json` from `PICTURE_EXPECT_DIR`. **`changed` does not work
     with the hook:** it needs a picture from before the switch and the hook
     takes one per hold, so the picture is logged as `error (camera-check
     status N)`; use `drawing` with the hook, and judge `changed` by hand with
     `--compare`.
     A6 has two pictures: `--scenario recovery --phase before` and `--phase
     after`.
   - KVM pictures are the whole screen: use `--panel full`
     ([camera-check-README.md](camera-check-README.md)).
2. [picture-hook.sh](picture-hook.sh) is the hook for `board-scenarios.sh
   --hook`. It needs `PICTURE_CAPTURE` (a command called as `$PICTURE_CAPTURE
   OUTFILE`; the lease supplies it), `PICTURE_DIR`, and optionally
   `PICTURE_EXPECT_DIR`; `PICTURE_DELAY` defaults to 20 s, so run with
   `--seconds 25` or more. Each picture takes `PICTURE_SHOTS` (default 3;
   see the lessons above) captures back to back and keeps and judges
   the last, because a KVM can
   return a stale first frame. `hold-end` logs `picture missed` if the hold
   was shorter than the delay. Results go to `PICTURE_DIR/pictures.log`
   (`ROW PHASE UTC-TIME FILE VERDICT`) with a `*.check.txt` per picture. A
   second, separately judged picture 20 s into the hold can be had with a
   second hook phase in `PICTURE_ON_PHASES` or by hand; name it in the report.
   See [picture-hook-README.md](picture-hook-README.md).
3. **KVM MCP tool fallback.** If the KVM MCP tool writes its file outside
   `$TMPDIR`, where the agent cannot move it, do not use the tool: use
   [kvm-snapshot.sh](kvm-snapshot.sh) (see
   [kvm-snapshot-README.md](kvm-snapshot-README.md)). It
   saves one NanoKVM frame to a path you choose, with the address
   and credentials taken from the environment, never from arguments or
   files. Use it as `PICTURE_CAPTURE`. If it
   cannot be used either, report the pictures as not taken, with the reason;
   do not invent a verdict.
4. Judge by hand if needed: `python3 -I camera-check.py PICTURE EXPECT.json
   --panel full [--compare PICTURE2]`.

The reTerminal takes no pictures: skip this step there and say so.

## 7. Confirm the event types in the board log

On the board (or on the host, with the aarch64 binary's host-built twin):

```sh
drm-harness trace-check /tmp/rerun/A1/<run>.trace
drm-harness trace-check /tmp/rerun/run.log      # a log holding trace lines
```

`trace-check FILE` parses strictly and prints `TRACE <type> <count>` for
`lines hdr check validate commit commit_ok commit_err latched released
dropped dropped_replaced dropped_device_lost latch_timeout device_lost
caps_changed`. Exit 1 on a malformed line or no trace line, 2 if the file is
unreadable. Serial-console logs may have CRLF line ends; the parser accepts
them. Report, per row, the counts of `commit`, `latched`, `released`,
`dropped`, and say which of the event types above occurred at least once
across the run. Other consumers, if wanted:
[check-trace-log.sh](check-trace-log.sh) and
[trace-events.sh](trace-events.sh).

## 8. Redact the log

Before a log leaves the host session or goes into a report:

```sh
sh scripts/redact-board-log.sh run.log > run.redacted.log
```

[redact-board-log.sh](redact-board-log.sh) replaces IPv4/IPv6 and MAC
addresses, serial-console device paths, serial-number values and
host names, and passes `CETRACE` and `VERDICT` lines unchanged. It does not
catch bare host names in free text: read the log yourself before using it.
[check-no-board-secrets.sh](check-no-board-secrets.sh) takes no file
arguments: it scans the added lines and commit messages of a branch against a
base ref (see [check-no-board-secrets-README.md](check-no-board-secrets-README.md)),
so it applies when the redacted log or the report is committed, not to a loose
file. Never paste an unredacted log into a report, commit or doc.

## 9. Clean up

Restore the display (step 4) and show it active. Remove the files you copied
to `/tmp` on the board (only those; the board is otherwise unchanged).

## Per-board notes

- **NanoPC-T6**: HDMI sink; the KVM sees it, so take pictures. Pick the
  connector and card from the preflight (the display unit and card number
  differ per image). Check the connector offers more than one mode for A5.
- **RPi5**: HDMI sink with the KVM; pictures as for the T6. The VC4 card and
  the first card number can differ; select the card with `--device` rather
  than relying on the default `card0`. Check the modes of the HDMI connector
  for A5.
- **reTerminal (CM4)**: A1-A4 and A6 use the DSI panel, connector `DSI-1`
  (`--connector DSI-1`). A5 needs `HDMI-A-1` with more than one mode, so run
  A5 with `--connector HDMI-A-1` only if the preflight shows more than one
  mode there; otherwise A5 is `BLOCKED` and that is the result. No pictures
  are taken. The CM4 has no camera or KVM in the lease: its evidence is the
  `VERDICT` lines, host times and traces.

## What the report contains

- The board, the date, and the commit of the checkout built.
- Every `VERDICT` line and every `SCENARIO`/`ROW` result line, with exit
  codes; BLOCKED rows with the harness's reason.
- The host time (UTC) at the start and end of every row, from the
  `host_start=`/`host_end=` fields.
- Trace counts per row from `trace-check`: commit, latched, released,
  dropped, plus which event types occurred, and that `dropped(replaced)` and
  `caps_changed` cannot be produced by a board run.
- The picture verdict of each picture (`pictures.log` lines), or why none
  was taken; for the reTerminal, that none is taken.
- The display state before and after: the units `display-guard.sh detect`
  printed at the start, the `stop` and `restore` lines, and the final
  `detect`.
- What was observed, what was read from source, what was inferred, each
  tagged as such (see [check-doc-tags.sh](check-doc-tags.sh) for the doc
  tags).
- The redacted log only. No board address, host name, IP, serial, UART path
  or credential.
- The sentence: these runs are portability evidence and never count toward
  M1, M2 or M3.
