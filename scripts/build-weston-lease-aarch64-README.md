# build-weston-lease-aarch64.sh

Cross-builds Weston 15.0.2 with the three AGL drm-lease patches, plus `libdlmclient`, `drm-lease-manager` and the libraries Weston needs that the OK3572-C image lacks (or has in unmeasured versions). Target: aarch64 Linux, glibc. Everything goes into one private prefix (default `/tmp/wl`) that runs on the board without being installed into the image. Part of WP5-07, portability evidence only. The full record is in `docs/weston-lease-aarch64.md`.

```sh
scripts/build-weston-lease-aarch64.sh [DEPS_DIR]      # DEPS_DIR defaults to $CONNECTED_DEPS_DIR
```

- **Sources:** 19 git sources, each pinned by a full 40-hex commit hash. A pin or URL can be overridden with `<NAME>_COMMIT` or `<NAME>_URL`. Sources are fetched into `DEPS_DIR`, using the same fetch logic as `build-dlm-aarch64.sh`.
- **Toolchain:** host `clang`, plus a Debian **bookworm** arm64 sysroot (glibc 2.36) and bookworm's x86-64 aarch64 binutils, bison and m4. These are unpacked into `DEPS_DIR/weston-aarch64-toolchain`, and each package's SHA256 is checked against the Packages index.
- **Host tools needed:** `git meson(>=1.1) ninja pkg-config cmake cc clang clang++ python3 ar zstd xz file readelf objdump`, and the host file `/usr/share/hwdata/pnp.ids`, which libdisplay-info reads at build time.
- **Build tree:** `BUILD_DIR`, default `$TMPDIR/weston-lease-aarch64-build`, else `<repo>/target/...`. The script refuses `/tmp` and `/var/tmp` for both the sources and the build tree. `WL_PREFIX` is only the path on the board and is never written on the host.
- **Weston fix:** `WESTON_FD_FIX=0` leaves out our own one-line fix (`int drm_fd = -1;` in `frontend/drm-lease.c`). The fix is applied by default.
- **Output:** the tree is written to `$BUILD_DIR/stage$WL_PREFIX` and packed into `$BUILD_DIR/weston-lease-aarch64.tar.gz`, which holds the runtime files only. At the end the script prints `file` output, then the NEEDED/RUNPATH of every ELF, then the highest `GLIBC_` version.
- **Library check:** the script fails if any library an ELF file needs is neither in the prefix (looked up through that file's RUNPATH) nor in the board set (glibc and `libudev.so.1`).
- **Entry point on the board:** `bin/weston-lease`. It sets `LD_LIBRARY_PATH`, `WESTON_MODULE_MAP`, `LIBSEAT_BACKEND=noop`, `DLM_RUNTIME_PATH` and `XDG_RUNTIME_DIR` for the directory the prefix sits in, then runs `weston --backend=drm --renderer=pixman --shell=kiosk`, adding `--no-config` unless a config is given.

## Test

`sh scripts/build-weston-lease-aarch64.test.sh` runs offline. It checks the following:

- `sh -n` passes on the script.
- Every fetched source has a 40-hex default pin and an https default URL.
- Pin refusals: a tag name, 39 hex digits, upper case.
- Option refusals: `WESTON_FD_FIX`, `WL_PREFIX` (relative, with shell characters, `/`) and `WL_JOBS`.
- Directory refusals under `/tmp` and `/var/tmp`.
- A missing host tool is reported, and so is a meson older than 1.1.
- None of these failures creates a directory.

Observed 2026-12-20: "all passed" under both dash and bash.

## Real run

Observed 2026-12-20 on the task host: exit 0 in about 35 s once the sources and the toolchain were cached, highest symbol version `GLIBC_2.34`. Details are in `docs/weston-lease-aarch64.md`. Nothing was run on a board or under emulation.
