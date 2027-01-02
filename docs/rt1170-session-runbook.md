# RT1170 EVK(B) cm7 board session runbook

**Portability and timing evidence only.** Nothing from these sessions counts
toward M1 to M3. The choice of the M3-06 third target is the owner's decision.

Date: 2026-12-30, apps, readers and checks updated 2027-01-02.
**No board command on this page has been run on a board**;
each is marked so. Follow the steps in order. The reasons are in the
[flash path page](rt1170-flash-path.md), the
[capture script page](../scripts/board-console-capture-README.md) and the app
READMEs linked in step 7. Tags: `read from source`, `inferred`.

Placeholders: `<usbip-host>`, `<busid>`, `<vhci-port>`, `SERIAL_DEVICE`,
`<rev>` (`A` or `B`), `<app>`. Take the real values from the farm's access
route and keep them out of files, commits and pasted output.

Set in each shell. `OUT` is a directory outside the repository for logs:

```sh
REPO=<repository root>
BUILD=<build directory>
OUT=<log directory>
PYOCD="$CONNECTED_DEPS_DIR/pyocd/venv/bin/pyocd"
PROBERS="$CONNECTED_DEPS_DIR/probe-rs/v0.32.0/probe-rs"
```

## 1. Task machine: check and install

Check (host only):

```sh
which usbip && sudo -n true
modinfo vhci-hcd cdc-acm
test -x "$PYOCD" && "$PYOCD" --version    # 0.47.0
test -x "$PROBERS" && "$PROBERS" --version    # 0.32.0
```

Kernel modules, if `modinfo` does not find them (loading **not run**):

```sh
sudo apt-get install -y "linux-modules-extra-$(uname -r)"
sudo modprobe vhci-hcd
sudo modprobe cdc-acm
```

pyOCD, pinned:

```sh
python3 -m venv "$CONNECTED_DEPS_DIR/pyocd/venv"
"$CONNECTED_DEPS_DIR/pyocd/venv/bin/pip" install pyocd==0.47.0
```

Install probe-rs 0.32.0 too (the fallback of step 8), with the commands and
SHA-256 check of
[flash path, section 3](rt1170-flash-path.md#install-commands-that-were-run-observed-2026-12-30).

### Prepare on the host, before the board is touched

**Host only.** Run both and go on only if both exit 0:

```sh
sh "$REPO/scripts/rt1170-log-pipeline.test.sh"    # synthetic logs through the capture script and log tools
sh "$REPO/scripts/build-rt1170-apps.sh" --out "$BUILD/apps"    # every app, revisions A and B
```

[The build script](../scripts/build-rt1170-apps-README.md) leaves
`$BUILD/apps/<app>_<rev>` for each app, plus these
[variants](../scripts/build-rt1170-apps-README.md#variants), each in
`$BUILD/apps/<app>_<rev>_<variant>`:

| App | `<variant>` |
|---|---|
| `rt1170_blend_bench` | `720x1280`, `ram` (step 4a) |
| `rt1170_blend_check` | `ram` |
| `rt1170_elcdif_underflow_probe`, `rt1170_latch_probe`, `rt1170_vsync_probe` | `rk055hdmipi4m` (the older panel), `fb2` |
| `rt1170_tcm_bench` | `itcm` |

It does not build the `rk055hdmipi4m` shield for event-delay (step 7) or for
lcdifv2-latch-probe. Note the commit the images
come from, from a clean tree; steps 7c and 7h need it:

```sh
git -C "$REPO" status --porcelain    # prints nothing
git -C "$REPO" rev-parse HEAD
```

**Check the blend pixel loop** that the expected bounds describe, in every image
whose figures are set against them
([loop check](../scripts/rt1170-blend-loop-check-README.md); it needs the
Zephyr SDK's objdump, from `$ZEPHYR_SDK_INSTALL_DIR`):

```sh
for b in rt1170_blend_bench_<rev> rt1170_blend_bench_<rev>_720x1280 \
         rt1170_blend_bench_<rev>_ram; do
  python3 -I "$REPO/scripts/rt1170-blend-loop-check.py" "$BUILD/apps/$b/zephyr/zephyr.elf"
  echo "$b: exit $?"
done
```

Exit 0: the expected pixel loop. Exit 1: a different loop; you may still measure,
but record the difference the script prints on the session's page, and do not
read the blend bounds of step 7g as applying to that image. Exit 2: the check did
not run (usage error, no objdump, unreadable file or symbol not found); fix that
and run it again before comparing any figure with those bounds. An image built
again needs a new check.

**Boot delay.** The apps of step 7 that are in this tree set
`CONFIG_BOOT_DELAY=45000` in `prj.conf`, and each calls `wait_boot_delay()`
first in `main()`, which busy-waits until 45000 ms of uptime (read from source).

| App | Before its own first line in `main` (read from source) | Printed before the wait |
|---|---|---|
| blend-bench | 45 s of uptime | Zephyr's two lines |
| blend-check (flash and RAM builds) | 45 s of uptime | Zephyr's two lines |
| mem-bench | 45 s of uptime | Zephyr's two lines |
| sync-bench | 45 s of uptime | Zephyr's two lines |
| vsync-probe | 45 s of uptime | the probe's boot line, display driver messages, Zephyr's two lines |
| engine-bench | 45 s of uptime | Zephyr's two lines |
| producer-bench | 45 s of uptime | Zephyr's two lines |
| frame-bench | 45 s of uptime | Zephyr's two lines |
| latch-probe | 45 s of uptime | `LATCH-BOOT`, display driver messages, Zephyr's two lines |
| lcdifv2-latch-probe | 45 s of uptime | the probe's boot line, display driver messages, Zephyr's two lines |
| elcdif-underflow-probe | 45 s of uptime | `ELCDIF-UF-BOOT`, display driver messages, Zephyr's two lines |
| event-delay | 45 s of uptime | `EVENT-DELAY-BOOT`, display driver messages, Zephyr's two lines |
| tcm-bench (both images) | 45 s of uptime | Zephyr's two lines |

- Zephyr's own wait for `CONFIG_BOOT_DELAY` is one `k_busy_wait` before `main`
  (`lib/os/boot_banner.c` of Zephyr v4.5.0, read from source). In these cm7
  builds it multiplies 45000000 us by 996 cycles/us in 32 bits (inferred),
  which wraps to
  about 1.88 s at 996 MHz (inferred from the source and the built images; not
  measured on the board). A larger `CONFIG_BOOT_DELAY` does not give 45 s: no
  value gives more than about 4.3 s on this clock (inferred). The rest of the
  45 s is the wait in `main`.

On the console, with each line's text from the source (**not seen on a board**):

1. The four display probes and event-delay only: their boot line (for example `LATCH-BOOT ...`)
   and any errors their display drivers print while they start.
2. `***** delaying boot 45000ms (per build configuration) *****` (read from source)
3. About 1.9 s of silence (inferred).
4. `*** Booting Zephyr OS build v4.5.0 (delayed boot 45000ms) ***` (read from source).
   Both lines say 45000ms (read from source).
5. Silence until 45 s of uptime (read from source; not measured), then the
   app's output.

After a power cycle the console probably attaches too late for lines 1 to 4
(inferred). To see which apps have the wait in `main` (**host only**):

```sh
grep -l wait_boot_delay "$REPO"/tests/board/rt1170_*/src/main.c
```

## 2. Attach the probe

**Not run on a board.**

Check the access first, in this order, and **stop at the first failure**. A
session that stops here reports which of the four it was.

```sh
getent ahosts <usbip-host>                 # 1: the name resolves
timeout 10 bash -c '</dev/tcp/<usbip-host>/3240'    # 2: the port answers
usbip list -r <usbip-host>                 # 3: a device is listed
modinfo vhci-hcd                           # 4: the module is there
```

| Check that fails | Report as | What it means |
|---|---|---|
| 1: `getent` prints nothing | name does not resolve | the task machine has no name or route for the adapter; it says nothing about the adapter |
| 2: the connection is refused or times out | port unreachable | the adapter or the network. A `No route to host` or `Network is unreachable` error goes here too: report the error text, without the address |
| 3: `usbip list` shows no device | no device | the board may be off. A device that another lease has attached is expected not to be listed either (inferred) |
| 4: `modinfo` does not find `vhci-hcd` (after step 1's install) | `vhci-hcd` not found | the machine's image or its module package |

3240 is the default USB/IP port (inferred); if the farm's access route gives
another, use it and add `--tcp-port <port>` right after `usbip`. When all four
pass, attach:

```sh
sudo usbip attach -r <usbip-host> -b <busid>
sudo usbip port            # gives <vhci-port>
"$PYOCD" list
```

The probe and the console are one USB device, and the farm exports them as one
USB/IP device that only one lease can attach: **a session leases the board and
its power control, not the console as well.** Find `SERIAL_DEVICE` among the
new serial devices. If `pyocd list` shows no probe, the USB node may need a udev
rule or root (inferred).

## 3. Read the board's identity before any flash write

Stop here if the revision stays unclear; do not flash on a guess.

1. From `pyocd list` (**not run on a board**): MCU-Link means EVKB, build
   `@B`; DAPLink (OpenSDA) means EVK, build `@A` (inferred from
   [flash path, section 1](rt1170-flash-path.md#1-board-revision)). The output
   carries the probe's unique ID: do not paste it anywhere.
2. From the camera: the board's label and revision, the panel and its label,
   the position of SW1, the silicon marking, as far as they can be seen. Tag
   each with the date.
3. Read the flash config tag (**not run on a board**):

```sh
"$PYOCD" commander -W -t mimxrt1170_cm7 -M attach -c 'read32 0x30000400 4'
```

`42464346` means a flash configuration block is there. This read writes no
flash, but every pyOCD connect writes a few words of RAM
([flash path, section 4](rt1170-flash-path.md#pyocd-all-not-run-on-a-board)).
The flash image that is on the board now will be lost at the first flash.

## 3a. Save the flash content before the first flash

**Not run on a board.** Do this once, after step 3 and before anything is
flashed. It saves the 16 MiB at `0x30000000` that pyOCD's memory map declares
for this target (`flexspi`, `length=0x1000000`,
[`target_MIMXRT1176xxxxx.py`](https://github.com/pyocd/pyOCD/blob/v0.47.0/pyocd/target/builtin/target_MIMXRT1176xxxxx.py),
read from source). The command is commander's `savemem ADDR LEN FILENAME`
([`commands.py`](https://github.com/pyocd/pyOCD/blob/v0.47.0/pyocd/commands/commands.py),
`SavememCommand`, pyOCD 0.47.0, read from source):

```sh
"$PYOCD" commander -W -t mimxrt1170_cm7 -M attach \
  -c "savemem 0x30000000 0x1000000 $OUT/flash-before.bin"
"$PYOCD" commander -W -t mimxrt1170_cm7 -M attach \
  -c "compare 0x30000000 $OUT/flash-before.bin"    # must print no "Mismatched byte" line
wc -c < "$OUT/flash-before.bin"                    # 16777216
sha256sum < "$OUT/flash-before.bin"
```

- `savemem` reads the memory-mapped flash over the debug port and runs no flash
  algorithm (same source). It relies on the boot ROM having set up FlexSPI at
  power-on (inferred).
- **If the read fails, the size differs or a byte mismatches, do not flash.**
  Report it.
- The file stays in `$OUT`, outside the repository. It is the board's content:
  do not commit, attach or paste it. **Record only its size and SHA-256.**
  `$OUT` must outlast the task, or there is nothing to write back later.
- **Revision B (64 MiB):** `0x31000000` to `0x33FFFFFF`, 48 MiB, is **not
  saved**: pyOCD's memory map does not declare it, so there is no flash region
  or algorithm there to write it back with. The apps do not reach it (they stay
  below 16 MiB), so flashing them by sector leaves it alone (inferred). A chip
  erase would destroy it: never run one.

**Writing it back**, when the board's owner wants the earlier content
(**not run on a board**):

```sh
"$PYOCD" flash -W -t mimxrt1170_cm7 -e sector -a 0x30000000 "$OUT/flash-before.bin"
```

Then power-cycle, attach again (step 5) and repeat the `compare` command above.

## 4. RAM-only blend-check first (writes no flash)

Build with the committed files `ram.overlay` and `ram.conf`, from
`$ZEPHYR_WORKSPACE`, as in
[the app's README](../tests/board/rt1170_blend_check/README.md#ram-image-writes-no-flash)
(**host only**). The build directory's name ends in `_ram`:

```sh
APP="$REPO/tests/board/rt1170_blend_check"
RAM="$BUILD/rt1170_blend_check_ram"
west build -p always -b mimxrt1170_evk@<rev>/mimxrt1176/cm7 -d "$RAM" "$APP" -- \
  -DEXTRA_DTC_OVERLAY_FILE="$APP/ram.overlay" -DEXTRA_CONF_FILE="$APP/ram.conf"
```

**Never run `west flash` on a `_ram` build directory.** It would write the image
to the boot flash at `0x30000000` and overwrite what is there.

Take SP and PC from this build:

```sh
xxd -e -l 8 "$RAM/zephyr/zephyr.bin"    # first word SP, second PC
```

Start the capture in one shell (**not run on a board**):

```sh
python3 -I "$REPO/scripts/board-console-capture.py" --device SERIAL_DEVICE \
  --out "$OUT/blend-check-ram.log" --done CHECK-DONE
```

After `ready: reset the board now`, **do not reset**: load and start the image
from another shell (**not run on a board**):

```sh
"$PYOCD" commander -W -t mimxrt1170_cm7 -c 'reset halt' \
  -c "load $RAM/zephyr/zephyr.elf" \
  -c 'wreg sp <SP>' -c 'wreg pc <PC>' -c 'go'
```

- **The RAM build waits until 45 s of uptime after `go`**, as the flash build
  does. Expect the delay line, about 1.9 s of silence (inferred), the banner,
  silence until 45 s, then `BLEND-CHECK v1`. Do not read that silence as a
  hang.
- There is no SDRAM in this image: cases without a suffix run in OCRAM. Say so
  wherever this log is used.

Check the log, with `--ram` (step 7a):

```sh
python3 -I "$REPO/scripts/rt1170-blend-check-report.py" --date DAY --ram "$OUT/blend-check-ram.log"
```

### 4a. RAM image of blend-bench (writes no flash)

**Not run on a board.** A first small figure, from
[RAM-IMAGE.md](../tests/board/rt1170_blend_bench/RAM-IMAGE.md). **Its figures
are not flash-build figures:** code runs from ITCM instead of flash, and the
stack is in OCRAM instead of SDRAM. Quote them only with their `.code-itcm`
case names, and keep them out of flash-code tables and the budget. It has 15
cases, all on chip: none per frame and none for rows A1-A6.

The image is the one step 1 built and loop-checked; there is no separate build:

```sh
RAM="$BUILD/apps/rt1170_blend_bench_<rev>_ram"
```

To build it again (**host only**), run the command below, which rebuilds every
blend-bench image of both revisions, then repeat step 1's loop check:

```sh
sh "$REPO/scripts/build-rt1170-apps.sh" --app rt1170_blend_bench --out "$BUILD/apps"
```

The rules of step 4 hold: **never `west flash` this directory**, and take SP and
PC from this build. Capture in one shell:

```sh
python3 -I "$REPO/scripts/board-console-capture.py" --device SERIAL_DEVICE \
  --out "$OUT/blend-bench-ram.log" --times "$OUT/blend-bench-ram.times" \
  --done BENCH-DONE --timeout 600
```

After `ready`, do not reset; load and start from another shell with the
`commander` command of step 4, with this `$RAM`, SP and PC. Then, from `$REPO`
(`DATE` as in step 7):

```sh
sh tests/board/rt1170_blend_bench/host/extract.sh "$OUT/blend-bench-ram.log" DATE > "$OUT/blend-bench-ram.v1.log"
python3 -I scripts/precompose-bench-summary.py "$OUT/blend-bench-ram.v1.log"
python3 -I scripts/rt1170-blend-bench-report.py "$OUT/blend-bench-ram.log"
python3 -I scripts/rt1170-clock-check.py "$OUT/blend-bench-ram.log" "$OUT/blend-bench-ram.times"
```

Expected: `BENCH-DONE status=ok errors=0`, 15 cases. Then the
[blend bounds](../scripts/rt1170-blend-bounds-README.md). **Read the `CACHE` line
first:** the script does not, and with the D-cache off any case of this image can
stay inside.

```sh
grep -a 'CACHE dcache=' "$OUT/blend-bench-ram.log"
python3 -I scripts/rt1170-blend-bounds.py "$OUT/blend-bench-ram.log"
```

Exit 0: every case is inside (plausible, not confirmed). Exit 1: a case is not;
explain it (step 7g). Exit 2: usage or read error, or a log or page that does not
parse.

## 5. Flash, power-cycle, attach, capture

All **not run on a board**. Do step 3a first. `<build>` is a flash build,
`$BUILD/apps/<app>_<rev>` (with `_720x1280` or `_itcm` for those variants) or
one built as in step 7, never a `_ram` directory.

**The order for a flashed app is fixed:**

1. Flash (from `$ZEPHYR_WORKSPACE`).
2. Disconnect pyOCD: the command ends by itself. Check that no `pyocd` or
   `probe-rs` process is left (`pgrep -af 'pyocd|probe-rs'`).
3. Power-cycle the board with the farm's power control (pyOCD's own reset is
   expected to leave the core in the boot ROM, inferred).
4. Attach the USB device again.
5. Start the capture (step 6).

**No debugger connects again until the app's done line**: no pyOCD command and
no probe-rs command, a read included. A pyOCD disconnect writes 0 to `DEMCR`
when it resumes the core
([`cortex_m.py`](https://github.com/pyocd/pyOCD/blob/v0.47.0/pyocd/coresight/cortex_m.py),
`CortexM.disconnect`, read from source). That clears `TRCENA`, which stops the
DWT cycle counter the apps time with (inferred from
[the DWT page](cortex-m7-dwt-timing-source.md)).

```sh
west flash -d <build> --no-rebuild -r pyocd --pyocd "$PYOCD" --tool-opt=-W
pgrep -af 'pyocd|probe-rs'           # nothing
# power-cycle now, with the farm's power control
sudo usbip port                      # an old entry may remain
sudo usbip detach -p <vhci-port>     # if it does
sudo usbip attach -r <usbip-host> -b <busid>
```

`<busid>` and `SERIAL_DEVICE` may differ after the power cycle; check both.

## 6. Capture

The image starts by itself at power-on and each app prints its run once. The
time to attach is not measured. The power cycle was the reset, so **do nothing
at `ready`**.

- **Every app:** the capture must be running within 45 s of power-on.
- **The four display probes** (vsync, latch, LCDIFv2, eLCDIF underflow) and
  **event-delay**: their boot line and the display drivers' messages come before
  the wait (step 1), so expect to lose them (inferred).

The capture, on the board's console (**not run on a board**):

```sh
python3 -I "$REPO/scripts/board-console-capture.py" --device SERIAL_DEVICE \
  --out "$OUT/<file>.log" --times "$OUT/<file>.times" --done <PREFIX> --timeout <seconds>
date -u +%Y-%m-%dT%H:%M:%SZ    # right after it exits: the done line's time
```

`<file>`, `<PREFIX>` and `<seconds>` are in step 7. The timeouts are upper bounds
chosen here or by the app READMEs, not measured times. **Always give `--times`:**
arrival times cannot be recovered afterwards. Keep the times file next to its
log ([capture script](../scripts/board-console-capture-README.md#arrival-times---times)).

**Frame bench:** its 10 cases take longer than the earlier 5, and its README
gives no run time (not measured). A run of 50 iterations plus 2 warm-up frames
per case is 520 frames, so (inferred) 600 s holds the 45 s wait and frames of up to about
1 s each, checks and printing not counted; keep 600 s.

**Latch probe:** its README expects 5 to 6 minutes from reset to `LATCH-DONE`,
the 45 s wait included in that count, and about 300 kB of log (inferred). The
script's `--timeout` counts from the start of the capture to the done line and
it sets no size limit
([source](../scripts/board-console-capture.py), read from source), so 600 s
leaves about 4 minutes of room (inferred). Do not stop the capture early. **An
attached panel flickers strongly** during the run; that is the probe swapping
two inverse buffers, not a fault.

**LCDIFv2 latch probe:** its README expects about 6 minutes and 0.6 MB of log
(inferred): use 900 s. **eLCDIF underflow probe:** about 2 to 4 minutes and
0.25 MB (inferred): use 600 s. Both flicker a block at the top left of an
attached panel.

**Event-delay:** `--done EVENT-DELAY-DONE --timeout 300`. Its README expects
about 80 s from reset to the last line (inferred).

**If the header line is missing, power-cycle and try again**: attach, and
capture into a new file. The same way gives a repeat. If the attach keeps taking
longer than the 45 s wait, record the loss and report it.

**Clock check.** blend-bench, tcm-bench, engine-bench, producer-bench,
frame-bench, latch-probe and LCDIFv2 latch probe print two uptime lines that
[the clock check](../scripts/rt1170-clock-check-README.md) sets against their
arrival times. Run it after each such capture, from `$REPO`:

```sh
python3 -I scripts/rt1170-clock-check.py "$OUT/<file>.log" "$OUT/<file>.times"
```

Exit 0: agrees within the limit it prints. Exit 1: it does not, so the ns figures
are suspect; repeat the run before concluding. Exit 2: it cannot tell, for
example a run under about 10 s between the two lines (not a failure), or a
missing or repeated line. blend-check, mem-bench and sync-bench print no such
pair. The script does not read the vsync or underflow probe, nor event-delay;
their READMEs say what their logs offer, and the times file holds the arrival
times.

| App | Header line starts with | A log that misses lines |
|---|---|---|
| hello | see its README | see its README |
| blend-check | `BLEND-CHECK v1` | the report script refuses a missing header or `CHECK` line: rerun |
| blend-bench, tcm-bench | `BENCH-INFO app=` | without `PRECOMPOSE-BENCH`, `extract.sh` refuses; without the `BENCH-INFO app=`, `CLOCK`, `CACHE` or `DWT` lines, the report script refuses; missing `BENCH` lines fail the count: rerun |
| mem-bench | `MEM-BENCH v1` | `summary.py` refuses: rerun |
| sync-bench | `SYNC-BENCH v1` | the same: rerun |
| vsync-probe | see its README | its report script refuses a log without a line it needs: rerun |
| engine-bench | `ENGINE-INFO app=` | the report script refuses a log without `ENGINE-BENCH v1`, the `CLOCK` line or a span line; with only `ENGINE-INFO app=` lost, its table says `not in the log` for the board: rerun |
| producer-bench | `PRODUCER-BENCH v1` | the report script refuses, a lost `CLOCK` line included: rerun |
| frame-bench | `FRAME-INFO app=` | the report script refuses a log without `FRAME-BENCH v1`, the `CLOCK` line or any `FRAME-SPAN` line; with only `FRAME-INFO app=` lost, its table says `not in the log` for the board: rerun |
| latch-probe | `LATCH-BOOT` | `LATCH-BOOT` alone may be lost. Without `LATCH-PROBE v1` the report script refuses; without the `LATCH-INFO` lines it may say `not in the log` for the core clock or underflow figures: rerun |
| lcdifv2-latch-probe | see its README | its boot line may be lost; its report script refuses a log without the other lines it needs: rerun |
| elcdif-underflow-probe | `ELCDIF-UF-BOOT` | `ELCDIF-UF-BOOT` may be lost. The report script refuses a log without the other lines it needs: rerun |
| event-delay | `EVENT-DELAY-BOOT` | `EVENT-DELAY-BOOT` may be lost. The report script refuses a log without the other lines it needs: rerun |

Capture exit codes: 0 `status=ok`; 1 another status; 2 timeout, lost port or
setup error. An existing `--out` file is refused; keep failed logs and use a new
name.

## 7. Apps

Step 1's build script has built most targets. To build one by hand, from
`$ZEPHYR_WORKSPACE` (**host only**), with the extra arguments of the table
(`--shield` goes before `-d`, `-- -D...` at the end):

```sh
west build -p always -b mimxrt1170_evk@<rev>/mimxrt1176/cm7 -d "$BUILD/apps/<app>_<rev>" "$REPO/tests/board/<app>"
```

Each flashed app goes through steps 5 and 6. Do not connect a debugger before
the done line (step 5); a pyOCD connect also writes into OCRAM1, which the apps
use. The `--done` prefix is the first word of the done line.

| App (session) | Build: target, extras | Done line, `--timeout` | Expected | `<file>` |
|---|---|---|---|---|
| hello | not in this tree yet: `tests/board/rt1170_hello` is being written | expected `HELLO-DONE status=ok`; see its README | see its README | see its README |
| [rt1170_blend_check](../tests/board/rt1170_blend_check/README.md), RAM (first) | `@<rev>`, plus step 4's extras, `_ram` directory | `CHECK-DONE status=ok cases=58 failed=0`, 600 | 58 cases | `blend-check-ram` |
| the same, flash (probes) | `@<rev>` | the same | 58 cases | `blend-check` |
| [rt1170_blend_bench](../tests/board/rt1170_blend_bench/README.md) (bench) | `@<rev>` (1920x1080) | `BENCH-DONE status=ok errors=0`, 600 | `BENCH-END cases=45` | `blend-bench`; repeats `blend-bench-run1` to `run5` |
| the same, 720x1280 | `@<rev>`, `-- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y`, directory `..._720x1280` | the same | `BENCH-END cases=45` | `blend-bench-720` |
| the same, RAM | step 4a | `BENCH-DONE`, 600 | 15 cases | `blend-bench-ram` |
| [rt1170_tcm_bench](../tests/board/rt1170_tcm_bench/README.md), code in flash (tcm) | `@<rev>` | `BENCH-DONE status=ok errors=0`, 600 | `BENCH-END cases=8` | `tcm-bench` |
| the same, code in ITCM | `@<rev>`, `-- -DCONFIG_TCM_BENCH_CODE_ITCM=y`, directory `..._itcm` | the same | `BENCH-END cases=8` | `tcm-bench-itcm` |
| [rt1170_mem_bench](../tests/board/rt1170_mem_bench/README.md) (probes) | `@<rev>` | `MEM-DONE status=ok cases=40 errors=0`, 600 | 40 cases | `mem-bench` |
| [rt1170_sync_bench](../tests/board/rt1170_sync_bench/README.md) (sync) | `@<rev>` | `SYNC-DONE status=ok cases=8 errors=0`, 600 | 8 cases | `sync-bench` |
| [rt1170_engine_bench](../tests/board/rt1170_engine_bench/README.md) (engine) | `@<rev>` | `ENGINE-DONE status=ok cases=13 errors=0`, 600 | 13 `ENGINE-CASE` and 8 `ENGINE-SPAN` lines | `engine-bench` |
| [rt1170_producer_bench](../tests/board/rt1170_producer_bench/README.md) (engine) | `@<rev>` | `PRODUCER-DONE status=ok cases=24 errors=0`, 600 | 24 `PRODUCER-RESULT` lines | `producer-bench` |
| [rt1170_frame_bench](../tests/board/rt1170_frame_bench/README.md) (engine) | `@<rev>` | `FRAME-DONE status=ok cases=10 errors=0`, 600 | 10 `FRAME-CASE` and 59 `FRAME-SPAN` lines | `frame-bench` |
| [rt1170_vsync_probe](../tests/board/rt1170_vsync_probe/README.md) (probes) | `@<rev>`, `--shield rk055hdmipi4ma0` or `rk055hdmipi4m` by the panel's label | `VSYNC-DONE status=ok`, 600 | see its README; check the pattern on the camera | `vsync` |
| [rt1170_latch_probe](../tests/board/rt1170_latch_probe/README.md) (latch) | `@<rev>`; default shield `rk055hdmipi4ma0`, add `--shield rk055hdmipi4m` for that panel label (own directory) | `LATCH-DONE status=ok`, 600 | 2200 `LATCH-TRIAL` lines with the default repeats when both passes run | `latch-probe` |
| [rt1170_lcdifv2_latch_probe](../tests/board/rt1170_lcdifv2_latch_probe/README.md) (latch) | `@<rev>`, `--shield rk055hdmipi4ma0` only (also the default) | `LCDIFV2-DONE status=ok`, 900 | see its README | `lcdifv2-latch` |
| [rt1170_elcdif_underflow_probe](../tests/board/rt1170_elcdif_underflow_probe/README.md) (latch) | `@<rev>`, `--shield rk055hdmipi4ma0` (also the default) | `ELCDIF-UF-DONE status=ok`, 600 | `cases=980` with the defaults | `elcdif-underflow` |
| [rt1170_event_delay](../tests/board/rt1170_event_delay/README.md) (latch) | `@<rev>`; default shield `rk055hdmipi4ma0`, add `--shield rk055hdmipi4m` for that panel label (own directory) | `EVENT-DELAY-DONE status=ok`, 300 | 3 `EVENT-DELAY-RUN` and 14 `EVENT-DELAY-CASE` lines | `event-delay` |

If the underflow probe's display does not start or its first writes hang, its
README gives a build with `-- -DCONFIG_MCUX_ELCDIF_FB_NUM=2`. The hello app
should wait 45 s as the blend bench does and end with a done line such as
`HELLO-DONE status=ok`; if it does not, say so in the session's page.

The host commands of 7a to 7i run from `$REPO`. `DATE` is the `date -u` value of
step 6; `DAY` is its date part, `YYYY-MM-DD`. A reader that refuses a log prints
why and exits non-zero: do not quote figures from that log.

### 7a. blend-check

```sh
python3 -I scripts/rt1170-blend-check-report.py --date DAY "$OUT/blend-check.log"
python3 -I scripts/rt1170-blend-check-report.py --date DAY --ram "$OUT/blend-check-ram.log"
```

`--ram` is for the RAM image's log only; the log cannot show which image ran.
**Exit 0 does not mean the cases passed: read the verdict.** Run the
[report script](../scripts/rt1170-blend-check-report-README.md) from the tree the
image was built from.

### 7b. blend-bench

For `blend-bench` and `blend-bench-720`:

```sh
sh tests/board/rt1170_blend_bench/host/extract.sh "$OUT/<file>.log" DATE > "$OUT/<file>.v1.log"
python3 -I scripts/precompose-bench-summary.py "$OUT/<file>.v1.log"
python3 -I scripts/rt1170-blend-bench-report.py "$OUT/<file>.log"
```

Five repeats of the same image: `extract.sh` per run, then
([repeats](../scripts/precompose-bench-runs-README.md)):

```sh
python3 -I scripts/precompose-bench-runs.py "$OUT"/blend-bench-run?.v1.log
```

### 7c. tcm-bench

Both images are captured as above, `--done BENCH-DONE`. Per log:

```sh
sh tests/board/rt1170_blend_bench/host/extract.sh "$OUT/<file>.log" DATE > "$OUT/<file>.v1.log"
python3 -I scripts/precompose-bench-summary.py "$OUT/<file>.v1.log"
python3 -I scripts/rt1170-blend-bench-report.py "$OUT/<file>.log"
```

Then [the comparison of the two images](../scripts/rt1170-tcm-compare-README.md),
on the console logs, not the `extract.sh` output. `COMMIT` is the commit noted in
step 1 for each image; the app does not print it:

```sh
python3 -I scripts/rt1170-tcm-compare.py --flash-rev COMMIT --itcm-rev COMMIT \
  "$OUT/tcm-bench.log" "$OUT/tcm-bench-itcm.log" > "$OUT/tcm-compare.md"
```

Check by hand that both logs name the same board target. The script does not
apply the floors of section 11.1 of
[the expectation page](rt1170-blend-expectation.md), nor the link to blend-bench
of its section 11.7.

### 7d. mem-bench and sync-bench

```sh
python3 -I tests/board/rt1170_mem_bench/host/summary.py "$OUT/mem-bench.log"
python3 -I scripts/rt1170-blend-vs-memory.py "$OUT/blend-bench.log" "$OUT/mem-bench.log"
python3 -I tests/board/rt1170_sync_bench/host/summary.py "$OUT/sync-bench.log"
```

The [second](../scripts/rt1170-blend-vs-memory-README.md) needs the blend-bench
log too.

Then [the memory and sync bounds check](../scripts/rt1170-sync-mem-bounds-README.md),
once per captured log:

```sh
python3 -I scripts/rt1170-sync-mem-bounds.py "$OUT/mem-bench.log"
python3 -I scripts/rt1170-sync-mem-bounds.py "$OUT/sync-bench.log"
```

Exit 0: every row is `within` and each row of the page has a figure. Exit 1:
another verdict or a missing figure; a finding to explain (section 7 of
[the expectation page](rt1170-sync-mem-expectation.md)). Exit 2: usage or read
error, a page without a needed table or column, or a log that does not parse, was
cut or reports a failure; no table is printed. It does not repeat `summary.py`'s
checks of a sync case's geometry.

### 7e. engine, producer and frame benches

One app per call ([engine and producer](../scripts/rt1170-engine-producer-report-README.md),
[frame](../scripts/rt1170-frame-bench-report-README.md)):

```sh
python3 -I scripts/rt1170-engine-producer-report.py --date DAY "$OUT/engine-bench.log" > "$OUT/engine-bench.md"
python3 -I scripts/rt1170-engine-producer-report.py --date DAY "$OUT/producer-bench.log" > "$OUT/producer-bench.md"
python3 -I scripts/rt1170-frame-bench-report.py --date DAY "$OUT/frame-bench.log" > "$OUT/frame-bench.md"
```

### 7f. Display probes

```sh
python3 -I scripts/rt1170-vsync-report.py --date DAY "$OUT/vsync.log" > "$OUT/vsync.md"
python3 -I scripts/rt1170-latch-report.py --date DAY "$OUT/latch-probe.log" > "$OUT/latch-probe.md"
python3 -I scripts/rt1170-lcdifv2-report.py --date DAY "$OUT/lcdifv2-latch.log" > "$OUT/lcdifv2-latch.md"
python3 -I scripts/rt1170-elcdif-underflow-report.py --date DAY "$OUT/elcdif-underflow.log" > "$OUT/elcdif-underflow.md"
```

Read each script's page before quoting it
([vsync](../scripts/rt1170-vsync-report-README.md),
[latch](../scripts/rt1170-latch-report-README.md),
[LCDIFv2](../scripts/rt1170-lcdifv2-report-README.md),
[underflow](../scripts/rt1170-elcdif-underflow-report-README.md)). For all four,
a run that ended `status=ok` does not by itself mean that a result was found.

Before quoting a figure from the latch or the eLCDIF underflow log, compare the
log with [what those two probes should show](rt1170-latch-expectation.md). Its
main rules:

- Latch probe: follow its section 7, in that order.
- Quote no `g` if `g`, `LATCH-CUR`, `disagree`, the set-up writes and
  `latch_frames` (with `clean_ns`) do not all point to the same latch instant.
- Keep the raw latch log: `LATCH-CUR` and `vsync_after_done` are not in the
  report.
- Underflow probe: read `latch_frames` together with `clean_ns`. A short clean can
  give 1 frame even when the copy comes after the frame-done flag.
- Compare its number of cases and of `display_write` calls with the page's
  section 5.1. The expected number of calls depends on the latch instant, which
  comes from `g`; do not use it to choose the instant.

Event-delay ([report script](../scripts/rt1170-event-delay-report-README.md);
the session's page is `docs/rt1170-event-delay.md`):

```sh
python3 -I scripts/rt1170-event-delay-report.py --date DAY "$OUT/event-delay.log" > "$OUT/event-delay.md"
```

Its times count from the frame-done handler, not from the latch; the
[app's README](../tests/board/rt1170_event_delay/README.md#what-part-of-d-this-measures)
says how to add the offset, and how not to count it twice.

Before quoting a figure, compare the log with
[what the app should show](rt1170-event-delay-expectation.md). In particular:

- First take `cycles_median` of `frame_interval` modulo 996000. Within 1660 of 0
  or of 996000, or close to a third or a half, the `poll` waits can cover only
  part of their range: run again with another
  `CONFIG_EVENT_DELAY_POLL_PERIOD_US` (its section 5.3).
- `late` above 0: do not use that case for `d` (its section 7).

### 7g. Checks against the expected bounds

**Read the log's `CACHE` line first: neither bounds script reads it.** A run with
a cache off can look plausible.

```sh
grep -a 'CACHE dcache=' "$OUT/<file>.log"
python3 -I scripts/rt1170-blend-bounds.py "$OUT/blend-bench.log"
python3 -I scripts/rt1170-blend-bounds.py "$OUT/blend-bench-720.log"
python3 -I scripts/rt1170-frame-bounds.py "$OUT/engine-bench.log"
python3 -I scripts/rt1170-frame-bounds.py "$OUT/producer-bench.log"
python3 -I scripts/rt1170-frame-bounds.py "$OUT/frame-bench.log"
```

- [Blend bounds](../scripts/rt1170-blend-bounds-README.md): give it the console
  log, which states the clock. tcm-bench cases have no bound. The RAM image of
  blend-bench has bounds of its own (step 4a).
- [Frame, engine and producer bounds](../scripts/rt1170-frame-bounds-README.md):
  one log per call.
- Exit 1 is a finding to explain, not a failed board. Inside the bounds is
  plausible, not confirmed.

The clock check is in step 6 and the loop check in step 1.

### 7h. Draft the dated blend page

[The draft script](../scripts/rt1170-blend-page-README.md) takes one console log
of blend-bench (not tcm-bench). `--commit` is the commit the image was built
from:

```sh
python3 -I scripts/rt1170-blend-page.py --date DAY --revision <rev> --commit COMMIT \
  "$OUT/blend-bench.log" > "$OUT/page.tmp" && mv "$OUT/page.tmp" docs/rt1170-blend-bench-DAY.md
```

Replace the four `TO FILL` lines, each with its date, then:

```sh
sh scripts/check-no-board-secrets.sh -- docs/rt1170-blend-bench-DAY.md
```

Read the raw log too: the checks match patterns and can miss, for example, an
unlabelled serial number. For a RAM-image log, say on the load path line that it
was the RAM image.

### 7i. Budget scenarios, after the runs

[The scenario script](../scripts/rt1170-budget-scenarios-README.md) takes the
console logs, each with the day of its run; leave out a log you do not have.
The blend log must be of the **720x1280 flash build**, never the RAM image. One
board revision per call, and one day for repeated runs of one app:

```sh
python3 -I scripts/rt1170-budget-scenarios.py \
  --blend "$OUT/blend-bench-720.log" DAY --producer "$OUT/producer-bench.log" DAY \
  --engine "$OUT/engine-bench.log" DAY --frame "$OUT/frame-bench.log" DAY \
  --latch "$OUT/latch-probe.log" DAY --vsync "$OUT/vsync.log" DAY \
  --event-delay "$OUT/event-delay.log" DAY > "$OUT/scenarios.json"
python3 -I scripts/precomposition-budget.py "$OUT/scenarios.json"
```

Read the notes on stderr before quoting a figure. `d` (latch to engine) comes from
the event-delay log and needs the latch log too; without both it stays "not
measured", and no scenario can say `fits`.

A negative `g` means the copy comes after the frame-done flag (at VSYNC or
later). This driver then learns of the latch one period late, and
[the latch page](rt1170-latch-expectation.md) (section 7) puts that period into
`d`. The script does not add it: if the latch can come later than the smallest
`handler_to_engine`, it leaves `d` not measured; otherwise its `d` holds only for
a backend that looks for the latch when the client asks, not in the handler.

### 7j. Largest covered area (optional)

After 7i, [the max-covered script](../scripts/precomposition-max-covered-README.md)
gives how many covered pixels still fit before the next latch. Its input is a
JSON file written by hand: scenarios of the budget script **without `t_blend`**,
each with `frame` (`width`, `height`) and `cost` (`per_pixel`, the measured time
per covered pixel; optionally `per_call`). `scenarios.json` of 7i is not that
input as it stands. Start from
[the example](../scripts/precomposition-max-covered-example.json), whose figures
are not this session's:

```sh
python3 -I scripts/precomposition-max-covered.py "$OUT/max-covered.json"
```

Exit 0: table printed. Exit 1: bad input. Exit 2: usage or read error. Name the
coverage pattern and conditions of the cost in the scenario's `name`; the area
holds for them only. An `upper bound` never says that an area fits.

## 8. Failures

From the [flash path page](rt1170-flash-path.md):

| Seen | Do |
|---|---|
| `vhci-hcd` or `cdc-acm` not found | step 1's module package; if `vhci-hcd` is still missing, report it (step 2, check 4) |
| pyOCD waits for ever | stop it; give `-W` |
| Name does not resolve, port unreachable or no device listed | stop and report which (step 2) |
| `No connected debug probes` | check the attach (step 2), then udev rule or root |
| `--skip-rebuild` rejected | the option is `--no-rebuild` |
| `west flash -r probe-rs`: runner not supported | there is no west form; call probe-rs directly |
| `required program LinkServer not found` | LinkServer needs an NXP login; use pyOCD |
| App does not start after `pyocd flash` or `pyocd reset` | power-cycle |
| Header line missing | power-cycle, attach, capture again (step 6); if the attach keeps taking more than 45 s, report it |
| A debugger connected before the done line | discard the run; power-cycle and capture again |
| The flash step fails | note SW1's position and the silicon revision, then try probe-rs (`download --verify`, same algorithm, so it may fail the same way), then power-cycle as in step 5 |
| SW1 is not where flashing needs it | it cannot be moved remotely; record it and report |
| Image above 16 MiB | the tools cover only the first 16 MiB; do not flash it |
| Tempted to chip-erase | do not, on revision B above all: it is expected to erase the whole part |
| About to `west flash` a `_ram` build | do not; load it as in step 4 |

## 9. Leaving the board

All **not run on a board**.

1. Stop captures and pyOCD or probe-rs processes.
2. Power-cycle once more, to clear what pyOCD left in RAM and registers
   (inferred).
3. Detach: `sudo usbip port`, then `sudo usbip detach -p <vhci-port>`.

State left (inferred): the board is powered, and its flash holds the last image
flashed, which starts at every power-on. The earlier flash content is not
restored unless it is written back (step 3a). A RAM image is gone after the
power cycle. Record in the session's page which image is in flash.
