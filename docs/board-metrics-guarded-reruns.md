# X-04 metrics runs blocked by DRM master: inventory for guarded reruns

**Non-milestone input for the roadmap. This page measures nothing and says nothing
about M1, M2 or M3.** It lists the boards whose X-04 `m2scene` run
(`scripts/board-metrics-run.sh`, method in
[`board-metrics.md`](board-metrics.md) and
[`board-metrics-runbook.md`](board-metrics-runbook.md)) ended in exit 2 or was not
run because another process held DRM master, and the display units involved. Every
claim is read from the repository pages named in it, on 2026-12-13 (read from
source). No board address, host name or serial is named.

## Status (2026-12-29)

Both guarded reruns this inventory planned were done on 2026-12-14 (read from
source 2026-12-29, the two pages linked below). The rest of this page is the
inventory as of 2026-12-13, kept as written; statements marked "Superseded" no
longer hold. This section reports no new measurement.

| Board | Guarded rerun | Stopped by the guard | Restored |
| --- | --- | --- | --- |
| STM32MP257F-DK | done, three runs exit 0 (observed 2026-12-14): [page](observed/stm32mp257-metrics-2026-12-14.md) | `display-manager.service`, `weston-graphical-session.service`, `seatd-weston.service`, in that order (observed 2026-12-14) | in the reverse order; `systemctl is-active` over ssh printed `active` for all three (observed 2026-12-14) |
| OK3572-C | done, three runs exit 0 (observed 2026-12-14): [page](observed/rk3572-ok3572-c-metrics-2026-12-14.md) | `init.d/S49weston` (observed 2026-12-14) | `DISPLAY-GUARD restored init.d/S49weston active`; the image has no `systemctl`, so weston was confirmed over ssh with `pidof` and as the DRM holder of card0 again (observed 2026-12-14) |

Init-script support, read from
[`scripts/display-guard.sh`](../scripts/display-guard.sh) and
[its README](../scripts/display-guard-README.md) (read from source 2026-12-29):

- A second fixed list, `INIT_CANDIDATES="S49weston:weston"` (init script and
  its process), is used only when `systemctl` is not on `PATH`, so `-g` can now
  stop and restore the OK3572-C's weston. The OK3572-C page of 2026-12-14
  records that its session's branch added the list (read from source
  2026-12-29).
- An entry counts as active when the script in `/etc/init.d` is executable and
  `pidof` finds the process. It is recorded as `init.d/S49weston`, stopped
  with `S49weston stop` (the guard waits for the process to end) and restored
  with `S49weston start` (the guard waits for the process, then checks again a
  second later) (read from source 2026-12-29).
- Restore acts only on names on one of the two lists. Init scripts other than
  the listed one are not managed; with `systemctl` absent and no listed script
  active, the guard still prints
  `DISPLAY-GUARD no-systemd: units not managed` (read from source 2026-12-29).

## Summary

| Board | X-04 session page | Holder as observed | Display units | Units in `display-guard.sh` CANDIDATES | Guarded rerun |
| --- | --- | --- | --- | --- | --- |
| STM32MP257F-DK (LTDC) | `3ec4792b:docs/observed/stm32mp257-metrics-2026-11-30.md` | `seatd -u weston -g video`, for Weston; all three runs exit 2 (observed 2026-11-30) | `weston-graphical-session.service`, `seatd-weston.service`; `display-manager.service` is an alias of the first (observed 2026-12-11, 2026-12-12) | yes, both (read from source 2026-12-13); the alias too | first, with `-g STATEFILE` (inferred 2026-12-13). **Superseded (2026-12-29):** see [Status](#status-2026-12-29). |
| OK3572-C (RK3572) | `3ec4792b:docs/observed/rk3572-ok3572-c-metrics-2026-12-13.md` | `weston`, exit 2 on run 1, runs 2 and 3 not run (observed 2026-12-13) | no systemd unit: `/etc/init.d/S49weston` (observed 2026-12-12, 2026-12-13) | not applicable: the guard manages systemd units only and printed `DISPLAY-GUARD no-systemd: units not managed` (observed 2026-12-13). **Superseded (2026-12-29):** see [Status](#status-2026-12-29). | second, but `-g STATEFILE` alone cannot stop it (inferred 2026-12-13). **Superseded (2026-12-29):** see [Status](#status-2026-12-29). |

No other board page in the repository records an X-04 exit 2 or a master-blocked
non-run (read from source 2026-12-13; method under "Search").

## STM32MP257F-DK

- Session: three `m2scene` runs, every one exit 2 (`EBUSY`), so there is no frame,
  CPU or RSS figure. Weston was not stopped, by the runbook's hard rule 1
  (observed 2026-11-30). Two earlier sessions on 2026-11-29 and 2026-11-30 gave the
  same result on the same image, their results not merged (observed 2026-11-30).
- Holder: debugfs `clients` showed `seatd ... master y`; `weston`,
  `weston-desktop-shell`, `weston-keyboard` and the ST demo launcher were running
  (observed 2026-11-30).
- Units: `systemctl is-active weston-graphical-session seatd-weston` printed
  `active` twice before and after the session (observed 2026-11-30). The X-05
  regression pages record the same two units, with `display-manager.service`
  as an alias of `weston-graphical-session.service` (`systemctl show`:
  `Names=weston-graphical-session.service display-manager.service`), in
  `3ec4792b:docs/board-regression-stm32mp257f-dk-2026-12-11.md`
  (observed 2026-12-11) and
  `3ec4792b:docs/board-regression-stm32mp257f-dk-2026-12-12.md`
  (observed 2026-12-12). `display-guard.sh` found Weston through the alias and
  stopped it; the two real units were recorded in the STATEFILE by hand
  (observed 2026-12-12). Restore: `display-guard.sh restore` started and checked
  both again, `active` three times after cleanup (observed 2026-12-12).
- CANDIDATES: `weston-graphical-session.service`, `seatd-weston.service` and
  `display-manager.service` are all listed in `scripts/display-guard.sh` at the
  tip of this branch (read from source 2026-12-13). The two regression pages
  above say the first two were missing; they predate commit `fca5547d`, which
  added them (read from source, `git log` 2026-12-13). Their "missing" sentences
  are stale and are not edited here.
- Also seen: the ST demo launcher removes `demo_launcher.lock` when Weston stops
  and recreates it after the restart (observed 2026-12-11). It is a side
  effect, not a unit.
- **Superseded (2026-12-29):** see [Status](#status-2026-12-29). The rerun was done.
  Rerun order: first. The units are known and listed, and the board has been
  stopped and restored by the guard twice (observed 2026-12-11, 2026-12-12). Use
  `board-metrics-run.sh -g STATEFILE` (`-d PATH` for `display-guard.sh`), and
  read the restore log for `active` on both units (inferred 2026-12-13; the
  option is being added by another item of the plan, not read from source here).

## OK3572-C

- Session: run 1 exited 2 with `VERDICT m2scene: FAIL DRM master unavailable on
  /dev/dri/card0`, runs 2 and 3 not run, nothing stopped (observed 2026-12-13).
- Holder: `weston` on `card0` and `renderD128` (`drm-holders.sh`, before and
  after), with `weston-keyboard` and `weston-desktop-shell` (observed 2026-12-13).
- Units: none. The image has no systemd; weston is started by the init script
  `/etc/init.d/S49weston` (`stop` is `killall weston`) (observed 2026-12-12, in
  `3ec4792b:docs/board-regression-ok3572-c-2026-12-12.md`,
  and 2026-12-13, in
  `3ec4792b:docs/board-regression-ok3572-c-2026-12-13.md`).
  There the guard printed `DISPLAY-GUARD no-systemd: units not managed` and
  stopped nothing; weston was stopped and started by hand with the init script
  (observed 2026-12-12, 2026-12-13).
- **Superseded (2026-12-29):** see [Status](#status-2026-12-29). `S49weston` is on the separate
  `INIT_CANDIDATES` list.
  CANDIDATES: not applicable, there is no unit name to list. Adding
  `S49weston` is not possible there: CANDIDATES holds systemd unit names
  (read from source 2026-12-13).
- **Superseded (2026-12-29):** see [Status](#status-2026-12-29). The rerun was done, and the
  guard has an init-script path.
  Rerun order: second, after the STM32 session proves the mode. Caveat: with
  `-g STATEFILE` the guard would find no systemd and stop nothing, so run 1 would
  exit 2 again (inferred 2026-12-13, from the no-systemd record above). The
  rerun needs either an init-script path in the guard or a documented by-hand
  stop and start of `S49weston` around the session; neither exists in the
  repository today (read from source 2026-12-13). Choosing one is the planner's
  decision, not made here.

## Search

Read on 2026-12-13 (read from source): every `docs/observed/*-metrics-*.md`,
`docs/board-metrics.md`, every `docs/board-regression-*.md` and the board pages
under `docs/observed/`, for "exit 2", "master", "holder", `.service`,
`display-guard`.

| Board | X-04 status | Display state | Evidence |
| --- | --- | --- | --- |
| Raspberry Pi 5 (BCM2712) | run, not blocked | nobody held DRM master | page, observed 2026-11-29 |
| Raspberry Pi 4 (BCM2711) | run, not blocked | nobody held DRM master | page, observed 2026-11-29 |
| reTerminal / CM4 | run, not blocked | nobody held master; `lightdm.service` and `slint-launcher.service` inactive | page, observed 2026-11-28; `slint-launcher.service` is not in CANDIDATES (observed 2026-12-12, page; not re-checked against the source today) |
| NanoPC-T6 / RK3588 | run on 2026-11-29 and 2026-12-13, not blocked | no holder; `display-manager` and other compositors inactive | 2026-11-29, [2026-12-13](observed/rk3588-metrics-2026-12-13.md), observed 2026-11-29 and 2026-12-13 |
| i.MX8MP Armadillo X2 | no X-04 run recorded | OpenRC, no `systemctl`, no compositor; guard printed `DISPLAY-GUARD none` | page, observed 2026-12-11. Not blocked by evidence: not measured |
| i.MX95 | no X-04 run recorded | `weston.service` found by `detect` (in CANDIDATES) | [page](board-regression-imx95-2026-12-03.md), observed 2026-12-03. Not measured; its M1 figures come later per `board-metrics.md` |
| Verdin AM62P | no X-04 run recorded | the panel shows the `slint-fx-demo` Docker container holding `card0`; no display unit, guard printed `DISPLAY-GUARD none` | page, observed 2026-12-13. A container holds master, so a guarded run would not stop it: inferred 2026-12-13, not measured |

The i.MX8MP X2 observed pages (`docs/observed/imx8mp-x2-*`) hold harness and
scenario logs, not an `m2scene` X-04 session (read from source 2026-12-13). The
absence of an X-04 run on the last three boards is not a recorded exit 2, so they
are not in the summary table.

## Order and open points for the rerun roadmap (inferred 2026-12-13)

**Superseded (2026-12-29):** see [Status](#status-2026-12-29). This covers
steps 1 and 2; step 3 is not covered by that section (read from source
2026-12-29).

1. STM32MP257F-DK: all units known and listed; first guarded session, since it is
   the one the mode is designed for.
2. OK3572-C: after step 1, once a way to stop `S49weston` exists (see above).
3. Only if the planner wants them: i.MX95 (`weston.service`, listed) and the
   AM62P (Docker holder, not a unit). Neither has an X-04 blocked-run record.

Not measured here: any figure of these boards under the guarded mode. Nothing on
this page was run on a device.
