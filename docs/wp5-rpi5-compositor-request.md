# WP5 compositor trial: a compositor on the Raspberry Pi 5 image — farm-owner request (2026-12-19)

This is a **request**, not an action. No board was touched for this note; every quoted board observation is copied, with its date, from the trial record [wp5-trial-rpi5-2026-12-19.md](wp5-trial-rpi5-2026-12-19.md) and its raw output [look.txt](wp5-trial-rpi5-2026-12-19/look.txt). No host name, address, serial path or credential appears here. The trial itself keeps using `<board>` for the ssh destination (plan §6 of [wp5-compositor-trial-plan.md](wp5-compositor-trial-plan.md)).

Step 4 of the trial plan (the secondary-board step) recorded the Raspberry Pi 5 (BCM2712, vc4/HVS6) as:

> **Result: the trial is blocked by image.** The image has no compositor, so there is no Weston assignment to compare with `composition_core::advise`. Plan §7 forbids installing one, so none was installed.
>
> Reopening the trial needs an image that ships a compositor; that is a farm-owner decision.

— quoted from [wp5-trial-rpi5-2026-12-19.md](wp5-trial-rpi5-2026-12-19.md).

Only the image can lift that block, so this note states exactly what the trial would need on the image, why each item is needed, and what the 2026-12-19 look found. The board itself is otherwise ready: the harness runs on it as an ordinary user (observed 2026-12-14, [board-regression-rpi5-2026-12-14.md](board-regression-rpi5-2026-12-14.md)), the debugfs DRM state reads today (observed 2026-12-19), and the host-side tool chain (advice, state-dump reading, log parsing) is in the repository.

## The request, in one table

| # | Item on the image | Status observed 2026-12-19 | Trial step it unblocks |
|---|---|---|---|
| 1 | `weston` package, version 12.0.x preferred (12.0.5 through 14.x acceptable) | no compositor binary: `command -v weston labwc wayfire sway cage cog mutter kwin_wayland` → "(no output) exit 1" | plan §2, §4 row 1 (the assignment to compare against) |
| 2 | a seat for it: `seatd`, or a logind graphical session; installed inactive, start/stop as a unit pair | no weston/seatd/greetd/lightdm/gdm unit (`not-found` for all of them) | plan §5.B.3 and §5.B.6 (start Weston, drive scenes, stop, hand the DRM over) |
| 3 | the `drm-backend` debug scope readable without a unit edit (see section 3) | no compositor, so no scope (inferred from rows 1 and 2) | plan §5.D.2 (second assignment source; reason lines for unplaced views) |
| 4 | debugfs DRM state stays readable | **already satisfied**: `sudo -n head /sys/kernel/debug/dri/1/state` → "plane[48]: plane-0 crtc=(null) fb=0 … (readable; planes listed, none bound)" | plan §5.D.1 (primary assignment source; keep as found, do not regress) |

Everything below is a request for a future image change. None of it is a request to change the current board state: the trial rule "No image changes" (plan §7) stays in force for every run, and these items only take effect whenever the owner next rebuilds or reseeds the image.

## 1. A Weston package, version 12.0.x preferred

**Ask:** the distribution's arm64 `weston` package for the image's Debian 13 (trixie) base (observed 2026-12-19: `PRETTY_NAME="Debian GNU/Linux 13 (trixie)"`, `DEBIAN_VERSION_FULL=13.7`, kernel `6.18.50+rpt-rpi-2712`). Accepted version range: **12.0.5 through 14.x**, with **12.0.x the cheapest**. `weston --version` must answer; the trial records the answer as its compositor version (plan §5.B.1).

**Why a compositor at all:** the trial's single comparison is "the planes a real Weston gives each view" against what `composition_core::advise` advises for the same scene (plan §1 and §4). With no compositor installed there is one side of the comparison and the trial cannot run — which is exactly the 2026-12-19 result: `dpkg -l` matched none of weston, labwc, wayfire, sway, cage, mutter, kwin, wlroots (0 lines, observed 2026-12-19).

**Why that range:**

- **12.0.x is the zero-rework choice.** The repository's host-side preparation was read against upstream Weston tag `12.0.5` (commit `3d2cd9978c68c6338e902e9369266dbe8c4766c3`): the planner half in `docs/weston-12.0.5-state-propose-source.md` (read from source) and the log-line half in `docs/weston-plane-debug-source.md` §0 (read from source 2026-11-30). The parser for the second assignment source quotes only those lines: "Another Weston version may print different strings: not checked" (`scripts/weston-debug-planes-parse-README.md`).
- **13.x or 14.x is acceptable, with named extra work.** Plan §2 allows any version that is recorded and for which the `state-propose.c` reading is redone (host work, no extra board time). Newer Weston is common on this farm: Weston 14.0.2 runs on the OK3572-C image (observed 2026-12-19, [wp5-compositor-scout-ok3572-2026-12-19.md](wp5-compositor-scout-ok3572-2026-12-19.md)).
- **Below 12 is not asked for:** the debug-scope mechanism of section 3 and both source notes lose their basis there (inferred).
- **No lease-capable Weston is needed.** The trial does not lease from Weston; it stops Weston and the harness takes DRM master afterwards (plan §5.B.5 and §5.B.6). Stock distribution Weston suffices.

## 2. A seat for it: seatd or a logind graphical session

**Ask:** whatever the compositor in item 1 needs to acquire DRM master as a service, shipped on the image and **inactive at boot** until a trial run: either a `seatd` broker with a weston unit behind it, or a logind-based graphical-session unit. The RK3588 image in this farm already ships the first shape: units `weston`, `seatd-weston` and `weston-graphical-session`, all `inactive` as found (observed 2026-12-14, [liftoff-board-nanopc-t6-2026-12-14/conditions-before.txt](liftoff-board-nanopc-t6-2026-12-14/conditions-before.txt); confirmed as the found state again 2026-12-15, [board-regression-nanopc-t6-2026-12-15.md](board-regression-nanopc-t6-2026-12-15.md): "weston-graphical-session, weston, cage, cog, sway, plasma-kiosk, kiosk, seatd-weston) inactive, which is how they were found").

**Why:** the trial's board steps are "start the existing weston unit for the shortest time needed, drive scenes, stop it, hand the DRM to the harness for the TEST_ONLY checks, restore" (plan §5.B.3, §5.B.5, §5.B.6). That needs a unit (pair) that starts and stops cleanly and releases the DRM device on stop, because plan §7 forbids the trial from creating or changing any seat configuration, unit or `weston.ini` for the run.

**What the 2026-12-19 look shows on the Pi 5:** no such mechanism exists — `systemctl list-unit-files` matched none of weston, labwc, wayfire, sway, cage, lightdm, gdm, greetd or seatd, and `weston`, `seatd`, `lightdm`, `gdm`, `greetd` are all `inactive` / `not-found` (observed 2026-12-19). The image is Raspberry Pi OS Lite; its only session is the ssh login and the tty1 console ("The board runs no display manager or compositor", observed 2026-12-14, [board-regression-rpi5-2026-12-14.md](board-regression-rpi5-2026-12-14.md)).

**Two facts that narrow the ask:**

- The **harness side needs nothing new**: the regression ran the DRM harness as "an ordinary user; no sudo was used" and it held `/dev/dri/card1` (vc4) with real commits (observed 2026-12-14, same doc). Whether Weston itself would take the card nodes the same way without a seat is **not measured**.
- The **root-init shape is the wrong shape for this trial**: the OK3572-C runs Weston as root from an init script with no systemd (observed 2026-12-19, scout doc). It works there, but the trial's stop-and-restore step is specified as a unit stop/start, and the Pi 5 image has systemd; the RK3588 unit shape is the closer fit and the one the runbooks were written against.

## 3. The `drm-backend` debug scope, reachable without a unit edit

**Ask:** one of the two unit-baked routes to the `drm-backend` debug-scope text, so a stock start of the item-1/unit-2 compositor already exposes it (the routes and their mechanisms are tabled in `docs/weston-plane-debug-source.md` §2, read from source):

- ship the `weston-debug` client **and** start Weston with `--debug` in the unit, so `weston-debug drm-backend` streams the scope live from the running compositor; or
- start Weston with `-l log,drm-backend` in the unit, so the scope lines go into Weston's log (the journal) from the start.

The third known route — the flight recorder, which keeps `drm-backend` by default — needs its dump triggered through Weston's debug key, and whether that can be done headless and where `stderr` lands are recorded as **not observed** in the same source note; it is not a dependable ask.

**Why:** plan §5.D.2 makes Weston's own debug output the **second** source of the per-view assignment, and the only source for *why* a view was not placed on a plane. The line that names the final placement per view is `[repaint] view %p on <primary|overlay|cursor> plane %lu`, or `[repaint] view %p using renderer composition`, and views Weston did not place get reason lines in the same scope (quoted from `docs/weston-plane-debug-source.md` §4, read from source). The §4 comparison table needs a "compositor: plane or renderer" value per view, and the trial's report of advise-versus-Weston differences is much weaker without the renderer-fallback reasons. The host parser is already written for exactly this text: `scripts/weston-debug-planes-parse.py` reads a saved log ("the caller saves the log first (`weston -l`, the flight recorder dump, or `weston-debug -o`)") — quoted from `scripts/weston-debug-planes-parse-README.md`.

**Why it is an image request and not a run detail:** the trial cannot turn the scope on itself. Plan §7: Weston's unit and `weston.ini` "are not edited", and starting Weston with extra options through a changed unit is forbidden outright (plan §5.D.2). The switch therefore has to live in the image's own unit. If neither route is in the image, the trial records this source as "blocked by image" and keeps only the debugfs dump (plan §5.D.2's own fallback) — so item 3 refines the trial; item 4 is what the trial cannot do without.

**Look of 2026-12-19:** moot today — with no compositor there is no scope (`weston-debug` is not installed and no Wayland tool exists: `command -v wayland-info weston-info foot wlr-randr` → "(no output)", observed 2026-12-19).

## 4. debugfs DRM state: already readable — keep it that way

**Status: satisfied on the current image.** The 2026-12-19 look read the live DRM state unattended: `sudo -n ls /sys/kernel/debug/dri` → "0 1 1002000000.v3d 128 axi:gpu bridges client-1"; `sudo -n head /sys/kernel/debug/dri/1/state` → "plane[48]: plane-0 crtc=(null) fb=0 … (readable; planes listed, none bound)"; `sudo -n cat /sys/kernel/debug/dri/1/clients` → "(header only, no clients)" (all observed 2026-12-19).

**Ask:** keep exactly this after the compositor is added — debugfs mounted, the DRM `state`/`clients` files readable through the same unattended `sudo -n` path. A hardened kernel config, lockdown, or an image that drops the non-interactive sudo allowance would silently move the trial's primary assignment source (plan §5.D.1: the DRM state dump, taken twice per scene while the scene is stable, plan §5.B.4) from "works today" to "blocked by image". A running Weston changes nothing here today on the sibling boards, so this is a preservation request, not new access.

## Adjacent, not part of the request

- **Scene clients.** Plan §5.B.3 drives each scene with clients already installed and limits the scene to what is there if none is. The 2026-12-19 look found "no Wayland client or tool installed" (only `libwayland-client0/-cursor0/-egl1/-server0` 1.24.0 as libraries). If the same image change that adds Weston also adds the demo clients (as the OK3572-C image does: `weston-simple-egl`, `weston-simple-dmabuf-egl`, `weston-simple-shm`, `weston-terminal` among others, observed 2026-12-19 in that scout record), the trial keeps its full scene set instead of dropping to a shell-only scene. Not required — the plan adapts — so this is an offer, not an ask.
- **Keep the compositor units disabled at boot**, as they are found on the RK3588 image (observed 2026-12-14), so the trial always starts from "installed, inactive" and its restore check has a fixed before-state.

## What this note does not ask for

No board access now; no package installed by a trial run (plan §7 stays); no running compositor until a trial starts one; no change to units, seat configuration, `weston.ini`, overlays, the boot chain or anything else as a side effect of a trial run. If items 1 and 2 land, the record's 2026-12-19 verdict "blocked by image" can be reopened by simply re-running the trial; item 3 refines it and item 4 only preserves what already works.
