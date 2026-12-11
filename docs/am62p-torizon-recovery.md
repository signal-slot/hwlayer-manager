# Verdin AM62P: returning to the Torizon boot chain after an R5F run (desk study)

Desk study for SoW §9 M3 (WP4). The owner rule of 2026-11-25 says a task that booted the Verdin AM62P into anything other
than its Torizon boot chain must put the board back on that chain and confirm over ssh that Torizon is up. The M3 session
loads its own MCU R5F image through remoteproc. This page sets out what that run changes and how to undo it. **Nothing here
was observed**: no board was used. It is built from five merged documents only; no new source was read.

## Tags

Each statement ends with one of:

- **read from source** (document, section): stated in one of the five documents. The tag names the document and the section.
  This page does not re-verify that document's own source; where the document calls the fact inferred, so does this page.
- **inferred**: reasoned from those statements, not stated in them.

Short names: *boot-source* = [`am62p-torizon-boot-source.md`](am62p-torizon-boot-source.md); *rproc-source* =
[`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md); *board-test* =
[`board-test-am62p-r5f.md`](board-test-am62p-r5f.md); *check-README* =
[`am62p-torizon-check-README.md`](../scripts/am62p-torizon-check-README.md); *snapshot-README* =
[`am62p-state-snapshot-README.md`](../scripts/am62p-state-snapshot-README.md).

No board address, host name or credential appears here. The ssh destination comes from the lease.

## Limits of this task

- The M3 session makes no U-Boot environment change (no `fw_setenv`, no `setenv` with `saveenv`, no edit of `uEnv.txt`,
  `overlays.txt` or `boot.scr`), writes nothing to the eMMC boot areas and installs no package. This page adds no step that
  needs any of them (read from source: boot-source, "c.2 What this project forbids").
- There is no remote power control. A board that does not answer is reported, not recovered (section 5).

## 1. What the run changes

The run, as board-test "Run" describes it: install the image as the R5F firmware, stop or unbind what the route needs
(the showcase's `remoteproc-bringup.md` listed it when this note was written), start the remote processor, read the console from the trace buffer, restore, reboot (read from
source: board-test, "Run"). The showcase document is not among the five, so its list of things to stop or unbind is unknown
here; rows 3 and 4 are classes, not names (inferred).

| # | Change | Persists across a reboot? | Tag |
|---|---|---|---|
| 1 | The firmware file for the MCU R5F: a file placed in `/lib/firmware`, or an image in a writable directory such as `/tmp` plus the kernel's custom firmware path | A file in `/lib/firmware` persists if the write succeeds; `/tmp` and the custom path do not (section 3) | read from source: rproc-source, "Q2. Loading a new firmware" (name resolved on the search path; `/lib/firmware` likely read-only on Torizon); boot-source, "b.3" (the `/tmp` and custom-path route). Persistence of each: inferred |
| 2 | The remoteproc state and `firmware` attribute of the MCU R5F: `stop`, write `firmware`, `start`; the trace buffer is read before any stop | No: the attribute is a RAM string set from the device tree at probe; the halt state and mode are rebuilt at the next probe | read from source: rproc-source, "Q2" (order stop, firmware, start) and "Q4" (a reboot restores everything) |
| 3 | Display or related drivers unbound from their devices so the R5F can take the display | No (runtime binding) | the unbind: read from source: board-test, "Run"; the driver list: unknown; not persistent: inferred |
| 4 | Services or containers stopped (display server, compositor, container runtime) | A stop is runtime state; a unit that is enabled starts again at boot | the snapshot covers units matching docker, weston, portainer, display, tidss, wayland, cog and running containers: read from source: snapshot-README; persistence: inferred |
| 5 | `m4boot` or `uEnv.txt` | Would persist. **The run does not change them**: the route leaves the boot chain alone | read from source: board-test, "Run"; boot-source, "c.2" (forbidden). That U-Boot runs `m4boot` before the kernel when it is set: boot-source, "Boot script read" |
| 6 | The ostree deployment (booted checksum, pending and rollback entries) | Would persist. **The run does not change it** | read from source: boot-source, "(c) What back on the Torizon boot chain means" (RAM and `/tmp` only; inferred there) |
| 7 | The bootloader files in the eMMC boot areas | Would persist. **The run does not change them** | read from source: boot-source, "c.2" |
| 8 | The kernel's custom firmware path (`firmware_class.path`), if row 1 used it | No, a run-time setting | read from source: boot-source, "b.3" (inferred there) |

Two further facts shape the undo:

- The MCU R5F is in one of two modes, decided once at probe: remoteproc mode (core off at probe; `start` and `stop` work) or
  IPC-only mode (core already running, state `detached`; Linux cannot stop it and cannot restore an original image it never
  loaded) (read from source: rproc-source, "Q1" and "Q4").
- If a file named like the device tree `firmware-name` (`am62p-mcu-r5f0_0-fw`) is on the firmware search path when the driver
  probes, the R5F boots at probe with no `start` (inferred: rproc-source, section 1, consequence row). A firmware file left in
  `/lib/firmware` under that name would therefore start at the next boot (inferred).

## 2. How each change is undone, in order

Before the first change, take a snapshot on the board (`sh am62p-state-snapshot.sh snapshot FILE`) and record `name`, `state`,
`firmware`, the `dmesg` line naming the mode, and `firmware_class.path` (read from source: snapshot-README; rproc-source,
"Q4": "Before touching anything record ...").

Undo in reverse order of the change (the order is inferred from rproc-source, "Q4", where it is itself inferred):

1. **Copy out the trace buffer** and the `dmesg` remoteproc lines. A stop removes the `trace0` file (read from source:
   rproc-source, "Q3").
2. **Stop the MCU R5F** (`stop`, state `offline`). A second `stop` on an `offline` core gives `Invalid argument`, which is
   benign (read from source: rproc-source, section 2, case B). If `dmesg` shows `can't stop rproc: -110` and `state` still
   reads `running`, the stop failed (case D) and only a reboot clears it (inferred). A core that read `detached` or `attached`
   from the start cannot be stopped (read from source: rproc-source, "Q1").
3. **Write the original name back** to the `firmware` attribute; it is writable only while `offline`. Start the core again
   **only if it was `running` at the start** (read from source: rproc-source, "Q4").
4. **Remove the run's image files and reset the custom path**: delete the files placed under `/tmp`; write the value read
   before to `firmware_class.path` with `echo -n` (a newline is taken literally) (read from source: boot-source, "b.3"). If a
   file was written to `/lib/firmware`, remove it (inferred; this is the case a reboot does not undo, section 3).
5. **Re-bind what was unbound and restart what was stopped**, in the reverse order of the stop (inferred). Do **not** use unbind
   and bind on the remoteproc driver as a restore step: after a stop the core is halted with its power on and the next probe
   can fail with `mismatched mode` (read from source: rproc-source, "Q4" and section 2, case H; unverified there).
6. **Reboot** with a plain `reboot`, after steps 1 to 5. The boot ROM, the bootloader files and the unchanged U-Boot
   environment run again and U-Boot boots the same ostree deployment (read from source: boot-source, "(c) What back on the
   Torizon boot chain means"; inferred there).
7. **Verify** with section 4, then take the second snapshot and compare it.

## 3. What a reboot alone restores, and what it does not

| Restored by a reboot | Tag |
|---|---|
| The `firmware` attribute, the halt state of the core, the carveout contents, debugfs and the mode decision, all rebuilt at the next probe; the boot chain starts the R5F again | read from source: rproc-source, "Q4" (boot-chain part inferred there) |
| The custom firmware path | read from source: boot-source, "b.3" (inferred there) |
| An image under `/tmp` | inferred: whether `/tmp` is cleared is not stated in the five documents; look at the directory after the reboot |
| Driver bindings and stopped units, which are runtime state | inferred |

| Not restored by a reboot | Tag |
|---|---|
| A **firmware file left in `/lib/firmware`** (or any directory on the search path that is on a persistent file system). It lives in the root file system, and a file named like the device tree `firmware-name` makes the driver boot it at probe, so the stale image runs at the next boot | inferred from rproc-source, section 1 and "Q2" |
| A unit enabled or disabled, or any other persistent setting changed during the run. The run is not meant to change any | inferred; board-test, "Run" (leaves the boot chain alone) |
| `m4boot`, `uEnv.txt`, `overlays.txt`, the eMMC boot areas, the ostree deployment. A reboot neither undoes nor causes a change here, so a difference found afterwards is a finding | inferred |
| A hung core Linux cannot reach, and the DM R5F: Linux does not stop the DM R5F, so only a power cycle restarts it. A power cycle is not available remotely (section 5) | read from source: boot-source, "(c)" (inferred there) |

A difference in `ostree=` after the reboot may be a legitimate slot change: judge it, do not hide it (read from source:
snapshot-README). Do not roll back to cure it: a rollback writes boot loader entries, which this task does not do (read from
source: boot-source, "(d) Read-only checks that Torizon is up", last paragraph).

## 4. The ssh checks that confirm Torizon is up

Run `scripts/am62p-torizon-check.sh` with the destination from the lease (argument or `AM62P_SSH_DEST`). It uses BatchMode and
a 10 s connect timeout, runs read-only commands only, needs no root and writes nothing on the board (read from source:
check-README). If the connection fails it prints `TORIZON NOT-UP ssh failed`. The time the board needs after `reboot` is
unknown: poll at an interval and run the check once ssh answers (inferred).

What it reads, against the checks of boot-source section (d):

| Output | Reads | Expect | Tag |
|---|---|---|---|
| `OS_ID`, `OS_NAME`, `OS_VERSION_ID`, `OS_PRETTY_NAME`, `OS_VARIANT` | `/etc/os-release` | ID, NAME or PRETTY_NAME names Torizon (the script lowercases and matches `torizon`) | read from source: check-README; boot-source, "(d)" (the expected ID value is inferred there) |
| `KERNEL` | `uname -r` | a TI-based 6.x string; record it | read from source: check-README; expectation: boot-source, "(d)" (inferred) |
| `UPTIME` | `uptime` | the board restarted since the run ended | read from source: check-README; boot-source, "(d)" |
| `OSTREE` lines | `ostree admin status`, if present | the first entry is marked booted (`*`); the checksum equals the one in the first snapshot | read from source: check-README; marks and comparison: boot-source, "(d)" (inferred there) |
| `SYSTEMD` | `systemctl is-system-running` | `running`, or `degraded` (then list the failed units with `systemctl --failed`, which the script does not run) | read from source: check-README; boot-source, "(d)" |
| `REMOTEPROC` lines | name, state, firmware of each remoteproc | the MCU R5F is back to the state and firmware name recorded before the run; the DM R5F is not `offline` | read from source: check-README; boot-source, "(d)" (inferred there); the original: rproc-source, "Q4" |

The last output line is the verdict (read from source: check-README):

- `TORIZON UP`, exit 0: os-release names Torizon and systemd reports `running` or `degraded`.
- `TORIZON NOT-UP <reason>`, exit 1: ssh failure, another OS, system still starting, or an incomplete answer. Exit 2 is a
  usage error.

For the owner rule, `degraded` counts as up for the script, but record the failed units; a system still `starting` is not
up, so repeat the check (inferred).

The script does not read two items of boot-source "(d)": `cat /proc/cmdline` (the `ostree=` entry) and
`firmware_class.path` (empty means the run's setting was reverted). The state snapshot records `ostree=` (read from source:
snapshot-README); that it does not record `firmware_class.path` is inferred from the README's list. Read the path with a plain
read-only `cat` (boot-source, "(d)").

Then compare the snapshots: `sh am62p-state-snapshot.sh compare BEFORE AFTER` prints `SAME`, or a diff and exits 1 (read from
source: snapshot-README). Torizon is confirmed up when the verdict is `TORIZON UP`, the booted checksum is the one recorded
before, the remoteproc rows and driver bindings match, and the comparison says `SAME` (inferred, from boot-source "(d)" and
snapshot-README). Put the check output into `docs/m3-am62p-report.md` (read from source: check-README).

## 5. If ssh does not come back

There is no remote power control and no other way into the board (given by the task; none of the five documents says
otherwise). The session therefore:

1. Waits a bounded time after `reboot` and repeats the check a few times (inferred; the bound is the session's choice).
2. If the check still prints `TORIZON NOT-UP ssh failed`, **reports and stops**. It tries no bootloader write, no U-Boot
   environment change, no eMMC boot-area write and no install (read from source: boot-source, "c.2": if the board does not
   come back after a reboot and a power cycle, the session reports it and stops; recovery by hand is the owner's).
3. The report states: which undo steps were done and with what output; the time of `reboot`; the last successful ssh reading
   (the first snapshot, and whether a second was taken); the exact reason line of the check; and that the owner rule is **not**
   met (inferred).
4. Possible causes to list for the owner, none verified: a firmware file left in `/lib/firmware` that starts a stale image at
   probe (section 3); a hang that only a power cycle clears (read from source: boot-source, "(c)", inferred there); the network
   not yet up (inferred).
5. A `TORIZON NOT-UP` with another reason (os-release not Torizon, a different booted deployment) is reported the same way. Do
   not roll back the deployment (section 3).

## Open points

- The list that `remoteproc-bringup.md` gives of what to stop or unbind is not in the five documents; rows 3 and 4 of section 1
  stay classes until the board session records the exact list.
- Whether the board's `/lib/firmware` is writable, and which route the M3 session uses, decides whether step 4 of section 2 has
  anything to remove.
- Whether the MCU R5F is in remoteproc or IPC-only mode on this Torizon image (rproc-source, "Q1").
- The time the board needs to come back after `reboot`.
