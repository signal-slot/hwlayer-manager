# am62p-r5f-run.sh

Runs an image on the Verdin AM62P MCU R5F through remoteproc and reads the
core's console from its trace buffer (`debugfs
remoteproc/remoteprocN/trace0`). It runs on the board itself, over ssh.

```
am62p-r5f-run.sh [--timeout SECS] [--run-secs SECS] [--interval SECS]
                 [--log FILE] IMAGE REMOTEPROC [STOPFILE]
am62p-r5f-run.sh restore STATEFILE
```

- `IMAGE` — the image to load. It must be a regular file under `/tmp`
  (anything else is refused). It is never copied or installed: it is loaded
  by pointing `firmware_class` path at its directory and writing its file
  name to the remoteproc `firmware` attribute.
- `REMOTEPROC` — index (e.g. `1`) or the contents of the remoteproc `name`
  file. The trace buffer used is `.../remoteprocN/trace0` of that core.
- `STOPFILE` — lines `stop UNIT`, `unbind DRIVER DEVICE` and
  `container NAME` (a Docker container, stopped with `docker stop` and never
  removed or recreated), `#` starts a comment. What the bring-up
  documentation lists as the things to stop or unbind is not in this
  repository, so it is passed as this file and never hard-coded here. A
  container that drives the display through the Linux DRM driver competes
  with the R5F for the DSS (on 2026-12-15 a container left running gave a
  dark panel and `tidss ... flip_done timed out`), so such a container
  belongs in this file.
- `--run-secs` seconds to keep copying the trace buffer (default 60,
  `0` = no time limit), `--interval` seconds between copies (default 1),
  `--timeout` seconds to wait for `running` (default 10), `--log` the log
  file under `/tmp` (default `<state dir>/log`, overwritten per run).
  The capture ends early once a line starting with `RESULT` appears.

The kernel creates the trace buffer only when it boots the core and removes
it at stop, so the script does not require it before the start: after
`running` it waits up to `AM62P_TRACE_WAIT` seconds (default 5) for it to
appear. If it never does, it prints `trace buffer missing: <path>` to stderr
and exits 1 (the firmware_class path is restored as usual).

The start flow refuses an image outside `/tmp`, a malformed stop file (or
one naming a driver or container that does not exist), and a core that is
not offline — it never stops the core. It records the active state of every
listed unit, the bound state of every listed binding and the running state
of every listed container in a state file (`/tmp/am62p-r5f-run/state` by
default; if a container's state cannot be read it changes nothing, removes
the file and exits 1), stops and unbinds them,
sets the firmware name and firmware_class path, starts the core, copies new
trace-buffer lines into the log every `--interval` seconds (also printing
them as `trace: ...`, and new kernel lines as `dmesg: ...`), then restores
the firmware_class path and — when the core is offline — the firmware name.
At the end it makes the log mode 0644 and, when the log is in the state
directory, that directory 0755 (the state file stays 0600), so the ssh login
user can read a log written by a privileged run.
The core is left running on purpose: a second stop fails on this board and
a second image needs a reboot, so when the core is still running the
firmware name is reported as `kept` instead of restored.

`restore STATEFILE` rebinds what the state file recorded as bound, starts
the units it recorded as active and then the containers it recorded as
running (`docker start`; a container still running counts as restored),
then removes the state file. It prints
`restored: bindings=N units=N containers=N state=...`. Run it before
rebooting the board back to its normal boot chain; it is the only moment
units, bindings and containers are touched again.

The script writes only under `/tmp` (state file, log, scratch), under
`${ROOT}/sys` (bind and unbind files, remoteproc `state` and `firmware`,
`firmware_class` path) and the units and containers it was told to stop. It never touches
the U-Boot environment, the eMMC boot areas or packages, and needs no board
addresses or credentials.

Exit status: 0 ok (a capture that ran out of time without a `RESULT` line
is a normal end and prints `note: no RESULT line ...`); 1 failure (a stop,
unbind, start or trace failure, including a trace buffer that does not
appear after the start; the core restore is still attempted). A start the
kernel refuses prints `start: write failed` on stderr, then the `dmesg:`
lines with the kernel's reason; the shell's own write or open error for
the state file is not shown. 2 usage or refused input; 3 refused, core
not offline; 4 core restore failed after an otherwise good run (the
firmware_class path, or, with the core offline, the firmware name could
not be restored). Exit 4 prints one line on stderr, `restore failed:
firmware_class.path` or `restore failed: firmware name` (both, comma
separated, if both failed), besides the `restored:` line on stdout. A
failed or signalled run keeps its own status. 5 previous run not
restored (run `restore` on the state file first); 129, 130, 143 HUP, INT, TERM once the
state file is being written. A signal while the stop file is applied
prints `interrupted before the start; core untouched; run: ... restore
STATEFILE` to stderr; a signal after the start runs the core restore and
prints its `restored:` and `state:` lines, as a normal end does. Through
`sudo -n` and ssh the caller sees the same status. A signal before the
state file is written takes the shell's default action (nothing was
changed yet).

Test hooks (environment): `ROOT` (sysfs and debugfs prefix),
`RPROC_FW_ROOT` (allowed directory for image, log and state, default `/tmp`),
`AM62P_STATE_DIR`, `AM62P_TRACEFS`, `RPROC_POLL` and `RPROC_POLLS_PER_SEC`
(start-wait poll), `AM62P_TRACE_WAIT` (seconds to wait for trace0 after the start),
`AM62P_TRACE_POLL` and `AM62P_TRACE_POLLS` (trace copy
interval and count), `SYSTEMCTL`, `DOCKER`, `DMESG`.

Test: `sh scripts/am62p-r5f-run.test.sh` (fake sysfs/debugfs tree, fake
systemctl and fake docker under `$TMPDIR`; no board access).

## Trust checks

The state directory must be a real directory owned by the caller (it is set to
mode 700); a symlinked state directory, state file or log is refused. `restore`
refuses a state file or directory that is a symlink or not owned by the caller,
accepts driver paths only under `${ROOT}/sys/bus/*/drivers/*`, and accepts only
path-free unit, device and container names.
