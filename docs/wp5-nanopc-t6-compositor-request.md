# Request to the farm owner: a compositor on the NanoPC-T6 (RK3588) image

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is a request, not an action. Nothing on a board was changed to write it, and
no board was touched. It serves the WP5 compositor trial
([`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md)); nothing here
counts toward M1-M3.

## Why a request is needed

The trial compares, scene by scene, the planes a real Weston gives each view with
what `composition_core::advise` advises. On the NanoPC-T6 the Weston column
cannot be filled today, because there is no Weston to run.

| Source | What it says | Tag |
|---|---|---|
| [`wp5-trial-nanopc-t6-look-2026-12-19.md`](wp5-trial-nanopc-t6-look-2026-12-19.md) | `weston --version` gives `command not found` (exit 127); `dpkg -s weston` reports not installed; no `libweston-*` packages; the units `weston`, `seatd-weston`, `weston-graphical-session` and `seatd` are `not-found`; `systemctl list-unit-files` matches nothing for weston or seatd | observed 2026-12-19 |
| same record | No other compositor (`cage`, `cog`, `sway`, `wayfire`, `labwc`, `mutter`, `kwin_wayland`) and none of the `weston-*` clients; only the three gears demos of `mesa-utils-bin` and the Wayland client/server libraries 1.23.1-3 | observed 2026-12-19 |
| same record | Nothing holds `/dev/dri`; debugfs is mounted and `/sys/kernel/debug/dri/0/state` is readable as root through `sudo -n` | observed 2026-12-19 |
| same record | Image: Armbian 26.8.10 trixie, kernel `6.18.55-current-rockchip64` | observed 2026-12-19 |

## Where the older docs differ

The plan and the item that scheduled this trial describe the three Weston units as
"installed but inactive". The two records they cite do not show that:

- `liftoff-board-nanopc-t6-2026-12-14/conditions-before.txt`
  has the lines `unit weston inactive`, `unit seatd-weston inactive` and
  `unit weston-graphical-session inactive` (observed 2026-12-14).
- [`board-regression-nanopc-t6-2026-12-15.md`](board-regression-nanopc-t6-2026-12-15.md)
  lists the same units, with `weston`, as "inactive, which is how they were found"
  (observed 2026-12-15).

Both only record `systemctl is-active` output. `is-active` prints `inactive` for
a unit that does not exist, so those lines never showed the units installed. The
2026-12-19 look is the first record that reads `not-found` and
`list-unit-files`; it reads the earlier lines the same way (its premise
correction). Whether a Weston package ever existed on this image is unknown:
`/var/log` is volatile and was empty at the look (inferred). The older docs were
not edited.

## What the trial needs on an RK3588 image

1. **Weston package, version 12.0.x to 14.0.x.** Needed to get the "what Weston
   assigned" column. The trial reads `libweston/backend-drm/state-propose.c` for
   the exact version the board reports, so any version works, but the version
   must be one whose source has been or can be read. The i.MX95's 12.0.5 is the
   only version with a source read on record
   ([`weston-12.0.5-state-propose-source.md`](weston-12.0.5-state-propose-source.md));
   14.0.2 has been seen running on another VOP2 board
   ([`wp5-compositor-scout-ok3572-2026-12-19.md`](wp5-compositor-scout-ok3572-2026-12-19.md),
   observed 2026-12-19). The RK3588 and that board both use the VOP2 driver, so
   a 14.0.x package keeps the plane hardware comparable (inferred). Include the
   `drm` backend; the `weston` binary and the unit files the Debian package ships
   are enough. A recorded `weston --version` and the package revision are
   required in the trial record.
2. **seatd (and its Weston unit wiring).** Needed so Weston can obtain DRM master
   without a logind session on a headless-started image. Without a seat
   provider, Weston run as a second instance fails to open `/dev/dri/card0`
   (inferred from the libseat dependency in
   [`weston-plane-debug-source.md`](weston-plane-debug-source.md), which lists a
   `libseat-debug` scope, read from source at Weston 12.0.5).
3. **The `drm-backend` debug scope reachable.** Needed because the DRM state dump
   shows the committed state but not why a view was refused a plane. In Weston
   12.0.5 the scope is in the 5 MiB in-memory flight recorder by default; the
   standard way to log it is `--logger-scopes=drm-backend` on the command line
   (read from source, Weston 12.0.5, same note). The trial may therefore only
   need the package to start Weston by hand for the shortest time; it does not
   need a permanent change to a unit. If the owner prefers a unit drop-in, it
   should be one the trial can remove again. The scope output is parsed by the
   existing drm-backend plane parser (`scripts/weston-debug-planes-parse.py`).
4. **Read access to debugfs DRM state.** Needed to read the atomic state
   (`/sys/kernel/debug/dri/0/state`) twice during a scene, which is the
   compositor-independent source for Weston's assignment. This is already
   available (root through `sudo -n`, observed 2026-12-19); it is listed so that
   the new image does not lose it (for example a kernel without `DEBUG_FS`, or
   debugfs left unmounted).
5. **At least one Wayland client to drive the scenes.** Needed so views exist.
   The Weston package normally brings `weston-simple-shm`, `weston-simple-egl`
   and `weston-terminal`; the image's gears demos are a fallback.

## What the trial will and will not do

It will start the installed `weston` unit once for the shortest time, read the
state, stop it, run the kernel TEST_ONLY check of the advice, and restore every
unit to the state found. It will install nothing itself (plan §7), edit no unit
and write only under `/tmp`. Until a compositor exists, the NanoPC-T6 trial
record can show the advice and the kernel's TEST_ONLY verdict only, with Weston
marked "blocked by image".

## Not measured

Any Weston plane assignment on RK3588; whether a Debian 13 `weston` package
works with the Panthor/rockchip-drm pair on kernel 6.18.55; the cost of installing
it (size, dependencies). All of these are not measured.

## Decision wanted

Either add a Weston package (and seatd) to the RK3588 image as above, or tell the
planner that the NanoPC-T6 stays out of the compositor trial.
