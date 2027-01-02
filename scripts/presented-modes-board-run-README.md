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

   **Check that the pin took effect.** Read `pin=` in `smoke/meta.txt` (`smoke/meta<tag>.txt` with `--tag`). It must
   read `pin=PIN performance`. A skipped pin does not fail the session: when the ssh user cannot write
   `scaling_governor` it reads `pin=PIN skipped scaling_governor not writable` and the run still ends `status=ok`. Do
   not start the timed runs, or the warm-up, on a `pin=PIN skipped` line: they would be timed unpinned. For
   `scaling_governor not writable`, pin once as root before the driver, into the
   [warm-up](#warm-up-and-level-check)'s state file (`warmup-state-<tag>.txt` with a tag):

        sudo sh precompose-board-conditions.sh pin N warmup-state.txt

   It must print `PIN performance`. This is the session's one pin: do not pin into that file again. The driver and the
   bench script then find `performance` and record `PIN performance`; repeat the smoke run with `--out smoke2` and read
   its meta file. Restore at the end with the same script (step 10):

        sudo sh precompose-board-conditions.sh restore warmup-state.txt

   [`session.sh` of the Raspberry Pi 5 session](../docs/observed/presented-modes-rpi5-2027-01-02/conditions.txt) is the
   worked example (its state file is `root-state`). Another `PIN skipped` reason is not cured by this; remove its cause
   first.
7. **Warm up** ([Warm-up and level check](#warm-up-and-level-check)), then **timed runs**, started detached. Print them first with `--dry-run`.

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
10. **End state.** First `sh precompose-board-conditions.sh restore warmup-state.txt` if step 6 or the
    [warm-up](#warm-up-and-level-check) pinned the governor (with `sudo` if the pin needed it). Then
    `sh display-guard.sh restore /tmp/presented-modes-display.state` and read its verdict lines; read
    the governor back and compare it with the one found; copy the results to the host and check them; remove `$W` and
    the state file; check that no harness, driver or bench process is left. Nothing is installed, no module loaded, no
    reboot, no boot, udev or seat setting changed.

## Warm-up and level check

On the Raspberry Pi 4 the in-place blend of one and the same frame has two stable levels that follow the board's
temperature: presented 60.1 ms and 61.9 ms, bench 58.4 ms and 60.4 ms (observed 2027-01-01,
`docs/observed/rpi4-blend-drift-*.md`). A comparison of modes that crosses the step mixes temperature with mode. The
effect on other boards is not measured unless a page about that board says otherwise. Do these six things in every
session; they fit between steps 6 and 10 of the [session](#session), in `$W`, with the display clients stopped.

### Per board

Find your board first. **A row wins over the general rules below.** Levels are medians of the **in-place** `blend_us`,
observed 2027-01-01; warm-up advice and temperature margins are **inferred** on the linked pages. Each level belongs to
that session's binary, overlay opaque, `performance`; compare modes within your own session. The response of the
`direct` and `shadow` modes to temperature is **not measured**. **Every board keeps an in-place run in every round as
the level check**, also where no warm-up is needed.

| board, core | warm-up before timed rounds | in-place level and conditions | record | source |
|---|---|---|---|---|
| Raspberry Pi 4, core 2 | **yes**: in-place runs without pause until at least 70 °C, at least 5 runs; again if it reads below 70 °C | 61.9 ms, not 60.1 ms (540x540 overlay, 1080x1080 output); bench 60.4 ms, not 58.4 ms | temperature, clock, `throttled` | [drift](../docs/observed/rpi4-blend-drift-2027-01-01.md) |
| Raspberry Pi 5, core 2 | no | 99728 to 99740 us, at 45 to 51 °C, fan working; above about 55 °C or without fan: unknown | temperature, fan, clock, `throttled` | [rpi5](../docs/observed/blend-warmup-rpi5-2027-01-01.md) |
| OK3572-C, A73 core 6 / A53 core 0 | no | A73 141.460 to 141.815 ms, A53 147.763 to 147.905 ms; soc 37.9 to 41.6 °C, hottest zone up to 43.5 °C; under about 0.25 % is no difference | all five thermal zones, clock | [ok3572-c](../docs/observed/blend-warmup-ok3572-c-2027-01-01.md) |
| Luna SL1680, core 3 | no | 117327 to 117375 us, at 34 to 36 °C, fan running; higher: not measured | temperature, fan, clock | [sl1680](../docs/observed/blend-warmup-sl1680-2027-01-01.md) |
| STM32MP257F-DK, core 0 | no | 167484 to 167703 us, `cpu-thermal` 47 to 51 °C; above: not measured | `cpu-thermal`, clock, cooling states | [stm32mp257f-dk](../docs/observed/blend-warmup-stm32mp257f-dk-2027-01-01.md) |
| reTerminal CM4, core 2 | **yes**: 5 composed runs of 300 frames back to back (about 3.5 minutes) | 114.95 ms, not 113.2 ms, in the last warm-up run from end to end; bench 111.2 ms, not 109.5 ms. Check blend time, not temperature (43 °C is only a hint). Repeat a round that reads 113.2 ms or is mixed | temperature, clock, `throttled` | [reterminal](../docs/observed/blend-warmup-reterminal-2027-01-01.md) |
| Armadillo-X2, unpinned (no `taskset`) | no | 123624 to 123708 us, soc 50 to 53 °C (cpu 52 to 56 °C); above about 58 °C: unknown; across sessions no finer than about 0.5 ms | temperature, clock, `cooling_device0` | [armadillo-x2](../docs/observed/blend-warmup-armadillo-x2-2027-01-01.md) |
| NanoPC-T6, A76 and A55 | **not measured**: general rule (point 2) | **not measured** | temperature, fan, clock | not measured |

The driver's snapshots hold governor, clock and temperature zones only. Read fan, `throttled` and cooling states by hand
(for example before and after the timed runs; no login while they run). Where a row says "no", skip point 2 and the
warm-up of point 4.

### Log location

Hold a run's output in `/dev/shm` while it runs and copy it off afterwards. With logs on the SD card, 160 of 7475 steady
frames on the Raspberry Pi 5 took extra periods, with the blend time unchanged
([page](../docs/observed/blend-warmup-rpi5-2027-01-01.md#frames-over-7-periods), observed 2027-01-01). The driver does
this by default (read from source): `--memdir` is the first writable memory filesystem of `/dev/shm`, `/run`, `/tmp`,
and `output_held_on=` in the meta file names its type. The hand-run loop of point 2 writes to `$W` on disk: use its blend
times, not its period counts.

### 1. Follow the board's page

Look for `docs/observed/blend-warmup-<board>-*.md`; on the Raspberry Pi 4, `docs/observed/rpi4-blend-drift-*.md`. If
it is there, follow its advice on how to warm up (run count, temperature, level to reach), including "no warm-up". It
replaces the rule of point 2. Points 3 to 6 still apply.

### 2. Otherwise warm up by hand

The driver always runs all five modes, so the warm-up uses the harness. Pin the governor first, **once** per session
and per core type, and keep the state file: a second `pin` on the same file would record `performance` as the governor
found. If [step 6](#session) already pinned into this file, do not run the `pin` below again. With a tag use
`warmup-state-<tag>.txt`, and restore it before pinning the other core type.

    mkdir warmup
    sh precompose-board-conditions.sh pin N warmup-state.txt

The driver's and the bench script's `--pin-governor` then find `performance` and leave it; step 10 restores the governor
found before the warm-up, also when the session ends early.

Then at least 5 in-place runs of 300 frames, which count toward nothing, with the command of the
[`opinplace` set](#runs), started detached like the timed runs. Add `--connector C` after `--device D` if the timed runs
have it, leave out `taskset -c N` on a board without `taskset`, and on a tagged core write `warmup<tag>-run$i`:

    setsid sh -c 'for i in 1 2 3 4 5; do
        sh precompose-board-conditions.sh snapshot >warmup/warmup-run$i.before.txt
        taskset -c N ./drm-harness --device D --source kernel-lease --planes= --precompose \
            --blend-mode in-place --overlay opaque --frame-records --frames 300 rotate \
            >warmup/warmup-run$i.log 2>warmup/warmup-run$i.err
        echo "exit=$?" >>warmup/warmup-run$i.err
        sh precompose-board-conditions.sh snapshot >warmup/warmup-run$i.after.txt
    done; : >warmup/done-run5' >warmup.out 2>&1 </dev/null &

When `warmup/done-run5` exists, copy `warmup/` to the host, check that every `.err` ends in `exit=0`, and read the
medians (`R` is the refresh period in µs, `1000000000 / refresh_mhz`):

    for f in warmup/*.log; do
        echo "$f"
        python3 -I scripts/compose-latch-metrics.py --refresh-us R "$f" | grep '^STAT metric=blend_us '
    done

The board has **settled** when, over the last three runs, the medians are within 0.5 % of each other and the
temperatures in the `after` snapshots are within 1 °C. If not, run more (`for i in 6 7 8`, marker `done-run8`) and read
again. After 20 runs that have not settled, go on and say so on the page. Start the timed runs within 5 minutes of the
last warm-up run.

**Where the logs go:** the `warmup/` subdirectory of the page's raw directory,
`presented-modes-<board>-<run date>/warmup/`. Neither `check-presented-compose-page.sh` nor
`presented-modes-table.py` reads subdirectories (tried on synthetic logs: the checker printed `ok` and the table was
byte for byte the same with and without `warmup/`). Do not put `warmup-run<N>.log` in the raw directory itself: the
checker fails on it (`set warmup is not one of …`).

### 3. Check the level in every round

Each round has two in-place runs, `opinplace<tag>-run<N>` and `pminplace<tag>-run<N>`, where `N` is the round. On the
host, after the timed runs:

    for f in timed/*inplace*-run*.log; do
        echo "$f"
        python3 -I scripts/compose-latch-metrics.py --refresh-us R "$f" | grep '^STAT metric=blend_us '
    done

Compare each median with the median of the same set (and tag) over all rounds, and with the level where the
[board's row](#per-board) asks for one (a whole session on the lower level agrees with itself). If either in-place run of a round differs
by more than 1 %, **repeat the whole round** and say so on the page, with both medians. Warm up again if point 4 asks for
it, then, here for round 3 and with the `--connector` and `--tag` of the timed runs:

    setsid sh ./presented-modes-board-run.sh --harness ./drm-harness --out repeat-r3 --device D \
        --cpu N --pin-governor --rounds 1 --delay 10 >repeat-r3.out 2>&1 </dev/null &

In the raw directory, move all files of the replaced round (`<set><tag>-run3.*` of the five sets, and their metrics
files) into `discarded/`, which the checker and the table script do not read either. Copy the repeat's
`<set><tag>-run1.*` in as `-run6.*` (then `-run7`, …) and make their metrics files. Keep the repeat's meta and `DONE`
in `conditions.txt`. Repeat a round at most twice; after that keep the last and say on the page that its level differs.

### 4. Warm up again after a pause

After more than about 5 minutes without a run, warm up again (point 2, or as the board's page says) before anything that
is counted. Give the new warm-up runs the next free numbers.

### 5. Bench references after the warm-up

Take them (step 8) on a warm board: right after the timed runs, or after a new warm-up if point 4 asks for one. Compare
bench and presented figures only from the same level.

### 6. Temperature beside every run

The driver writes `<stem>.before.txt` and `<stem>.after.txt`, and the loop of point 2 does the same. For a run started by
hand (smoke, still), run `sh precompose-board-conditions.sh snapshot` before and after it. The bench script records
conditions per set, not per run. On the page, give the temperature before and after every run, warm-up and discarded
runs included, and beside each round its in-place medians.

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
