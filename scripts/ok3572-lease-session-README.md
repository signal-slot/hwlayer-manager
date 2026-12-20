# ok3572-lease-session

`scripts/ok3572-lease-session.sh` is the **board-side driver** of the OK3572-C
drm-lease-client session: the cast of
[`docs/wp5-lease-client-runbook-ok3572.md`](../docs/wp5-lease-client-runbook-ok3572.md)
sections 4 to 6, with the teardown of section 10. It runs **on the board**
(BusyBox userland, POSIX sh), copied into the session directory the runbook
makes on the board. It is portability evidence for WP5-07 in
[`docs/open-issues.md`](../docs/open-issues.md) only; it claims nothing about
M1, M2 or M3.

Status: **not observed**. Written 2026-12-20 on the host; no board has run it.
The host test is `sh scripts/ok3572-lease-session.test.sh`.

## Usage

```sh
sh ok3572-lease-session.sh up PREFIX RUNDIR
sh ok3572-lease-session.sh snapshot RUNDIR
sh ok3572-lease-session.sh down RUNDIR
```

`PREFIX` is the private prefix of the patched Weston (`$P` of the runbook:
`PREFIX/bin/weston`, `PREFIX/lib`). `RUNDIR` is the session directory (`$W` of
the runbook): the staged binaries, `dlm.toml`, the Weston config, the dlm
socket directory and every log. Both must be absolute, hold no `..` and no
character outside `[A-Za-z0-9_./-]`, because the command lines below are split
on spaces.

### `up`

1. Checks the three binaries, `RUNDIR/dlm.toml` and the Weston config, and that
   no process of an earlier `up` is still running.
2. Stops the factory Weston with `/etc/init.d/S49weston stop` and waits for the
   `weston` process to be gone. A `weston` that survives is sent one `SIGTERM`;
   if it still survives, `up` fails with `UP-FAILED factory-weston` and starts
   nothing. (Runbook 4.1.)
3. Starts `drm-lease-manager` **first**, so that it is the only opener of the
   DRM card and therefore DRM master, and waits for its lease entries to appear
   in the socket directory. (Runbook 4.2 and 4.3.)
4. Starts the patched Weston with `LD_LIBRARY_PATH`, `XDG_RUNTIME_DIR` and
   `DLM_RUNTIME_PATH` set. (Runbook 5.)
5. Starts this repository's harness on the second lease. (Runbook 6.)

Each of the three is detached (`setsid` where it exists), with stdout and
stderr in a log under `RUNDIR` and its pid in `RUNDIR/<name>.pid`. The pid is
written by the child before it `exec`s, so it is right even where `setsid` has
to fork. `up` prints `UP-OK` as its last line, or `UP-FAILED <step>` and exits
1.

`up` does **not** judge the run: it does not look for the fall-through to
`card0` of runbook section 5, does not read `clients`, and does not take a
picture. Those stay with the session.

### `snapshot`

Writes `RUNDIR/snapshot-<UTC stamp>.txt` (a second call in the same second gets
a `-2` suffix). It runs `scripts/drm-lease-state-snapshot.sh` when that script
is next to the driver (or at `SNAPSHOT_SH`), and always appends its own
sections, which are correct with or without `ROOT`:

| Section | Content |
|---|---|
| `=== snapshot script` | the output of `drm-lease-state-snapshot.sh`, or `no snapshot script at <path>` |
| `=== date` | UTC |
| `=== drm cards` | every `$ROOT/sys/kernel/debug/dri/*` directory: its `name` and its `clients` table, or `clients unavailable` |
| `=== dlm entries` | the entries of the dlm socket directory (`entry <name>`), or `none` |
| `=== weston processes` | the pids whose `comm` is `weston` that this session did not start |

The `dri/*` glob is the point of the driver's own section: the snapshot script
reads `dri/0`, and the runbook wants the directory whose `name` names the VOP2
device. Reading debugfs needs root on a board. Nothing is written except the
one file.

### `down`

Stops the harness, the Weston and `drm-lease-manager`, in that order, by the
pids `up` recorded (`SIGTERM`, then `SIGKILL` after `STOP_WAIT`). A missing pid
file is a `SKIP`, so `down` follows a partial `up`. It then removes **only the
files and directories it created**, listed in `RUNDIR/.ok3572-lease-session.files`
and only under `RUNDIR`, with `rm -f` for files and `rmdir` (never recursive)
for directories; a path that is gone is skipped. Files a program created for
itself and the driver did not name are left alone: the staged binaries,
`dlm.toml`, the Weston config, the dlm socket entries and Weston's runtime
socket.

Then it runs `/etc/init.d/S49weston start`, waits up to `RESTORE_WAIT` seconds
for a `weston` process, waits one more second (an init script only forks its
process) and checks again. The last lines are `RESTORE-OK pids: ...` or
`RESTORE-FAILED: ...`, then `DOWN-OK` when nothing failed. **Fetch the logs
before `down`**: it removes them.

## Environment

Every default below follows the runbook. The tag says where it comes from.

| Variable | Default | Tag |
|---|---|---|
| `ROOT` | empty | proposal. Prefix for `/etc`, `/proc` and `/sys`. Empty on a board; the host test points it at a fake root |
| `DLM_BIN` | `RUNDIR/drm-lease-manager` | read from source: the runbook stages it there |
| `HARNESS_BIN` | `RUNDIR/drm-harness` | read from source: the runbook stages it there |
| `WESTON_BIN` | `PREFIX/bin/weston` | read from source: the runbook's prefix layout |
| `DLM_DEVICE` | `/dev/dri/card0` | observed 2026-12-20 for the card of that session |
| `DLM_DIR` | `RUNDIR/dlm` | read from source: `DLM_RUNTIME_PATH` is the socket directory; the runbook uses `<workdir>/dlm` |
| `DLM_ARGS` | `--config RUNDIR/dlm.toml -v -u 1 DLM_DEVICE` | read from source: `--config` takes the path, `-u` takes a dummy argument and the device goes last ([`docs/dlm-aarch64.md`](../docs/dlm-aarch64.md), `main.c`) |
| `WESTON_LEASE` | `dsi` | proposal: the lease name of the runbook's `dlm.toml` |
| `HARNESS_LEASE` | `hdmi` | proposal: as above |
| `HARNESS_SECONDS` | `600` | proposal: long enough for the KVM lag of 2026-12-19 and 2026-12-20 |
| `WESTON_CONFIG` | `RUNDIR/weston-lease.ini` | proposal: the runbook's private config |
| `WESTON_LOG` | `RUNDIR/weston-lease.log` | proposal: the log stays in `RUNDIR`, not `/var/log` |
| `WESTON_ARGS` | `--drm-lease=WESTON_LEASE --config=WESTON_CONFIG --renderer=pixman --log=WESTON_LOG` | `--drm-lease` read from source ([`docs/agl-drm-lease-patches-source.md`](../docs/agl-drm-lease-patches-source.md) rows 5, 8, 12); the rest proposal |
| `HARNESS_ARGS` | `--source dlm --lease HARNESS_LEASE --seconds HARNESS_SECONDS two-planes` | the option spellings read from source (`tools/drm-harness/src/main.rs`); the values proposal |
| `WESTON_LIBDIRS` | `PREFIX/lib:PREFIX/lib/libweston-15` | proposal: the runbook's `LD_LIBRARY_PATH`; check it against the build note |
| `XDG_DIR` | `RUNDIR/xdg` | proposal: Weston refuses a runtime directory that is not private; `up` makes it 0700 |
| `START_WAIT`, `STOP_WAIT`, `RESTORE_WAIT` | `5`, `10`, `15` | proposal: seconds |
| `SNAPSHOT_SH` | the `drm-lease-state-snapshot.sh` next to this script | proposal |

The environment `up` sets for the three children is fixed, not configurable:
`DLM_RUNTIME_PATH=DLM_DIR` for all three, and for the Weston
`LD_LIBRARY_PATH=WESTON_LIBDIRS` and `XDG_RUNTIME_DIR=XDG_DIR`. To change them,
set `DLM_ARGS`, `WESTON_ARGS` or `HARNESS_ARGS` and prefix the binary path with
your own `env`, or edit the defaults here.

`WESTON_LIBDIRS` is colon-separated and is not checked character by character;
a space in it would break the word splitting.

## `ROOT`, and what the driver will not do

With `ROOT` set, the driver reads `/proc` and `/sys` under it and runs
`$ROOT/etc/init.d/S49weston`. That mode exists for the host test. It also
changes one behaviour: a `weston` process found under a fake `ROOT` is **not**
killed, because such a pid need not be a pid on the machine; `up` reports it
and stops. On a board `ROOT` is empty and the runbook's `killall`-equivalent
(one `SIGTERM`, then abort) applies.

The driver never:

- touches DRM, udev or seat configuration, or writes a kernel or module
  parameter;
- edits, enables, disables or masks anything under `/etc` — it only runs
  `/etc/init.d/S49weston` with `stop` or `start`;
- starts `seatd`, uses `loginctl` or sets `LIBSEAT_BACKEND` (runbook section 5:
  the launcher question stays with the session);
- writes outside `RUNDIR`, and removes nothing outside `RUNDIR`;
- reads or writes any address, host name, credential or farm id.

## Test

```sh
sh scripts/ok3572-lease-session.test.sh
```

It runs `up`, `snapshot` and `down` on the host against stub binaries, a fake
`/etc/init.d/S49weston` and a fake `/proc` and `/sys` under a temporary root,
and checks: the stop-before-start order and the factory Weston gone; the three
command lines and environments; the lease-entry wait; both snapshot paths; the
reverse stop order with the pids really gone; that only the files the driver
created are removed and the staged ones survive; `RESTORE-OK` from the fake
init script; a `down` with nothing running; and that a `weston` left under
`ROOT` is reported and not killed. Nothing real is touched: no `/etc`, no
`/dev/dri`, no board.

The `SIGTERM` branch for a leftover `weston` with `ROOT` empty needs a real
`/proc` and a real `/etc/init.d`, so the host test does not exercise it; that
branch is **not observed**.
## Coverage

Which steps of
[`docs/wp5-lease-client-runbook-ok3572.md`](../docs/wp5-lease-client-runbook-ok3572.md)
the driver performs (read from the script and its host test, 2026-12-20; no
board has run it, so none of this is observed on a board).

| Runbook step | Driver | Notes |
| --- | --- | --- |
| 0 to 2 (preconditions, preflight) | by hand | read-only board state, library versions, `IGNORE_IOTCL_PERMIT` line |
| 3 (stage binaries, `dlm.toml`, Weston config) | by hand | `up` refuses without them |
| 4.1 stop factory Weston | `up` | `S49weston stop`, abort if a `weston` remains |
| 4.2 start dlm first, 4.3 lease entries | `up` | waits for the lease sockets |
| 4.3 `clients` / holder checks beyond the sockets, 4.4 dmesg baseline | by hand (`snapshot` helps) | |
| 5 start patched Weston as lessee | `up` | launcher/seat question stays with the session; no `seatd`, no `LIBSEAT_BACKEND` |
| 5 fall-through detection, `clients` reading, fd check | by hand | the driver does not judge |
| 6 start harness on HDMI-A-1 | `up` | |
| 6 KVM pictures and their judging | by hand | |
| 7, 8 verdict lines, bypass question | by hand | `coexistence-summary.py`, `lease-bypass-judge.py` |
| 9 abort rules | by hand | |
| 10.1 stop harness, Weston, dlm | `down` | reverse order, by recorded pids |
| 10.2 remove session files | `down` | only the files it created; logs are removed, so fetch (and redact) them first; the staged binaries, `dlm.toml` and the prefix are removed by hand |
| 10.3 restore Weston | `down` | always runs `/etc/init.d/S49weston start`, never skipped; ends with `RESTORE-OK` or `RESTORE-FAILED` |
| 10.4 confirm over ssh that Weston is running | **by hand, never skipped** | the driver runs on the board and cannot ssh; `RESTORE-OK` is a process check only, not the runbook's confirmation |
| 10.5, 10.6 recovery, state-after table | by hand | |
| 11, 12 dated page, outcomes | by hand | |
