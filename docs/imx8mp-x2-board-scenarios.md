# Armadillo-X2: SoW §10 scenarios A1-A6 (record skeleton)

Scope: the SoW §10 hardware integration scenarios A1-A6
([`board-scenarios.md`](board-scenarios.md),
[`linux-board-scenarios.md`](linux-board-scenarios.md)) on the Atmark
Techno Armadillo-X2 (i.MX8M Plus, LCDIFv3). This is the SoW §5.3
contrasting-design work. It is outside M1-M3 and counts toward none of M1,
M2 or M3. The board note is [`imx8mp-x2-board.md`](imx8mp-x2-board.md); the
run steps are in [`imx8mp-x2-scenarios-runbook.md`](imx8mp-x2-scenarios-runbook.md).
No address, host name or credential appears here.

Status: **skeleton, nothing measured.** No scenario has been run on the
board for this file. Tags: *inferred from host tests* means the recorded
2026-11-28 capabilities were planned on the host (no board commit, no
picture); *read from source* means read from the files named. The only
*observed 2026-11-28* facts used are those of the board note: one connected
output (HDMI-A-1 on CRTC 37), one primary plane (35) on it, no overlay, no
scaling (ERANGE), and a primary accepted only full-screen at (0,0).

Host tests: `crates/composition-drm/tests/scenarios_imx8mp.rs` (`T:` names
below omit the `cargo test` path). Expected pictures:
[`../scripts/x2-scenarios-expect-README.md`](../scripts/x2-scenarios-expect-README.md)
(an expectation, not a measurement).

## Rows

Result for every row is *not measured yet (pending board session)* until the
board session fills it; the date column then holds the run date. `H` is the
harness on the board, `$DEV` the card chosen by driver name or by-path link
(`/dev/dri/by-path/platform-display-subsystem-card`), never `card1`.

| Scenario | What it checks | X2 expression | Result | Date | Evidence |
| --- | --- | --- | --- | --- | --- |
| A1 startup | two distinct planes on one output, a `master` run then a `kernel-lease` run | composed fallback (both layers into the one full-screen primary). The two-plane form is not runnable: one primary reaches the output and there is no overlay (inferred from host tests: `a1_startup_composes_both_layers_onto_the_primary`, `no_plane_without_a_composition_target_means_no_a1_a6_scene_runs_as_two_planes`, `the_top_layer_alone_cannot_go_on_the_primary`) | not measured yet (pending board session) | pending | pending. Run: `H --device "$DEV" --profile imx8mp --source master --seconds 1 two-planes`, then the same with `--source kernel-lease` |
| A2 steady state | `rotate` for a hold, `--buffers 3`, releases equal `2*(presented-1)+2*dropped` | composed fallback at every position of the moving layer (inferred from host tests: `a2_steady_state_composes_at_every_position_of_the_moving_layer`). The two-plane form and the two-plane release formula are not runnable: one primary, no overlay, so a one-plane run's releases differ (a runner limit, not a board fault) | not measured yet (pending board session) | pending | pending. Run: `H --device "$DEV" --profile imx8mp --source master rotate --frames N --buffers 3` |
| A3 stop / restart | SIGTERM then SIGKILL of a long run, restart passes A1's master check | composed fallback, the A1 scene repeated (inferred from host tests: `a3_stop_restart_repeats_the_a1_prediction`). The `two-planes` vehicle is not runnable as two planes: one primary reaches the output; stop and restart themselves do not depend on planes | not measured yet (pending board session) | pending | pending. Run: the A1 master pattern with `--seconds 600`, signalled after the first commit; or `sh board-scenarios.sh --rows A3 ...` |
| A4 lease loss | a kernel lease of output and plane, `revoke` during a rotate run | composed fallback scene (inferred from host tests: `a4_lease_loss_scene_composes_like_a1`). The harness `revoke` wants two buffers scanning before the revoke; composition leaves one, so the harness form is not runnable on one primary (read from source: `scripts/x2-scenarios-expect-README.md`). Whether a lease works on `imx-drm` is unmeasured | not measured yet (pending board session) | pending | pending. Run: `H --device "$DEV" --profile imx8mp --source kernel-lease revoke --frames 60 --buffers 3` |
| A5 modeset | a second mode that passes `TEST_ONLY`, switch, restore the original | composed fallback before and after a size change (inferred from host tests: `a5_modeset_composes_before_and_after_a_size_change`). HDMI-A-1 lists 15 modes (observed 2026-11-28), so the HDMI half may run. The LVDS-1 half is not runnable: it is off through `video=LVDS-1:d`, and enabling it changes the kernel command line, which is out of scope | not measured yet (pending board session) | pending | pending. Run: `H --device "$DEV" --profile imx8mp --source master modeset` |
| A6 display recovery | induce a loss, the engine reports it, a new run relatches | composed fallback, the A1 scene (inferred from host tests: `a6_recovery_composes_like_a1`). The "compositor takes the display back" variant is not runnable: the board has no display manager (observed 2026-11-28) | not measured yet (pending board session) | pending | pending. Run: `H --device "$DEV" --profile imx8mp --source master recovery` |

## What the single-plane target cannot express (inferred from host tests)

- **One primary reaches the output.** A frame of two layers has no second
  plane; `no_plane_without_a_composition_target_means_no_a1_a6_scene_runs_as_two_planes`
  shows the planner composes both layers into one buffer on plane 35.
- **No overlay.** The top layer alone is refused on the primary
  (`the_top_layer_alone_cannot_go_on_the_primary`, reason `FULL_OUTPUT`).
- **No scaling.** The profile sets scaling to none; only a full-screen,
  unscaled layer is placeable
  (`the_bottom_layer_alone_goes_on_the_primary_full_screen`).
- The recorded capabilities themselves are checked by
  `recorded_x2_has_one_primary_that_reaches_the_output`.

These are predictions by the planner. They claim no board commit and no
picture; a row stays pending until the session runs it.

## Pictures (pending)

Per row, the KVM capture is judged on the host with
`python3 scripts/camera-check.py PICTURE EXPECT.json --rotation 0`, with
expectations from `scripts/x2-scenarios-expect.py`. A picture verdict is
recorded beside the log verdict, never merged with it. A5 after the switch,
A3 after the stop and A4 at the revoke have no expected picture in the
source (the expectation tool marks them unknown or not expressible).

## Session records (pending)

Display state before and after, the cleanup of the board `/tmp`, and the
scrubbed dumps in a dated `docs/platform-capabilities.md (i.MX8M Plus section)<date>/` directory are
added by the board session.
