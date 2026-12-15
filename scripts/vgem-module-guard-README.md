# vgem-module-guard

Load the `vgem` kernel module for a board run only if the board ships it and
has it unloaded, then unload it again and show that the module list is as it
was. It serves the rule that a module the board already ships may be loaded
only if it is unloaded again, so the board is left as found. Run it on the
board; POSIX sh. It is written in the style of `display-guard.sh`.

    sh vgem-module-guard.sh detect
    sh vgem-module-guard.sh load [STATEDIR]
    sh vgem-module-guard.sh restore [STATEDIR]

STATEDIR is the argument or `$HWL_VGEM_STATE_DIR`, a directory the caller
names (e.g. under `/tmp` on the board). It holds `modules-before`,
`modules-after` and the marker `loaded-by-guard`.

## Commands

- `detect`: prints `VGEM-GUARD shipped=yes|no loaded=yes|no` (a module
  file for shipped, see below; `/proc/modules` for loaded), then `VGEM-GUARD node=<path>`.
- `load`: records the module names in STATEDIR, then runs
  `sudo -n modprobe vgem` only when shipped=yes and loaded=no.
  - `VGEM-GUARD loaded-by-guard`: the guard loaded it; marker written.
  - `VGEM-GUARD already-loaded`: nothing done, exit 0; `restore` will not
    unload it.
  - `VGEM-GUARD not-shipped`: exit 3.
  - `VGEM-GUARD load-failed`: modprobe failed, exit 1, no marker.
- `restore`: runs `sudo -n modprobe -r vgem` only if the marker exists, then
  compares the module names with `modules-before`. Prints
  `VGEM-GUARD restored same-as-before=yes|no`; exit 1 on `no` or if the
  unload failed (`VGEM-GUARD unload-failed`). Without recorded state it
  prints `VGEM-GUARD no-state-file` and exits 2.

## What "shipped" means

`shipped=yes` needs a vgem module file, not a modinfo exit status: busybox
`modinfo` exits 0 after `module vgem not found`. It is yes when either

- `modinfo vgem` prints a `filename:` line naming an existing file, or
- a `vgem.ko`, `vgem.ko.xz`, `vgem.ko.zst` or `vgem.ko.gz` file exists under
  `/lib/modules/$(uname -r)`.

A `(builtin)` modinfo result counts as `no`: a built-in vgem has no file to
load and cannot be unloaded, so the guard has nothing to do.

## The DRM node

`VGEM-GUARD node=` names the card under `/dev/dri` whose
`/sys/class/drm/card*/device/driver` link, `device/name` file or `device`
link is `vgem`; `node=none` if there is none. No card number is assumed.
The `-connector` entries are skipped.

## Overrides

For host tests: `HWL_VGEM_MODINFO`, `HWL_VGEM_MODPROBE`, `HWL_VGEM_SUDO`
(command and options, default `sudo -n`), `HWL_VGEM_PROC_MODULES`,
`HWL_VGEM_SYSDRM`, `HWL_VGEM_DEVDRM`, `HWL_VGEM_MODROOT` (default `/lib/modules`),
`HWL_VGEM_UNAME` (default `uname -r`).

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | `detect`; `load` loaded it or it was already loaded; `restore` list identical |
| 1 | `load` failed; `restore` unload failed or list differs |
| 2 | usage error, no STATEDIR, or `restore` without state |
| 3 | `load`: vgem not shipped |

## Test

`sh scripts/vgem-module-guard.test.sh` runs every branch against shims for
modinfo, modprobe, sudo, `/proc/modules` and sysfs. No real modprobe runs.
It is not registered in `cargo test` or CI: no such list exists for
`display-guard.test.sh` either.
