# libseat and seatd for aarch64 (OK3572-C, Weston 15)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Status (2026-12-20): `scripts/build-libseat-aarch64.sh` **built** libseat (shared and static) and the `seatd` server for aarch64 on the host, from a pinned seatd commit. Nothing was run on a board: no board was touched by this item. Portability evidence only, never M1, M2 or M3.

Tags: *observed 2026-12-20 (host build)*, *read from source*, *inferred*, *not measured*.

## Why

- Weston 15.0.0 (commit `c9c305121cfb3427182eaf3761961094b1196b99`) requires libseat `>= 0.4` for the DRM backend: `libweston/meson.build` has `dependency('libseat', version: '>= 0.4')` inside `if get_option('backend-drm')`, and `libweston/launcher-libseat.c` is the only launcher in `libweston/` (`launcher-impl.h`, `launcher-util.c`, `launcher-libseat.c`). *read from source* (fetched 2026-12-20, depth 1). Whether the AGL lease patches change this is the business of the Weston build item.
- The OK3572-C has Buildroot SysV init, no systemd and no seatd (observed 2026-12-20, `docs/observed/ok3572-c-coexistence-2026-12-20/preflight.md`, "Init" row). The factory `drm-backend.so` is linked against libc, libdrm, libudev, libinput and others, but not libseat (library names from `strings`, same preflight).
- libseat's builtin backend runs the seat server inside the client process, so no daemon and no logind are needed. The `seatd` binary is built too, so the `seatd` backend can be used instead (`LIBSEAT_BACKEND=seatd`). *read from source*: `meson_options.txt` (`libseat-builtin`, `libseat-seatd`, `libseat-logind`, `server`). Which backend works on the board with the DRM/VT permissions there is *not measured*.

## Pin

| Item | Commit | Basis |
| --- | --- | --- |
| seatd, `https://git.sr.ht/~kennylevinsen/seatd` | `daa8196e10b180b8b0caeafa8e5f860eb1bd6706` | the commit that tag `0.9.3` points to (`git ls-remote`, peeled `^{}` entry, 2026-12-20), version 0.9.3. The newest tag then; the branch head was later (`92b1617c50f710699b3a6db6b0cd8197bf3f62ca`, not used). The script checks out only the hash. |

Toolchain route (same as `docs/dlm-aarch64.md` route 6, observed 2026-12-20 on an x86-64 Linux host with clang 18.1.3 and no aarch64 gcc): clang `--target=aarch64-linux-gnu`, Debian trixie arm64 sysroot (libc6/libc6-dev 2.41-12+deb13u5, linux-libc-dev 6.12.117-1, libgcc-14-dev 14.2.0-19, libcrypt 4.4.38-1) and GNU ld/ar/strip/objdump 2.44-3 (`binutils-aarch64-linux-gnu`), all unpacked without root into `$CONNECTED_DEPS_DIR/aarch64-toolchain`, SHA256 checked against the Debian index. meson 1.6.1 (PyPI wheel) in a venv in `$CONNECTED_DEPS_DIR/meson-venv`. **The image has no meson** (as in `docs/dlm-aarch64.md`): that is the image's lack, and the venv is the documented fix. ninja, pkg-config, file, objdump, git, zstd were on the image.

One difference from the dlm build: the outputs are **dynamic** glibc objects, not static, because Weston links `libseat.so.1`. The Debian packages leave the merged-usr symlink `/lib -> usr/lib` out, so the dynamic link failed at first with `cannot find /lib/aarch64-linux-gnu/libc.so.6 inside .../sysroot` (meson's `find_library('rt')`, observed 2026-12-20). The script now creates that symlink in the sysroot; the static dlm build does not need it.

## Build

`sh scripts/build-libseat-aarch64.sh "$CONNECTED_DEPS_DIR/libseat-aarch64"` with the venv's `bin` on `PATH`; about 10 s after the toolchain is cached. meson options: `-Dlibseat-builtin=enabled -Dlibseat-seatd=enabled -Dlibseat-logind=disabled -Dserver=enabled -Dexamples=disabled -Dman-pages=disabled --default-library both --buildtype release`. The resulting `libseat.pc` says `have_seatd=true have_logind=false have_builtin=true`, `Libs.private: -lrt`.

## Outputs (observed 2026-12-20, host build)

Stripped. Same sha256 from a second build with a different prefix and build directory (observed 2026-12-20), so these do not depend on the paths.

| File | Type | sha256 |
| --- | --- | --- |
| `bin/seatd` | ELF 64-bit LSB pie executable, ARM aarch64, dynamic, interpreter `/lib/ld-linux-aarch64.so.1`, for GNU/Linux 3.7.0; NEEDED `libc.so.6` | `d0d2e6cbf412b4f8822fcad91b9b76fb4aba85d71299ea39dbcbda767f0d7fea` |
| `lib/libseat.so.1` (`libseat.so` links to it) | ELF 64-bit LSB shared object, ARM aarch64; NEEDED `libc.so.6` | `9149e7c9f504f12de31d847bd76ee7a91f1bab81b5abd75ade5e964e24606aae` |
| `bin/seatd-launch` | aarch64 executable | `20eaeab9127253867622d1a579dc22b64321fc9d3e5ab1ee59fbbf1154d05d8f` |
| `lib/libseat.a` | static archive (hash from the first build only; not compared with the second) | `8c382f86ed3df3b41b7763f8b30eb75970b83fcab1938a00f49fea0f69863552` |

Also installed: `include/libseat.h`, `lib/pkgconfig/libseat.pc` (its `prefix=` is the build prefix, so its hash is path-dependent and not recorded).

## GLIBC comparison

`objdump -T` of the outputs (observed 2026-12-20, host build):

| Output | `GLIBC_` versions needed |
| --- | --- |
| `lib/libseat.so.1` | 2.17, 2.28 |
| `bin/seatd` | 2.17, 2.28, 2.33, 2.34 |

**Highest needed: GLIBC_2.34** (`seatd`; `libseat.so.1` alone: 2.28). The sysroot's glibc is 2.41, but the build links against symbol versions, not the sysroot's version, so a glibc of 2.34 or newer on the board satisfies both files.

The board's glibc version is **not measured**: the 2026-12-20 preflight records Buildroot 2025.02.7 and `libc.so.6` among the library names of `drm-backend.so` and `libweston-14.so`, but no glibc version, and `readelf`/`ldd` are absent there. **Inferred**: a Buildroot 2025.02 glibc toolchain is far newer than 2.34 (Buildroot's glibc is 2.39 or newer at that release; the figure itself is from memory, not from a source read here), so the outputs should load. The run itself is not measured; the Weston build item, or the board session, should check with `/lib/libc.so.6` (it prints its version when executed) before relying on this. If the board's libc were uClibc or musl instead (nothing observed points that way, since the preflight shows `libc.so.6`), these outputs would not run.

The dynamic loader name `/lib/ld-linux-aarch64.so.1` on the board is likewise *not measured*.

## Use by the next item

- Weston's meson: `PKG_CONFIG_PATH=$CONNECTED_DEPS_DIR/libseat-aarch64/lib/pkgconfig` (with the cross file's `pkg_config_libdir` pointing there too). The `.pc` has no `Requires`, so no other pkg-config entry is needed.
- On the board: copy `lib/libseat.so.1` next to Weston's private libraries and set `LD_LIBRARY_PATH`; `LIBSEAT_BACKEND=builtin` selects the in-process backend. Whether the builtin backend can open `/dev/dri/card0` and input nodes as the session user, and whether it tries VT switching on a board with no VT, is *not measured*.

## Not done

Not built: Weston, libdlmclient (see `docs/dlm-aarch64.md`). No board access. No run of `seatd` even under qemu: *not measured*.
