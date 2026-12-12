# Draft upstream issues for yakogl blockers B1 to B5

**These drafts are unfiled. Only the owner files them.** Nothing here was
opened, pushed or sent anywhere.

Draft texts for [signal-slot/yakogl](https://github.com/signal-slot/yakogl/tree/cff840fa56bc67393457931325f37719f2044849),
one per blocker B1 to B5 of
[am62p-r5f-yakogl-gap.md](am62p-r5f-yakogl-gap.md) (the gap study, 2026-12-11).
Every yakogl path and line is at commit `cff840fa56bc` (full hash
`cff840fa56bc67393457931325f37719f2044849`).

Tags: **read from source** means read in yakogl at that commit, in the gap
study or in a yakogl clone read for this file. **Inferred** means a
conclusion drawn from that. Error texts and the 31-assertion count are
quoted from the gap study, which records them as run on 2026-12-11; they
were not rerun for this file.

Why the R5F needs these changes (the same for all five): this repository's
display image for the AM62P MCU Cortex-R5F
([tests/board/am62p_r5f_m3_03/README.md](../tests/board/am62p_r5f_m3_03/README.md))
must use yakogl's DSS, DSI and bridge drivers, and the owner has ruled that
no driver code is written here (gap study, header). B1 to B4 are the four
blockers that stop the build at configuration, compile and header level; B5
is the one that remains at link time once they hold (draft B5 below). B6 and
B7 are not part of these drafts.
The first four are independent in the files they touch, but a build only gets past
one when the earlier ones hold (inferred from the gap study's B1 note that
the bridge's request for the Rust library reaches B2).

## Draft B1: AM62P DSS and Cadence DSI Kconfig symbols `depends on ARM64`

**Title:** `YAKOGL_DRV_DSS_AM62P` and `YAKOGL_DRV_DSI_CDNS_J721E` cannot be enabled on 32-bit Cortex-R5F

**yakogl commit:** `cff840fa56bc`

**Location (read from source):**

- `driver/zephyr/Kconfig.am62p:58`: `depends on ARM64` in `config YAKOGL_DRV_DSS_AM62P`.
- `driver/zephyr/Kconfig.am62p:81`: `depends on ARM64` in `config YAKOGL_DRV_DSI_CDNS_J721E`.
- `driver/zephyr/Kconfig:659-663`: `YAKOGL_DRV_SN65DSI8X` has no architecture
  dependency and selects `YAKOGL_DRV_DISPLAY_RUST`.
- `driver/zephyr/Kconfig:563-571`: the help of `YAKOGL_DRV_DISPLAY_RUST`
  names `aarch64-unknown-none-softfloat`.

**Symptom:** with the AM62P DSS and DSI devicetree nodes enabled in a Zephyr
build for the AM62P MCU R5F, the generated `.config` has
`CONFIG_DT_HAS_YAKOGL_AM62P_DSS_ENABLED=y` and
`CONFIG_DT_HAS_YAKOGL_CDNS_DSI_J721E_ENABLED=y` but neither
`CONFIG_YAKOGL_DRV_DSS_AM62P` nor `CONFIG_YAKOGL_DRV_DSI_CDNS_J721E`
(gap study B1, from the repository's earlier build record at yakogl
`31531fb448ba`; the lines are unchanged at `cff840fa56bc`, read from
source). Kconfig gives no message: the symbols stay off. Because the SN65DSI8x
bridge symbol still selects the Rust library, the build goes on and then stops
in the CMake check of B2.

**Why the R5F needs it:** see the common paragraph above and
[the gap study, B1](am62p-r5f-yakogl-gap.md).

**Proposed change (prose):** let both symbols be enabled on a Cortex-R5
target as well as on ARM64, for example `depends on ARM64 || CPU_CORTEX_R5`,
and update the help of `YAKOGL_DRV_DISPLAY_RUST` so that it no longer says
the library is aarch64 only. This only helps once B2 to B4 hold, so it can be
one change set with them or land after them (inferred).

**Note on this repository's build guard (read from source):** the guard in
`tests/board/am62p_r5f_m3_03/CMakeLists.txt:30-31` reads
`driver/zephyr/Kconfig.am62p` with the regex `^[ \t]*depends on .*ARM64`
and stops the build when a line matches. It matches the word `ARM64`
anywhere on a `depends on` line. An upstream fix should therefore either drop
the dependency or use a form such as `depends on ARM64 || CPU_CORTEX_R`;
the second form still contains the word `ARM64` and would still match the
guard as it stands. Whether and how the guard changes is a separate item of
this repository and not part of the upstream issue.

## Draft B2: CMake stops for non-ARM64 images and defaults the Rust target to aarch64

**Title:** `driver/zephyr/CMakeLists.txt` rejects 32-bit ARM and has no Armv7-R Rust target

**yakogl commit:** `cff840fa56bc`

**Location (read from source):**

- `driver/zephyr/CMakeLists.txt:181-186`: when `CONFIG_YAKOGL_DRV_DISPLAY_RUST`
  (or one of the other options on lines 181-183) is set, `if(NOT CONFIG_ARM64)`
  leads to a `message(FATAL_ERROR ...)`.
- `driver/zephyr/CMakeLists.txt:188`: `YAKOGL_DRIVERS_RUST_TARGET` defaults to
  `aarch64-unknown-none-softfloat`.
- `driver/zephyr/CMakeLists.txt:170-177`: the reason given for softfloat is
  that no FP/SIMD registers may be used at `PRE_KERNEL_1` and in ISRs.
- `driver/zephyr/CMakeLists.txt:192-276, 284`: the crate features come from
  Kconfig, and the target is passed to `yakogl_add_rust_archive`. Nothing
  there depends on the architecture (gap study B2).

**Symptom:** CMake configuration stops at line 185 with

```
yakogl-drivers: libyakogl_drivers.a is built for aarch64 only
```

(gap study B2: the message at line 185, recorded in
[tests/board/am62p_r5f_m3_03/README.md](../tests/board/am62p_r5f_m3_03/README.md),
"Build", at `31531fb448ba`; the line is the same at `cff840fa56bc`).

**Why the R5F needs it:** see the common paragraph above and
[the gap study, B2](am62p-r5f-yakogl-gap.md). The R5F image of this
repository sets `CONFIG_FPU=y` and builds its engine for
`armv7r-none-eabihf` (`tests/board/am62p_r5f_m3_03/prj.conf:27-29`, as the
gap study cites it).

**Proposed change (prose):** accept `CONFIG_ARM` with a Cortex-R CPU in the
check, and choose the default Rust target per architecture. For the R5F the
choice is a question for upstream: `armv7r-none-eabihf` matches an image with
`CONFIG_FPU=y`; `armv7r-none-eabi` keeps the "no FP registers in ISRs" rule.
The gap study observed (2026-12-11) that the yakogl objects of an
`armv7r-none-eabihf` archive contain no VFP instruction, which makes either
choice workable but does not decide it. Keeping `YAKOGL_DRIVERS_RUST_TARGET`
a cache variable lets an image override it.

## Draft B3: the Rust crate fails 31 layout assertions on `armv7r-none-eabihf`

**Title:** `yakogl-drivers` layout `assert!`s pin LP64 sizes; 31 fail for `armv7r-none-eabihf`

**yakogl commit:** `cff840fa56bc`

**Location (read from source):**

- `driver/rust/src/env.rs:150-160`: eight asserts on `YdEnv` (`size_of` 56
  and the offsets after `ctx`), in one `const` block.
- `driver/rust/src/ffi/am62p.rs:46-66`: asserts on `DssData`; the fields
  `common`, `vid`, `vidl1`, `ovr`, `vp` are `usize`
  (`driver/rust/src/soc/am62p/dss.rs:106-111`).
- `driver/rust/src/ffi/am62p.rs:258-262`: asserts on `YdCdnsDsiData`; `dsi`,
  `wrap`, `dphy` are `usize` (`ffi/am62p.rs:218-220`).
- `driver/rust/src/ffi/board.rs:175-178`: asserts on `GmListScene`
  (pointer and `usize` fields, `ffi/board.rs:164-173`).
- `driver/rust/src/ffi.rs:43`: `mod board;` has no feature gate, so
  `GmListScene` is compiled for every target (gap study B3).

**Symptom (gap study B3, run on 2026-12-11 in a checkout at
`cff840fa56bc`):**

```sh
cargo check --locked -p yakogl-drivers --features am62p --target armv7r-none-eabihf
```

exits with status 101 after about 3 s with `could not compile
yakogl-drivers (lib) due to 31 previous errors`. All 31 are
`error[E0080]: evaluation panicked: assertion failed`. By group: `YdEnv`
1 reported (the eight asserts share one `const` block, so only the first is
reported), `DssData` 21, `YdCdnsDsiData` 5, `GmListScene` 4. The 32-bit
values, from compiling the C header with `arm-zephyr-eabi-gcc
-mcpu=cortex-r5`, are: `YdEnv` size 28 (56 on LP64), `DssData` 168 (184),
`YdCdnsDsiData` 56 (64), `GmListScene` 32 (48). That the Rust `repr(C)`
twins have the same numbers is inferred, as `repr(C)` follows the target ABI.

The gap study also records that with exactly those assertions commented out
in a scratch copy, the crate builds for `armv7r-none-eabihf` in about 7 s
with no error (observed 2026-12-11). That only shows nothing else stops the
crate; it is not a proposed change, since removing the pins removes the
C/Rust layout check.

**Why the R5F needs it:** see the common paragraph above and
[the gap study, B3](am62p-r5f-yakogl-gap.md).

**Proposed change (prose), one of:**

1. Pin per pointer width: `#[cfg(target_pointer_width = "32")]` and
   `"64"` blocks carrying both sets of numbers, matched by width-specific
   blocks in the C header (draft B4).
2. Make the shared fields fixed width (for the register bases and lengths),
   converting to `usize` where `Mmio` takes an address. `YdEnv` holds
   function pointers that cannot be widened, so it still needs option 1 or
   explicit padding.

Option 1 changes no Rust outside the assertions; option 2 also changes the C
shims that fill the bases (`driver/drivers/display/display_am62p_dss_rust.c:338-354`
and the DSI shim), per the gap study.

## Draft B4: `yakogl_drivers.h` is LP64 only (`#error`) and four i.MX 95 assertions fail first

**Title:** `yakogl_drivers.h` cannot be included by 32-bit C: `#error "LP64 targets only"` and 4 static assertions outside the LP64 block

**yakogl commit:** `cff840fa56bc`

**Location (read from source, `driver/rust/include/yakogl_drivers.h`):**

- Line 10: the header says "LP64 only (aarch64)".
- Line 2622: `#if defined(__LP64__)` opens the layout pins.
- Lines 3058-3060: `#else`, `#error "yakogl_drivers.h: LP64 targets only"`, `#endif`.
- Lines 1292-1293: `_Static_assert` on `struct yd_imx95_display_bases`
  (`sizeof == 72`, `offsetof(tpm) == 64`), outside the LP64 block.
- Lines 1358-1359: `_Static_assert` on `struct yd_imx95_lvds_bases`
  (`sizeof == 48`, `offsetof(gpio) == 40`), outside the LP64 block.
- The header is included by every C shim of the display path:
  `driver/drivers/common/yd_zephyr.c:14`,
  `driver/drivers/display/display_am62p_dss_rust.c:28`,
  `driver/drivers/display/bridge_sn65dsi8x.c:25`,
  `driver/drivers/mipi_dsi/dsi_cdns_rust.c:25`.

**Symptom (gap study B4, run on 2026-12-11):** a file that only includes the
header, compiled with `arm-zephyr-eabi-gcc -mcpu=cortex-r5 -mfloat-abi=hard
-mfpu=vfpv3-d16 -std=c11 -fsyntax-only`, fails with five errors: `static
assertion failed` at lines 1292, 1293, 1358 and 1359, and

```
#error "yakogl_drivers.h: LP64 targets only"
```

at line 3059. With `-D__LP64__=1` added for the test only, the same compile
reports 150 static-assertion failures. The ones for the display path match
the B3 failures one for one (`yd_env` 7, `yd_gm_list_scene` 4,
`yd_am62p_dss_data` 21, `yd_cdns_dsi_data` 5); the rest belong to other
SoCs' structures (i.MX 8M Plus HDMI and PWM, RK3588, PowerVR, i.MX 95).

**Why the R5F needs it:** see the common paragraph above and
[the gap study, B4](am62p-r5f-yakogl-gap.md).

**Proposed change (prose):**

- Replace the `#error` with a 32-bit set of pins, or with fixed-width fields,
  in step with draft B3.
- Move the i.MX 95 assertions at 1292-1293 and 1358-1359 into the
  width-specific blocks, so they no longer stop a 32-bit include.
- Put the other SoCs' pins that fail on 32-bit behind their SoC, or give
  them a 32-bit set, because they stop a 32-bit compile of the header just as
  much (gap study B4).
- Keep the C and Rust numbers equal for each pointer width; that is the
  purpose of the pins.

## Draft B5: `tisci_poll.h` has no implementation, and the calls are not compiled away without a `tisci` phandle

**Title:** `yakogl_drv_tisci_*` stay undefined on the Cortex-R5F: offer a polling client or an explicit "no TISCI" option

**yakogl commit:** `cff840fa56bc`

**Location (read from source):**

- `driver/include/yakogl_drv/tisci_poll.h:21-35`: declares the nine
  `yakogl_drv_tisci_*` functions; the header (lines 1-13) describes a
  polling client for the MCU R5F, which has no secure-proxy RX interrupt.
- `driver/lib/tisci_zephyr/tisci_zephyr.c`: the only implementation, on
  Zephyr's interrupt-driven TISCI driver; built only with
  `CONFIG_YAKOGL_DRV_TISCI_ZEPHYR` (`driver/zephyr/CMakeLists.txt:378-382`),
  which `driver/zephyr/Kconfig.am62p:30-37` gates with `depends on TISCI`.
- `driver/drivers/display/display_am62p_dss_rust.c:284-287`: with no
  `tisci` phandle the function logs "no TISCI" and returns 0; the calls at
  `:291`, `:297`, `:305`, `:313`, `:323`, `:324`, `:327` follow.
- `driver/drivers/mipi_dsi/dsi_cdns_rust.c:57-60` does the same; the calls
  are at `:64`, `:69`, `:75`, `:77`, `:79` to `:82`, `:96`.

**Symptom (observed 2026-12-12 in the scratch build of
[am62p-r5f-yakogl-patch-trial.md](am62p-r5f-yakogl-patch-trial.md), where it
is called B8):** with B1 to B4 patched, the link of the M3-03 image stops with
16 `undefined reference` errors, all to functions of `tisci_poll.h`
(`yakogl_drv_tisci_device_ensure_on`, `_clock_set_freq`, `_clock_get_freq`,
`_clock_set_state`, `_clock_set_parent`). The first one, as printed:

```
display_am62p_dss_rust.c:291:(.text.dss_init+0xbe): undefined reference to `yakogl_drv_tisci_device_ensure_on'
```

The device-tree nodes of this image have no `tisci` phandle, yet the calls
stay in `dss_init`, `cdns_init` and `cdns_attach`. Inferred: the NULL check
reads `cfg->tisci` through `dev->config` at run time, so the compiler cannot
prove the calls dead. The patch trial found no further link error after a
stub of all nine functions (each returning `-ENOTSUP`) was added in the
scratch copy, so B5 is the only link blocker left after B1 to B4.

**Why the R5F needs it:** see the common paragraph above and
[the gap study, B5](am62p-r5f-yakogl-gap.md). Whether the DSS, DSI and D-PHY
are powered and clocked when the R5F starts is not measured; the options and
what each needs are in
[am62p-r5f-tisci-options-source.md](am62p-r5f-tisci-options-source.md).

**Proposed change (prose), one of:**

1. Implement the polling client that `tisci_poll.h` and the Kconfig help
   already announce (secure-proxy polling, same messages as Zephyr's
   driver), so the nine symbols exist for a core without the RX interrupt.
   The R5F then needs its TISCI host ID and secure-proxy thread pair, which
   the options study lists as open.
2. Add an explicit "no TISCI" option: a Kconfig symbol that, when the node
   has no `tisci` phandle, either builds the shims without the calls
   (preprocessor or `IS_ENABLED` constant condition) or links a small
   library that defines the nine functions as failing stubs. The calls then
   do not depend on the compiler seeing through `dev->config`.

The stub used in the scratch trial only satisfied the linker and is not
offered as the fix.

## Notes for the owner

- Inferred: B1 to B4 are small enough for one pull request each, but the R5F
  build only gets past all four together. The patch trial
  ([am62p-r5f-yakogl-patch-trial.md](am62p-r5f-yakogl-patch-trial.md)) tried
  B1 to B4 in a scratch copy and the M3-03 image built once the B5 stub was
  added.
- B5 is now included (draft B5). It is the only link blocker the patch
  trial found after B1 to B4. B6 (barriers on Armv7-R) and B7 (buffer
  addresses) are not in these drafts; they are runtime or owner-decision
  questions in the gap study.
- These drafts are unfiled; only the owner files them.
