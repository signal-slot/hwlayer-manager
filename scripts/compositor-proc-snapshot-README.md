# compositor-proc-snapshot

Read-only before/after snapshot of the compositor state for boards **without
systemd** (e.g. the OK3572-C image), for the restore check of the WP5
compositor trial. Counterpart of `weston-units-snapshot.sh`, which needs
`systemctl`. Runs ON the board; POSIX sh. It starts and stops nothing.

    sh compositor-proc-snapshot.sh [--name NAME]... > FILE
    sh compositor-proc-snapshot.sh --compare BEFORE AFTER

`--compare` prints `SAME` and exits 0, or prints a unified diff and exits 1
(usage error: 2), like `weston-units-snapshot.sh compare`.
`COMPOSITOR_SNAPSHOT_ROOT=DIR` prefixes `/proc` and `/etc` (default: real `/`);
the test uses it with fixture trees.

## Snapshot lines (sorted with `LC_ALL=C`, one fact per line)

| line | source |
|---|---|
| `process <comm>` | `/proc/*/comm` matching `weston*`, `sway*`, `Xorg`, `matchbox*` or a `--name` (exact, or the 15-character truncation); one line per process, no PID or start time; `process none` if there is none |
| `initd <name> absent` / `executable\|not-executable start-link\|no-start-link` | `/etc/init.d/<name>` for weston, sway, Xorg, matchbox and each `--name`; `start-link` = an `/etc/rc*.d/S<nn><name>` entry exists. The script is never run |
| `dri-holder card\|render <comm>` | `/proc/*/fd` links to `/dev/dri/card*` / `renderD*`; names only, one line per open fd; `dri-holder none` if no holder |

No host names, addresses, user names, PIDs or paths are written. If `/proc`
is missing the lines are `proc unavailable` / `dri-holder unavailable`.
Note: `--name` must be given identically for both snapshots, since it changes
the `initd` lines too.

## Use

Take a snapshot before the trial starts a compositor and another after it is
stopped, then `--compare`. Any diff is a restore failure; a snapshot taken
while the compositor runs differs by design.

## Test

`sh scripts/run-script-tests.sh compositor-proc-snapshot` runs against the
fake trees in `compositor-proc-snapshot-fixtures/`: equal pair, differing pair
(compositor gone, other process, init-script link), `--name`, new DRM holder,
no holder, missing `/proc`, usage errors.
