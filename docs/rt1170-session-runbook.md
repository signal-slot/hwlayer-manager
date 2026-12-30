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

Install probe-rs 0.32.0 too (step 6 uses its reset), with the commands and
SHA-256 check of
[flash path, section 3](rt1170-flash-path.md#install-commands-that-were-run-observed-2026-12-30).

Build the images before attaching, from `$ZEPHYR_WORKSPACE`. Targets and
options are in step 7; the RAM image of step 4 needs the two extra files of
[flash path, section 5](rt1170-flash-path.md#5-fallback-that-writes-no-flash).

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

## 4. RAM-only blend-check first (writes no flash)

Build as in
[flash path, section 5](rt1170-flash-path.md#5-fallback-that-writes-no-flash)
into `$BUILD/ram`. Take SP and PC from this build:

```sh
xxd -e -l 8 "$BUILD/ram/zephyr/zephyr.bin"    # first word SP, second PC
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
  -c "load $BUILD/ram/zephyr/zephyr.elf" \
  -c 'wreg sp <SP>' -c 'wreg pc <PC>' -c 'go'
```

- **Never `west flash` this build.** It would overwrite the boot flash.
- There is no SDRAM in this image: cases without a suffix run in OCRAM. Say so
  wherever this log is used.

## 5. Flash, power-cycle, attach again

All **not run on a board**. `<build>` is a flash build of step 7, never
`$BUILD/ram`.

```sh
west flash -d <build> --no-rebuild -r pyocd --pyocd "$PYOCD" --tool-opt=-W
```

Then power-cycle the board with the farm's power control (pyOCD's own reset is
expected to leave the core in the boot ROM, inferred). Then:

```sh
sudo usbip port                      # an old entry may remain
sudo usbip detach -p <vhci-port>     # if it does
sudo usbip attach -r <usbip-host> -b <busid>
```

`<busid>` and `SERIAL_DEVICE` may differ after the power cycle; check both.

## 6. Capture

The image starts by itself at power-on. The power cycle is expected to drop the
console with the probe (inferred), and each app prints its run once, so the
first output is likely to be gone before the console is back. Ways out:

**A. Reset again with probe-rs (default; inferred).** It asks for a system
reset and starts the image from flash, with USB left attached. After step 5,
wait until the console has been quiet, so that the run started by the power
cycle is over and its lines cannot land in the new log. Then start the capture,
wait for `ready: reset the board now`, and run (**not run on a board**):

```sh
"$PROBERS" reset --non-interactive --chip MIMXRT1170
```

The capture, on the board's console (**not run on a board**):

```sh
python3 -I "$REPO/scripts/board-console-capture.py" --device SERIAL_DEVICE \
  --out "$OUT/<file>.log" --done <PREFIX> --timeout 600
date -u +%Y-%m-%dT%H:%M:%SZ    # note it at capture time
```

`<file>` and `<PREFIX>` are in step 7. 600 s is an upper bound chosen for the
blend bench, not a measured time. For a repeat, reset again into a new file.

**B. Delay the app's start (inferred on a board).** Add
`-- -DCONFIG_BOOT_DELAY=30000` to the `west build` command; no app changes.
(`lib/os/boot_banner.c` of Zephyr v4.5.0 busy-waits that long before the banner
and `main`, read from source.) Flash, power-cycle, attach, and start the
capture within the 30 s. The power cycle was the reset, so do nothing at
`ready`. The 30 s is a chosen value; the time to attach is not measured. Note
the option with the results.

**C.** If the console does not drop after all, start the capture before the
power cycle and power-cycle at `ready`.

A log that misses its first lines:

| App | Meaning |
|---|---|
| hello | not known here; see its README |
| blend-check | the last line still gives the app's own verdict, but the header and some `CHECK` lines are missing: rerun |
| blend-bench | without `PRECOMPOSE-BENCH`, `extract.sh` refuses; without the earlier `BENCH-INFO`, `CLOCK`, `CACHE` or `DWT` lines, the report script refuses; missing `BENCH` lines fail the summary's count: rerun |
| mem-bench | the first line is the header; `summary.py` refuses: rerun |
| sync-bench | the same: rerun |
| vsync-probe | `VSYNC-BOOT` alone may be lost. Without `VSYNC-PROBE` or the `VSYNC-INFO` lines the run's facts are missing: rerun |

Capture exit codes: 0 `status=ok`; 1 another status; 2 timeout, lost port or
setup error. An existing `--out` file is refused; keep failed logs and use a new
name.

## 7. Apps

Build from `$ZEPHYR_WORKSPACE` (**host only**):

```sh
west build -p always -b mimxrt1170_evk@<rev>/mimxrt1176/cm7 -d "$BUILD/<app>" "$REPO/tests/board/<app>"
```

Run the host commands from `$REPO`. `DATE` is the `date -u` value of step 6.

| App (session) | Build target and options | Done line | Expected | Host command for the result | Output files in `$OUT` |
|---|---|---|---|---|---|
| hello | not in this tree yet: `tests/board/rt1170_hello` is being written | see its README | see its README | see its README | see its README |
| [rt1170_blend_check](../tests/board/rt1170_blend_check/README.md), RAM (first) | `@<rev>`, plus step 4's extras | `CHECK-DONE status=ok cases=58 failed=0` | 58 | `grep -c 'CHECK case=' "$OUT/blend-check-ram.log"` | `blend-check-ram.log` |
| [rt1170_blend_check](../tests/board/rt1170_blend_check/README.md), flash (probes) | `@<rev>` | `CHECK-DONE status=ok cases=58 failed=0` | 58 | `grep -c 'CHECK case=' "$OUT/blend-check.log"` | `blend-check.log` |
| [rt1170_blend_bench](../tests/board/rt1170_blend_bench/README.md) (bench) | `@<rev>` (1920x1080) | `BENCH-DONE status=ok errors=0`, after `BENCH-END cases=45` | 45 | `sh tests/board/rt1170_blend_bench/host/extract.sh "$OUT/blend-bench.log" DATE > "$OUT/blend-bench.v1.log"`, then `python3 -I scripts/precompose-bench-summary.py "$OUT/blend-bench.v1.log"` and [`python3 -I scripts/rt1170-blend-bench-report.py "$OUT/blend-bench.log"`](../scripts/rt1170-blend-bench-report-README.md) | `blend-bench.log`, `blend-bench.v1.log` |
| the same, five repeats | the same image | the same, each run | 45 each | `extract.sh` per run, then [`python3 -I scripts/precompose-bench-runs.py`](../scripts/precompose-bench-runs-README.md) `"$OUT"/blend-bench-run?.v1.log` | `blend-bench-run1..5.log`, `.v1.log` |
| the same, 720x1280 (repeats) | `@<rev>`, `-- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y`, own build directory | the same | 45 | as the bench row | `blend-bench-720.log`, `.v1.log` |
| [rt1170_mem_bench](../tests/board/rt1170_mem_bench/README.md) (probes) | `@<rev>` | `MEM-DONE status=ok cases=40 errors=0` | 40 | `python3 -I tests/board/rt1170_mem_bench/host/summary.py "$OUT/mem-bench.log"`; with the bench log, [`python3 -I scripts/rt1170-blend-vs-memory.py "$OUT/blend-bench.log" "$OUT/mem-bench.log"`](../scripts/rt1170-blend-vs-memory-README.md) | `mem-bench.log` |
| [rt1170_vsync_probe](../tests/board/rt1170_vsync_probe/README.md) (probes) | `@<rev>`, `--shield rk055hdmipi4ma0` or `rk055hdmipi4m` by the panel's label | `VSYNC-DONE status=ok` | no case count; `VSYNC intervals=600` | read the `VSYNC` and `VSYNC-NEAREST` lines; check the pattern on the camera | `vsync.log` |
| [rt1170_sync_bench](../tests/board/rt1170_sync_bench/README.md) (sync) | `@<rev>` | `SYNC-DONE status=ok cases=8 errors=0` | 8 | `python3 -I tests/board/rt1170_sync_bench/host/summary.py "$OUT/sync-bench.log"` | `sync-bench.log` |

The `--done` prefix is the first word of the done line. Each app goes through
steps 5 and 6. Do not connect pyOCD while a check or bench runs: its connect
writes into OCRAM1, which the apps use.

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
| App stops early after `probe-rs reset` (SDRAM may not be set up) | power-cycle, then way B |
| The flash step fails | note SW1's position and the silicon revision, then try probe-rs (`download --verify`, same algorithm, so it may fail the same way) |
| SW1 is not where flashing needs it | it cannot be moved remotely; record it and report |
| Image above 16 MiB | the tools cover only the first 16 MiB; do not flash it |
| Tempted to chip-erase | do not, on revision B above all: it is expected to erase the whole part |
| About to `west flash` the RAM build | do not; load it as in step 4 |

## 9. Leaving the board

All **not run on a board**.

1. Stop captures and pyOCD or probe-rs processes.
2. Power-cycle once more, to clear what pyOCD left in RAM and registers
   (inferred).
3. Detach: `sudo usbip port`, then `sudo usbip detach -p <vhci-port>`.

State left (inferred): the board is powered, and its flash holds the last image
flashed, which starts at every power-on. The earlier flash content is not
restored. A RAM image is gone after the power cycle. Record in the session's
page which image is in flash.
