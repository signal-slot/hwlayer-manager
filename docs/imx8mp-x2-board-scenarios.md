# Armadillo-X2: SoW §10 scenarios A1-A6

Scope: the SoW §10 hardware integration scenarios A1-A6
([`board-scenarios.md`](board-scenarios.md),
[`linux-board-scenarios.md`](linux-board-scenarios.md)) on the Atmark
Techno Armadillo-X2 (i.MX8M Plus, LCDIFv3). This is the SoW §5.3
contrasting-design work. It is outside M1-M3 and counts toward none of M1,
M2 or M3. The board note is [`imx8mp-x2-board.md`](imx8mp-x2-board.md); the
run steps are in [`imx8mp-x2-scenarios-runbook.md`](imx8mp-x2-scenarios-runbook.md).
No address, host name or credential appears here.

No milestone is claimed: none of M1, M2 or M3 is met by these rows, and the
X2 results are not counted toward any of them.

Status: **first board session run on 2026-12-08; no row ran to a commit.**
The board had no HDMI sink that day (HDMI-A-1 `disconnected`, empty EDID,
no modes, observed 2026-12-08), so the harness stopped every row before its
first commit, and the KVM returned no frame. Every row is therefore *not
runnable* on that date for that reason; the parts a single-primary target
cannot express are listed per row as before. Tags: *observed 2026-12-08*
is this session (records in
[`observed/imx8mp-x2-scenarios-2026-12-08/`](observed/imx8mp-x2-scenarios-2026-12-08/README.md));
*inferred from host tests* means the recorded 2026-11-28 capabilities
were planned on the host (no board commit, no picture); *read from source*
means read from the files named. The *observed 2026-11-28* facts used are
those of the board note: one connected output (HDMI-A-1 on CRTC 37) on that
date, one primary plane (35) on it, no overlay, no scaling (ERANGE), and a
primary accepted only full-screen at (0,0).

Host tests: `crates/composition-drm/tests/scenarios_imx8mp.rs` (`T:` names
below omit the `cargo test` path). Expected pictures:
[`../scripts/x2-scenarios-expect-README.md`](../scripts/x2-scenarios-expect-README.md)
(an expectation, not a measurement).

## Rows

The 2026-12-08 session ran every row through `scripts/board-scenarios.sh`
(`--profile imx8mp --hold 1 --seconds 1`) after the two `--seconds 1`
probes of the runbook. Runner exit 1 (every row FAIL in its own terms);
it is recorded here as *not runnable*, not as a board or driver failure,
because no output existed to commit to. `H` is the
harness on the board, `$DEV` the card chosen by driver name or by-path link
(`/dev/dri/by-path/platform-display-subsystem-card`), never `card1`.

| Scenario | What it checks | X2 expression | Result | Date | Evidence |
| --- | --- | --- | --- | --- | --- |
| A1 startup | two distinct planes on one output, a `master` run then a `kernel-lease` run | composed fallback (both layers into the one full-screen primary). The two-plane form is not runnable: one primary reaches the output and there is no overlay (inferred from host tests: `a1_startup_composes_both_layers_onto_the_primary`, `no_plane_without_a_composition_target_means_no_a1_a6_scene_runs_as_two_planes`, `the_top_layer_alone_cannot_go_on_the_primary`) | **not runnable** on 2026-12-08: no HDMI sink connected, so there was no output to commit to (observed 2026-12-08: `VERDICT two-planes FAIL no connected output` with `--source master`, `VERDICT two-planes FAIL open /dev/dri/card1: no connected connector` with `--source kernel-lease`, no commit, no lease record; KVM verdict: no frame, the screenshot tool failed) | 2026-12-08 | [`results-A1-result.txt`](observed/imx8mp-x2-scenarios-2026-12-08/results-A1-result.txt) and the `results-A1-*.log` beside it. Run: `H --device "$DEV" --profile imx8mp --source master --seconds 1 two-planes`, then the same with `--source kernel-lease` |
| A2 steady state | `rotate` for a hold, `--buffers 3`, releases equal `2*(presented-1)+2*dropped` | composed fallback at every position of the moving layer (inferred from host tests: `a2_steady_state_composes_at_every_position_of_the_moving_layer`). The two-plane form and the two-plane release formula are not runnable: one primary, no overlay, so a one-plane run's releases differ (a runner limit, not a board fault) | **not runnable** on 2026-12-08: no HDMI sink connected, so there was no output to commit to (observed 2026-12-08: `VERDICT rotate FAIL no connected output`, no `rotate_result`; KVM verdict: no frame, the screenshot tool failed) | 2026-12-08 | [`results-A2-result.txt`](observed/imx8mp-x2-scenarios-2026-12-08/results-A2-result.txt) and the `results-A2-*.log` beside it. Run: `H --device "$DEV" --profile imx8mp --source master rotate --frames N --buffers 3` |
| A3 stop / restart | SIGTERM then SIGKILL of a long run, restart passes A1's master check | composed fallback, the A1 scene repeated (inferred from host tests: `a3_stop_restart_repeats_the_a1_prediction`). The `two-planes` vehicle is not runnable as two planes: one primary reaches the output; stop and restart themselves do not depend on planes | **not runnable** on 2026-12-08: no HDMI sink connected, so there was no output to commit to (observed 2026-12-08: no commit before either signal (polled 5 s); both restarts `VERDICT two-planes FAIL no connected output`; KVM verdict: no frame, the screenshot tool failed) | 2026-12-08 | [`results-A3-result.txt`](observed/imx8mp-x2-scenarios-2026-12-08/results-A3-result.txt) and the `results-A3-*.log` beside it. Run: the A1 master pattern with `--seconds 600`, signalled after the first commit; or `sh board-scenarios.sh --rows A3 ...` |
| A4 lease loss | a kernel lease of output and plane, `revoke` during a rotate run | composed fallback scene (inferred from host tests: `a4_lease_loss_scene_composes_like_a1`). The harness `revoke` wants two buffers scanning before the revoke; composition leaves one, so the harness form is not runnable on one primary (read from source: `scripts/x2-scenarios-expect-README.md`). Whether a lease works on `imx-drm` is unmeasured | **not runnable** on 2026-12-08: no HDMI sink connected, so there was no output to commit to (observed 2026-12-08: `VERDICT revoke FAIL open /dev/dri/card1: no connected connector`, no lease made, no `revoke_result`; KVM verdict: no frame, the screenshot tool failed) | 2026-12-08 | [`results-A4-result.txt`](observed/imx8mp-x2-scenarios-2026-12-08/results-A4-result.txt) and the `results-A4-*.log` beside it. Run: `H --device "$DEV" --profile imx8mp --source kernel-lease revoke --frames 60 --buffers 3` |
| A5 modeset | a second mode that passes `TEST_ONLY`, switch, restore the original | composed fallback before and after a size change (inferred from host tests: `a5_modeset_composes_before_and_after_a_size_change`). HDMI-A-1 lists 15 modes (observed 2026-11-28), so the HDMI half may run. The LVDS-1 half is not runnable: it is off through `video=LVDS-1:d`, and enabling it changes the kernel command line, which is out of scope | **not runnable** on 2026-12-08: no HDMI sink connected, so there was no output to commit to (observed 2026-12-08: `VERDICT modeset FAIL no connected output`, no connector or mode list read; the LVDS-1 half stays not runnable for the command-line reason; KVM verdict: no frame, the screenshot tool failed) | 2026-12-08 | [`results-A5-result.txt`](observed/imx8mp-x2-scenarios-2026-12-08/results-A5-result.txt) and the `results-A5-*.log` beside it. Run: `H --device "$DEV" --profile imx8mp --source master modeset` |
| A6 display recovery | induce a loss, the engine reports it, a new run relatches | composed fallback, the A1 scene (inferred from host tests: `a6_recovery_composes_like_a1`). The "compositor takes the display back" variant is not runnable: the board has no display manager (observed 2026-11-28) | **not runnable** on 2026-12-08: no HDMI sink connected, so there was no output to commit to (observed 2026-12-08: `VERDICT recovery FAIL no connected output`, no loss induced, no `recovery_result`; KVM verdict: no frame, the screenshot tool failed) | 2026-12-08 | [`results-A6-result.txt`](observed/imx8mp-x2-scenarios-2026-12-08/results-A6-result.txt) and the `results-A6-*.log` beside it. Run: `H --device "$DEV" --profile imx8mp --source master recovery` |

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
picture; the 2026-12-08 session did not reach a commit, so none of them is
confirmed or contradicted on the board yet.

## Pictures

Not taken. The KVM screenshot tool returned `failed to capture screenshot`
on all four calls, three before and one after the run (observed 2026-12-08),
which fits a board that drives no HDMI signal (inferred). No frame is
judged with `scripts/camera-check.py`, and no picture verdict is given. The
method stays as planned: `python3 scripts/camera-check.py PICTURE
EXPECT.json --rotation 0`, with expectations from
`scripts/x2-scenarios-expect.py`, the picture verdict beside the log verdict.
A5 after the switch, A3 after the stop and A4 at the revoke have no expected
picture (the expectation tool marks them unknown or not expressible).

## Session record (observed 2026-12-08)

- Card: `/dev/dri/card1` through the by-path link
  `platform-display-subsystem-card`. `drm-card-select.sh --driver
  imx-lcdifv3` matched no card on this boot (exit 1); the by-path link is
  the selector that worked.
- The connector state: HDMI-A-1 `disconnected` and `disabled`, empty EDID,
  no modes; LVDS-1 `disconnected` (forced off by `video=LVDS-1:d`). The
  kernel log since boot had `[drm] Cannot find any crtc or sizes`, so no
  fbdev console was on HDMI either. The connector was not forced on: that
  is a DRM state or kernel command-line change outside this session.
- Display state before and after (`x2-display-state.sh`): kernel
  `6.12.105-0-at`, the same boot id, `unit systemctl unavailable`, no
  process holding `/dev/dri/*`, no running container. `compare` printed
  `SAME`. Nothing was stopped, so nothing was restarted.
- The harness, the runner, the helpers, the hook and all result files were
  copied under one fresh `/tmp` directory only and removed afterwards
  (`x2-board-cleanup.sh`: removed 27, missing 0; then the directories with
  `rmdir`). The board's `/tmp` then held only the boot-time `.ICE-unix` and
  `.X11-unix` directories.
- No boot-chain, U-Boot environment or kernel command-line change; nothing
  installed.

## What a rerun needs

An HDMI sink on the board's HDMI output (the KVM, as on 2026-11-28 and
2026-11-30) that the board detects at boot or by hotplug, then the same
steps with holds long enough for the KVM (`--seconds 25` or more, two
back-to-back screenshots per picture, keep the second).
