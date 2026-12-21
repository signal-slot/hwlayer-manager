# Weston 15.0.2 + AGL drm-lease for aarch64: private prefix for the OK3572-C

Date: 2026-12-20. Host-only work for WP5-07: portability evidence only, which counts toward no milestone (not M1, M2 or M3). Nothing here was run on a board or under emulation. The board session is a later item.

Tags used:

- **observed 2026-12-20 (host build)**: seen in this build on the task host.
- **read from source**: read in the pinned sources.
- **inferred**: concluded, not seen.
- **not measured**: not checked at all.

Starting points: `docs/agl-weston15-lease-build-source.md` (tag, patches, needs-versus-board table) and `docs/dlm-aarch64.md` (drm-lease-manager). Script: [`scripts/build-weston-lease-aarch64.sh`](../scripts/build-weston-lease-aarch64.sh). Its README and offline test sit next to it.

**Result: a working aarch64 private prefix** (observed 2026-12-20, host build). It contains:

- `weston`, `drm-backend.so`, `kiosk-shell.so`, `libexec_weston` with the AGL lease client compiled in;
- `libdlmclient.a`, linked into Weston;
- `drm-lease-manager`;
- all libraries except glibc and `libudev`.

The highest glibc symbol version any file references is **`GLIBC_2.34`**. Nothing found makes the run "blocked by the image". One open condition stays: the board's glibc must be 2.34 or newer. Its version was **not measured** (section 6).

## 1. Pins

Every source is fetched by full commit hash. Tag names are references only; the script never resolves them. The script uses the same fetch logic as `build-dlm-aarch64.sh`: fetch by hash, falling back to all branches and tags, then a detached checkout and a check that `HEAD` equals the pin. The tag-to-commit mapping was read with `git ls-remote` on 2026-12-20.

| Name (`<NAME>_COMMIT`) | Source | Commit | Reference |
|---|---|---|---|
| `WESTON` | gitlab.freedesktop.org/wayland/weston | `de09947fc128d4c7af3d8e292a1044a812aee954` | `15.0.2` (tag object `c3c97480…`) |
| `METAAGL` | gerrit.automotivelinux.org AGL/meta-agl | `3cb893411904a7fe1ff27e9c76011c8210f012ce` | patch source (`meta-agl-drm-lease/recipes-graphics/weston/weston/`) |
| `DLM` | gerrit.automotivelinux.org src/drm-lease-manager | `68c48758c46d93c8e83abb2fb1ec168fa13d1a53` | same pin as `build-dlm-aarch64.sh` |
| `LIBDRM` | gitlab.freedesktop.org/mesa/libdrm | `25dec5b91fe4d2638787d033a0b22b6c1dc145e0` | `libdrm-2.4.123` |
| `TOML` | github.com/cktan/tomlc99 | `62ce93ceb713dc49909d0fef1411f9d37bef83f2` | as in `build-dlm-aarch64.sh` |
| `LIBSEAT` | git.sr.ht/~kennylevinsen/seatd | `daa8196e10b180b8b0caeafa8e5f860eb1bd6706` | `0.9.3` (see note) |
| `WAYLAND` | gitlab.freedesktop.org/wayland/wayland | `a9fec8dd65977c57f4039ced34327204d9b9d779` | `1.23.1` (the board's libwayland is 1.23.1 by file name) |
| `WLPROTO` | gitlab.freedesktop.org/wayland/wayland-protocols | `88223018d1b578d0d8869866da66d9608e05f928` | `1.47` (Weston needs >= 1.46) |
| `LIBFFI` | gitlab.freedesktop.org/gstreamer/meson-ports/libffi | `83d0cfd00d7d37af4b4349511d29f1f0512621b3` | head of branch `meson` on 2026-12-20; soname `libffi.so.7` |
| `EXPAT` | github.com/libexpat/libexpat | `f31adfd584b7f6c50bbf4d22eb928538ffc9145a` | `R_2_7_5`, host only (for `wayland-scanner`) |
| `PIXMAN` | gitlab.freedesktop.org/pixman/pixman | `46655e15671e1ca62d699821d75a85d341d7229c` | `pixman-0.44.2` |
| `ZLIB` | github.com/madler/zlib | `51b7f2abdade71cd9bb0e7a373ef2610ec6f9daf` | `v1.3.1` |
| `LIBPNG` | github.com/pnggroup/libpng | `cd952f49f95bb27154ae77dbb103032d95f6e580` | `v1.6.59` |
| `CAIRO` | gitlab.freedesktop.org/cairo/cairo | `4541e0cd3a751b85e52e2a83d02ac6145a5efa85` | `1.18.4` |
| `XKBCOMMON` | github.com/xkbcommon/libxkbcommon | `7a31e3585edf78be281559377e26d15f8c4bc655` | `xkbcommon-1.7.0` |
| `LIBEVDEV` | gitlab.freedesktop.org/libevdev/libevdev | `a158f468affb059669189454a52b0d78c563618b` | `libevdev-1.13.7` |
| `MTDEV` | bitmath.org/git/mtdev.git | `9035c2225494b80b02e985fc7ee77880e0bd6993` | `v1.1.7` |
| `LIBINPUT` | gitlab.freedesktop.org/libinput/libinput | `917783150a5bab7d55eedc5714f1b49b192426ac` | `1.29.2` |
| `DISPLAYINFO` | gitlab.freedesktop.org/emersion/libdisplay-info | `66b802d05b374cd8f388dc6ad1e7ae4f08cb3300` | `0.2.0` (Weston needs >= 0.2.0, < 0.4.0) |

Notes on the pins:

- **libseat pin.** `docs/agl-weston15-lease-build-source.md` names `92b1617c50f710699b3a6db6b0cd8197bf3f62ca` as "the clone head, not a tag". This build pins the commit of tag `0.9.3` instead: `daa8196e…` (read from `git ls-remote` 2026-12-20).
- **Patches.** The three AGL patches are applied in the order of `weston_agl-drm-lease.inc`:
  1. `0001-backend-drm-Add-method-to-import-DRM-fd.patch`
  2. `0002-Add-DRM-lease-support.patch`
  3. `0001-compositor-do-not-request-repaint-in-output_enable.patch`

  They are applied with `git apply` to an exported copy of the Weston tree, so the checkout stays clean. All three applied without error (observed 2026-12-20, host build).
- **Our own fix, not an AGL patch.** With `WESTON_FD_FIX=1`, the default, the script changes `int drm_fd;` to `int drm_fd = -1;` in `frontend/drm-lease.c`. This fixes the uninitialised return value when `dlm_get_lease()` fails (read from source; `docs/agl-weston15-lease-build-source.md` section 3). `WESTON_FD_FIX=0` builds the AGL patches exactly as published.

## 2. Toolchain and host tools

- **Cross compiler.** Code generation is done by the host `clang` (`Ubuntu clang version 18.1.3`) with `--target=aarch64-linux-gnu`.
- **Sysroot and host tools.** The script downloads Debian **bookworm** packages over https, checks each SHA256 against the bookworm `Packages.xz` index, and unpacks them into `$DEPS_DIR/weston-aarch64-toolchain`. Nothing is installed and no root is needed. Package versions are written to its `VERSIONS` file. Observed 2026-12-20:
  - arm64 sysroot: `libc6`/`libc6-dev` 2.36-9+deb12u14, `linux-libc-dev` 6.1.176-1, `libgcc-12-dev`/`libgcc-s1`/`libstdc++-12-dev`/`libstdc++6` 12.2.0-14+deb12u1, `libcrypt` 1:4.4.33-2, `libudev-dev`/`libudev1` 252.39-1~deb12u2, `libcap2` 1:2.66-4+deb12u3+b1.
  - amd64 host tools: `binutils-aarch64-linux-gnu`/`binutils-common`/`libbinutils` 2.40-2 (GNU ld 2.40), `libjansson4` 2.14-2, `bison` 3.8.2, `m4` 1.4.19-3. The pool image has neither bison nor m4, and xkbcommon needs a yacc.
- **Why bookworm.** Its glibc 2.36 is an upper bound on the symbol versions any linked object can reference. The board's glibc version is not measured (section 6).
- **Host tools the script requires.** The script checks for these before any download: `git meson ninja pkg-config cmake cc clang clang++ python3 ar zstd xz file readelf objdump`. meson must be 1.1 or newer.
  - On the task host, **meson was missing**, as `docs/dlm-aarch64.md` already records for this pool image. meson 1.6.1 was installed with pip into `$CONNECTED_DEPS_DIR/meson-venv` and put on `PATH`.
  - The other tools were already present: ninja 1.11.1, cmake 3.28.3, pkg-config (pkgconf) 1.8.1, file 5.45.
  - The host had **no aarch64 gcc, no wayland-scanner, no expat and no bison**. wayland-scanner and expat are built natively by the script from the pinned `WAYLAND` and `EXPAT` sources.
  - libdisplay-info reads the host's `/usr/share/hwdata/pnp.ids` at build time. It was present on the task host; the script stops with a clear message if it is missing.
- **libudev is link-only.** It comes from the sysroot through a generated `libudev.pc`. At run time the board's own `libudev.so.1` is used. The board has that file (observed 2026-12-20, preflight row "drm-backend link"). The prefix references only symbol version `LIBUDEV_183` (observed 2026-12-20, host build, 71 references). Whether the board's libudev exports `LIBUDEV_183` is **not measured**. It is inferred: systemd's libudev and eudev keep the same version script.
- **mtdev has only autotools.** Its six C files are compiled by hand into `libmtdev.so.1` with a hand-written `mtdev.pc`, the same approach `build-dlm-aarch64.sh` uses for tomlc99.

## 3. Build

```sh
python3 -m venv "$CONNECTED_DEPS_DIR/meson-venv"                  # only because the image has no meson
"$CONNECTED_DEPS_DIR/meson-venv/bin/pip" install meson==1.6.1
PATH=$CONNECTED_DEPS_DIR/meson-venv/bin:$PATH \
  sh scripts/build-weston-lease-aarch64.sh "$CONNECTED_DEPS_DIR"
```

Optional environment: `BUILD_DIR`, `WL_PREFIX` (default `/tmp/wl`), `WL_JOBS`, `WESTON_FD_FIX`, and `<NAME>_COMMIT`/`<NAME>_URL` for any name in section 1.

Build steps, in order:

1. Native expat and wayland-scanner 1.23.1.
2. Cross-built with cmake: zlib and libpng. zlib is built from an exported copy, because its CMakeLists renames `zconf.h` inside the source tree.
3. Cross-built with meson: libffi, wayland (libraries only), wayland-protocols, pixman, cairo (png/zlib only: no fontconfig, freetype, X or glib), xkbcommon (X, Wayland, tools, docs and registry off; XKB root `/usr/share/X11/xkb`), libevdev, mtdev (by hand), libinput (libwacom, debug-gui, tests and docs off), libdisplay-info, libdrm (shared, no GPU drivers), libseat (client only).
4. tomlc99 and drm-lease-manager (`libdlmclient.a` static and PIC). Its `localstatedir` is `$WL_PREFIX/var`, so the compiled-in socket directory is `/tmp/wl/var/run/drm-lease-manager`.
5. Weston, configured with the option block of `docs/agl-weston15-lease-build-source.md` section 4 unchanged, plus the meson defaults:

   ```
   -Dbackend-drm=true -Dbackend-default=drm -Dbackend-headless=false -Dbackend-wayland=false
   -Dbackend-x11=false -Dbackend-rdp=false -Dbackend-vnc=false -Dbackend-pipewire=false
   -Drenderer-gl=false -Drenderer-vulkan=false -Dxwayland=false -Dpipewire=false -Dremoting=false
   -Dsystemd=false -Dcolor-management-lcms=false -Dimage-jpeg=false -Dimage-webp=false
   -Dshell-desktop=false -Dshell-ivi=false -Dshell-lua=false -Dshell-kiosk=true
   -Ddeprecated-shell-fullscreen=false -Ddeprecated-screenshare=false -Dtools=[]
   -Ddemo-clients=false -Dsimple-clients=shm -Dwcap-decode=false -Dresize-pool=false
   -Dtests=false -Ddoc=false -Ddrm-lease=true
   ```

   meson accepted this block at the tag (observed 2026-12-20, host build). The script checks that `BUILD_DRM_LEASE_CLIENT` is set in the generated `config.h`.

How the parts are linked:

- Every target is configured with `--prefix /tmp/wl` and installed with `DESTDIR` into a staging tree.
- Every ELF file carries `-Wl,-rpath,$ORIGIN:$ORIGIN/../lib:$ORIGIN/../../lib:$ORIGIN/../lib/weston` as a DT_RUNPATH. It also uses `-static-libgcc` and `-ffile-prefix-map`.
- No libstdc++ or libgcc_s is needed (observed, NEEDED lists in section 5).

### Runs (observed 2026-12-20, host build)

Repository commit `0141fc61361718c671740caff81b27867a301fd5` plus this item's script.

- The first full run downloaded the toolchain and all 19 sources. Script defects that came up then were fixed in the script; none remains.
  - bookworm binutils needs `libbinutils`.
  - libpng's `genout.cmake` needs a compiler wrapper.
  - zlib dirties its own source tree.
  - libffi has no `tests` option.
  - meson drops a `$ORIGIN/..` rpath at install.
  - `libexec_weston` lives in `lib/weston`.
- The final runs were made from an empty `BUILD_DIR` with sources cached: **exit 0, about 35 s** wall time on 8 cores.
- Two separate runs produced the **same BuildIDs**, e.g. `bin/weston` `256a3289…` and `drm-backend.so` `d183fac8…`. So the build is reproducible on this host.
- Runtime tarball `weston-lease-aarch64.tar.gz`: 2704 KiB, 210 entries. Headers, `.a` files, pkg-config files, man pages and wayland-protocols XML are left out. The whole staged prefix is 13 MiB.
- `scripts/build-weston-lease-aarch64.test.sh`: "all passed" under dash and bash.

## 4. Output tree (`$BUILD_DIR/stage/tmp/wl`, observed 2026-12-20, host build)

```
bin/   weston  weston-lease (wrapper)  weston-simple-shm  weston-screenshooter  drm-lease-manager
       libinput  di-edid-decode  cairo-trace  libevdev/libinput helper tools, libpng-config
lib/   libweston-15.so.0.0.2  libwayland-{server,client,cursor,egl}.so.0.23.1  libffi.so.7.1.0
       libpixman-1.so.0.44.2  libcairo.so.2.11804.4  libpng16.so.16.59.0  libz.so.1.3.1
       libxkbcommon.so.0.0.0  libinput.so.10.13.0  libevdev.so.2.3.0  libmtdev.so.1.0.0
       libdisplay-info.so.0.2.0  libdrm.so.2.123.0  libseat.so.1  libdlmclient.a  libtoml.a
lib/libweston-15/drm-backend.so                       (LIBWESTON_MODULEDIR = /tmp/wl/lib/libweston-15)
lib/weston/kiosk-shell.so  lib/weston/libexec_weston.so.0.0.0   (MODULEDIR = /tmp/wl/lib/weston)
share/libinput/ (quirks)  share/weston/  share/libweston-15/
var/run/drm-lease-manager/   (compiled-in DLM socket directory)
```

`file` (observed 2026-12-20, host build, file 5.45):

```
bin/weston:                         ELF 64-bit LSB pie executable, ARM aarch64, version 1 (SYSV), dynamically linked, interpreter /lib/ld-linux-aarch64.so.1, BuildID[sha1]=256a32893eb591145d19e54d25bd1a369093b534, for GNU/Linux 3.7.0, stripped
bin/drm-lease-manager:              ELF 64-bit LSB pie executable, ARM aarch64, version 1 (SYSV), dynamically linked, interpreter /lib/ld-linux-aarch64.so.1, BuildID[sha1]=0549f6c8c5a634c130a2c0779d3c195e32c08110, for GNU/Linux 3.7.0, stripped
lib/libweston-15/drm-backend.so:    ELF 64-bit LSB shared object, ARM aarch64, version 1 (SYSV), dynamically linked, BuildID[sha1]=d183fac8f0132a7d80787c6f0eeae9c0d3eb634f, stripped
lib/weston/kiosk-shell.so:          ELF 64-bit LSB shared object, ARM aarch64, version 1 (SYSV), dynamically linked, BuildID[sha1]=1fc561c0462a6977b002dcfd4838a9781c77f7b6, stripped
lib/weston/libexec_weston.so.0.0.0: ELF 64-bit LSB shared object, ARM aarch64, version 1 (SYSV), dynamically linked, BuildID[sha1]=6cf397fac89ca77cdfa472f3583572611ee578b9, stripped
lib/libweston-15.so.0.0.2:          ELF 64-bit LSB shared object, ARM aarch64, version 1 (SYSV), dynamically linked, BuildID[sha1]=8772654aa3115994690f96500d5417d09f7d6d23, stripped
lib/libseat.so.1:                   ELF 64-bit LSB shared object, ARM aarch64, version 1 (SYSV), dynamically linked, BuildID[sha1]=429c5148695c39e86f632658282741292bcb24e4, stripped
lib/libdlmclient.a:                 current ar archive
```

The members of `libdlmclient.a` are `dlm-protocol.c.o`, `socket-path.c.o`, `log.c.o` and `dlmclient.c.o`, each `ELF 64-bit LSB relocatable, ARM aarch64, version 1 (SYSV), not stripped`. The archive is linked into `libexec_weston.so`, so nothing on the board loads it. Lease support is in the binary: `libexec_weston.so` contains the strings `--drm-lease=lease	Use the specified DRM lease. e.g "card0-HDMI-A-1"` and `Could not get DRM lease %s` (observed 2026-12-20, host build, `strings`).

## 5. Needed libraries and the GLIBC floor (observed 2026-12-20, host build, `readelf -d`, `objdump -T`)

Unless the table says otherwise, the RUNPATH of each file is `$ORIGIN:$ORIGIN/../lib:$ORIGIN/../../lib:$ORIGIN/../lib/weston`.

| File | NEEDED | Highest GLIBC_ |
|---|---|---|
| `bin/weston` | `libexec_weston.so.0 libc.so.6` (RUNPATH starts with `/tmp/wl/lib/weston`, from Weston's own meson `install_rpath`) | 2.34 |
| `lib/weston/libexec_weston.so.0.0.0` | `libweston-15.so.0 libwayland-client.so.0 libwayland-server.so.0 libinput.so.10 libevdev.so.2 libdisplay-info.so.2 libc.so.6` | 2.33 |
| `lib/libweston-15/drm-backend.so` | `libweston-15.so.0 libwayland-client.so.0 libpixman-1.so.0 libwayland-server.so.0 libdrm.so.2 libudev.so.1 libdisplay-info.so.2 libseat.so.1 libinput.so.10 libc.so.6` | 2.33 |
| `lib/weston/kiosk-shell.so` | `libexec_weston.so.0 libweston-15.so.0 libwayland-server.so.0 libc.so.6` | 2.17 |
| `lib/libweston-15.so.0.0.2` | `libwayland-server.so.0 libpixman-1.so.0 libdrm.so.2 libxkbcommon.so.0 libc.so.6` | 2.34 |
| `lib/libseat.so.1` | `libc.so.6` | 2.17 |
| `bin/drm-lease-manager` | `libdrm.so.2 libc.so.6` (libtoml static) | 2.34 |
| `lib/libinput.so.10.13.0` | `libmtdev.so.1 libudev.so.1 libevdev.so.2 libc.so.6 ld-linux-aarch64.so.1` | 2.33 |
| `lib/libwayland-server.so.0.23.1` | `libffi.so.7 libc.so.6` | 2.34 |
| `lib/libcairo.so.2.11804.4` | `libz.so.1 libpng16.so.16 libpixman-1.so.0 libc.so.6 ld-linux-aarch64.so.1` | 2.34 |

The script checks every NEEDED entry of every ELF file in the prefix. It resolves each one through that file's own RUNPATH, or finds it in the board set. Nothing outside the prefix is needed except:

- `libc.so.6` and `ld-linux-aarch64.so.1` (glibc), and
- `libudev.so.1`.

The board has both (`libc.so.6`, `libudev.so.1`: observed 2026-12-20 in the preflight).

**GLIBC floor of the prefix: `GLIBC_2.34`** (the highest version any file references). Symbols newer than `GLIBC_2.27`:

| Version | Symbols |
|---|---|
| `GLIBC_2.28` | `fcntl64` |
| `GLIBC_2.32` | `pthread_sigmask` |
| `GLIBC_2.33` | `stat64`, `fstat64`, `lstat64`, `mknod` |
| `GLIBC_2.34` | `__libc_start_main` (every executable), `dlopen`, `dlsym`, `dlclose`, `dlerror`; `pthread_create`, `pthread_join`, `pthread_cancel`, `pthread_key_create`, `pthread_once`, `pthread_getspecific`/`setspecific`, `pthread_mutex_trylock`, `pthread_mutexattr_*`; `__pthread_register_cancel`/`unregister_cancel`/`unwind_next` |

These are glibc 2.34's libpthread/libdl merge into libc and its new `__libc_start_main`, so any glibc 2.34 or newer satisfies them (inferred, from glibc's symbol versioning).

**Not blocked by the image, as far as measured.** The image is Buildroot 2025.02.7 (observed 2026-12-20, preflight). That Buildroot release normally ships glibc 2.40 or newer, but this is from memory: **inferred, unverified**. The board's glibc version is **not measured**. The session's first read-only check decides it, for example `/lib/libc.so.6 | head -1` (glibc prints its version when executed) or `strings /lib/libc.so.6 | grep 'GNU C Library'`. If it reports a version below 2.34, the run is blocked by the image at `__libc_start_main@GLIBC_2.34`. The cure would be a sysroot older than bookworm.

Residual strings: the stripped files still contain some unused build-host path strings. These are stale rpath bytes that meson's install-time rpath rewrite leaves in `.dynstr`, plus relative `../../connected-deps/...` paths in assert texts. The RUNPATHs are clean (table above). They are harmless at run time (inferred) and do not include a host name.

## 6. Running it on the board

From source and this build only. **Not run** (no board, no qemu-user on the task host).

1. **Copy.** Copy `weston-lease-aarch64.tar.gz` to the board and unpack it with `tar -xzf weston-lease-aarch64.tar.gz -C /`. This creates `/tmp/wl`; nothing else is touched. Remove it afterwards with `rm -rf /tmp/wl`.
   - For another location, rebuild with `WL_PREFIX=<path>`, or just unpack elsewhere and use the wrapper. Libraries resolve through `$ORIGIN` and `LD_LIBRARY_PATH`, modules through `WESTON_MODULE_MAP` (`libweston/compositor.c:10393`, read from source).
   - Even relocated, the compiled-in libinput quirks directory (`/tmp/wl/share/libinput`) and the DLM socket default still point at `/tmp/wl` (read from source / build options). The wrapper overrides the socket directory.
2. **First checks** (read-only):
   - the glibc version (section 5);
   - that `/tmp` is not mounted `noexec`;
   - `/tmp/wl/bin/weston-lease --help` runs and lists `--drm-lease`.
3. **Stop the factory Weston** with `/etc/init.d/S49weston stop` (runbook item; this changes board state and is restored at the end).
4. **Start the daemon** with the 2026-12-20 two-lease file. Use the same plane split as `3ec4792b:docs/observed/ok3572-c-coexistence-2026-12-20.md`:

   ```toml
   [[lease]]
   name = "hdmi"
   connectors = ["HDMI-A-1"]

   [[lease]]
   name = "dsi"
   connectors = ["DSI-1"]

   [HDMI-A-1]
   planes = [59, 184, 149]

   [DSI-1]
   planes = [106, 203, 167]
   ```

   ```sh
   mkdir -p /tmp/wl/var/run/drm-lease-manager
   DLM_RUNTIME_PATH=/tmp/wl/var/run/drm-lease-manager \
     /tmp/wl/bin/drm-lease-manager --config /tmp/wl/dlm.toml -v -u 1 /dev/dri/card0 &
   ```

   `--config` must be the long form, and `-u` takes an argument with the device last (`docs/dlm-aarch64.md`, caveats). This daemon is a dynamic build against the prefix's libdrm. The static one from `build-dlm-aarch64.sh` (same pin) works the same way; it is also the source of `dlm-client-test`, which this script does not copy because its uninstalled build copy carries a relative build RUNPATH.
5. **Start Weston as the lessee on DSI-1.** The lease name is the TOML `name`, so `dsi` here. Without a TOML the daemon's default names are `card0-<connector>`.

   ```sh
   /tmp/wl/bin/weston-lease --drm-lease=dsi --continue-without-input \
     --socket=wl-lessee --log=/tmp/wl/weston-lessee.log &
   ```

   The wrapper (`bin/weston-lease`) does the following:
   - It sets `LD_LIBRARY_PATH=<prefix>/lib:<prefix>/lib/weston`.
   - It sets `WESTON_MODULE_MAP`, mapping `drm-backend.so` and `kiosk-shell.so` to the files in the prefix.
   - It sets `LIBSEAT_BACKEND=noop`, because the board has no seatd and no logind. The noop backend opens devices directly (read from source, `docs/agl-weston15-lease-build-source.md` section 3).
   - It sets `DLM_RUNTIME_PATH=<prefix>/var/run/drm-lease-manager` unless it is already set.
   - It sets `XDG_RUNTIME_DIR=<prefix>/run` (mode 0700) unless it is already set.
   - It then runs `weston --backend=drm --renderer=pixman --shell=kiosk`. It adds `--no-config` unless `--config`/`-c`/`--no-config` is given, so the image's `/etc/xdg/weston/weston.ini` is **not** read (Weston searches `XDG_CONFIG_DIRS`, `shared/config-parser.c:76`, read from source).

   No `weston.ini` is needed. If one is wanted, give it with `--config=<file>`. `[core] require-input=false` is the ini equivalent of `--continue-without-input` (`frontend/main.c:5529`, read from source).
6. **Something to show on DSI-1.** Run `XDG_RUNTIME_DIR=/tmp/wl/run WAYLAND_DISPLAY=wl-lessee /tmp/wl/bin/weston-simple-shm &`. kiosk-shell shows it full screen (inferred).
7. **Log lines to check.** The first lines of the Weston log should show:
   - a libseat noop session;
   - no `Could not get DRM lease dsi`;
   - no `using /dev/dri/card0`.

   With our fix, a failed lease returns -1 and Weston falls back to opening the card itself. So `using /dev/dri/card0` in the log means the run is **not** a lessee run (read from source: the patched `drm_backend_create` imports only when `device_fd > 0`).
8. **The harness takes the other lease** (`hdmi`), with the same `DLM_RUNTIME_PATH`.
9. **Undo.** Kill `weston-simple-shm`, Weston and the daemon, run `rm -rf /tmp/wl`, then `/etc/init.d/S49weston start`, and confirm over ssh that the factory Weston is running again.

Not measured, and for the session to record:

- whether the leased fd gives Weston legacy or atomic KMS on this vendor kernel;
- whether the noop seat is enough with no udevd queries;
- whether libinput starts with `/tmp/wl/share/libinput` quirks;
- whether the run still depends on `CONFIG_DRM_IGNORE_IOTCL_PERMIT`.

## 7. What this item did not do

- No board access, no execution of any produced binary (natively or under emulation), no GL renderer.
- No change to `scripts/build-dlm-aarch64.sh`.
- No binaries committed: the build tree stays under `$TMPDIR`, and the sources and toolchain under `$CONNECTED_DEPS_DIR`.
- The board's glibc version, its libudev symbol versions, and its `/tmp` mount flags are **not measured**.
