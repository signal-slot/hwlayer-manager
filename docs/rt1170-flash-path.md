# Flashing and resetting the RT1170 EVKB cm7 from a task machine

Date: 2026-12-30. Host preparation only. **No board was used:** nothing was
attached, flashed, reset or read, and no USB/IP server was contacted.

**Portability and timing evidence only.** Nothing here counts toward M1 to M3,
and it does not choose the M3-06 third target; that choice stays with the owner.

Tags: `observed 2026-12-30` = a command run in the task machine on that date;
`read from source` = the cited file or URL says it; `inferred` = reasoned, not
seen. Every board command below is marked **not run on a board**.

Paths: `Z/` is the Zephyr v4.5.0 tree (`$ZEPHYR_BASE`), `B/` is
`Z/boards/nxp/mimxrt1170_evk/`, `P/` is the `pyocd` package of
[pyOCD v0.47.0](https://github.com/pyocd/pyOCD/tree/v0.47.0/pyocd), `R/` is
[probe-rs v0.32.0](https://github.com/probe-rs/probe-rs/tree/v0.32.0).

## Summary

- **USB/IP:** the command and sudo are there; `vhci-hcd` is not. It is in the
  Ubuntu package `linux-modules-extra-$(uname -r)`, which apt offers for the
  running kernel. The console driver `cdc-acm` is missing too and is in the same
  package. The package was unpacked and inspected, not installed or loaded.
- **Tool to use first:** pyOCD 0.47.0. It installs without a licence step and
  knows `mimxrt1170_cm7`. probe-rs 0.32.0 is a second tool with the same flash
  algorithm and a more useful reset. LinkServer is blocked by an NXP login.
- **Flash coverage:** both usable tools declare 16 MiB at `0x30000000`. That is
  all of revision A's flash and the first 16 MiB of revision B's 64 MiB.
- **After pyOCD flashes, power-cycle the board.** pyOCD's own reset is expected
  to leave the core in the boot ROM (section 4).
- **RAM-only image:** `rt1170_blend_check` builds for internal RAM without an
  app change. Load it with `pyocd commander`, **never with `west flash`**, which
  would write it to the boot flash (section 5).

## 1. Board revision

| Fact | Tag |
|---|---|
| Zephyr supports "the initial revision of this EVK, as well as rev EVKB" (`B/doc/index.rst:8-9`) | read from source |
| Revision `A` maps to LinkServer's `MIMXRT1170-EVK`, `B` to `MIMXRT1170-EVKB` (`B/board.cmake:12-16`); the default is `B` (`B/board.yml:7-12`) | read from source |
| The EVKB's on-board probe is MCU-Link with CMSIS-DAP, the EVK's is OpenSDA DAPLink (`B/doc/index.rst:310-311`) | read from source |
| So a MIMXRT1170-EVKB is `mimxrt1170_evk@B/mimxrt1176/cm7` | inferred |
| Which board the farm has | not observed; the board session checks it |

Board settings, all read from source (`B/doc/index.rst`): the EVKB probe USB
port is J86 (`:355`), JP2 stays open for the console (`:350`), and the console
is 115200 8N1 (`:361-364`). The page flashes with SW1 at `0001b` (`:371`), then
powers off, sets SW1 to `0010b` and powers on to boot from flash (`:378-380`).
Whether flashing also works with SW1 left at `0010b` is not known. It matters,
because nobody can move SW1 in a remote session.

## 2. USB/IP in the task machine

All `observed 2026-12-30`, kernel `6.8.0-147-generic`, Ubuntu 24.04.5:

| Check | Command | Result |
|---|---|---|
| Command | `which usbip`; `usbip version` | `/usr/bin/usbip`, `usbip-utils 2.0` (package `linux-tools-common`) |
| sudo | `sudo -n true` | works without a password |
| Module | `modinfo vhci-hcd` | `Module vhci-hcd not found` |
| Built in | `grep -i usbip /lib/modules/$(uname -r)/modules.builtin` | no match: absent, not built in |
| Kernel config | `grep USBIP /boot/config-$(uname -r)` | `CONFIG_USBIP_VHCI_HCD=m`, `CONFIG_USBIP_CORE=m` |
| Console driver | `modinfo cdc-acm` | not found (`CONFIG_USB_ACM=m`) |
| HID driver | `find /lib/modules -name 'usbhid*'` | present; `CONFIG_HIDRAW=y` |
| Package | `apt-cache policy linux-modules-extra-$(uname -r)` | candidate `6.8.0-147.147`, the version of the installed kernel package; not installed |
| Dry run | `apt-get -s install linux-modules-extra-$(uname -r)` | 2 new packages (with `wireless-regdb`), 0 upgraded, 0 removed |

The package was downloaded with `apt-get download` (114 MB) and unpacked with
`dpkg-deb -x` into `$TMPDIR`. It holds `usbip-core`, `vhci-hcd` and `cdc-acm`.
The two USB/IP modules' vermagic is `6.8.0-147-generic SMP preempt mod_unload
modversions`, the running kernel's release. Kernel lockdown is `none`
(`observed 2026-12-30`). They should therefore load (inferred; loading was not
tried, because this item changes neither the image nor the kernel).

**So this machine cannot attach a USB/IP device as it is.** The image lacks
`linux-modules-extra-$(uname -r)`. Two ways to get it:

- in the image: install the package for the kernel the machine boots;
- in the session's own machine, **not run**:

```sh
sudo apt-get install -y "linux-modules-extra-$(uname -r)"
sudo modprobe vhci-hcd
sudo modprobe cdc-acm
```

Attaching then follows the farm's access route, which is not written here. The
probe's USB node needs a udev rule or root (inferred; probe-rs prints the same
hint when it finds no probe).

## 3. Flash tools

`which pyocd LinkServer probe-rs openocd JLinkExe` found none of them, and
`/opt/zephyr-venv/bin` has no pyocd (`observed 2026-12-30`). Zephyr configures
the runners linkserver (default), jlink and pyocd for this board
(`B/board.cmake:8-18,32-34`, read from source).

| Tool | Version | Obtainable without login or click-through | Knows the cm7 |
|---|---|---|---|
| pyOCD | 0.47.0, Apache 2.0 | yes, PyPI | yes, `mimxrt1170_cm7` built in |
| probe-rs | 0.32.0, MIT or Apache 2.0 | yes, GitHub release | yes, `MIMXRT1170` (`MIMXRT1176` is not a known name) |
| LinkServer | 26.5.59 named in its [readme](https://mcuxpresso.nxp.com/linkserver/latest/Readme.html) | **no** | yes, by its documentation |

NXP does "not test or support the pyOCD runner" (`B/doc/index.rst:339-340`,
read from source).

### Install commands that were run (`observed 2026-12-30`)

pyOCD (the first install was unpinned and resolved to 0.47.0; this is the
pinned form):

```sh
python3 -m venv "$CONNECTED_DEPS_DIR/pyocd/venv"
"$CONNECTED_DEPS_DIR/pyocd/venv/bin/pip" install pyocd==0.47.0
"$CONNECTED_DEPS_DIR/pyocd/venv/bin/pyocd" --version          # 0.47.0
"$CONNECTED_DEPS_DIR/pyocd/venv/bin/pyocd" list --targets     # lists mimxrt1170_cm7
```

SHA-256 of the wheel:
`9a24e2b78c375107d6214bf91a4618efd2533a9bebcac4d924024485961de4d5`.

probe-rs:

```sh
mkdir -p "$CONNECTED_DEPS_DIR/probe-rs/dl" "$CONNECTED_DEPS_DIR/probe-rs/v0.32.0"
cd "$CONNECTED_DEPS_DIR/probe-rs/dl"
curl -sLO https://github.com/probe-rs/probe-rs/releases/download/v0.32.0/probe-rs-tools-x86_64-unknown-linux-gnu.tar.xz
sha256sum probe-rs-tools-x86_64-unknown-linux-gnu.tar.xz
tar -xJf probe-rs-tools-x86_64-unknown-linux-gnu.tar.xz -C ../v0.32.0 --strip-components=1
../v0.32.0/probe-rs chip info MIMXRT1170
```

SHA-256, equal to the digest the release lists:
`c2ccc46049e52a5d403ef212078cd637ecda55b662708327960558f83e851ff5`.

`$CONNECTED_DEPS_DIR` is per machine: a session on another machine repeats the
install.

### What blocks LinkServer

Its [product page](https://www.nxp.com/linkserver) links the Linux installer as
a download of type `license`. Following that link without an account ends at
NXP's sign-in page (`observed 2026-12-30`). Nothing was accepted and no account
was made, so the installer's own terms were not seen. A person with an NXP
account would have to get it.

### Boot flash against the flash algorithm

| | Revision A | Revision B | Source (read from source) |
|---|---|---|---|
| Part | IS25WP128 | W25Q512NWEIQ | `B/doc/index.rst:91,95` |
| Node | `is25wp128` | `w25q512nw` | `B/mimxrt1170_evk.dtsi:294`; `B/mimxrt1170_evk_mimxrt1176_cm7_B.overlay:37` |
| JEDEC id | 9d 70 18 | ef 60 20 | `.dtsi:288`; `_B.overlay:32` |
| Address, size | `0x30000000`, 16 MiB | `0x30000000`, 64 MiB | `.dtsi:292`; `_B.overlay:33` |
| Erase block | 4 KiB | 4 KiB | `.dtsi:297`; `_B.overlay:40` |

| Tool | Region | Sector, page | Source (read from source) |
|---|---|---|---|
| pyOCD | `0x30000000`, 16 MiB | 4 KiB, 256 B | `P/target/builtin/target_MIMXRT1176xxxxx.py:792-793` |
| probe-rs | `0x30000000` to `0x31000000`, 16 MiB | 4 KiB, 256 B | `R/probe-rs/targets/MIMXRT1170.yaml:36-40,57-67` |

- The two algorithms are the same code: the 10992 instruction bytes of
  probe-rs equal pyOCD's after its 32-byte header (`observed 2026-12-30`).
- Neither names a flash part in its target file. Disassembling pyOCD's blob
  shows that its init passes the option word `0xC0000007` to the boot ROM's
  `get_config` for FlexSPI instance 1, then calls the ROM's init, erase and
  program functions (`observed 2026-12-30`). The option's fields are tag `0xC`
  and device type 0
  (`hal_nxp`, `MIMXRT1176/drivers/romapi/fsl_romapi.h:127-143`); type 0 is
  "ReadSFDP_SDR" in the MCXA577 header of the same tree
  (`fsl_flexspi_nor_flash.h:127`). So the ROM reads the part's own SFDP table,
  and both parts should work (inferred; **not shown for either part**).
- Coverage: revision A in full; revision B only `0x30000000` to `0x30FFFFFF`.
  A Zephyr hello for revision B uses 43888 bytes from `0x30000000`
  (`observed 2026-12-30`), and `slot0` and `slot1` end at 14.1 MiB
  (`_B.overlay:62-72`), so the apps fit. An image above 16 MiB does not.
- Do not use chip erase on revision B. It goes to the ROM's erase-all, which
  covers the whole part, not just the 16 MiB region (inferred).
- NXP's device pack `MIMXRT1176_DFP` 26.12.00 lists a 64 MiB algorithm
  (`MIMXRT117x_64MB_QuadSPI_4KB_SEC.FLM`,
  [pack description](https://mcuxpresso.nxp.com/cmsis_pack/repo/NXP.MIMXRT1176_DFP.pdsc),
  read from source). **Do not fetch the pack without the owner's decision:** its
  licence says that downloading it is acceptance. It was downloaded once here
  before that text was read, and deleted; nothing from it is used.

## 4. Flash, reset, read

`PYOCD="$CONNECTED_DEPS_DIR/pyocd/venv/bin/pyocd"` and
`PROBERS="$CONNECTED_DEPS_DIR/probe-rs/v0.32.0/probe-rs"`; `<build>` is a build
directory for `mimxrt1170_evk@B/mimxrt1176/cm7`.

Give pyOCD `-W`. Without it, it waits for a probe for ever.

### pyOCD: all not run on a board

```sh
# flash, through west (not run on a board)
west flash -d <build> --no-rebuild -r pyocd --pyocd "$PYOCD" --tool-opt=-W
# the same, directly (not run on a board)
"$PYOCD" flash -W -t mimxrt1170_cm7 -e sector -a 0x30000000 <build>/zephyr/zephyr.bin
# reset (not run on a board; see below, a power cycle is preferred)
west reset -d <build> -r pyocd --pyocd "$PYOCD" --tool-opt=-W
"$PYOCD" reset -W -t mimxrt1170_cm7
# read a word: the flash config tag, expect 42464346 (not run on a board)
"$PYOCD" commander -W -t mimxrt1170_cm7 -M attach -c 'read32 0x30000400 4'
```

Without a probe, the west flash and reset forms print the direct commands and stop at
"No connected debug probes" (`observed 2026-12-30`), so the west wiring is
checked up to the probe. `--no-rebuild` is the correct option name;
`--skip-rebuild` is rejected.

**pyOCD's default reset probably does not start the app.**

- pyOCD resets this target's core with VECTRESET
  (`target_MIMXRT1176xxxxx.py:847`, `P/coresight/cortex_m.py:925-927`).
- On every connect it writes a "trap" vector at `0x2001FF00` whose reset address
  is `0x223105`, and points the cm7's initial vector register at it
  (`target_MIMXRT1176xxxxx.py:822-826,833-843`).
- probe-rs names `0x223104` as the address where the boot ROM of revision A
  silicon spins after a debugger reset, and `0x2231FC` for revision B silicon
  (`R/probe-rs/src/vendor/nxp/sequences/nxp_armv7m.rs:348-361`). All read from
  source.
- So after `pyocd flash` or `pyocd reset` the core is expected to sit in the
  ROM (inferred). On revision B silicon that address is not the spin address,
  so the behaviour is unknown.

A power cycle clears this and boots the image through the ROM, which also sets
up SDRAM. It is the reset to use after pyOCD. The probe is on the same board,
so the USB/IP attachment and the console are likely to drop and need attaching
again (inferred). A capture that must start at reset has to allow for that.

**Connecting writes to memory.** Each pyOCD connect, a plain read included,
also writes 8 bytes at `0x20250000` (OCRAM1) and 8 at `0x2001FF00` (DTCM), and
releases the cm4 (`:810-843`, read from source). `rt1170_blend_bench` keeps its
OCRAM destination, 256 KiB from `0x20240000`, across the first address. Do not
connect pyOCD while a bench or check runs.

### probe-rs: all not run on a board

```sh
# flash (not run on a board)
"$PROBERS" download --non-interactive --chip MIMXRT1170 --verify <build>/zephyr/zephyr.elf
# reset and run the flash image (not run on a board)
"$PROBERS" reset --non-interactive --chip MIMXRT1170
# read four words (not run on a board)
"$PROBERS" read --non-interactive --chip MIMXRT1170 b32 0x30000400 4
```

There is no west form: `west flash -r probe-rs` stops with "does not support
runner probe-rs" (`observed 2026-12-30`).

Its reset is a SYSRESETREQ. It then expects the ROM at one of the two spin
addresses, takes the entry point from the image's IVT at `0x30001000` and starts
it (`nxp_armv7m.rs:366-427,464-573`, read from source). The Zephyr image has a
matching IVT: header `0x412000D1`, entry `0x300036B9` for the hello
(`observed 2026-12-30`). So `probe-rs reset` should start a flashed app without
a power cycle (inferred). Whether the ROM has applied the XMCD, and so SDRAM,
on that path is not known; if an app stops early, power-cycle.

### LinkServer: blocked, not run at all

```sh
west flash -d <build> --no-rebuild -r linkserver        # not run on a board
LinkServer reset --probe '#1' MIMXRT1176xxxxx:MIMXRT1170-EVKB   # not run on a board
LinkServer gdbserver MIMXRT1176xxxxx:MIMXRT1170-EVKB -c cm7     # then in gdb: x/4xw 0x30000400; not run on a board
```

The device string is from `B/board.cmake:15`, the reset and gdbserver forms from
the readme (read from source). In this machine the west form stops at "required
program LinkServer not found" (`observed 2026-12-30`).

## 5. Fallback that writes no flash

**Built.** `tests/board/rt1170_blend_check` links into internal RAM with the
committed [`ram.overlay`](../tests/board/rt1170_blend_check/ram.overlay) and
[`ram.conf`](../tests/board/rt1170_blend_check/ram.conf); the app's code is
unchanged.

The build command of
[the app's README](../tests/board/rt1170_blend_check/README.md#ram-image-writes-no-flash),
from `$ZEPHYR_WORKSPACE`, for revision `B` (`@A` for revision `A`); exit 0 for
both (`observed 2026-12-30`, host build):

```sh
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_blend_check_ram \
  <repo>/tests/board/rt1170_blend_check -- \
  -DEXTRA_DTC_OVERLAY_FILE=<repo>/tests/board/rt1170_blend_check/ram.overlay \
  -DEXTRA_CONF_FILE=<repo>/tests/board/rt1170_blend_check/ram.conf
```

| Region | Used | Holds |
|---|---|---|
| ITCM `0x00000000` | 52852 B of 256 KiB (revision B; revision A is 52656 B, `observed 2026-12-30`, host build) | code, constants, initial data (the linker calls it FLASH) |
| OCRAM `0x20200000` | 53376 B of 256 KiB | data, bss, stacks, and the app's "SDRAM" buffers |
| DTCM | 41216 B | the app's `.dtcm` buffers |
| OCRAM1, OCRAM2 | 20480 B, 20736 B | the app's `.ocram` buffers |
| SDRAM | 0 B | nothing |

Every loadable segment lies in ITCM, `0x0` to `0xCE73`, which pyOCD's memory map
treats as writable RAM. In the revision B build of that day the first two words
were SP `0x20202F00` and reset `0x00000E21` (both `observed 2026-12-30`); do not
load another build with them.

Why each setting (read from source unless marked):

- `zephyr,sram = &ocram`: `0x20200000` is the cm7's view of the cm4's TCM, which
  this app does not use. OCRAM1, OCRAM2 and DTCM already hold its buffers.
- Boot header off: the ROM does not load this image, so the FCB, IVT and XMCD
  serve no purpose, and the code then starts at ITCM offset 0.
- `sdram0` disabled: the board's MPU table maps SDRAM as cacheable while the
  node is enabled (`Z/boards/nxp/common/mpu/rt11xx_cm7_mpu_regions.c:181-184`).
  Disabled, the linked image has no SDRAM entry (`observed 2026-12-30`), so a
  stray access faults instead of reaching an uninitialised controller.
- `CONFIG_INIT_ARCH_HW_AT_BOOT`: resets core state at boot; its help text names
  images loaded by a debugger (`Z/arch/Kconfig:831-843`).

### Loading it: not run on a board

```sh
"$PYOCD" commander -W -t mimxrt1170_cm7 \
  -c 'reset halt' \
  -c "load <build>/rt1170_blend_check_ram/zephyr/zephyr.elf" \
  -c 'wreg sp <SP>' -c 'wreg pc <PC>' -c 'go'
```

`<SP>` and `<PC>` are the first two words of the `zephyr.bin` of the build you
load. That file starts with the vector table: word 0 is the initial SP, word 1
the PC (the reset handler).

```sh
xxd -e -l 8 <build>/rt1170_blend_check_ram/zephyr/zephyr.bin
# 00000000: <SP> <PC>   (write each with 0x in front)
```

They can change with every build. Zephyr
sets its own vector table address at start
(`Z/arch/arm/core/cortex_m/prep_c.c:58-66`, read from source). Do not reset after
the load, because that leaves the image.

- **Do not run `west flash` on this build.** For it west prints
  `pyocd flash -e sector -t mimxrt1170_cm7 ... zephyr.bin` with no `-a`
  (`observed 2026-12-30`), because address 0 is dropped
  (`Z/scripts/west_commands/runners/pyocd.py:38`). pyOCD then uses the start of
  boot memory, `0x30000000` (`P/flash/file_programmer.py:205-212`). It would
  overwrite the board's flash image.
- probe-rs is not a route for this image: it recognises a RAM image by a section
  named `.vector_table` (`R/probe-rs/src/flashing/loader.rs:215-232,528-538`),
  which Zephyr does not use (inferred).
- The 256 KiB ITCM and DTCM sizes are what the devicetree states. The real
  split comes from the board's fuses (inferred).

### SDRAM

The XMCD in the flash image's boot header is what makes the ROM set up SDRAM
([memory page, section 5](rt1170-cm7-memory-source.md)). An image loaded by the
probe carries none, and nothing in this build initialises the controller, so
**SDRAM must be treated as absent**. Consequences:

- `rt1170_blend_check` still runs all its cases, but cases without a suffix,
  which its README calls SDRAM, are in OCRAM here. A log of this image must say so.
- `rt1170_blend_bench` has a RAM image of its own, with its on-chip cases only:
  [RAM-IMAGE.md](../tests/board/rt1170_blend_bench/RAM-IMAGE.md). Its large
  cases need SDRAM and are left out.
- `rt1170_mem_bench` needs SDRAM for its large buffers, so this configuration
  does not suit it.
- SDRAM may still work if a flash image with an XMCD booted since power-on and
  only the core was reset (inferred). Do not rely on it.

## 6. Order for the first board session (inferred)

1. Install the module package, load both modules, attach the probe.
2. `pyocd list`, then the flash-tag read of section 4. This writes no flash, but
   it does write the trap words.
3. Load the RAM image and look for `CHECK-DONE` on the console. This proves the
   probe, core and console without touching the flash.
4. Flash a hello with pyOCD, power-cycle, attach again, read the console.
5. If the flash step fails, note SW1's position and the silicon revision before
   trying probe-rs. Both tools use the same algorithm, so a failure inside the
   algorithm will probably repeat.
