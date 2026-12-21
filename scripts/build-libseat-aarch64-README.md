# build-libseat-aarch64.sh

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Cross-builds libseat and the `seatd` server from seatd at a pinned commit for aarch64 Linux (glibc), into a private prefix. A Weston 15 build for the OK3572-C needs libseat (`libweston/meson.build` at 15.0.0 has `dependency('libseat', version: '>= 0.4')` when the DRM backend is on; read from source). The board has no seatd and no systemd-logind (observed 2026-12-20, `docs/observed/ok3572-c-coexistence-2026-12-20/preflight.md`). Details, pins, hashes and the glibc comparison: [`docs/libseat-aarch64.md`](../docs/libseat-aarch64.md).

```sh
export PATH=$CONNECTED_DEPS_DIR/meson-venv/bin:$PATH     # meson from a venv; the image has none
sh scripts/build-libseat-aarch64.sh "$CONNECTED_DEPS_DIR/libseat-aarch64"
```

- Argument 1: install prefix (required; never under `/tmp` or `/var/tmp`).
- `CONNECTED_DEPS_DIR` (or `LIBSEAT_DEPS_DIR`): source and Debian arm64 sysroot/binutils cache, shared with `build-dlm-aarch64.sh`.
- `BUILD_DIR`: build tree (default `$TMPDIR/libseat-aarch64-build`).
- `LIBSEAT_CC`, `LIBSEAT_AR`, `LIBSEAT_STRIP`: force a glibc cross compiler. `LIBSEAT_COMMIT`, `LIBSEAT_URL`: override the pin (40-hex only) or the source URL.
- Options: `-Dlibseat-builtin=enabled -Dlibseat-seatd=enabled -Dlibseat-logind=disabled -Dserver=enabled`, shared and static libseat, no man pages, no examples.
- Output: `bin/seatd`, `bin/seatd-launch`, `lib/libseat.so.1` (+ `.so`, `.a`), `lib/pkgconfig/libseat.pc`, `include/libseat.h`. At the end the script prints `file`, sha256, NEEDED libraries and the highest `GLIBC_` symbol version.
- Weston's meson: `PKG_CONFIG_PATH=<prefix>/lib/pkgconfig`; on the board `LD_LIBRARY_PATH=<board prefix>/lib` and `LIBSEAT_BACKEND=builtin` (or `seatd` with `seatd` running).
- Exit codes: 1 error, 2 no cross toolchain (nothing fetched). Needs host `git meson ninja pkg-config file objdump` and, for the self-bootstrapped route, `clang python3 ar zstd` and network.

Test (offline, stubs only): `sh scripts/build-libseat-aarch64.test.sh`.
