# AGL drm-lease-manager for aarch64 (i.MX95 Linux)

Status (2026-11-28): the source at the pinned commit was read (this document's file:line references are to it), and `scripts/build-dlm-aarch64.sh` **built** `drm-lease-manager`, `dlm-client-test` and `libdlmclient.a` for aarch64 on the x86-64 development machine (record under "Build record"). **Nothing has been run on a board**: the binaries are unexecuted there, and the behaviour described under "Run on the board" is from source only.

## Pinned source

Every source is pinned by a **full commit hash only**. Tag and branch names in this table are for reference and are never used to check anything out.

| Item | Commit | Reference / basis |
| --- | --- | --- |
| drm-lease-manager, `https://gerrit.automotivelinux.org/gerrit/src/drm-lease-manager` | `68c48758c46d93c8e83abb2fb1ec168fa13d1a53` | `master` when read on 2026-11-28 (`git ls-remote`). Version `0.1.0` (`meson.build:4`) |
| libdrm, `https://gitlab.freedesktop.org/mesa/libdrm.git` | `25dec5b91fe4d2638787d033a0b22b6c1dc145e0` | the commit that tag `libdrm-2.4.123` points to (tag object `55c2ca2fa5b6e8dbe1a7aa25135919c8c8a1c023`; commit "build: bump version to 2.4.123"), read 2026-11-28 from the GitLab tags API of project mesa/libdrm. The daemon needs libdrm `>= 2.4.89` (`meson.build:31`) |
| tomlc99 (libtoml), `https://github.com/cktan/tomlc99` | `62ce93ceb713dc49909d0fef1411f9d37bef83f2` | `master` when read on 2026-11-28. Needed because `meson.build:33` has `dependency('libtoml')` and the tree has no wrap for it (`subprojects/` holds only `fff.wrap`). The header at that commit has the `toml_int_at`/`toml_string_in`/`toml_datum_t.u` API that `lease-config.c` uses |

How the script fetches (in `fetch()`):

1. Each pin is checked to be 40 lowercase hex digits before anything else runs. A tag or branch name is rejected.
2. If the commit object is already in the checkout under the deps directory, there is no network access.
3. Otherwise it runs `git fetch --depth 1 origin <hash>`. GitHub, GitLab and AGL gerrit serve a fetch by hash; the drm-lease-manager source was read this way. If a server refuses, the script fetches all branches and tags with explicit destination refspecs (`+refs/heads/*:refs/remotes/origin/*`, `+refs/tags/*:refs/tags/*`, unshallowing first), so every object reachable from them is local.
4. It checks that the commit object exists (`git cat-file -e <hash>^{commit}`), refuses a checkout with local changes, checks out `<hash>` detached, and compares `HEAD` with the pin.

No ref name is ever resolved, so the fetched refs cannot change what gets built.

Override a pin with `DLM_COMMIT`, `LIBDRM_COMMIT` or `TOML_COMMIT` (full hashes), and a URL with `DLM_URL`, `LIBDRM_URL` or `TOML_URL` (e.g. a mirror). Sources go into `$CONNECTED_DEPS_DIR`, or the directory given as the argument, as `drm-lease-manager/`, `libdrm/` and `tomlc99/`. The script refuses `/tmp` and `/var/tmp`. Sources and binaries are not committed.

Options of the tree (`meson_options.txt`): `enable-docs` (default true), `enable-tests` (false, needs `check` and `fff`), `enable-systemd` (false), `runtime_subdir` (`run/drm-lease-manager`). The script turns docs, tests and systemd off, so neither Doxygen nor `check` is needed.

## Build

```sh
scripts/build-dlm-aarch64.sh [DEPS_DIR]
```

Host tools: `git`, `meson`, `ninja`, `pkg-config`, `file`. The script picks the first cross toolchain it finds and prints it (`cross toolchain: ...`):

1. `DLM_CC`: a full compiler command, e.g. `zig cc -target aarch64-linux-musl`. Set `DLM_AR`/`DLM_STRIP` with it.
2. `aarch64-linux-gnu-gcc`: glibc, `-static`.
3. `aarch64-linux-musl-gcc`: musl, `-static`.
4. `zig cc -target aarch64-linux-musl`: musl, `-static`. zig bundles musl and its headers, so it needs no sysroot, but it needs **meson 1.6.0 or newer**: older meson does not recognise zig's linker. With an older meson the script prints `zig found, but meson <version> cannot drive zig cc (needs meson >= 1.6.0); trying the next route` and goes on to routes 5 and 6 (section "zig route and the host's libc6-dev" below).
5. `clang --target=aarch64-linux-gnu --sysroot=$DLM_SYSROOT -fuse-ld=lld`: needs `ld.lld` and a sysroot that has `usr/include`.
6. Self-bootstrapped (used on the development machine): `clang`, `python3`, `ar` and `zstd` on the host and nothing else. The script downloads Debian stable (trixie) packages over https, checks each SHA256 against the `Packages.xz` index, and unpacks them (no root, nothing installed) into `$DEPS/aarch64-toolchain`: an arm64 glibc sysroot (`libc6-dev`, `libc6`, `linux-libc-dev`, `libgcc-14-dev`, `libgcc-s1`, `libcrypt-dev`, `libcrypt1`) and the x86-64 build of aarch64 GNU binutils (`binutils-aarch64-linux-gnu` and its libraries `binutils-common`, `libjansson4`, `libsframe1`) as the linker/ar/strip. clang does the code generation, with `--ld-path` given at link time only. Versions used are written to `$DEPS/aarch64-toolchain/VERSIONS`.

If none is found, it prints what is missing and exits with status 2 **before** fetching or creating anything.

The build steps:

- libdrm: static, GPU drivers, tests and man pages off (the `-D` options are accepted at the pin: the build ran).
- tomlc99: compiled by hand into `libtoml.a`, plus a `libtoml.pc`.
- drm-lease-manager and `libdlmclient`: built with `-static`.

Everything goes into `$BUILD_DIR/out`. `$BUILD_DIR` defaults to `$TMPDIR/dlm-aarch64-build`, else `<repo>/target/dlm-aarch64-build`. A cross file restricts pkg-config to that prefix. At the end the script prints `file out/bin/drm-lease-manager`, fails unless it is an aarch64 executable, and warns if it is not statically linked. A good result reads `ELF 64-bit LSB executable, ARM aarch64 ... statically linked`. The musl routes give a binary that does not depend on the board's glibc.

The default meson `localstatedir` is relative to the prefix, so the compiled-in socket directory is a build-host path, not a board path. Always set `DLM_RUNTIME_PATH` at run time (below).

### zig route flags (2026-12-07)

The zig route of `scripts/build-dlm-aarch64.sh` now passes `-D_GNU_SOURCE -include string.h` to `zig cc -target aarch64-linux-musl`. Since 2026-12-08 these flags are in the meson cross file's `c_args` (and on the hand-compiled tomlc99 line), no longer in the compiler command itself; see "zig route and the host's libc6-dev" below. Reason (observed 2026-12-03 in the demo walk, section 9 of `docs/wp5-demo.md`): zig's clang rejects implicit function declarations, and the pinned sources use `strerror` (`lease-server.c`) and, in libdrm under musl, `strdup` without the feature macros or `<string.h>`. Without the flags the route failed; `DLM_CC` set by hand with the same flags worked.

Observed 2026-12-07: ran the fixed route on an x86-64 host with zig 0.13.0, meson 1.6.1 and ninja 1.12.1 (fetched into the dependency cache, no root) at the pinned commits (drm-lease-manager `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, libdrm `25dec5b91fe4d2638787d033a0b22b6c1dc145e0`, tomlc99 `62ce93ceb713dc49909d0fef1411f9d37bef83f2`). Exit 0; `drm-lease-manager` and `libdlmclient.a` were produced as static aarch64 ELF (checked with a stand-in `file`, since the host had none: it read the ELF header and the absence of an interpreter, not real `file` output). One harmless `'_GNU_SOURCE' macro redefined` warning in `lease-manager.c`. Not run: the binaries were not executed on a board. `sh -n` fails on dash (bash arrays in the script, shebang is bash, already so before this change); `bash -n` passes (observed 2026-12-07). Superseded 2026-12-08: the script is POSIX sh now and `sh -n` passes under dash.

Host conditions of this record (added 2026-12-08, from the record itself): meson **1.6.1**, zig 0.13.0, ninja 1.12.1. Whether that host had glibc headers in `/usr/include` (`libc6-dev`) was **not recorded**. With meson 1.6.1 it does not matter (read from source and observed 2026-12-08, section below).

### zig route, plain run (observed 2026-12-08 (host build))

Observed 2026-12-08 (host build): ran `bash scripts/build-dlm-aarch64.sh <deps dir>` with no `DLM_CC`, `DLM_AR` or `DLM_STRIP` set and no aarch64 gcc on `PATH`, so the script printed `cross toolchain: zig cc -target aarch64-linux-musl (musl, -static)`. Host tools were fetched without root into the dependency cache, nothing system-wide: zig 0.13.0 (the `ziglang.org` x86-64 Linux tarball), meson 1.6.1 and ninja 1.11.1 (PyPI wheels, unpacked), and `file` 5.45 (Ubuntu package unpacked, because the host had none). Pins used: drm-lease-manager `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, libdrm `25dec5b91fe4d2638787d033a0b22b6c1dc145e0`, tomlc99 `62ce93ceb713dc49909d0fef1411f9d37bef83f2` (the script's own check that `HEAD` equals each pin passed).

Result: exit 0. Artefacts under `<build dir>/out`, with real `file` output:

- `bin/drm-lease-manager`: `ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, with debug_info, not stripped`
- `bin/dlm-client-test`: `ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, with debug_info, not stripped`
- `lib/libdlmclient.a`: `current ar archive`
- `include/libdlmclient/dlmclient.h`

Notes: the zig route sets `STRIP=true`, so the binaries are not stripped (observed). One `'_GNU_SOURCE' macro redefined` warning (as on 2026-12-07) and a few upstream warnings (format, sign-compare, unused parameter) in the pinned sources; none stopped the build. The script is bash-only and was run with `bash`. The script was not changed and no script defect showed up in this run.

Host conditions of this record (added 2026-12-08, from the record itself): meson **1.6.1** (PyPI wheel), zig 0.13.0, ninja 1.11.1. Whether that host had `libc6-dev` in `/usr/include` was **not recorded**. The bash-only note is superseded: the script is POSIX sh since 2026-12-08.

### zig route and the host's libc6-dev (observed 2026-12-08)

Background: the second host walk-through of 2026-12-08 in `docs/wp5-demo.md` (section 8) ran the plain zig route on an x86-64 Ubuntu 24.04 host with `libc6-dev` installed and meson **1.3.2**. It failed at the libdrm configure step with `Unable to get clang pre-processor defines` / `/usr/include/string.h:26:10: fatal error: 'bits/libc-header-start.h' file not found`.

Cause. There are two causes, and both depend on the **meson version**. `libc6-dev` only decides which error text appears.

1. Defines probe (observed 2026-12-08, and read from source in the meson wheels). meson 1.3.2 and 1.4.0 probe the compiler with `<cc> -E -dM -`, reading from stdin with no `-x c` (`mesonbuild/compilers/detect.py`, `_get_clang_compiler_defines`). meson 1.5.0, 1.6.0 and 1.6.1 try `-x c -E -dM -` first. zig 0.13.0's `cc` adds its bundled musl include directories for stdin input only when `-x c` is given (observed with `-v`). Without `-x c`, clang's default search list is `/usr/local/include` and `/usr/include`. The old compiler command contained `-include string.h`, so on a host with `libc6-dev` the glibc `string.h` was pulled in and failed. **Inferred, not measured**: on a host without `libc6-dev`, the same probe fails with `'string.h' file not found` instead (`/usr/include` could not be emptied here to check).
2. Linker detection (observed 2026-12-08). After fix 1, meson 1.3.2 stops at the next step: `Unable to detect linker for compiler 'zig cc -target aarch64-linux-musl -Wl,--version -static'`, whose output is `zig ld 0.13.0`. The `zig ld` case of `mesonbuild/linkers/detect.py` is present in meson 1.6.0 and 1.6.1 and absent in 1.3.2, 1.4.0 and 1.5.0 (read from source in each wheel).

So the passing records above ran meson 1.6.1, and the failing walk-through ran 1.3.2. This explains both without any difference in host headers. Nothing above was run on, or says anything about, a board.

Fix in `scripts/build-dlm-aarch64.sh` (2026-12-08):

- `-D_GNU_SOURCE -include string.h` moved from the zig compiler command to the cross file's `c_args = ['-D_GNU_SOURCE', '-include', 'string.h']` and to the tomlc99 compile line. meson does not pass `c_args` to the defines probe, so the probe no longer depends on `/usr/include`. The real compile steps use file inputs, which get zig's musl headers.
- The zig route is taken only when `meson --version` is 1.6.0 or newer. Otherwise the script says so and tries the next route. No meson on `PATH` still selects zig, and the host-tool check then reports `missing host tool: meson`.
- The script is now POSIX sh (`#!/bin/sh`, no arrays, `[[`, `${!v}`, `BASH_SOURCE`, `pipefail` or `local`). `sh -n` passes under dash, and `bash -n` passes too.

Rebuild, observed 2026-12-08. x86-64 Linux host (Ubuntu 24.04) **with `libc6-dev` 2.39 installed** (glibc headers in `/usr/include`), no aarch64 gcc. On `PATH`: clang 18 and python3, plus tools fetched without root into the dependency cache: zig 0.13.0 (the `ziglang.org` x86-64 Linux tarball, SHA256 `d45312e61ebcc48032b77bc4cf7fd6915c11fa16e4aad116b66c9468211230ea`), meson wheels from PyPI (each SHA256 checked against PyPI's JSON), ninja 1.11.1 (PyPI wheel), and `file` 5.45 and `zstd` 1.5.5 unpacked from the distribution's packages. The script was run as `sh scripts/build-dlm-aarch64.sh <deps dir>` (dash), with no `DLM_CC`, with a fresh build directory each time, at the three pins (drm-lease-manager `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, libdrm `25dec5b91fe4d2638787d033a0b22b6c1dc145e0`, tomlc99 `62ce93ceb713dc49909d0fef1411f9d37bef83f2`, fetched by hash from their servers on the first run of the day).

| Script | meson | Result (observed 2026-12-08) |
| --- | --- | --- |
| before the fix (run with `bash`) | 1.3.2 | **fails**, exit 1: `Unable to get clang pre-processor defines` … `'bits/libc-header-start.h' file not found` (reproduces the walk-through) |
| before the fix (run with `bash`) | 1.6.1 | **passes**, exit 0: zig route, static aarch64 binaries |
| after the fix | 1.6.1 | **passes**, exit 0, 18 s: `cross toolchain: zig cc -target aarch64-linux-musl (musl, -static)`; `out/bin/drm-lease-manager` and `out/bin/dlm-client-test`: `ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, with debug_info, not stripped`; `out/lib/libdlmclient.a`, `libdrm.a`, `libtoml.a`, `out/include/libdlmclient/dlmclient.h`; one `'_GNU_SOURCE' macro redefined` warning, as before |
| after the fix | 1.6.0 | **passes**, exit 0, 19 s, same artefacts and `file` output |
| after the fix | 1.5.0 | zig skipped (`zig found, but meson 1.5.0 cannot drive zig cc (needs meson >= 1.6.0); trying the next route`); with no `zstd` on `PATH`, no other route was usable, so exit 2 with the "no usable aarch64 Linux cross toolchain" message, before any fetch |
| after the fix | 1.3.2 | same as 1.5.0 without `zstd` (exit 2). With `zstd` added to `PATH`: zig skipped, route 6 taken, **passes**, exit 0, 44 s, `ELF 64-bit LSB executable, ARM aarch64, version 1 (GNU/Linux), statically linked, for GNU/Linux 3.7.0, stripped` |

Result: on a host with `libc6-dev`, the plain zig route **passes** with meson 1.6.0 or newer. With an older meson, the script now skips zig and uses another route instead of failing inside meson. `scripts/build-dlm-aarch64.test.sh` passes under bash, and also passes when it runs the script with dash (observed 2026-12-08). This is a host cross-build only: no binary was run, on a board or under emulation.

This is a host cross-build only. Nothing was run on a board and nothing here says how the binaries behave there.

### Build record (2026-11-28)

Run on the x86-64 development machine (Linux 6.18, Gentoo) with `scripts/build-dlm-aarch64.sh`, route 6 above. Nothing was installed and no root was used; sources went into `$CONNECTED_DEPS_DIR`, the build tree into `$TMPDIR`.

- Sources: drm-lease-manager `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, libdrm `25dec5b91fe4d2638787d033a0b22b6c1dc145e0`, tomlc99 `62ce93ceb713dc49909d0fef1411f9d37bef83f2` (all fetched by hash from the real servers: gerrit.automotivelinux.org, gitlab.freedesktop.org, github.com).
- Compiler: clang 22.1.8 (`--target=aarch64-linux-gnu`), meson 1.11.2, ninja.
- Sysroot and linker (Debian trixie 13.8, from `deb.debian.org`): libc6/libc6-dev 2.41-12+deb13u5 (glibc 2.41, static `libc.a`), linux-libc-dev 6.12.117-1, libgcc-14-dev 14.2.0-19, libcrypt 4.4.38-1; GNU ld/ar/strip 2.44-3 (`binutils-aarch64-linux-gnu`).
- Result of the script (`file`, after `strip`):

```
out/bin/drm-lease-manager: ELF 64-bit LSB executable, ARM aarch64, version 1 (GNU/Linux), statically linked, for GNU/Linux 3.7.0, stripped
out/bin/dlm-client-test:   ELF 64-bit LSB executable, ARM aarch64, version 1 (GNU/Linux), statically linked, for GNU/Linux 3.7.0, stripped
out/lib/libdlmclient.a     (members: ELF 64-bit relocatable, Machine AArch64: dlm-protocol, socket-path, log, dlmclient)
out/include/libdlmclient/dlmclient.h
```

- `readelf -d out/bin/drm-lease-manager`: "There is no dynamic section in this file", so **no shared libraries are needed**, not even the board's libc or loader. libdrm and libtoml are linked in statically. `dlm-client-test` is linked the same way.
- The build has the compiled-in default socket directory `<prefix>/var/run/drm-lease-manager` of the build host (`--localstatedir var`); always set `DLM_RUNTIME_PATH` (see below).
- `libdlmclient` is only a static archive (`--default-library static`); a program that uses it links `libdlmclient.a` and `dlmclient.h`. The Rust harness does not need it (wire protocol below).

Fixes the first real run needed (all in the script now):

1. No linker: the host has no `ld.lld` and no aarch64 `ld`, so route 6 was added.
2. `--ld-path` in the compiler command made meson's compile-only probes fail under `-Werror=unused-command-line-argument` (`has_header_symbol('sys/sysmacros.h', 'major')` was wrongly false and `xf86drm.c` failed to compile). It is now passed in `c_link_args` only.
3. Upstream's meson install script runs `install -d $DESTDIR/$1` with an absolute `var/run/drm-lease-manager`, which fails without root. Install goes into a staging `DESTDIR` and is copied to the prefix; `--localstatedir var`.
4. `dlm-client-test` is not installed by meson; the script copies it to `out/bin`.
5. Binaries are stripped.

Warnings seen and left alone: the `usage()` format-string warning in `main.c` (the `-h` text bug noted below).

Not tested: any execution. The binaries have not been run, not even under qemu-user (not available). The unit tests (`-Denable-tests`) were off.

#### What the board session must check

1. `file`/`readelf` on the copies in `/tmp` match this record, and `/tmp` on the board is not mounted `noexec` (else run via an exec-permitted directory).
2. `/tmp/drm-lease-manager --help` runs (aarch64 kernel 6.6, static glibc 2.41 needs kernel ≥ 3.7). If it fails with "Illegal instruction", report the CPU features; the build is generic armv8-a.
3. The daemon becomes DRM master on `/dev/dri/card*` only after Weston (or whatever holds master) is stopped; record the exact error if it does not.
4. The daemon needs `DRM_CLIENT_CAP_UNIVERSAL_PLANES` and the atomic cap for `-u`; lease creation needs a kernel with `CONFIG_DRM` lease ioctls (`DRM_IOCTL_MODE_CREATE_LEASE` is core, but the DPU driver must not fail it). Record the `-v` log of the first lease request, including any `EINVAL`/`EPERM` from `drmModeCreateLease`.
5. Plane IDs for the TOML come from WP0; a wrong ID makes lease creation fail (see caveats below).
6. The socket appears at `$DLM_RUNTIME_PATH/<lease name>` and `dlm-client-test` (same `DLM_RUNTIME_PATH`) receives a lease fd; then that the harness's lease client sees only the leased CRTC, connector and planes.
7. On release or client exit, the lease is revoked and the display returns to Weston after restart (board-runner item).

## Run on the board, from /tmp

Nothing is installed into the image. Copy only the binary and a config, then run as root:

```sh
scp drm-lease-manager root@<board>:/tmp/
scp dlm.toml          root@<board>:/tmp/
# on the board:
chmod +x /tmp/drm-lease-manager
mkdir -p /tmp/dlm
DLM_RUNTIME_PATH=/tmp/dlm /tmp/drm-lease-manager --config /tmp/dlm.toml -v -u 1 /dev/dri/card0
```

Config format (`doc/configuration-guide.md` §2–3, `lease-config.c`): an array of `[[lease]]` tables with `name` and `connectors`, plus an optional top-level table named after a connector, with `optional` and `planes`. Plane IDs are kernel object IDs. They are placeholders until WP0 has recorded them:

```toml
[[lease]]
name = "hwlayer"
connectors = ["LVDS-1"]

[LVDS-1]
planes = [<PRIMARY_PLANE_ID>, <OVERLAY_PLANE_ID>]
```

The socket is then `/tmp/dlm/hwlayer` (`<DLM_RUNTIME_PATH>/<lease name>`). A client must use the same `DLM_RUNTIME_PATH`.

Caveats:

- **Option parsing (verified in source).** The short option string is `"vtkhcu:"` (`drm-lease-manager/main.c:46`): `-c` takes **no** argument, and `-u` **requires** one. The long options `--config` and `--enable-universal-plane` are both `required_argument` (`main.c:52-53`).
  - `-c /tmp/dlm.toml` silently drops the path: the next word is taken as the DRM device, and the default `/etc/drm-lease-manager.toml` is used. Write `--config /tmp/dlm.toml` instead.
  - `-u` needs a dummy argument (`-u 1`), and the word after it is not the device. Put the DRM device last.
  - `usage()` also has a stray comma that makes `-h` print the wrong text (`main.c:41-42`).
- Without `-u`, universal planes are off. With it, primary and cursor planes are enumerated too. Whether the listed overlays are accepted on i.MX95 is not tested. On the board's kernel, overlays are shared between CRTCs, and an explicit `planes` list is what permits shared planes (`configuration-guide.md:69-72`).
- On a TOML parse error, a missing `lease` array or a missing `name`, `parse_config()` returns 0. The daemon then silently falls back to one lease per connector, named `card<minor>-<connector>` (`configuration-guide.md:76-90`). Run with `-v` and read the startup log.
- A listed plane ID that does not exist makes lease creation fail (`configuration-guide.md:131-132`).
- Stop the display stack that holds DRM master (e.g. Weston) first, or the daemon cannot become master.
- Only one client per lease: a second `DLM_GET_LEASE` is refused unless `-t` (`--lease-transfer`) is given (`main.c:130-141`). With `-t`, the old client is disconnected (`main.c:143-146`).

## libdlmclient wire protocol

All references are to commit `68c48758c46d`.

**Socket.** `AF_UNIX`, `SOCK_SEQPACKET`: client `libdlmclient/dlmclient.c:51`; server `drm-lease-manager/lease-server.c:191`, non-blocking, `bind` at `:197`, `listen` with backlog 0 at `:204`. There is one socket per lease name.

**Path.** `common/socket-path.c:27-48` writes `"<dir>/<lease name>"` into `sockaddr_un.sun_path` with `snprintf`.

- `<dir>` is `getenv("DLM_RUNTIME_PATH")` if set. Otherwise it is the compiled-in `DLM_DEFAULT_RUNTIME_PATH` (`meson.build:20-21`: `localstatedir` + `run/drm-lease-manager`, i.e. `/var/run/drm-lease-manager` for a system prefix).
- The path must fit in `sun_path` (108 bytes), else `ENAMETOOLONG`. The client connects with `addrlen = sizeof(struct sockaddr_un)` (`dlmclient.c:57-58`).
- The server also holds a lock file named `<socket path>.lock` (`lease-server.c:35,139-165`), and `unlink`s a stale socket before `bind` (`:187`).
- The lease name is the `name` in the TOML, or `card<minor>-<connector>` by default (`configuration-guide.md:76-84`).
- The server does not create the directory: there is no `mkdir` in `lease-server.c`, and the project only installs it (`meson.build:23`). Create it first.

**Request (client → server).** `common/dlm-protocol.h:21-28`:

```c
enum dlm_opcode { DLM_GET_LEASE /*0*/, DLM_RELEASE_LEASE /*1*/ };
struct dlm_client_request { enum dlm_opcode opcode; };
```

- The message is exactly `sizeof(struct dlm_client_request)` = 4 bytes: one native-endian `u32` (a C enum, `int` on aarch64 and x86-64 Linux). `0` means get lease, `1` means release.
- It is sent as one `sendmsg` with a single iovec and no ancillary data (`dlm-protocol.c:49-66`).
- The server reads it with `recvmsg` and rejects any length other than 4 with `EPROTO` (`dlm-protocol.c:24-47`). An unknown opcode is logged and ignored (`lease-server.c:117-135`).

**Reply (server → client).** `send_lease_fd` (`dlm-protocol.c:122-149`) sends one `sendmsg` with:

- **1 byte** of payload, whose content is undefined (the buffer is uninitialised);
- one `SCM_RIGHTS` control message (`cmsg_level = SOL_SOCKET`, `cmsg_type = SCM_RIGHTS`, `cmsg_len = CMSG_LEN(sizeof(int))`) with exactly one fd, the DRM lease fd.

The client side is `receive_lease_fd` (`dlm-protocol.c:68-120`). It calls `recvmsg` with a 1-byte iovec and a `CMSG_SPACE(sizeof(int))` control buffer.

- A zero-length read (the server closed the socket) means refusal and is reported as `EACCES` (`:84-87`).
- A control message carrying any number of fds other than 1 closes them all and gives `EPROTO` (`:101-109`).

There is no status field: **success is a message with one fd, refusal is EOF**. When it cannot satisfy a request, the server disconnects the client (`main.c:135-141`).

**Release.** The client sends `DLM_RELEASE_LEASE` (4 bytes, as above), then closes the lease fd and the socket (`dlmclient.c:140-149`). On its failure path the client also sends a release before closing (`dlmclient.c:130-137`).

- Closing the socket without that message is handled too: the server treats `LS_REQ_CLIENT_DISCONNECT` like a release and revokes the lease (`main.c:159-166`).
- With `-k` (`--keep-on-crash`), a disconnect without an explicit release keeps the lease object open.
- Revoking invalidates the lease fd the client holds (DRM lease revoke), so every ioctl on it fails afterwards.

**A Rust client** therefore does the following:

1. `socket(AF_UNIX, SOCK_SEQPACKET)`.
2. `connect` to `<DLM_RUNTIME_PATH or /var/run/drm-lease-manager>/<name>`, with a full-size `sockaddr_un`.
3. `send` the four bytes `00 00 00 00`.
4. One `recvmsg` with 1 data byte and a control buffer for one `RawFd`; take the fd from the `SCM_RIGHTS` message.
5. Use that fd as a DRM device. It is a lease fd: `drmModeGetResources` shows only the leased objects.
6. On exit, `send` `01 00 00 00` and close both fds.

The client API is `dlm_get_lease(name)`, `dlm_lease_fd()` and `dlm_release_lease()` (`libdlmclient/dlmclient.h`; implemented at `dlmclient.c:108-157`).

A fallback that needs none of this: the kernel lease ioctls (`DRM_IOCTL_MODE_CREATE_LEASE`) from a small leaser, which is also an item of the plan.

## How the source was read

`git fetch --depth 1 https://gerrit.automotivelinux.org/gerrit/src/drm-lease-manager 68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, then `git show FETCH_HEAD:<path>`; tomlc99 the same way from GitHub. That fetch by hash also shows the gerrit server serves the script's primary fetch path. Gitiles and gitweb URLs on the gerrit host return HTTP 404.

Not read: `lease-manager.c` (how planes and CRTCs are put into the lease object), and libdrm's `meson_options.txt` at the pin.

## Build record (2026-12-20, plan 473, OK3572-C coexistence)

Host cross-build in the pool task image (x86-64 Linux 6.8, Ubuntu), to show that the build route works there before the OK3572-C board session. Nothing was run on a board or under emulation, and the binaries are not reused: the board session rebuilds them on its own machine. Tagged observed 2026-12-20 (host build).

- Command: `bash scripts/build-dlm-aarch64.sh "$CONNECTED_DEPS_DIR/dlm-aarch64"`, build tree under `$TMPDIR`. Repository commit `6ae6be3d4f61ffcebde02b12bc8f947247a39851` (script unchanged). Exit status 0.
- Route printed: `cross toolchain: clang --target=aarch64-linux-gnu, Debian arm64 sysroot (glibc, -static), GNU ld (aarch64)` (the self-bootstrapped Debian route, route 6).
- Tool versions: clang 18.1.3 (Ubuntu), meson 1.6.1, ninja 1.11.1, GNU ld (aarch64) 2.44. Sysroot packages: libc6/libc6-dev 2.41-12+deb13u5, linux-libc-dev 6.12.117-1, libgcc-14-dev 14.2.0-19, libcrypt 4.4.38-1, binutils-aarch64-linux-gnu 2.44-3.
- Pins fetched by hash: drm-lease-manager `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, libdrm `25dec5b91fe4d2638787d033a0b22b6c1dc145e0`, tomlc99 `62ce93ceb713dc49909d0fef1411f9d37bef83f2`.
- The image had no meson. The first run stopped with `missing host tool: meson`. meson 1.6.1 was installed with pip into a venv in `$CONNECTED_DEPS_DIR/meson-venv` and put on `PATH`; the second run succeeded. This is an image gap (no `meson`), not a script fault.

```
out/bin/dlm-client-test:   ELF 64-bit LSB executable, ARM aarch64, version 1 (GNU/Linux), statically linked, BuildID[sha1]=9f733d9d85f9e8360021e220ddb21010895e5105, for GNU/Linux 3.7.0, stripped
out/bin/drm-lease-manager: ELF 64-bit LSB executable, ARM aarch64, version 1 (GNU/Linux), statically linked, BuildID[sha1]=dcef2b65d120a9cd1228a9a1197f6fc81d266e76, for GNU/Linux 3.7.0, stripped
```

```
b7718601d1d7ab3aafe4dcb0450dbf7c6326523c10cf3c8bfd6ea5546161022e  drm-lease-manager
27871a19053171271bbacd94cea062a6d794694ad7c83b4c3279c4aaf58b9023  dlm-client-test
```

- `scripts/build-dlm-aarch64.test.sh` passes ("all passed") under `bash`. Under `sh` (dash) it cannot start: the test file itself uses bash arrays (`#!/usr/bin/env bash`, syntax error at line 26). The script under test is POSIX sh and is unaffected.
- Not measured: execution of either binary.
