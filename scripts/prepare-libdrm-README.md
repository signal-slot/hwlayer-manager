# prepare-libdrm

`scripts/prepare-libdrm.sh [PREFIX]` builds upstream libdrm (core library
only) into a user-space prefix, for the liftoff-crosscheck C self-tests
(`tools/liftoff-crosscheck/c/selftest.sh`, `c/real/selftest.sh`).

## Why

The task-machine image (ubuntu+hwlayer-manager) has no `libdrm-dev`, so
`pkg-config libdrm` fails and the self-tests cannot compile against the
libdrm headers. The build scripts fall back to fetching headers only for the
host (fake-libdrm) case, and `build-liftoff-aarch64.sh --host` has no fallback
at all. Installing the package needs root; this script does not.

## What it does

- Pins tag `libdrm-2.4.124` (`LIBDRM_TAG` in the script), cloned shallow from
  https://gitlab.freedesktop.org/mesa/drm.git. Needs network access to it.
- Builds with meson + ninja, vendor drivers, tests, man pages, cairo and
  valgrind disabled. Installs into `$CONNECTED_DEPS_DIR/libdrm-2.4.124`, or
  into the directory given as first argument.
- If `meson` is not on PATH, it is installed with pip into a venv
  `meson-venv` next to the prefix (never system-wide, no sudo/apt).
- Idempotent: if `lib*/pkgconfig/libdrm.pc` already exists in the prefix, it
  only prints the exports. Refuses prefixes under `/tmp` or `/var/tmp`.
- Build trees are temporary, inside the prefix, and removed on exit.

## Usage

    eval "$(bash scripts/prepare-libdrm.sh 2>/dev/null | grep '^export ')"
    TMPDIR=$TMPDIR bash tools/liftoff-crosscheck/c/real/selftest.sh
    TMPDIR=$TMPDIR bash tools/liftoff-crosscheck/c/selftest.sh

Progress goes to stderr, export lines to stdout. Only `PKG_CONFIG_PATH` is
exported: both self-tests find libdrm through `pkg-config libdrm`
(>= 2.4.108). Do not export `LD_LIBRARY_PATH` for them: `c/selftest.sh` links
a fake `libdrm.so` and the real one would shadow it (`undefined symbol:
xc_fake_install`). A program linked against this real libdrm needs
`LD_LIBRARY_PATH=<prefix>/lib` or `-Wl,-rpath,<prefix>/lib`.
