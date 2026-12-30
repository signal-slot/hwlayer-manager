# build-rt1170-apps.sh

Builds every `tests/board/rt1170_*` Zephyr app for both revisions of the
i.MX RT1170 EVK, cm7 core. CI does not build these apps. It only builds:
nothing is flashed and no device is touched.

```sh
sh scripts/build-rt1170-apps.sh [--list] [--app NAME] [--out DIR]
```

| Option | Meaning |
|---|---|
| `--list` | Print the builds (`<app> <revision> <board> [extra arguments]`) without running them. Needs neither `west` nor `ZEPHYR_WORKSPACE` |
| `--app NAME` | Only the app `tests/board/NAME` |
| `--out DIR` | Directory for the build directories `<app>_<revision>` and the logs `<app>_<revision>.log`. Default: a new `rt1170-apps.XXXXXX` under `$TMPDIR`, kept after the run; its path goes to stderr. `/tmp` and `/var/tmp` are refused |

Each app with a `CMakeLists.txt` is built with `west build -p always`, from
`$ZEPHYR_WORKSPACE`, for `mimxrt1170_evk@A/mimxrt1176/cm7` and
`mimxrt1170_evk@B/mimxrt1176/cm7`.

## Extra arguments

The table is `extra_args()` at the top of the script. Add an app there when
its README requires more arguments.

| App | Arguments | From |
|---|---|---|
| `rt1170_vsync_probe` | `--shield rk055hdmipi4ma0` | [Its README](../tests/board/rt1170_vsync_probe/README.md): a build without a shield stops with an `#error` |

Not built: the older panel's shield `rk055hdmipi4m` and the optional
`CONFIG_` variants of the app READMEs, such as the 720x1280 blend bench.

## Needs

`west`, `ZEPHYR_WORKSPACE` naming a Zephyr v4.5.0 workspace with `hal_nxp` and
`cmsis_6` (`scripts/prepare-zephyr.sh`), the Zephyr SDK with
`arm-zephyr-eabi`, and, for the apps that link the engine, Rust with
`thumbv7em-none-eabihf`.

## Output and exit codes

One line per build on stdout; the output of `west` goes to the log.

```
ok <app> <revision> flash=<bytes>
fail <app> <revision> <log file>
```

`flash` is the `FLASH` used size of the linker's memory report, in bytes. A
build that exits 0 without that line is reported as `fail`. A failed build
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
memory report, `--list`, `--app` with an unknown name and a missing `west`.
