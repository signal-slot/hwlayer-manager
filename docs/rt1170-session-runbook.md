# RT1170 EVK(B) cm7 board session runbook

**Portability and timing evidence only.** Nothing from these sessions counts
toward M1 to M3. The choice of the M3-06 third target is the owner's decision.

Date: 2026-12-30. **No board command on this page has been run on a board**;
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
sh "$REPO/scripts/rt1170-log-pipeline.test.sh"    # synthetic logs through every log tool
sh "$REPO/scripts/build-rt1170-apps.sh" --out "$BUILD/apps"    # every app, revisions A and B
```

[The build script](../scripts/build-rt1170-apps-README.md) leaves
`$BUILD/apps/<app>_<rev>` for each app. It does not build the 720x1280 bench,
the `rk055hdmipi4m` shield or the RAM image; those are built as in steps 7
and 4.

**Boot delay.** All five apps set `CONFIG_BOOT_DELAY=45000` in `prj.conf`, but
**only the blend bench waits 45 s**. The others have no effective delay.

| App | How it waits | Before its own first line in `main` |
|---|---|---|
| blend-bench | `CONFIG_BOOT_DELAY`, then `wait_boot_delay()`, called first in `main()`, busy-waits until 45000 ms of uptime | 45 s of uptime |
| blend-check (flash and RAM builds) | `CONFIG_BOOT_DELAY` only | about 1.88 s of waiting (inferred) |
| mem-bench | `CONFIG_BOOT_DELAY` only | about 1.88 s of waiting (inferred) |
| sync-bench | `CONFIG_BOOT_DELAY` only | about 1.88 s of waiting (inferred) |
| vsync-probe | `CONFIG_BOOT_DELAY` only | about 1.88 s of waiting (inferred); `VSYNC-BOOT` comes before it |

- `CONFIG_BOOT_DELAY` is one `k_busy_wait` before `main`
  (`lib/os/boot_banner.c` of Zephyr v4.5.0, read from source). In these cm7
  builds it multiplies 45000000 us by 996 cycles/us in 32 bits, which wraps to
  about 1.88 s at 996 MHz (inferred from the source and the built images; not
  measured on the board). A larger `CONFIG_BOOT_DELAY` does not give 45 s: no
  value gives more than about 4.3 s on this clock (inferred).
- Where an app's README says that it busy-waits 45 s before `main`, that does
  not hold for the four apps without `wait_boot_delay()` (inferred).

On the console, with each line's text from the source (**not seen on a board**):

1. `VSYNC-BOOT ...` (vsync-probe only), and any errors its display drivers
   print while they start.
2. `***** delaying boot 45000ms (per build configuration) *****`
3. About 1.9 s of silence (inferred).
4. `*** Booting Zephyr OS build v4.5.0 (delayed boot 45000ms) ***`. Both lines
   say 45000ms whatever the wait really is.
5. blend-bench: silence until 45 s of uptime, then `BENCH-INFO`. The other
   apps: their output at once.

After a power cycle the console probably attaches too late for lines 1 to 4
(inferred). To see which apps have the wait in `main` (**host only**):

```sh
grep -l wait_boot_delay "$REPO"/tests/board/rt1170_*/src/main.c
```

## 2. Attach the probe

**Not run on a board.**

```sh
usbip list -r <usbip-host>
sudo usbip attach -r <usbip-host> -b <busid>
sudo usbip port            # gives <vhci-port>
"$PYOCD" list
```

The probe and the console are one USB device. Find `SERIAL_DEVICE` among the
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

- **The RAM build does not wait 45 s after `go`.** It has no
  `wait_boot_delay()`, and its built image has the same wrapping wait: about
  1.88 s (inferred; not measured). Expect the delay line, about 1.9 s of
  silence, the banner, then `BLEND-CHECK v1`. The capture is already running
  and there is no power cycle, so the short wait should lose nothing
  (inferred).
- There is no SDRAM in this image: cases without a suffix run in OCRAM. Say so
  wherever this log is used.

## 5. Flash, power-cycle, attach, capture

All **not run on a board**. Do step 3a first. `<build>` is a flash build,
`$BUILD/apps/<app>_<rev>` or one of step 7, never a `_ram` directory.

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

- **blend-bench:** the capture must be running within 45 s of power-on.
- **blend-check, mem-bench, sync-bench, vsync-probe:** they start to print after
  about 1.88 s of waiting (inferred, step 1). Expect to lose the header, and
  possibly the whole output with its done line, which ends the capture as a
  timeout (inferred). Do not read that silence as a hang.

The capture, on the board's console (**not run on a board**):

```sh
python3 -I "$REPO/scripts/board-console-capture.py" --device SERIAL_DEVICE \
  --out "$OUT/<file>.log" --done <PREFIX> --timeout 600
date -u +%Y-%m-%dT%H:%M:%SZ    # right after it exits: the done line's time
```

`<file>` and `<PREFIX>` are in step 7. 600 s is an upper bound chosen for the
blend bench, not a measured time.

**If the header line is missing, power-cycle and try again**: attach, and
capture into a new file. The same way gives a repeat. For the four apps without
an effective delay, another try is not expected to help unless the attach takes
less than the wait (inferred): record the loss and report it.

**Clock check.** Note the host time of the header line and of the done line.
For the header line, run this in a second shell, started just before the
capture (stop it with Ctrl-C):

```sh
tail -F "$OUT/<file>.log" 2>/dev/null |
  while IFS= read -r line; do printf '%s %s\n' "$(date -u +%H:%M:%S.%3N)" "$line"; done
```

Record both times with the results. Their difference is the run's length by the
host's clock, to set against the times the app reports.

| App | Header line starts with | A log that misses its first lines |
|---|---|---|
| hello | see its README | see its README |
| blend-check | `BLEND-CHECK v1` | the last line still gives the app's own verdict, but the header and some `CHECK` lines are missing: rerun |
| blend-bench | `BENCH-INFO app=` | without `PRECOMPOSE-BENCH`, `extract.sh` refuses; without the earlier `BENCH-INFO`, `CLOCK`, `CACHE` or `DWT` lines, the report script refuses; missing `BENCH` lines fail the summary's count: rerun |
| mem-bench | `MEM-BENCH v1` | `summary.py` refuses: rerun |
| sync-bench | `SYNC-BENCH v1` | the same: rerun |
| vsync-probe | `VSYNC-BOOT` | `VSYNC-BOOT` alone may be lost. Without `VSYNC-PROBE` or the `VSYNC-INFO` lines the run's facts are missing: rerun |

Capture exit codes: 0 `status=ok`; 1 another status; 2 timeout, lost port or
setup error. An existing `--out` file is refused; keep failed logs and use a new
name.

## 7. Apps

Step 1's build script has built most targets. To build one by hand, from
`$ZEPHYR_WORKSPACE` (**host only**):

```sh
west build -p always -b mimxrt1170_evk@<rev>/mimxrt1176/cm7 -d "$BUILD/apps/<app>_<rev>" "$REPO/tests/board/<app>"
```

Run the host commands from `$REPO`. `DATE` is the `date -u` value of step 6.

| App (session) | Build target and options | Done line | Expected | Host command for the result | Output files in `$OUT` |
|---|---|---|---|---|---|
| hello | not in this tree yet: `tests/board/rt1170_hello` is being written | expected `HELLO-DONE status=ok`; see its README | see its README | see its README | see its README |
| [rt1170_blend_check](../tests/board/rt1170_blend_check/README.md), RAM (first) | `@<rev>`, plus step 4's extras, `_ram` directory | `CHECK-DONE status=ok cases=58 failed=0` | 58 | `grep -c 'CHECK case=' "$OUT/blend-check-ram.log"` | `blend-check-ram.log` |
| [rt1170_blend_check](../tests/board/rt1170_blend_check/README.md), flash (probes) | `@<rev>` | `CHECK-DONE status=ok cases=58 failed=0` | 58 | `grep -c 'CHECK case=' "$OUT/blend-check.log"` | `blend-check.log` |
| [rt1170_blend_bench](../tests/board/rt1170_blend_bench/README.md) (bench) | `@<rev>` (1920x1080) | `BENCH-DONE status=ok errors=0`, after `BENCH-END cases=45` | 45 | `sh tests/board/rt1170_blend_bench/host/extract.sh "$OUT/blend-bench.log" DATE > "$OUT/blend-bench.v1.log"`, then `python3 -I scripts/precompose-bench-summary.py "$OUT/blend-bench.v1.log"` and [`python3 -I scripts/rt1170-blend-bench-report.py "$OUT/blend-bench.log"`](../scripts/rt1170-blend-bench-report-README.md) | `blend-bench.log`, `blend-bench.v1.log` |
| the same, five repeats | the same image | the same, each run | 45 each | `extract.sh` per run, then [`python3 -I scripts/precompose-bench-runs.py`](../scripts/precompose-bench-runs-README.md) `"$OUT"/blend-bench-run?.v1.log` | `blend-bench-run1..5.log`, `.v1.log` |
| the same, 720x1280 (repeats) | `@<rev>`, `-- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y`, own build directory | the same | 45 | as the bench row | `blend-bench-720.log`, `.v1.log` |
| [rt1170_mem_bench](../tests/board/rt1170_mem_bench/README.md) (probes) | `@<rev>` | `MEM-DONE status=ok cases=40 errors=0` | 40 | `python3 -I tests/board/rt1170_mem_bench/host/summary.py "$OUT/mem-bench.log"`; with the bench log, [`python3 -I scripts/rt1170-blend-vs-memory.py "$OUT/blend-bench.log" "$OUT/mem-bench.log"`](../scripts/rt1170-blend-vs-memory-README.md) | `mem-bench.log` |
| [rt1170_vsync_probe](../tests/board/rt1170_vsync_probe/README.md) (probes) | `@<rev>`, `--shield rk055hdmipi4ma0` or `rk055hdmipi4m` by the panel's label | `VSYNC-DONE status=ok` | no case count; `VSYNC intervals=600` | read the `VSYNC` and `VSYNC-NEAREST` lines; check the pattern on the camera | `vsync.log` |
| [rt1170_sync_bench](../tests/board/rt1170_sync_bench/README.md) (sync) | `@<rev>` | `SYNC-DONE status=ok cases=8 errors=0` | 8 | `python3 -I tests/board/rt1170_sync_bench/host/summary.py "$OUT/sync-bench.log"` | `sync-bench.log` |

The `--done` prefix is the first word of the done line. The hello app should
wait 45 s as the blend bench does and end with a done line such as
`HELLO-DONE status=ok`; if it does not, say so in the session's page. Each
flashed app goes through steps 5 and 6. Do not connect a debugger before the
done line (step 5); a pyOCD connect also writes into OCRAM1, which the apps
use.

## 8. Failures

From the [flash path page](rt1170-flash-path.md):

| Seen | Do |
|---|---|
| `vhci-hcd` or `cdc-acm` not found | step 1's module package |
| pyOCD waits for ever | stop it; give `-W` |
| `No connected debug probes` | check the attach (step 2), then udev rule or root |
| `--skip-rebuild` rejected | the option is `--no-rebuild` |
| `west flash -r probe-rs`: runner not supported | there is no west form; call probe-rs directly |
| `required program LinkServer not found` | LinkServer needs an NXP login; use pyOCD |
| App does not start after `pyocd flash` or `pyocd reset` | power-cycle |
| Header line missing | power-cycle, attach, capture again (step 6); for an app without an effective delay (step 1), report it |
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
