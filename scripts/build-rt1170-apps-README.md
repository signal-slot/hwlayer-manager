# build-rt1170-apps.sh

Builds every `tests/board/rt1170_*` Zephyr app for both revisions of the
i.MX RT1170 EVK, cm7 core, in their default configuration and in the named
[variants](#variants). CI does not build these apps. It only builds:
nothing is flashed and no device is touched.

```sh
sh scripts/build-rt1170-apps.sh [--list] [--app NAME] [--out DIR]
```

| Option | Meaning |
|---|---|
| `--list` | Print the builds (`<app> [<variant>] <revision> <board> [extra arguments]`) without running them. Needs neither `west` nor `ZEPHYR_WORKSPACE` |
| `--app NAME` | Only the app `tests/board/NAME`, with all its variants |
| `--out DIR` | Directory for the build directories `<app>_<revision>[_<variant>]` and the logs, each named as its build directory plus `.log`. Default: a new `rt1170-apps.XXXXXX` under `$TMPDIR`, kept after the run; its path goes to stderr. `/tmp` and `/var/tmp` are refused |

Each app with a `CMakeLists.txt` is built with `west build -p always`, from
`$ZEPHYR_WORKSPACE`, for `mimxrt1170_evk@A/mimxrt1176/cm7` and
`mimxrt1170_evk@B/mimxrt1176/cm7`.

## Extra arguments

The table is `extra_args()` at the top of the script. Add an app there when
its README requires more arguments.

| App | Arguments | From |
|---|---|---|
| `rt1170_vsync_probe` | `--shield rk055hdmipi4ma0` | [Its README](../tests/board/rt1170_vsync_probe/README.md): a build without a shield stops with an `#error` |

## Variants

The table is `variants` at the top of the script. Each is built for both
revisions, after the app's default build and with the app's extra arguments. A
`--shield` of a variant takes the place of the app's, so that a build has one
shield at most.

| App | Variant | What | Arguments | From |
|---|---|---|---|---|
| `rt1170_blend_bench` | `720x1280` | Output of the size of the RK055 portrait panel | `-- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y` | [Its README](../tests/board/rt1170_blend_bench/README.md#build) |
| `rt1170_blend_bench` | `ram` | Image in internal RAM, for loading with a debug probe; on-chip cases only | `-- -DEXTRA_DTC_OVERLAY_FILE=<app>/ram.overlay -DEXTRA_CONF_FILE=<app>/ram.conf`, both by full path | [RAM-IMAGE.md](../tests/board/rt1170_blend_bench/RAM-IMAGE.md) |
| `rt1170_blend_check` | `ram` | Image in internal RAM, for loading with a debug probe | `-- -DEXTRA_DTC_OVERLAY_FILE=<app>/ram.overlay -DEXTRA_CONF_FILE=<app>/ram.conf`, both by full path | [Its README](../tests/board/rt1170_blend_check/README.md#ram-image-writes-no-flash) |
| `rt1170_elcdif_underflow_probe` | `rk055hdmipi4m` | The older RK055 panel | `--shield rk055hdmipi4m` | [Its CMakeLists.txt](../tests/board/rt1170_elcdif_underflow_probe/CMakeLists.txt): `--shield` overrides the default |
| `rt1170_elcdif_underflow_probe` | `fb2` | Two eLCDIF driver frame buffers; the app's default is 0 | `-- -DCONFIG_MCUX_ELCDIF_FB_NUM=2` | [Its README](../tests/board/rt1170_elcdif_underflow_probe/README.md#buffers-and-config_mcux_elcdif_fb_num) |
| `rt1170_latch_probe` | `rk055hdmipi4m` | The older RK055 panel | `--shield rk055hdmipi4m` | [Its README](../tests/board/rt1170_latch_probe/README.md) |
| `rt1170_latch_probe` | `fb2` | `FB_NUM=2` stated; it is also the driver's default, which the default build uses | `-- -DCONFIG_MCUX_ELCDIF_FB_NUM=2` | Zephyr `drivers/display/Kconfig.mcux_elcdif` |
| `rt1170_tcm_bench` | `itcm` | The code of `ce_blend` in ITCM | `-- -DCONFIG_TCM_BENCH_CODE_ITCM=y` | [Its README](../tests/board/rt1170_tcm_bench/README.md#build) |
| `rt1170_vsync_probe` | `rk055hdmipi4m` | The older RK055 panel | `--shield rk055hdmipi4m`, in place of the app's `--shield` | [Its README](../tests/board/rt1170_vsync_probe/README.md) |
| `rt1170_vsync_probe` | `fb2` | `FB_NUM=2` stated; it is also the driver's default, which the default build uses | `-- -DCONFIG_MCUX_ELCDIF_FB_NUM=2` | Zephyr `drivers/display/Kconfig.mcux_elcdif` |

**Never run `west flash` on a `_ram` build directory**: it would write the
boot flash. The app's README has the load sequence.

Not built, for `rt1170_lcdifv2_latch_probe`: the older panel's shield
`rk055hdmipi4m` (its `app.overlay` fits `rk055hdmipi4ma0` only) and
`CONFIG_MCUX_ELCDIF_FB_NUM` (it uses the LCDIFv2). Also not built: a variant
with both the older shield and `FB_NUM=2`, and the other optional `CONFIG_`
settings of the app READMEs.

## Needs

`west`, `ZEPHYR_WORKSPACE` naming a Zephyr v4.5.0 workspace with `hal_nxp` and
`cmsis_6` (`scripts/prepare-zephyr.sh`), the Zephyr SDK with
`arm-zephyr-eabi`, and, for the apps that link the engine, Rust with
`thumbv7em-none-eabihf`.

## Output and exit codes

One line per build on stdout; the output of `west` goes to the log.

```
ok <app> <revision> flash=<bytes>
ok <app> <variant> <revision> flash=<bytes>
ok <app> <variant> <revision> ram-image=<bytes>
fail <app> [<variant>] <revision> <log file>
```

`flash` is the `FLASH` used size of the linker's memory report, in bytes.
`ram-image` is printed instead for a RAM variant: it is **not** a flash size.
There the linker's `FLASH` region is internal RAM (ITCM), and the figure is
what that line reports; data in other RAM regions is not counted. A build that
exits 0 without a `FLASH` line is reported as `fail`. A failed build
does not stop the others.

| Exit | Meaning |
|---|---|
| 0 | All builds passed |
| 1 | At least one build failed |
| 2 | Usage error, unknown app, no `west`, no `ZEPHYR_WORKSPACE`, or a refused build directory |

## Test

```sh
sh scripts/build-rt1170-apps.test.sh
```

A fake `west` on `PATH` and a fake repository tree; nothing is built and the
sizes are invented. It covers success, a failing build, a build without a
memory report, a variant build, a variant that replaces the app's shield, a
failing variant, `--list`, `--app` with an unknown name and a missing `west`.
