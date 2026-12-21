# WP5 compositor trial: a compositor on the Raspberry Pi 5 image — request to the farm owner (2026-12-19)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is a request. No board was touched for this note. Every board fact below is copied from the trial record [wp5-trial-rpi5-2026-12-19.md](wp5-trial-rpi5-2026-12-19.md) and its raw output `look.txt`.

## What is missing

- The Raspberry Pi 5 image (Debian 13 trixie, Raspberry Pi OS Lite, kernel `6.18.50+rpt-rpi-2712`) has no compositor: `command -v weston labwc wayfire sway cage cog mutter kwin_wayland` printed nothing, and `dpkg -l` matched none of them. — observed 2026-12-19
- It has no seat or session service: no unit file matches weston, labwc, wayfire, sway, cage, lightdm, gdm, greetd or seatd. — observed 2026-12-19
- It has only the Wayland libraries (1.24.0) and no Wayland client or tool. — observed 2026-12-19
- `/dev/dri` has card0, card1 and renderD128, and no process holds them. — observed 2026-12-19
- The kernel's debugfs DRM state is readable through `sudo -n`; planes are listed and none is bound. — observed 2026-12-19
- The record's result is "blocked by image": there is no Weston assignment to compare with `composition_core::advise`, and plan §7 forbids a trial run from installing one. — observed 2026-12-19

## What is asked for

1. **Compositor:** the distribution's arm64 `weston` package on the image. Wish: version 12.0.x, because the repository's host-side source reading is for Weston 12.0.5. — read from source (`docs/weston-12.0.5-state-propose-source.md`). A 13.x or 14.x is acceptable if the `state-propose.c` reading is redone on the host (trial plan §2). — inferred
2. **Seat or session:** a `seatd` broker with a weston unit behind it, or a logind graphical-session unit. Shipped inactive at boot, so the trial can start it, stop it and check it is back as found. The farm's RK3588 records already use this unit shape (`weston`, `seatd-weston`, `weston-graphical-session`, all inactive). — observed 2026-12-14 (`liftoff-board-nanopc-t6-2026-12-14/conditions-before.txt`)
3. **`/dev/dri` access:** Weston must be able to take DRM master on the card through that unit and release it on stop, so the harness can then run the TEST_ONLY check. Whether Weston can open the card nodes without a seat on this image is not measured. — inferred
4. **Keep as found:** debugfs mounted and the DRM `state` and `clients` files readable through `sudo -n`. — observed 2026-12-19
5. **Optional:** `-l log,drm-backend` (or `--debug` plus the `weston-debug` client) baked into the unit, because the trial may not edit the unit. Weston's debug output is the second source of the assignment and the only source of the reasons a view stays on the renderer. — inferred. Demo clients (for example `weston-simple-egl`) keep the full scene set. — inferred

## How the trial would use it

The trial starts the existing unit for the shortest time needed, drives each scene with the installed clients, reads Weston's assignment from the DRM state dump taken twice, stops Weston, runs the kernel TEST_ONLY check of the advice with the harness, and restores every unit as found. The steps are in [wp5-compositor-trial-plan.md](wp5-compositor-trial-plan.md) (step 4 for the secondary board, §5.B for the run, §7 for the no-install rule). The tool chain (scene annotation, debug-log parsing, the `trial_advise` table fill) is described in [wp5-trial-tools.md](wp5-trial-tools.md).

## What stays blocked until then

- The Pi 5 half of the WP5 comparison: Weston's plane assignment on vc4/HVS6, the advice-versus-Weston differences, and the TEST_ONLY verdict on the advice for trial scenes on this board. — observed 2026-12-19 (record, "Not measured")
- Nothing on the NanoPC-T6 trial depends on this. — inferred

Once items 1 to 3 are on the image, the trial reruns on the Pi 5 and the record's "blocked by image" is reopened. — inferred