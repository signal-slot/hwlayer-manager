# precompose-bench-board-run.sh

Runs one set of repeated `drm-harness precompose-bench` runs on a board and
records the CPU conditions around it. POSIX sh; runs under dash and busybox ash.
It uses `precompose-board-conditions.sh`
([README](precompose-board-conditions-README.md)) for the snapshots, the sampler
and the governor, so copy both scripts and the binary to the board.

    precompose-bench-board-run.sh --harness <drm-harness> --out <dir> --label <name>
        [--conditions <script>] [--runs <N>] [--cpu <N>] [--pin-governor]
        [--interval <seconds>] [-- <precompose-bench arguments>]

| option | meaning | default |
|---|---|---|
| `--harness` | the `drm-harness` binary | required |
| `--out` | output directory, created if missing | required |
| `--label` | set label (`[A-Za-z0-9_.-]`), for example `a53` | required |
| `--conditions` | the conditions script | beside the runner |
| `--runs` | number of runs | 5 |
| `--cpu` | run on this CPU with `taskset`, and sample its clock | not pinned, clock of CPU 0 |
| `--pin-governor` | pin the `performance` governor of `--cpu` (needs `--cpu`) | off |
| `--interval` | sampling interval in seconds | 1 |

Everything after `--` is passed to `drm-harness precompose-bench`.

## A set

Snapshot, pin (only with `--pin-governor`; `PIN skipped <reason>` is accepted),
start the sampler, run N times, stop the sampler, restore, snapshot. The set
stops at the first run that exits non-zero; earlier logs stay.

Files in `--out`:

| file | content |
|---|---|
| `<label>-runN.log` | standard output of run N |
| `<label>-runN.err` | standard error of run N |
| `<label>-meta.txt` | runner PID, affinity, pin result, arguments, start, end and exit status of each run |
| `<label>-snap-before.txt`, `<label>-snap-after.txt` | the two snapshots |
| `<label>-sample.txt` | the sampler's lines |
| `<label>-pin.txt`, `<label>-state.txt`, `<label>-restore.txt` | with `--pin-governor` only |
| `<label>.DONE` | written last: `status`, `runs_ok`, `runs`, `restore`, `exit` |

`affinity` is `taskset -c N`, `unpinned (no taskset)` or `unpinned (no --cpu)`.

A label that already has files in `--out` is refused. Several labels (one per
core type, say) can share a directory. The runner records no host name, address
or serial. The arguments after `--` are copied into the meta file, so give none
that must not be committed. It signals only the bench and the sampler that it
started itself. It does not look at display clients: record those separately.

## Exit status

| exit | `status=` | meaning |
|---|---|---|
| 0 | `ok` | all runs passed |
| 1 | `run-failed` or `error` | a run failed, or a snapshot or pin step did |
| 2 | (no `.DONE`) | usage error or refusal |
| 3 | `restore-failed` | the governor was not restored |
| 129, 130, 143 | `signal-HUP`, `-INT`, `-TERM` | stopped by that signal |

The governor is restored and the sampler stopped on every exit, including INT,
TERM and HUP. Nothing can do that after `kill -9` or a power cut. If there is no
`.DONE` and no runner, restore by hand and check the output:

    sh precompose-board-conditions.sh restore <dir>/<label>-state.txt

## Start it detached

Start it so that it survives the ssh session:

    nohup setsid sh ./precompose-bench-board-run.sh --harness ./drm-harness \
        --out out --label a53 --cpu 0 --pin-governor -- \
        --device /dev/dri/card0 \
        --paths shadow,shadow-heapsrc,shadow-refresh,shadow-frame,shadow-frame-heapsrc \
        >a53.out 2>&1 </dev/null &

`shadow-frame` and `shadow-frame-heapsrc` are the opt-in one-frame paths, so the
binary has to be new enough to know them.

busybox has `nohup` and `setsid` applets where they are configured in. Without
`setsid`, `nohup` alone is enough to ignore the hangup. Check with
`command -v nohup setsid`.

Then, from a later session, wait for the `.DONE` file:

    while [ ! -f out/a53.DONE ]; do sleep 5; done; cat out/a53.DONE

The wait never ends if the runner was killed with `kill -9` or the board
rebooted; the `pid=` line of the meta file tells whether it is still there. To
stop a detached set, send TERM to that PID (a background job ignores INT).

## Test

    sh scripts/precompose-bench-board-run.test.sh

Fake sysfs tree and stub harness under `${TMPDIR}`; runs the runner under `sh`,
and under dash and busybox ash where installed. Needs `python3`.
