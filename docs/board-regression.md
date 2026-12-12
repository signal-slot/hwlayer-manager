# Board regression run: method (X-05)

Written 2026-11-29. This is the method page of the repeatable board regression run that X-05 of [`open-issues.md`](open-issues.md) asks for. The wrapper is `scripts/board-regression.sh`; its options and output are in [`scripts/board-regression-README.md`](../scripts/board-regression-README.md) and are not restated here.

**No board result is claimed here.** Every statement is tagged *read from source* followed by the file it was read from, or *observed* followed by the date, quoting an existing page. Nothing on this page was run or measured on 2026-11-29. Dated results of runs go on their own pages, not here.

## 1. Purpose

- *Read from source:* [`open-issues.md`](open-issues.md) row X-05 says `scripts/camera-check.py` is not yet generic across boards or part of any regression run.
- *Read from source:* [`camera-check-boards.md`](camera-check-boards.md), last table, lists what a generic regression run lacks: gap 2 (capture-path settings in one place), gap 3 (corners from a bright reference picture), gap 4 (picture and log judged together), gap 6 (a regression hook) and gap 9 (KVM picture timing).
- This page states the method that brings hardware integration scenarios, structured traces and camera verification (SoW §10 bullets 3, 4 and 5) together in one repeatable run per board. It targets the "part of any regression run" half of X-05. The "generic across boards" half stays open until the roadmap in §6 is done.

## 2. The pass rule

*Read from source:* [`camera-check-boards.md`](camera-check-boards.md), section "The picture-and-log rule", citing [`m1-imx95-test-plan.md`](m1-imx95-test-plan.md) §1 and [`m3-am62p-test-plan.md`](m3-am62p-test-plan.md) §3:

- A picture alone cannot exclude a flattened buffer. A passing picture with a failing log is a failure, and a passing log with a failing picture is a failure.
- A row of the run passes only if the picture verdict, the log verdict and the trace verdict all pass. Any one failing, or missing, fails the row. This extends the two-column rule of that page by the trace column, the structured-trace half of SoW §10 bullet 4.
- Pictures of one comparison are taken with the same camera position and exposure (*read from source:* `scripts/camera-check-README.md`).

## 3. Capture paths

*Read from source:* [`camera-check-boards.md`](camera-check-boards.md) §1 and §3, `scripts/camera-check-README.md`, `scripts/scenario-expect-README.md`, `scripts/twoplane-expect-README.md`, `scripts/scenario-expect.py` (`DEFAULT_TOL = 40`). This table answers gap 2 of that page.

| Capture path | camera-check settings | Tolerance | EXPECT source | Timing |
| --- | --- | --- | --- | --- |
| RPi5 HDMI over NanoKVM | `--panel full --rotation 0`; the KVM shows the screen edge to edge, so the picture's own corners are the panel | 40 by default in camera-check, `scripts/scenario-expect.py` and `scripts/twoplane-expect.py`; the `rotate` and `revoke` scenarios use a wider value computed from the width | `scripts/scenario-expect.py` for the harness scenario rows A1-A6; `scripts/twoplane-expect.py` for the stdout of `twoplane` or `plane_commit`. Both write rotation 0 and panel full | Two shots, judge the second. observed 2026-11-28: the KVM picture is 0-56 s behind the screen on the RPi5 ([`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md)). That page says later sessions should hold 60 s or more and take the picture about 50 s in |
| Verdin iMX95 board camera | rotation 180 (the camera-check default, the picture is upside down) with explicit corners (TL, TR, BR, BL in the rotated picture), because scene backgrounds are black and `auto` needs a lit panel background | 40 by default; [`m1-imx95-test-plan.md`](m1-imx95-test-plan.md) §2 asks for a wide tolerance judged by hue class and relative order | The same two generators, called with `--rotation 180 --panel corners --corners ...` (both accept these options). Corners are derived per session from a picture of a bright reference screen and reused for the later pictures of that session | Same camera position and exposure for one comparison; at least three pictures per state and the median verdict ([`m1-imx95-test-plan.md`](m1-imx95-test-plan.md) §2) |

*Read from source:* [`camera-check-boards.md`](camera-check-boards.md) §1 says the i.MX95 plan gives no corner values and names no generator, and §2 gives the "corners from a picture of a bright scene" method for AM62P; applying it to the i.MX95 camera is this method's choice, not a value read from a file. The command line wins over `rotation` and `panel` set in the JSON (same page, §3).

## 4. Baselines

- **What a baseline holds.** The expected verdicts of the run, per row and per leg (picture, log, trace), and for each known FAIL the row, the leg and the reason. *Read from source:* [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md): observed 2026-11-28, RPi5 row A6 FAILs because `composition-drm` never releases the two buffers that were on screen after the loss; the fix belongs to another plan (#454). Such a row is recorded in the baseline as FAIL with that reason, so a run that matches what is known gives an empty diff.
- **Where they live.** `docs/board-regression/<board>-<date>.baseline`, next to the dated page `docs/board-regression-<board>-<date>.md` that reports the run. The file format is defined by the wrapper README, not here.
- **How they change.** A changed verdict against the baseline is a regression (or a fix) to be explained on the dated page. A baseline is never edited silently to make a diff empty. A new baseline is a new dated file; an old one stays as the record of its run.
- Claims on a dated page about RPi5 rows compare with the 2026-11-28 results at commit `a49d6ae` and carry their own *observed* date.

## 5. Display state rules

*Read from source:* `scripts/display-guard-README.md`, [`m1-imx95-test-plan.md`](m1-imx95-test-plan.md).

- A run that needs DRM master first stops the active display units with `display-guard.sh stop STATEFILE`, which records each unit in STATEFILE (named by the caller, under `/tmp` on the board) before stopping it.
- At the end, `display-guard.sh restore STATEFILE` starts every recorded unit and waits for it to be active. The run ends only after `systemctl is-active` shows the unit active again; the script prints `DISPLAY-GUARD restored <unit> active`, and `restore-failed` or exit 1 means the display state is not restored and must be reported.
- On a board without `systemctl` the script prints `DISPLAY-GUARD no-systemd: units not managed` from `stop` and `restore` (exit 0): nothing was stopped or restored, so that line is not evidence that a display was active again.
- The script runs on the board and only starts and stops units that were already active; it never touches DRM, udev or seat configuration. This method never loads vkms or changes those settings on a farm node.
- Board addresses, host names, serial numbers and UART paths are not written to pages or baselines; they come from the lease and the environment.

## 6. Roadmap (not done)

- **AM62P path (M3-01, issue #12).** *Read from source:* [`open-issues.md`](open-issues.md) row M3-01 and [`camera-check-boards.md`](camera-check-boards.md) §2: the EXPECT comes from `scripts/am62p-scenes.py` and the log half from its `summary` command. Not part of the wrapper yet.
- **Zephyr path (M2).** *Read from source:* [`camera-check-boards.md`](camera-check-boards.md) gap 10: no EXPECT source and no capture path is given for M2. Not part of the wrapper yet.
- **vkms CI job (X-01, plan 480).** *Read from source:* [`open-issues.md`](open-issues.md) row X-01: the vkms tests run only by `scripts/vkms-vm-test.sh`, outside CI. Not done.
- **Linux boards with dated baselines, and what is next for X-05.** Baselines exist for: RPi4 ([2026-12-08](board-regression-rpi4-2026-12-08.md), capture none, observed 2026-12-08, and [2026-12-12](board-regression-rpi4-2026-12-12.md), capture none, at `4d102c6`, A1-A4 and A6 log and trace PASS with picture NOT-RUN, A5 BLOCKED, compare SAME against 2026-12-08, observed 2026-12-12); RPi5 ([2026-11-29](board-regression-rpi5-2026-11-29.md), kvm, observed 2026-11-29, before the `--trace`, A3/A4 and provoke changes, and [2026-12-11](board-regression-rpi5-2026-12-11.md), kvm, all PASS, observed 2026-12-11, and [2026-12-12](board-regression-rpi5-2026-12-12.md), kvm, at `47a3064`, all PASS, compare SAME against 2026-12-11, observed 2026-12-12); i.MX95 ([2026-12-03](board-regression-imx95-2026-12-03.md), camera, observed 2026-12-03); reTerminal ([2026-12-11](board-regression-reterminal-2026-12-11.md), capture none, every row NOT-RUN, observed 2026-12-11, and [2026-12-12](board-regression-reterminal-2026-12-12.md), capture none after the KVM MCP connection failed again, log and trace legs PASS, every row NOT-RUN, observed 2026-12-12); NanoPC-T6 ([2026-12-11](board-regression-nanopc-t6-2026-12-11.md), kvm, all PASS, observed 2026-12-11, and [2026-12-12](board-regression-nanopc-t6-2026-12-12.md), kvm, at `bc39696`, all PASS, compare SAME against 2026-12-11, observed 2026-12-12); STM32MP257F-DK ([2026-12-11](board-regression-stm32mp257f-dk-2026-12-11.md), capture none after the KVM HTTP 404, every row NOT-RUN, observed 2026-12-11, and [2026-12-12](board-regression-stm32mp257f-dk-2026-12-12.md), capture none at `6c22fef` after the KVM failed again (tenth failure overall, see `observed/stm32mp257-kvm.md`), log and trace PASS, picture NOT-RUN, every row NOT-RUN, compare SAME against 2026-12-11, observed 2026-12-12); Armadillo X2 ([2026-12-11](board-regression-armadillo-x2-2026-12-11.md), capture none, every row FAIL on "no connected output", an environment gap, observed 2026-12-11); OK3572-C ([2026-12-12](board-regression-ok3572-c-2026-12-12.md), RK3572, capture none (no KVM or camera attached), log and trace PASS, every row NOT-RUN, observed 2026-12-12). Several of these have picture legs NOT-RUN, so they are not full pass-rule results. The next RPi5, RPi4 and STM32MP257F-DK runs compare with the 2026-12-12 baselines. This does not close the "generic across boards" half of X-05: the AM62P path and the Zephyr path remain not done and are the next X-05 steps (the two bullets above). No M1, M2 or M3 claim follows from these runs.
