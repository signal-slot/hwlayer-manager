# M3 AM62P board runbook (R5F run, photographs, restore to Torizon)

Written 2026-11-29.

**This runbook is not a hardware result.** Nothing in it has been run on a
board by the item that wrote it. It chains scripts that exist on `main`; each
was only exercised on the host against fakes. Statements below are *read from
source* (the script, its README or the usage text) unless marked *inferred*.
Board facts belong in the dated report `docs/m3-am62p-report.md`, not here.

It follows [imx95-m7-runbook.md](imx95-m7-runbook.md) in form. The plan and
its pass criteria are in [m3-am62p-test-plan.md](m3-am62p-test-plan.md); the
risks and fallbacks are in [m3-am62p-risks.md](m3-am62p-risks.md). Scene table
and build: [board-test-am62p-r5f.md](board-test-am62p-r5f.md).

## Rules (every step)

- No U-Boot environment change (`fw_setenv`, `saveenv`), no write to the eMMC
  boot areas, no package install on the board.
- On the board write only under `/tmp`. Keep results on the host.
- Restore whatever was stopped or unbound, then reboot into the Torizon boot
  chain and confirm Torizon over ssh before the session ends. This is the
  farm owner's rule for the Verdin AM62P and holds even when a step failed.
- The serial console is optional. `resource:serial-am62p` may be busy: the
  remoteproc trace buffer is the console.
- Lease values (ssh destination, camera access) come from the lease. Below
  they are placeholders: `<board>` is the ssh destination, `<S>` the session
  directory on the host. They never go into a file or a commit; run
  `sh scripts/check-no-board-secrets.sh` before committing anything derived
  from a session.
- A second image needs a reboot: the run script never stops the core, and a
  second stop fails ([am62p-r5f-remoteproc-source.md](am62p-r5f-remoteproc-source.md) §2).

Source studies behind the steps:
[am62p-r5f-remoteproc-source.md](am62p-r5f-remoteproc-source.md) (trace buffer,
stop), [am62p-torizon-boot-source.md](am62p-torizon-boot-source.md) (boot
chain), [am62p-dt-source.md](am62p-dt-source.md) (display route, carve-outs),
[am62p-dss-source.md](am62p-dss-source.md),
[am62p-dss-gobit-source.md](am62p-dss-gobit-source.md) (latch and GO bit),
[am62p-dss-sharing-source.md](am62p-dss-sharing-source.md) (Linux and R5F
sharing the DSS), [am62p-zephyr-upstream-source.md](am62p-zephyr-upstream-source.md).

## Scripts used

| Script | Where it runs | Writes |
|---|---|---|
| `scripts/check-am62p-board-env.sh` | build node | nothing |
| `scripts/am62p-board-info.sh` | board (read-only) | nothing |
| `scripts/am62p-state-snapshot.sh` | board (read-only) | the file you name |
| `scripts/am62p-r5f-run.sh` | board | state file, log, scratch under `/tmp`; remoteproc and unit state |
| `scripts/am62p-scenes.py` | host | stdout |
| `scripts/camera-check.py` | host | stdout |
| `scripts/am62p-photo-manifest.py` | host | stdout |
| `scripts/check-photo-metadata.py` | host | stdout (`strip` writes OUT) |
| `scripts/am62p-trace-extract.py` | host | stdout |
| `scripts/check-am62p-trace-size.sh` | host | nothing |
| `scripts/am62p-dss-regdump.sh` | board (read-only, `ssh sh -s`) | stdout, which you redirect on the host |
| `scripts/am62p-dss-regs.py` | host | stdout |
| `scripts/check-m3-report.sh` | host | nothing |
| `scripts/am62p-torizon-check.sh` | host, over ssh (read-only) | nothing |

## 0. Preconditions

- Both leases are held: the Verdin AM62P (`target:am62p`) and its camera
  (`resource:tailvision-am62p`, `target:am62p-camera`).
- The board answers over ssh and is under Torizon (step 2 shows it).
- Make a session directory `<S>` on the host, outside the repository tree or
  in an ignored location.

## 1. Environment of the build node

```sh
sh scripts/check-am62p-board-env.sh
```

Pass: exit 0 and last line `BOARD-ENV OK`. The `ENV` lines name
`YAKOGL_DIR`, `ZEPHYR_WORKSPACE` and `ZEPHYR_SDK_INSTALL_DIR`; `TOOL`
lines name `west` and `cmake`.

Failure: exit 1 and `BOARD-ENV MISSING <names>`. The `ENV <NAME> unusable ...`
line lists the marker files that are absent. **Stop.** The node cannot build
the image; report `needs environment`. The script prints no paths. Note
that the Rust target is not checked by it (see step 3).

## 2. Read the board before touching it

Read-only, over the lease:

```sh
ssh <board> sh -s < scripts/am62p-board-info.sh > <S>/board-info.md
ssh <board> sh -s < scripts/am62p-state-snapshot.sh snapshot /tmp/am62p-before.txt
scp <board>:/tmp/am62p-before.txt <S>/before.txt
```

Also, before anything is stopped or the image is started, keep the board's
current boot id in the session directory. Step 10 uses it to prove the reboot:

```sh
ssh <board> cat /proc/sys/kernel/random/boot_id > <S>/boot-id-before.txt
```

Pass: the file holds one non-empty line (a UUID). Do not start step 5 without
it. A boot id is not an address or a credential, but keep the file out of the
repository unless the report quotes it.

(The second command needs the script on the board: if `sh -s` passes no
argument through on your ssh, copy the script to `/tmp` first and run it
there.) `am62p-board-info.sh` prints a markdown table for the report's board,
BSP, kernel and panel section; the snapshot records remoteproc state, bound
display and remoteproc drivers, unit states, DRM connector status and
`ostree=` for the restore comparison in step 10.

Pass: `board-info.md` shows a Torizon `ID`/`NAME`, a kernel release, a model
string and one R5F remoteproc instance; `before.txt` is non-empty. Read the
output for addresses and serial numbers before saving it into the repository.

Failure: a field printing `not readable` is recorded as such. If the board is
not under Torizon, stop and do the recovery in step 11 first.

## 3. Build the image

**As of 2026-12-11 this step cannot pass:** the image does not build,
because yakogl's display drivers are built for the Cortex-A53 only
(`tests/board/am62p_r5f/README.md`, "What does not build"). The steps after
it wait for that.

Follow [board-test-am62p-r5f.md](board-test-am62p-r5f.md) "Build" exactly:
`west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 ...` from inside
`$ZEPHYR_WORKSPACE`, with `-DBOARD_ROOT`, `-DSOC_ROOT` and `-DDTS_ROOT` set
to `<repo>/tests/board`, `-DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver"`, the
build directory under `$TMPDIR`, and `YAKOGL_DIR` set (a checkout of yakogl
`main` outside this repository).
`rustup target add armv7r-none-eabihf` is needed. Optional
`-DTEST_HOLD_MS=<ms>` (default 5000, the time a scene is held for the
photograph).

Pass: `west build` exits 0 and `<build>/zephyr/zephyr.elf` exists. Keep its
checksum for the report.

Failure: `SETUP: panel ... needs ...` at run time means the panel exceeds
`TEST_APP_MAX_WIDTH` x `TEST_APP_MAX_HEIGHT` (default 1280x800). A build
failure in `tests/board/am62p_r5f` is fixed there and the build repeated;
that fix belongs to the board-run item.

## 4. Unit list and the image on the board

The list of units to stop and bindings to unbind is not fixed in this
repository. The session of 2026-11-30 recorded what it did
([m3-am62p-report.md](m3-am62p-report.md), "Route": `20010000.i2c` unbound
from `omap_i2c`, no display container running, `tidss` left bound); that
image had other drivers than the present sources would, so the list is to be
checked again on the board. Write the host-side file `<S>/stopfile` with the
lines for this session, in the script's format (`stop UNIT`, `unbind DRIVER DEVICE`,
`container NAME`, `#` starts a comment). The script refuses a malformed file.
List every container that drives the panel through the Linux display
driver with a `container` line; `restore` starts it again.

Copy to `/tmp` on the board, one file at a time:

```sh
scp scripts/am62p-r5f-run.sh <board>:/tmp/am62p-r5f-run.sh
scp <build>/zephyr/zephyr.elf <board>:/tmp/am62p-m3.elf
scp <S>/stopfile <board>:/tmp/am62p-stopfile
```

The script accepts the image only as a regular file under `/tmp` and does not
copy it again: it points the `firmware_class` path at the image's directory
and writes the file name to the remoteproc `firmware` attribute.

Pass: the three files are on the board. Failure: copy again; never choose a
destination outside `/tmp`.

## 5. Run (remoteproc route, trace buffer)

Confirm first that the core is `offline` and which index is the R5F (the name
is in `board-info.md`): `REMOTEPROC` below is that index or the contents of
its `name` file.

```sh
ssh <board> sh /tmp/am62p-r5f-run.sh --run-secs 120 \
    /tmp/am62p-m3.elf <REMOTEPROC> /tmp/am62p-stopfile | tee <S>/run.log
```

Options the script really has: `--timeout SECS` (wait for `running`, default
10), `--run-secs SECS` (keep copying the trace buffer, default 60, `0` = no
limit), `--interval SECS` (default 1), `--log FILE` (under `/tmp`). Size
`--run-secs` to the eight scenes: 8 x the hold time plus start-up; the
capture ends early at the first `RESULT` line. The photographs are taken
during this run (step 6), so start the camera first or run steps 5 and 6
together.

What it does (read from the README): refuses an image outside `/tmp`, a
malformed stop file and a core that is not offline (exit 3); records the state
of every unit and binding in `/tmp/am62p-r5f-run/state`; stops and unbinds
them; loads and starts the core; prints new trace lines as `trace: ...` and
kernel lines as `dmesg: ...`; restores the `firmware_class` path; leaves the
core running and reports the firmware name as `kept`.

Pass: exit 0, `trace:` lines with `SCENE 1` to `SCENE 8` and a `RESULT` line.
A run that ended without `RESULT` prints `note: no RESULT line ...` and is
still exit 0: treat it as a failure of the run (step on trace wrap or a
firmware that died).

Failure and exit codes: 1 a stop, unbind, start or trace failure (the core
restore was still tried); 2 usage or refused input; 3 core not offline (do
not force it: reboot, step 11); 4 firmware name or path not restored while
the core was offline; 5 a previous run was not restored (run
`sh /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state`, then retry). If
the trace shows no firmware output, check `dmesg:` lines, the resource table
and trace entry of the image, and the trace buffer size
([am62p-r5f-remoteproc-source.md](am62p-r5f-remoteproc-source.md)); a
wrapped buffer loses the first lines. The log stays on the board under
`/tmp`; keep `<S>/run.log` from the host side.

Before the run, the host can check that the console's `SCENE` and `RESULT`
lines fit the trace buffer (host stand-in, not a board result; default input
is `cargo test -p composition-twoplane board_scenes -- --nocapture`, or name a
console file):

```sh
sh scripts/check-am62p-trace-size.sh [-c <console-file>] [-s <source-dir>]
```

Output `TRACE-SIZE PASS used=<n> size=<m>`, `FAIL ...` (exit 1) or `SKIP:
size not found` (exit 0, nothing was checked).

Optional raw trace dump. While the core is still running (before step 9 and
the reboot), read the whole ring buffer and let the host cut out the last
run's own lines. debugfs must be mounted and the file is readable by root
only; `<REMOTEPROC>` is the same index as above:

```sh
ssh <board> cat /sys/kernel/debug/remoteproc/remoteproc<REMOTEPROC>/trace0 > <S>/trace0.raw
python3 scripts/am62p-trace-extract.py <S>/trace0.raw > <S>/console.txt
python3 scripts/am62p-scenes.py summary <S>/console.txt
```

The extractor drops NUL padding and takes the lines from the last
`BEGIN hwlayer-manager board test am62p_r5f` banner (or the last `SCENE 1`)
to the first `RESULT` after it. Exit 0: a complete run was found (`RESULT
FAIL` still exits 0; the verdict is the summary's). Exit 1: no run or the
last run is incomplete (`no RESULT line`, `missing SCENE n`; reason on
stderr). Exit 2: usage or unreadable file. A wrap that cut the banner and
`SCENE 1` makes the run incomplete. The `trace:` lines of `<S>/run.log` stay
the primary record; this is a second read of the same buffer.

**Do not run `restore` yet if you still want the display for photographs.**
Restore happens in step 9.

## 6. Photograph the scenes

Each scene is held for `TEST_HOLD_MS` after its `SCENE` line appears. Follow
test plan §5/§6: camera framed once and not moved, saturated colours, one
throw-away frame first, three pictures per state, every picture kept with the
scene and the time in its name. Save the pictures used for judgement as
`<S>/photos/scene1.jpg` .. `scene8.jpg` (`.jpeg` and `.png` also accepted by
the manifest tool). Scenes 6 to 8 are refused scenes: nothing was written, so
the panel still shows scene 5.

Pass: eight photographs exist and the camera did not move.
Failure: a scene's hold was missed: that scene is `BLOCKED` in the report, not
`PASS`; a repeat needs a reboot and a new image run (step 11, then step 5).

## 7. Judge the console and the photographs

Console summary (host):

```sh
python3 scripts/am62p-scenes.py summary <S>/run.log
```

The trace file may carry `trace:` prefixes and CR line ends; the tool ignores
text before `SCENE`/`RESULT`. Pass: exit 0, every row `ok` (status as
expected, latched equal to commits, delta as expected, `presented yes`,
releases as expected, `-` for refused scenes) and `RESULT PASS`. Exit 1: a
`FAIL` row or `RESULT FAIL`: record it, it is a finding. Exit 2: malformed,
missing or duplicate lines or no `RESULT`: the capture is incomplete.

EXPECT per scene and camera check (host; the options are the tool's own):

```sh
python3 scripts/am62p-scenes.py expect --scene 2 --width <W> --height <H> \
    [--rotation N] [--tolerance N] [--panel full|corners --corners ...] > <S>/expect-2.json
python3 scripts/camera-check.py <S>/photos/scene2.jpg <S>/expect-2.json \
    [--rotation N] [--json] > <S>/verdicts/scene2.txt
```

`<W>` x `<H>` is the panel's resolution as the report records it. Defaults:
`--rotation 180` (the board camera is upside down; use 0 for a KVM picture),
`--tolerance 60`, `--panel full`. Scenes 1 and 5 to 8 have a black
background, which automatic panel detection cannot find: give `--panel
corners --corners TLx,TLy,TRx,TRy,BRx,BRy,BLx,BLy` (fractions of the rotated
picture) read from the scene-1 red picture. For scenes 6 to 8 also compare
with scene 5 (`--compare <S>/photos/scene5.jpg`; the expect for those scenes
is the one of scene 5). `scripts/camera-check.py --self-test` checks the
tool itself.

Pass: `VERDICT: PASS`, exit 0, per scene. Exit 1 is `FAIL`: look at the
distance column; if the camera shows a colour offset, say so and widen the
tolerance only with the before and after value in the report. Exit 2 is an
input error (no `VERDICT` line; the manifest counts that scene as missing).

## 8. Metadata, DSS registers and the manifest

Photographs from a camera can carry EXIF or serial numbers. Before any
picture is committed:

```sh
python3 -I scripts/check-photo-metadata.py check <S>/photos/scene1.jpg ...
python3 -I scripts/check-photo-metadata.py strip IN OUT
```

Exit 0 clean, 1 metadata found (strip into a new file, then check the new
file; a checksum of the picture changes by stripping), 2 not parseable.
Pixel contents are not examined: look for a visible serial number yourself.

Optional read-only DSS register dump. It runs on the board over ssh, writes
nothing there, and its output goes to the host parser. Take it while the
display is still showing a scene (before step 9):

```sh
ssh <board> sh -s < scripts/am62p-dss-regdump.sh > <S>/dss-regs.txt
python3 -I scripts/am62p-dss-regs.py <S>/dss-regs.txt
```

If there is no `devmem`/`devmem2`, `/dev/mem` is unreadable or the first read
fails, it prints `REGDUMP SKIP: <reason>` and exits 0: that is no dump. A
later failing read becomes a `#` comment line.

**Its values, including the GO bit, are not evidence.** The register offsets
inside each region are written from memory and the field positions in
`am62p-dss-regs.py` are not yet checked: until both are checked against the
kernel tidss source (`tidss_dispc_regs.h`, `tidss_dispc.c`), do not put a
value or a GO bit from this dump in the report as a result. Set the
`DSS_OFF_*` or `DSS_BASE_*` environment variables (names in
[scripts/am62p-dss-regdump-README.md](../scripts/am62p-dss-regdump-README.md))
to override an offset or base without editing the script. They must reach
the board's shell: `ssh <board> env DSS_OFF_<NAME>=<value> sh -s < scripts/am62p-dss-regdump.sh`. A read may also
return the shadow or the work copy, and `/dev/mem` access may be refused
(`STRICT_DEVMEM`). Not run on a board when this was written.

Other DSS state per scene: if the session saved a DRM atomic state
(`drm-state`, from debugfs `dri/N/state` over ssh) or a register text in the
`regdump` format, run `python3 -I scripts/am62p-dss-regs.py [--json] FILE`.
Pass: exit 0 and a table of VP and planes. Exit 2: unknown format. The
register format is defined by the script and not confirmed against a kernel
register dump (see its README); `drm-state` is the format to capture first.
This step gives context, not a verdict.

Manifest lines for the report:

```sh
python3 -I scripts/am62p-photo-manifest.py --photos <S>/photos \
    --verdicts <S>/verdicts --link-prefix <relative path from the report>
```

Pass: one `Scene N: camera-check PASS|FAIL ...` line per scene, exit 0. Exit
1: a photograph or verdict is missing or ambiguous. Exit 2: usage or an
absolute prefix.

## 9. Restore what was stopped

Before the reboot, on the board:

```sh
ssh <board> sh /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state
```

`restore` rebinds what the state file records as bound and starts what it
records as active, then deletes the state file; it is the only place units and
bindings are touched again. Pass: exit 0. Failure: it refuses a state file or
directory that is a symlink or not owned by the caller. A unit that does not
come back is handled by the reboot of step 10; record it. If the state file is
gone or the session ended abnormally, go to step 10 anyway: the reboot
restores the boot chain.

## 10. Reboot into Torizon and confirm

Reboot the board the way the lease allows (ssh `reboot`; power cycle only if
the lease grants it). No U-Boot variable is changed: the board comes back on
its normal boot chain. Then, from the host:

```sh
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh \
    --boot-id-before "$(cat <S>/boot-id-before.txt)"
```

or `sh scripts/am62p-torizon-check.sh --boot-id-before "$(cat <S>/boot-id-before.txt)" <board>`.
The option takes the value saved in step 2; the destination comes from the
lease and is never printed. Right after a reboot ssh fails
or systemd reports `starting`: retry until the verdict is `TORIZON UP` or a
time limit (a few minutes) passes.

Pass: last line `TORIZON UP`, exit 0 (os-release names Torizon, systemd is
`running` or `degraded`). With `--boot-id-before` the verdict is also
`TORIZON NOT-UP same boot id, no reboot happened` if the board did not
actually reboot. The output has a `BOOT_ID` line (the new boot id) and a
`PROC_UPTIME` line (seconds since boot, small right after the reboot). Put
the output, with the date, in the report's restore/Torizon section, and quote
three things there: the verdict line, the new `BOOT_ID` next to the saved
`<S>/boot-id-before.txt` value showing they differ, and `PROC_UPTIME`.

Failure: `TORIZON NOT-UP <reason>`, exit 1 (2 is a usage error). Retry; if
still down, power-cycle if the lease allows and follow
[am62p-torizon-boot-source.md](am62p-torizon-boot-source.md); never write to
U-Boot or the boot areas to "fix" it. **The session does not end until
Torizon is confirmed**, or you report plainly that it is not and why.

Then compare with the state from step 2:

```sh
ssh <board> sh -s < scripts/am62p-state-snapshot.sh snapshot /tmp/am62p-after.txt
scp <board>:/tmp/am62p-after.txt <S>/after.txt
sh scripts/am62p-state-snapshot.sh compare <S>/before.txt <S>/after.txt
```

Pass: `SAME`. A difference in `ostree=` alone may be a legitimate slot change;
judge it and record it. Delete `/tmp/am62p-*` files on the board if desired
(they vanish at reboot anyway).

## 11. Repeating a run

A second image needs a reboot. Reboot, confirm `TORIZON UP` (step 10), then
read a fresh boot id into `<S>/boot-id-before.txt` (step 2) and repeat from
step 4 with the new image. Fixes found by the run go into
`tests/board/am62p_r5f` or `backends/twoplane`; rebuild (step 3) and run again.

## 12. Report and its check

Fill `docs/m3-am62p-report.md` from [m3-am62p-report-template.md](m3-am62p-report-template.md):
date, board/BSP/kernel/panel (step 2), the console lines (`SCENE 1`..`SCENE 8`
at line start and the `RESULT` line), the summary table, latched against
commits, releases, refused scenes, the manifest lines, the DSS state if taken,
and the restore/Torizon section from step 10. Then:

```sh
sh scripts/check-m3-report.sh docs/m3-am62p-report.md
sh scripts/check-doc-links.sh
sh scripts/check-no-board-secrets.sh
sh scripts/check-no-farm-ids.sh
```

Pass: `check-m3-report.sh` exit 0 (date, eight SCENE lines and `RESULT`, a
camera-check line per scene with PASS, FAIL, SKIP or BLOCKED, board/BSP/kernel/
panel labels, a restore or Torizon section with a date, existing links, no
addresses, MACs, tty paths or user-at-host strings). The other three pass
without output of findings. A missing report is exit 0 with "no report yet":
that is not a pass of the session. On failure fix the report text (never
paste an address to "prove" a step) and rerun.
