# yakogl Recheck 6 against B1 to B5 (2026-12-19)

**Neither AM62P R5F image builds from unpatched yakogl
`b3d5a3c0877be8558d520cf970e16ea9be570087`.** All five static blockers (B1 to
B5) are still present. `tests/board/am62p_r5f_m3_03` stops at configuration on
B1 (its own build guard); `tests/board/am62p_r5f` has no guard, gets past the
application and stops one step later, on B2 inside yakogl's own CMake
(observed, 2026-12-19). B5 is **not** settled in yakogl: the only
implementation of the `yakogl_drv_tisci_*` API is the interrupt-driven one,
and the polling client that yakogl's own comment names for the MCU R5F does
not exist in the tree. Scenes 9 to 12 of M3-03 stay blocked. No device was
used and yakogl was not patched.

## yakogl commit

Observed 2026-12-19: fresh clone of <https://github.com/signal-slot/yakogl>
at `main`, in `$CONNECTED_DEPS_DIR/yakogl-recheck6`:

- commit `b3d5a3c0877be8558d520cf970e16ea9be570087`
- committed 2026-12-18T19:04:32+00:00, "docs: why the GC7000UL line
  interpolation differs from dEQP-GLES3's reference"

`git ls-remote origin main` on the same day returns the same hash, so this is
the tip of `main` and not a stale clone. Recheck 5 was at
`a7e36f79ccabb90450d47326662857ab79f763c2` (2026-12-14). The `8d904911` of
2026-12-18 that triggered this recheck is an ancestor of the commit above, one
commit back (`8d9049114d73`, 2026-12-18T18:10:10+00:00), so nothing between
that observation and the clone changes the result (observed, 2026-12-19).

Size of the change since Recheck 5 (observed, 2026-12-19):

- `git log --oneline a7e36f79..HEAD -- driver | wc -l` -> **52** (505 commits
  over the whole repository).
- `git diff --stat a7e36f79 HEAD -- driver/zephyr driver/rust driver/include
  driver/lib driver/drivers/display` -> **40 files changed, 3676 insertions,
  271 deletions**. The bulk is the PowerVR GPU driver (`driver/rust/src/gpu/`,
  `transfer.rs` +1120, `hwperf.rs` +562, `render.rs` +522), the SN65DSI8x
  bridge and the Cadence DSI host, an OK3572-C board and the record/board
  helpers.
- Of the files that carry B1 to B5, only two have a commit since Recheck 5
  (observed, 2026-12-19): `driver/zephyr/CMakeLists.txt` (3 commits, all
  additions of PowerVR and test-knob feature lines *below* line 185) and
  `driver/rust/include/yakogl_drivers.h` (2 commits, seven added
  `_Static_assert` lines, which pushed the LP64 `#error` down). No commit
  touches `driver/zephyr/Kconfig.am62p`, `driver/rust/src/env.rs`,
  `driver/include/yakogl_drv/tisci_poll.h` or `driver/lib/tisci_zephyr`.

The clone was not modified: `git status --porcelain` is empty before the
builds and empty again after them, and `git rev-parse HEAD` is unchanged
(observed, 2026-12-19).

## Environment (observed, 2026-12-19)

The image has everything the two apps' READMEs ask for; nothing is missing:

| What | Where | Observed |
|---|---|---|
| `ZEPHYR_WORKSPACE` | `/opt/zephyrproject` (`zephyr/`, `modules/`) | present |
| Zephyr | `/opt/zephyrproject/zephyr` | `VERSION` 4.5.0; the build log prints "Zephyr version: 4.5.0" |
| `ZEPHYR_SDK_INSTALL_DIR` | `/opt/zephyr-sdk-1.0.1` | present, `sdk_version` reads 1.0.1; `gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi-gcc` is 14.3.0; the build log prints "Found toolchain: zephyr 1.0.1" |
| west | `/opt/zephyr-venv/bin/west` | present, `West version: v1.5.0` |

## Check script (observed, 2026-12-19)

`sh scripts/check-yakogl-r5f-ready.sh "$CONNECTED_DEPS_DIR/yakogl-recheck6"`,
exit 1:

```
BLOCKER kconfig-arm64: driver/zephyr/Kconfig.am62p:58
BLOCKER cmake-aarch64-only: driver/zephyr/CMakeLists.txt:185
BLOCKER rust-layout-asserts: driver/rust/src/env.rs:152
BLOCKER header-lp64: driver/rust/include/yakogl_drivers.h:3349
BLOCKER tisci-poll-client: driver/include/yakogl_drv/tisci_poll.h:21
YAKOGL R5F NOT READY (5 blockers)
```

Same verdict as Recheck 5. `sh scripts/check-yakogl-r5f-ready.test.sh` still
passes unchanged (`all passed`, exit 0; observed, 2026-12-19), and the script
and its test were **not** changed in this recheck: no layout change made any
heuristic wrong (see below).

## Per blocker (read from source, each line opened in the clone)

| Blocker | Present | File:line at `b3d5a3c0` | Line reads | Change since Recheck 5 |
|---|---|---|---|---|
| B1 Kconfig | yes | `driver/zephyr/Kconfig.am62p:58` | `depends on ARM64` | none: the file has no commit since `a7e36f79`; `:81` (the DSI host) also still reads `depends on ARM64` |
| B2 CMake | yes | `driver/zephyr/CMakeLists.txt:185` | `message(FATAL_ERROR "yakogl-drivers: libyakogl_drivers.a is built for aarch64 only")` | line unchanged; the 3 new commits add PowerVR feature lines below it, and `:188` still sets `YAKOGL_DRIVERS_RUST_TARGET "aarch64-unknown-none-softfloat"` |
| B3 Rust layout | yes | `driver/rust/src/env.rs:152` | `assert!(size_of::<YdEnv>() == 56);` | none: the file has no commit since `a7e36f79`, and still has no `target_pointer_width` |
| B4 C header | yes | `driver/rust/include/yakogl_drivers.h:3349` | `#error "yakogl_drivers.h: LP64 targets only"` | the `#error` moved from `:3247` to `:3349` (the header grew by 102 lines, seven new `_Static_assert`s); the text and the `#if defined(__LP64__)` at `:2899` are unchanged |
| B5 TISCI client | yes | `driver/include/yakogl_drv/tisci_poll.h:21` | `int yakogl_drv_tisci_version(const struct device *dev, char desc[32], uint16_t *revision,` | none: the header and `driver/lib/tisci_zephyr/` have no commit since `a7e36f79`; no polling client was added (see the verdict below) |

B6 (barriers) and B7 (bus addresses and size) are runtime questions; the check
does not cover them and they were not re-examined here. Spot checks agree they
are unchanged (read from source, 2026-12-19): `driver/rust/src/mmio.rs:119`
and `:186` still read "never run against hardware", and
`driver/drivers/display/display_am62p_dss_rust.c:364-365` still assigns the
safety buffers as `(uint64_t)(uintptr_t)`.

Heuristics: no change made a heuristic give a wrong CLEAR or BLOCKER
(observed, 2026-12-19).

- B1 reads only `driver/zephyr/Kconfig.am62p`. `grep -rn 'config
  YAKOGL_DRV_DSS_AM62P|config YAKOGL_DRV_DSI_CDNS_J721E'` over every `Kconfig*`
  under `driver/` finds them only in that file, so the single-file scan is
  still complete.
- B3 scans `env.rs`, `ffi/am62p.rs` and `ffi/board.rs`. None of the three has
  gained a `target_pointer_width`, and `env.rs` is still the first match. (For
  the record, 28 files under `driver/rust/src` hold `assert!(size_of|offset_of`
  and only `driver/rust/src/ffi/rk3588.rs` guards them by pointer width — the
  known limit noted in the script's README, not a new wrong verdict.)
- B4's grep is a single pattern in a file that still exists; it found the moved
  line correctly.
- B5 excludes only `driver/lib/tisci_zephyr/`; a wider search found no
  definition elsewhere either, so the verdict is right for the right reason.

## B5: is the TISCI client settled in yakogl? No (read from source, 2026-12-19)

The image would only link with a local stub, and a local stub does not count.

1. **The polling client yakogl names for the R5F does not exist.**
   `driver/lib/tisci_zephyr/tisci_zephyr.c:5-8`:

   ```c
    * The yakogl_drv_tisci_* API (include/yakogl_drv/tisci_poll.h) on top of Zephyr's
    * interrupt-driven TISCI driver (ti,k2g-sci). Cores whose secure proxy has an
    * RX interrupt (the A53) use this; the MCU R5F keeps the polling client in
    * drivers/firmware/tisci_poll.c. The display drivers see the same calls.
   ```

   That named file is not in the tree: `ls driver/drivers/firmware/` lists only
   `tisci_power_on.c`, and `find . -name 'tisci_poll*'` over the whole clone
   returns only the header `driver/include/yakogl_drv/tisci_poll.h`
   (observed, 2026-12-19). The comment describes a file that was never written.

2. **The one implementation is the interrupt-driven one, and it is not for the
   R5F.** `driver/include/yakogl_drv/tisci_poll.h:5-12` says so itself:

   ```c
    * Minimal polling TISCI client for cores without a secure-proxy RX
    * interrupt (the AM62P MCU R5F: no SEC_PROXY line in its VIM).  Speaks the
    * same messages as Zephyr's interrupt-driven TISCI driver, over the main
    * secure proxy threads assigned to the host in the TI board configuration.
    *
    * The same API is also implemented on top of Zephyr's TISCI driver
    * (lib/tisci_zephyr/tisci_zephyr.c, CONFIG_YAKOGL_DRV_TISCI_ZEPHYR) for cores
    * with a secure-proxy interrupt, so drivers using it run on the A53 too.
   ```

   and `driver/zephyr/Kconfig.am62p:30-37`:

   ```
   config YAKOGL_DRV_TISCI_ZEPHYR
   	bool "yakogl_drv_tisci_* API on Zephyr's TISCI driver"
   	default y
   	depends on TISCI
   help
   	Implements include/yakogl_drv/tisci_poll.h on top of the interrupt-driven
   	TISCI driver (ti,k2g-sci), so the display drivers run unchanged on the
   	A53. (The MCU R5F firmware uses a polling client instead.)
   ```

3. **That Zephyr path cannot serve this core anyway.** `yakogl_drv_tisci_version`
   and the six other calls are defined only in `driver/lib/tisci_zephyr/
   tisci_zephyr.c:15-95`, each a one-line forward to `tisci_cmd_*`. Zephyr's
   `TISCI` symbol `depends on DT_HAS_TI_K2G_SCI_ENABLED` (`/opt/zephyrproject/
   zephyr/drivers/firmware/tisci/Kconfig:7`), and the `ti,k2g-sci` binding
   requires `mboxes` with **tx and rx** channels
   (`zephyr/dts/bindings/firmware/ti,k2g-sci.yaml`). In Zephyr 4.5.0's whole
   device-tree source, exactly one file declares such a node:
   `grep -rn 'ti,k2g-sci' dts/` matches only the two bindings and
   `dts/vendor/ti/am64x_main.dtsi`. There is no AM62P secure-proxy or
   `k2g-sci` node, and none in `dts/arm/ti/j722s_mcu_r5.dtsi`, which the
   AM62P MCU R5F device tree of this repository includes
   (observed, 2026-12-19).

4. **This repository's own device tree records the same fact.**
   `tests/board/dts/arm/ti/am62p54_mcu_r5.dtsi:24-32` states that the MCU R5F
   VIM has no secure proxy RX line, so Zephyr's interrupt-driven TISCI driver
   "cannot serve this core, and neither this repository nor yakogl has a
   polling client", and the node is therefore absent.

The seven `yakogl_drv_tisci_*` calls the DSS driver makes
(`driver/drivers/display/display_am62p_dss_rust.c:291,297,305,313,323,324,327`:
`device_ensure_on`, `clock_set_freq`, `clock_get_freq`, `clock_set_state`) are
all declared in `tisci_poll.h` and all forwarded by `tisci_zephyr.c`, so the
API surface is complete — the missing part is a client that can run on the R5F,
which is exactly what does not exist. **B5 verdict: not settled in yakogl; the
image would link only against a local stub, and a stub does not settle it.**

## Unpatched west builds (observed, 2026-12-19)

Both commands are the ones their READMEs give, run in `/opt/zephyrproject`
with `YAKOGL_DIR="$CONNECTED_DEPS_DIR/yakogl-recheck6"`,
`ZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1`, `/opt/zephyr-venv/bin/west`,
and the build directory under `$TMPDIR`. Nothing under `tests/board` and
nothing in the yakogl clone was changed, and no guard was bypassed.

```sh
cd /opt/zephyrproject
/opt/zephyr-venv/bin/west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 \
    -d "$TMPDIR/b-m3-03" <repo>/tests/board/am62p_r5f_m3_03 -- \
    -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
    -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

### `tests/board/am62p_r5f_m3_03`: exit 1, stops at B1

The whole of the log before the trailing `FATAL ERROR` line:

```
-- west build: generating a build system
CMake Error at CMakeLists.txt:37 (message):
  needs environment: yakogl display drivers are 64-bit only (see
  docs/am62p-r5f-yakogl-gap.md)


-- Configuring incomplete, errors occurred!
```

Maps to **B1**, exactly as in Recheck 5: the application's own guard
(`<repo>/tests/board/am62p_r5f_m3_03/CMakeLists.txt:34-38`, rule
`cmake/yakogl_kconfig_guard.cmake`, the same rule as the check script's B1)
sees `depends on ARM64` at `driver/zephyr/Kconfig.am62p:58` and stops at
`CMakeLists.txt:37` before `find_package(Zephyr)`. The cause is yakogl's B1,
not the device tree or the toolchain: the toolchain, the SDK and the workspace
were all found and present (observed, 2026-12-19). No size table and no
`zephyr.elf`; nothing compiled or linked, so no ELF check applies.

### `tests/board/am62p_r5f`: exit 1, stops at B2

That app has **no** build guard (`grep -n 'guard|yakogl_kconfig'
<repo>/tests/board/am62p_r5f/CMakeLists.txt` finds none), so configuration
reaches yakogl's module. Excerpt of the log, with host paths elided:

```
-- west build: generating a build system
-- Application: <repo>/tests/board/am62p_r5f
-- Zephyr version: 4.5.0 (/opt/zephyrproject/zephyr)
-- Found west (found suitable version "1.5.0", minimum required is "0.14.0")
-- Board: verdin_am62p, qualifiers: am62p54/mcu_r5f0_0
-- Found host-tools: zephyr 1.0.1 (/opt/zephyr-sdk-1.0.1)
-- Found toolchain: zephyr 1.0.1 (/opt/zephyr-sdk-1.0.1)
-- Found Dtc: /usr/bin/dtc (found suitable version "1.7.0", minimum required is "1.4.6")
-- Found BOARD.dts: <repo>/tests/board/boards/toradex/verdin_am62p/verdin_am62p_am62p54_mcu_r5f0_0.dts
-- Found devicetree overlay: <repo>/tests/board/am62p_r5f/boards/verdin_am62p_am62p54_mcu_r5f0_0.overlay
node '/i2c@20010000/sn65dsi83@2c' compatible 'yakogl,sn65dsi8x' has unknown vendor prefix 'yakogl'
node '/dss@30220000' compatible 'yakogl,am62p-dss' has unknown vendor prefix 'yakogl'
node '/dsi@30500000' compatible 'yakogl,cdns-dsi-j721e' has unknown vendor prefix 'yakogl'
-- The C compiler identification is GNU 14.3.0
-- The CXX compiler identification is GNU 14.3.0
-- The ASM compiler identification is GNU
-- Found assembler: /opt/zephyr-sdk-1.0.1/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi-gcc
CMake Error at $CONNECTED_DEPS_DIR/yakogl-recheck6/driver/zephyr/CMakeLists.txt:185 (message):
  yakogl-drivers: libyakogl_drivers.a is built for aarch64 only


-- Configuring incomplete, errors occurred!
```

Exit 1. Maps to **B2**: `if(NOT CONFIG_ARM64)` at
`driver/zephyr/CMakeLists.txt:184` fires because the image is
`verdin_am62p/am62p54/mcu_r5f0_0` (Cortex-R5F), and the `FATAL_ERROR` at
`:185` stops configuration. The board definition, the device tree, the
overlay, the compiler and the SDK all resolved first; the `yakogl,*` vendor
prefix warnings are cosmetic (the bindings come from `ZEPHYR_EXTRA_MODULES`
after the check that fails). No size table and no `zephyr.elf`; nothing
compiled or linked, so no ELF check applies.

This second stop was only *inferred* at Recheck 5, which built the M3-03 app
alone. It is now observed.

### Inferred next stops (inferred, not observed)

With B1 and B2 answered, the next stops would be B3 (`driver/rust/src/env.rs`
layout asserts for a 32-bit target), then B4 (`driver/rust/include/
yakogl_drivers.h:3349`), then a link failure on the seven undefined
`yakogl_drv_tisci_*` symbols, since B5 has no R5F client. This follows the
2026-12-11 and 2026-12-12 patch trials recorded in the app READMEs and in
[am62p-r5f-yakogl-patch-trial.md](am62p-r5f-yakogl-patch-trial.md); it was not
reached here, because the guards and yakogl's CMake were not bypassed.

## Showcase bindings (observed, 2026-12-19)

`grep -rn 'mcui,' <repo>/tests/board` gives three hits, all inside READMEs
(`<repo>/tests/board/boards/README.md`), and no hit in any source, CMake,
device tree, binding or overlay. The device tree under `tests/board` names no
showcase binding.

## Result

- B1 to B5: all present at `b3d5a3c0877be8558d520cf970e16ea9be570087`; script
  verdict `YAKOGL R5F NOT READY (5 blockers)`. Only B4's line moved (`:3247`
  -> `:3349`).
- `tests/board/am62p_r5f_m3_03`: does not build; stops at B1 (its own guard).
- `tests/board/am62p_r5f`: does not build; stops at B2 (yakogl's CMake).
- B5 is not settled in yakogl: no polling TISCI client exists for the R5F, and
  the interrupt-driven one cannot serve this core.
- B6 and B7 remain open runtime questions in any case.

needs environment: the AM62P R5F board definition in tests/board does not build yet (stops at B1 for tests/board/am62p_r5f_m3_03, at B2 for tests/board/am62p_r5f)