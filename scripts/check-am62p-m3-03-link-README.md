# check-am62p-m3-03-link.sh

Host check that rebuilds the M3-03 link probe
([tests/board/am62p_r5f_m3_03_link](../tests/board/am62p_r5f_m3_03_link/README.md))
and re-reads its map with [map-symbol-provider.py](map-symbol-provider-README.md).
It is not a board result, and it is not run by `check-all.sh` or CI (CI builds no board programs).

```sh
scripts/check-am62p-m3-03-link.sh [-d BUILD_DIR]
```

- Needs `YAKOGL_DIR` (a yakogl checkout, with `driver/`), `ZEPHYR_WORKSPACE`, `ZEPHYR_SDK_INSTALL_DIR`, and `west` on `PATH`.
  If any is missing it prints `SKIP: <reason>` and exits 0.
- Runs the probe's `west build` command (its README, "Build") into `BUILD_DIR`. The default is
  `$TMPDIR/am62p-m3-03-link`; a build directory under `/tmp` is refused. The build log is `BUILD_DIR.log`.
- Prints one `SYMBOL <name>: <supplier>` line each for `__aeabi_memclr4`, `__aeabi_memclr8`, `memset`, `memcpy`,
  then `LINK PASS` or `LINK FAIL: <reason>`.
- Exit 1 if the build fails, or if `__aeabi_memclr4` is not supplied by a member of `libcomposition_engine.a`.
- Test hook: `M3_03_LINK_MAP=FILE` skips the environment checks and the build and reads FILE as `zephyr.map`.

Test: `sh scripts/check-am62p-m3-03-link.test.sh` (plain host, needs python3 only). It covers each missing
variable, a missing west, a stub map that passes, a wrong supplier, an unreadable or empty map, the `/tmp`
refusal and a failing build (a stub `west`).

## Observed run (2026-12-11)

Observed, on an x86_64 Linux host with Zephyr `v4.5.0`, Zephyr SDK 1.0.1 and yakogl `main` at `cff840fa`
(a fresh clone; the probe's README used `1258e7c79a2c`). Host time of the run: 21 s (`time`, real). Exit 0.

```
SYMBOL __aeabi_memclr4: libcomposition_engine.a(compiler_builtins-66c91a0802284493.compiler_builtins.e76e7db9c2360056-cgu.131.rcgu.o)
SYMBOL __aeabi_memclr8: libcomposition_engine.a(compiler_builtins-66c91a0802284493.compiler_builtins.e76e7db9c2360056-cgu.223.rcgu.o)
SYMBOL memset: libcomposition_engine.a(compiler_builtins-66c91a0802284493.compiler_builtins.e76e7db9c2360056-cgu.181.rcgu.o)
SYMBOL memcpy: libcomposition_engine.a(compiler_builtins-66c91a0802284493.compiler_builtins.e76e7db9c2360056-cgu.153.rcgu.o)
LINK PASS
```

This matches the probe README's link result of the same date. It answers for the probe's link only; the
M3-03 image's own map is **not measured**.
