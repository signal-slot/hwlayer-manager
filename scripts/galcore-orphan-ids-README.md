# galcore-orphan-ids.sh

Orphan recovery helper for the galcore fence source
(`docs/fences/vendor-gpu-fence-sources-design.md` §4.6, §8 step 5).

`drm-harness --fence-source galcore` prints one line per created fence:

    galcore_fence point=<p> signal_id=<id>

If the harness dies (for example `kill -9`) before it signals them, those user
signals stay unsignalled. This script pulls the ids out of the harness's own
log so they can be released.

    sh scripts/galcore-orphan-ids.sh LOG...              # ids, one per line
    sh scripts/galcore-orphan-ids.sh --command LOG...    # one release command
    sh scripts/galcore-orphan-ids.sh --command --device /dev/galcore LOG...

The output of `--command` is a line of the form
`drm-harness galcore-release [--device DEV] --signal-id <a> --signal-id <b> ...`,
to be run on the board.

- Ids are deduplicated, in order of first appearance, across all logs.
- Lines starting with `galcore_fence` that lack a decimal `signal_id=` or a
  `point=` are ignored with a warning on stderr.
- Exit 0: ids found. 1: none. 2: usage error or unreadable file.

## Warnings

- Pass only ids from **this harness's own log**. Never release an id that
  belongs to another client (for example weston on the STM32): that would
  signal a fence someone else is waiting on.
- If the release fails, the runbook is: **reboot** the board.

The script only reads logs and prints text; it touches no device.
