# imx95-session.sh

Host-side helper for short sessions on the Verdin iMX95 board (Toradex
Reference Multimedia Image, Weston owns the display). It deploys the probe
and `drm-harness` to `/tmp` on the board, takes the display from Weston and
gives it back, runs commands and saves their output, and removes what it
copied.

The ssh destination comes only from the environment, taken from the farm
lease. It is never written to a file by the script, and the script holds no
address, host name or user:

```sh
export IMX95_SSH='<destination from the lease>'     # required (not for --dry-run); --ssh DEST sets it too
export IMX95_SSH_OPTS='-i <key> ...'                # optional extra ssh/scp options
export IMX95_DISPLAY_UNIT=weston.service            # optional; default: autodetect
```

```
bash scripts/imx95-session.sh [--dry-run] [--ssh DEST] [--out DIR] <subcommand>
bash scripts/imx95-session.sh -h | --help
```

The script has a `bash` shebang but is not executable in git yet, so it is
started with `bash`. `-h`/`--help` prints the usage and exits 0.

| Option | Meaning |
|---|---|
| `--dry-run` | Prints the planned commands (`DRY ...`, the remote script is shown quoted) and runs nothing, builds nothing, needs no `IMX95_SSH`. No board state is recorded. |
| `--ssh DEST` | ssh destination, instead of `IMX95_SSH`. Never printed: it is replaced by `<board>` in all output. |
| `--out DIR` | Where `run` saves its files (default `./board-logs`). |
| `-h`, `--help` | Usage, exit 0. |

Options go before the subcommand.

| Environment variable | Meaning |
|---|---|
| `IMX95_SSH` | ssh destination (required unless `--dry-run`; `--ssh` overrides it). |
| `IMX95_SSH_OPTS` | Extra ssh/scp options, split on whitespace. The script always adds `-o BatchMode=yes -o ConnectTimeout=10`. |
| `IMX95_DISPLAY_UNIT` | Display unit to stop and start; default: `weston.service`, else the first `weston*.service` systemd knows. |

## Exit codes

| Code | When |
|---|---|
| 0 | Success (`-h`/`--help` too). |
| 1 | Error: `IMX95_SSH` not set, board state cannot be recorded (nothing was changed), bad run name, refused command, missing build output, `--then` without a command, `display-owner start` found the unit not active after 30 s; or a post-run check failed (see below). |
| 2 | Usage error: unknown option or subcommand, missing option value, extra arguments, `run` without `-- <cmd>`. |
| 3 | `display-owner stop` or `status`: no weston systemd unit found on the board. |
| 130 | Interrupted (HUP, INT or TERM); the post-run check still runs. |
| other | `run` returns the board command's exit status. `display-owner stop --then CMD` returns the status of `CMD`, unless a post-run check raises it to 1. |

## Post-run checks

Every subcommand except under `--dry-run` first records the board state
(Weston unit and `systemctl is-active`, `/sys/class/remoteproc/*/state`, a
checksum of `fw_printenv` if readable) and checks it again on every exit
path, printing `post-run check:` lines:

- `systemctl is-active weston: <now> (before: <then>)`. If Weston was active
  before and is not now, the script starts it again (up to 30 s) and reports
  `weston restored` or `ERROR: weston NOT restored` (exit 1). Plain
  `display-owner stop` keeps Weston stopped on request and is not restored.
- `remoteproc state: <now> (before: <then>)`; a difference prints
  `remoteproc state CHANGED` and sets exit 1.
- `uboot env: unchanged`, `CHANGED` (exit 1), or `not readable` (no `fw_printenv`
  or it failed; not an error).
- If the board cannot be reached afterwards: `board not reachable, state NOT
  verified`, and exit 1 if the exit status was 0.

If the state cannot be recorded first, the script stops with exit 1 before
changing anything.

## Subcommands

| Subcommand | What it does |
|---|---|
| `deploy` | `scripts/cross-aarch64.sh -p composition-drm --example probe` and `-p composition-drm-harness --bin drm-harness`, then `scp` to `/tmp/probe` and `/tmp/drm-harness`, `chmod 755`. Each path is recorded in `/tmp/imx95-session.files` on the board before it is copied, so a copy that fails half way is still removed by `cleanup`. Both builds run first; a build failure touches nothing on the board. |
| `display-owner status` | Prints the Weston unit, whether it is active, and whether a stop of this script is pending. |
| `display-owner stop [--then CMD...]` | Finds the unit (`IMX95_DISPLAY_UNIT`, else `weston.service`, else the first `weston*.service` systemd knows). Records `unit=` and `was=<is-active output>` in `/tmp/imx95-session.display`, then stops it. If that record already exists (an earlier stop was never undone) it is kept, so "was active" is not overwritten by the now-inactive state. Lists holders of `/dev/dri/card*` if `fuser` exists. |
| `display-owner start` | Reads the record. Starts the unit **only if it was active** before the stop, waits up to 30 s until `systemctl is-active` says active, prints the result, removes the record. Exits 1 if the unit did not come back. Without a record it does nothing. |
| `run <name> -- <cmd...>` | Runs the command on the board (words are single-quoted, so spaces and quotes survive). Saves `<out>/<name>.header` (UTC date, `uname -r`, `ID`, `VERSION_ID`, `PRETTY_NAME`, `BUILD_ID` from `/etc/os-release`, the command, then exit status and end time), `<name>.stdout`, `<name>.stderr`. Returns the command's exit status. `<name>` is `[A-Za-z0-9._-]+`. |
| `cleanup` | Removes only the files listed in `/tmp/imx95-session.files` (directly under `/tmp`), then the list. If a display stop is still pending it says so and leaves the record. Output files you made yourself on the board are not removed. |

## Using it across invocations

A session is normally several commands, so `display-owner stop` leaves Weston
stopped when it exits, and the state lives on the board, not in the shell:

```sh
export IMX95_SSH=...                       # from the lease
S='bash scripts/imx95-session.sh'
$S deploy
$S display-owner stop
$S --out m1/2026-11-28-a run two-planes -- /tmp/drm-harness --connector LVDS --profile imx95 two-planes
$S --out m1/2026-11-28-a run combos     -- /tmp/drm-harness --connector LVDS --profile imx95 combos
$S display-owner start                     # always, even after a failure
$S cleanup
```

Always finish with `display-owner start`; check that it printed
`... is active again` (the test plan requires Weston running at the end of a
session). If the shell or the ssh link dies in between, the record on the
board survives: just run `display-owner start` again.

### Restore on exit

For a single invocation that must not leave the display stopped, use `--then`:

```sh
$S display-owner stop --then ./my-session-script.sh
```

It stops Weston, runs the local command, and an `EXIT` trap runs
`display-owner start` on any exit of the script (command failure, Ctrl-C,
`set -e`), whatever the command returned. A failed restore is reported as a
warning; the board's record stays, so a later `display-owner start` retries.
Plain `display-owner stop` (no `--then`) arms no trap, since that would undo
the stop immediately.

## Safety

- Writes only under `/tmp` on the board: `probe`, `drm-harness`,
  `imx95-session.files`, `imx95-session.display`.
- Installs nothing, never touches the U-Boot environment, never touches
  `mmcblk0boot*`. `run` additionally refuses a command line that mentions
  `fw_setenv`, `saveenv`, `mmcblk0boot`, `update_uboot`, `dpkg`, `rpm`, `opkg`,
  `dnf`, `apt`/`apt-get`, `pip install` or `pip3 install`. This is a coarse guard, not a sandbox; the rules in
  `docs/imx95-board.md` still apply to what you type.
- `/tmp` on the board is memory; run `cleanup` at the end.

## Verification state

Host test with a fake ssh: `bash scripts/imx95-session.test.sh`. Other host
checks: `bash -n scripts/imx95-session.sh`, `shellcheck` if installed, and
`--dry-run` of each subcommand. The remote scripts have not been run on a
board by this README's author.
