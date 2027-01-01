# presented-modes-board-run.sh

Runs one session of presented composed frames in the five blender modes on a board: interleaved runs, optional
uncomposed controls, CPU conditions around every run. POSIX sh; runs under dash and busybox ash with coreutils or
busybox tools. It uses `precompose-board-conditions.sh` ([README](precompose-board-conditions-README.md)) for the
snapshots and the governor, so copy both scripts and the binary to the board. This file is also the runbook of the
`presented-modes-<board>` sessions: [Session](#session) and [Page](#page).

**A CPU blend is not hardware composition.** Nothing measured with it counts toward M1, M2 or M3.

The harness has to know `--blend-mode in-place|direct|shadow-s1|shadow-s3` and `--overlay opaque|premultiplied`.

    presented-modes-board-run.sh --harness <drm-harness> --out <dir> --device <node>
        [--connector <name>] [--cpu <N>] [--tag <name>] [--pin-governor]
        [--rounds <N>] [--frames <N>] [--controls <N>] [--delay <seconds>]
        [--conditions <script>] [--memdir <dir>] [--dry-run]

| option | meaning | default |
|---|---|---|
| `--harness` | the `drm-harness` binary | required |
| `--out` | output directory on the board's disk, created if missing | required |
| `--device` | DRM device node | required |
| `--connector` | connector name | the harness's choice |
| `--cpu` | run the harness on this CPU with `taskset`; without `taskset` recorded as unpinned | not pinned |
| `--tag` | `[a-z0-9]*`, core name added to every set name, for example `a76` | empty |
| `--pin-governor` | pin the `performance` governor of `--cpu`'s policy (needs `--cpu`) | off |
| `--rounds` | runs of each set | 5 |
| `--frames` | frames per run | 300 |
| `--controls` | uncomposed control runs | 0 |
| `--delay` | seconds to wait before the first run, to let the starting ssh session close | 0 |
| `--conditions` | the conditions script | beside the driver |
| `--memdir` | directory on a memory filesystem for a run's output | first writable tmpfs or ramfs of `/dev/shm`, `/run`, `/tmp` |
| `--dry-run` | print the commands in order; runs and creates nothing | off |

## Runs

| set | `--blend-mode` | `--overlay` |
|---|---|---|
| `opinplace` | `in-place` | `opaque` |
| `opdirect` | `direct` | `opaque` |
| `pminplace` | `in-place` | `premultiplied` |
| `pmshadows1` | `shadow-s1` | `premultiplied` |
| `pmshadows3` | `shadow-s3` | `premultiplied` |

Each composed run is

    <harness> --device D [--connector C] --source kernel-lease --planes= --precompose --blend-mode M --overlay O --frame-records --frames N rotate

and each control is the opaque scene without composition:

    <harness> --device D [--connector C] --source master --frame-records --frames N rotate

Every round runs each set once; round 2 starts with `opdirect`, round 3 with `pminplace`, and so on. Control `k` of `C`
runs before round `(k-1)*rounds/C+1` (integer division), so `--controls 2` with 5 rounds puts them before rounds 1 and 3.

## Files in `--out`

`<stem>` is `<set><tag>-run<N>`, or `control<tag>-run<N>`.

| file | content |
|---|---|
| `<stem>.log`, `<stem>.err` | standard output and error of the run |
| `<stem>.before.txt`, `<stem>.after.txt` | governor, clock and temperature just before and just after the run |
| `meta<tag>.txt` | options, affinity, pin result, and `run=<stem> exit=<status> start=… end=…` per run, in the order run |
| `pin<tag>.txt`, `state<tag>.txt`, `restore<tag>.txt` | with `--pin-governor` only |
| `DONE<tag>` | written last: `status`, `runs_ok`, `runs_failed`, `runs`, `restore`, `exit` |

A run's output is held on the memory filesystem and copied to `--out` after the run, followed by `sync`. Nothing is
written to `--out` while a run is going, and no sampler runs. A harness that fails is recorded and the next run starts.

| exit | `status` | meaning |
|---|---|---|
| 0 | `ok` | every run exited 0 |
| 1 | `run-failed` | at least one run did not; the others ran |
| 1 | `store-failed`, `error` | the output could not be stored, or a step failed |
| 2 | none | usage, missing file, or `--out` already holds this tag's files |
| 3 | `restore-failed` | the governor could not be restored |
| 129, 130, 143 | `signal-HUP`, `-INT`, `-TERM` | stopped by that signal |

The governor is restored on every exit, including INT, TERM and HUP. Nothing can do that after `kill -9` or a power
cut: with no `DONE<tag>` and no driver process, run `sh precompose-board-conditions.sh restore <out>/state<tag>.txt`.

## Session

One board, one session, these steps in this order. `D` is the DRM node, `W` the work directory. No address, host name,
serial number or credential goes into a file of the repository; they come from the lease.

1. **Lease.** Check that the lease names this board and that nobody else is using it. Take the KVM from the same lease.
2. **Preflight.** Copy `linux-board-preflight.sh` and `display-guard.sh` and run the preflight
   ([README](linux-board-preflight-README.md)). Record the output connector, mode and `refresh_mhz`, the CPUs, the
   governor found, temperature, whether `taskset` and `setsid` exist, and the display units. Pick the core of the
   board's 2026-12-31 page.
3. **Work directory.** `W=$(mktemp -d "$HOME/presented-modes.XXXXXX")`. It must be on the board's disk, not a tmpfs
   (`df "$W"`).
4. **Copy** into `$W`: `drm-harness`, `presented-modes-board-run.sh`, `precompose-board-conditions.sh`,
   `precompose-bench-board-run.sh`, `display-guard.sh`. Compare `sha256sum` on host and board and keep both lists.
5. **Stop the display clients**, and plan the restore before going on:
   `sh display-guard.sh stop /tmp/presented-modes-display.state` (the guard accepts only a state file under `/tmp`).
   From here on, every way out of the session runs step 10.
6. **Smoke run**, 30 frames per mode, with the options of the timed run:

        sh presented-modes-board-run.sh --harness ./drm-harness --out smoke --device D \
            --cpu N --pin-governor --rounds 1 --frames 30

   All five runs must exit 0, each `VERDICT` line must say PASS and name its mode, and `.err` files are read. Do not go
   on with a mode that fails; record it. Smoke figures go into no table.
7. **Timed runs**, started detached. Print them first with `--dry-run`.

        setsid sh ./presented-modes-board-run.sh --harness ./drm-harness --out timed --device D \
            --cpu N --pin-governor --controls 2 --delay 10 >driver.out 2>&1 </dev/null &

   Close the ssh session. **Do not log in, and take no KVM picture, until the runs are over**: wait on the host for the
   expected time, then log in once and read `timed/DONE`. Without `setsid`, use `nohup sh …`. A detached background job
   ignores INT; stop it with TERM to the `pid=` of the meta file. Use `--controls 0` where the planes allow no control.
   A board with two core types is run once per type with `--cpu` and `--tag` (`a76`, `a55`), one after the other. A
   board without `taskset` still takes `--cpu` for the governor and is recorded as unpinned.
8. **Bench reference**, after the timed runs, same core, one per core type:

        sh precompose-bench-board-run.sh --harness ./drm-harness --out bench --label bench --runs 3 \
            --cpu N --pin-governor -- --device D --sizes 960x540 \
            --paths blend,map,direct,shadow-frame,shadow-frame-copysrc --iterations 50

   Use `--label bench-<tag>` with a tag. The logs are then `bench-run<N>.log` or `bench-<tag>-run<N>.log`.
9. **Stills**, in separate runs that are in no timing figure, one per mode and only with a KVM: start the composed
   command of the [mode](#runs) with `--frames 600`, take one frame with `kvm-snapshot.sh`
   ([README](kvm-snapshot-README.md)), look at it, and run `strip-photo-meta.py` on it. Without a KVM the page says the
   picture is not measured.
10. **End state.** `sh display-guard.sh restore /tmp/presented-modes-display.state` and read its verdict lines; read
    the governor back and compare it with the one found; copy the results to the host and check them; remove `$W` and
    the state file; check that no harness, driver or bench process is left. Nothing is installed, no module loaded, no
    reboot, no boot, udev or seat setting changed.

## Page

`docs/observed/presented-modes-<board>-<run date>.md`, with its raw files in the directory of the same name without
`.md`. Follow [presented-compose-rpi5-2026-12-31.md](../docs/observed/presented-compose-rpi5-2026-12-31.md). Start with
"A CPU blend is not hardware composition" and the non-milestone sentence, then the tags used. Tag every figure
**observed** with its date, **inferred**, **read from source** or **not measured**.

Raw directory: `<set><tag>-run<N>.log`, each with `<set><tag>-run<N>-metrics.txt`, the unchanged output of
`python3 -I scripts/compose-latch-metrics.py --refresh-us R <log>`; `control<tag>-run<N>.log`; the bench logs;
`conditions.txt`, holding the meta, `DONE`, pin and restore files, every `before` and `after` snapshot under its file
name, the sha256 lists and the preflight output; the stills. Keep `.err` files that are not empty. Check everything
with `sh scripts/check-no-board-secrets.sh` before committing.

Sections, in this order:

1. **Result in short**: for each mode, refresh periods per frame and blend time; whether any mode reaches one period.
2. **Set-up** table: source commit, harness build and sha256, board, kernel, device and output, refresh period, lease and
   control planes, scene, core, display clients, the commands and their order.
3. **Conditions**: governor, clock and temperature before and after; throttling flags where the board has them.
4. The tables of `scripts/presented-modes-table.py` (see its README): blend time, commit without the blend, commit to
   flip, `flip_seq_diff`.
5. **First frame (modeset)**, apart from the steady frames.
6. **Late and dropped frames**, with `missed_vblanks` and `latch_timeouts`.
7. **By how much a mode misses one period**, in milliseconds, for every mode that does. A miss is a valid result. Say
   that the harness redraws the whole base before each commit, so more than one period does not by itself blame the
   blend.
8. **Comparison with the bench**: same pixels, same core; the bench commits nothing.
9. **Picture**: one still per mode and whether they show the same picture as their in-place counterpart, or not measured.
10. **Verdict lines** of all runs, failed runs included.
11. **End state**.
12. **Raw files**.
13. **Not measured**.

`sh scripts/check-presented-compose-page.sh docs/observed/presented-modes-<board>-<run date>.md` must print `ok`.

## Test

    sh scripts/presented-modes-board-run.test.sh

Fake harness and fake sysfs tree under `${TMPDIR}`; runs the driver under `sh`, and under dash and busybox ash where
installed.
