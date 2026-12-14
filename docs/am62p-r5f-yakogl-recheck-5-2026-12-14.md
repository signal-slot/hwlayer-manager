# yakogl Recheck 5 against B1 to B5 (2026-12-14)

**The unpatched M3-03 image does not build at yakogl
`a7e36f79ccabb90450d47326662857ab79f763c2`.** All five static blockers (B1 to
B5) are still present, and `west build` stops at configuration on B1 (observed,
2026-12-14). Scenes 9 to 12 of M3-03 stay blocked. No device was used and
yakogl was not patched.

## yakogl commit

Observed 2026-12-14: fresh clone of <https://github.com/signal-slot/yakogl> at
`main`, in `$CONNECTED_DEPS_DIR/yakogl`:

- commit `a7e36f79ccabb90450d47326662857ab79f763c2`
- committed 2026-12-14T03:26:59+00:00, "docs: fbo.render row states the
  reTerminal depth/stencil verdict (no fix commit exists)"

Recheck 4 was at `1eb103fbfef9b561758322355005dfa40487141e`.

## Check script (observed, 2026-12-14)

`sh scripts/check-yakogl-r5f-ready.sh $CONNECTED_DEPS_DIR/yakogl`, exit 1:

```
BLOCKER kconfig-arm64: driver/zephyr/Kconfig.am62p:58
BLOCKER cmake-aarch64-only: driver/zephyr/CMakeLists.txt:185
BLOCKER rust-layout-asserts: driver/rust/src/env.rs:152
BLOCKER header-lp64: driver/rust/include/yakogl_drivers.h:3247
BLOCKER tisci-poll-client: driver/include/yakogl_drv/tisci_poll.h:21
YAKOGL R5F NOT READY (5 blockers)
```

## Per blocker (read from source, each line opened in the clone)

| Blocker | Present | File:line | Line reads | Change since Recheck 4 |
|---|---|---|---|---|
| B1 Kconfig | yes | `driver/zephyr/Kconfig.am62p:58` | `depends on ARM64` | none |
| B2 CMake | yes | `driver/zephyr/CMakeLists.txt:185` | `message(FATAL_ERROR "yakogl-drivers: libyakogl_drivers.a is built for aarch64 only")` | none |
| B3 Rust layout | yes | `driver/rust/src/env.rs:152` | `assert!(size_of::<YdEnv>() == 56);` | none |
| B4 C header | yes | `driver/rust/include/yakogl_drivers.h:3247` | `#error "yakogl_drivers.h: LP64 targets only"` | line moved from 3059 (header grew), text same |
| B5 TISCI client | yes | `driver/include/yakogl_drv/tisci_poll.h:21` | `int yakogl_drv_tisci_version(const struct device *dev, char desc[32], uint16_t *revision,` (Linux-style poll header; Zephyr client only under `driver/lib/tisci_zephyr`) | none |

B6 (barriers) and B7 (bus addresses and size) are runtime questions; the check
does not cover them and they are not re-examined here (inferred: unchanged).
Between `1eb103fb` and `a7e36f79` yakogl changed 18 files under the relevant
directories (`git diff --stat`, observed), among them stm32mp2 board files;
none of them removes a blocker line.

## Unpatched west build (observed, 2026-12-14)

Command, as in `tests/board/am62p_r5f_m3_03/README.md` (Zephyr workspace
`/opt/zephyrproject`, SDK `/opt/zephyr-sdk-1.0.1`, west
`/opt/zephyr-venv/bin/west`, `YAKOGL_DIR` = the clone, build dir under
`$TMPDIR`):

```sh
cd /opt/zephyrproject
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d $TMPDIR/b <repo>/tests/board/am62p_r5f_m3_03 \
    -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
       -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

Exit 1. First (and only) error:

```
-- west build: generating a build system
CMake Error at CMakeLists.txt:37 (message):
  needs environment: yakogl display drivers are 64-bit only (see
  docs/am62p-r5f-yakogl-gap.md)

-- Configuring incomplete, errors occurred!
```

Maps to **B1**: the app's own guard (`CMakeLists.txt:37`, rule
`cmake/yakogl_kconfig_guard.cmake`, same rule as the check script's B1) sees
`depends on ARM64` in `driver/zephyr/Kconfig.am62p` and stops before
`find_package(Zephyr)`. So the cause is yakogl's B1, not the device tree or the
toolchain: the toolchain and Zephyr workspace were present in the image.
No size output exists; nothing compiled or linked.

Inferred, not observed: with the guard passed, the configuration would next
stop at B2 (`driver/zephyr/CMakeLists.txt:185`), as in the 2026-12-11 trial
(README of the app). The guard was not bypassed because `tests/board` is not
changed in this item.

## Result

- B1 to B5: all present at `a7e36f79ccab`; script verdict `YAKOGL R5F NOT READY (5 blockers)`.
- Unpatched M3-03 image: does not build; stops at B1.
- B5 (TISCI decision by the owner) and B6/B7 remain open in any case.
