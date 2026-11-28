# linux-board-preflight.sh

A read-only check of a Linux DRM board before a `board-scenarios.sh` run
(rows A1-A6). It is a POSIX sh script meant to run on the board, copied under
`/tmp` together with `display-guard.sh` and the `drm-harness` binary.

    sh /tmp/linux-board-preflight.sh --harness /tmp/drm-harness

Options: `--harness PATH` (start it with `--help` and check the scenario
names, including `modeset` and `recovery`), `--guard PATH` (default:
`display-guard.sh` next to the script).

## Output

One `preflight: KEY=VALUE` line each for:

- `cards=` the `/dev/dri/card*` nodes, or `none`
- `connector.<sysfs name>=<status> modes=<N>` per `card*-*` connector (the
  name sysfs uses, such as `card0-HDMI-A-1`, not the harness's)
- `a5_second_mode.<name>=no` for a connected connector with fewer than two
  modes: reported, not blocking (A5 needs a second mode)
- `connected_connectors=`
- `display_unit=` the active units, from `display-guard.sh detect`, so the
  unit list is that script's and is not copied here
- `harness=ok|start-failed|not-given`, or `missing_scenarios=` if a scenario
  name is absent from `--help`
- `tmp_free_kb=` free space in `/tmp`

The last line is `preflight: VERDICT=ok` or
`preflight: VERDICT=blocked reason=...`. Blocking reasons: `no-card`,
`no-connected-connector`, `harness-start-failed`,
`harness-missing-scenarios-...`, `tmp-space-low` (under 10 MiB).

Exit: 0 ok, 1 blocked, 2 usage error.

## Read-only

It runs `systemctl is-active` (through `display-guard.sh detect`), the
harness's `--help`, `df`, and reads sysfs. It never stops or starts a unit,
never opens a DRM node (so never takes DRM master), and writes only one
scratch file under `/tmp`, removed at once. It does not change DRM, udev or
seat configuration.

## Test

`sh scripts/linux-board-preflight.test.sh` builds a mocked board tree under
`$TMPDIR` (environment `PREFLIGHT_SYSFS`, `PREFLIGHT_DEV`, `PREFLIGHT_TMP`), a
stub `systemctl` and stub harnesses. It covers ok, no card, a single-mode
connector, and a harness that fails to start.
