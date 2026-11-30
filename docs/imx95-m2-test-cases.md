# i.MX95 M7: M2 board test cases

Written 2026-11-29 against the integration tip be61b60. Names only files that exist in the repository.

**Not a hardware result.** Every status below is "not measured", except where a dated record under `docs/` is cited. Nothing here was run on a board.

Rules and procedures are linked, not repeated: [imx95-board.md](imx95-board.md) (board rules), [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) (ownership, gate, proposed M2 items), [imx95-m7-runbook.md](imx95-m7-runbook.md) (how the scripts are used).

"Board rules kept" abbreviates the rules in imx95-board.md: **tmp** = write only under `/tmp`; **weston** = Weston restored and `systemctl is-active` confirmed if it was touched; **env** = no U-Boot env write and no `mmcblk0boot*` write; **m7-stop** = M7 stopped at the end and every changed setting restored.

## Cases

| # | Case | App or script | Verdict line prefix | Precondition | Board rules kept | Status |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | M7 start and stop through Linux remoteproc | script `scripts/imx95-m7-rproc.sh` (log: `scripts/imx95-m7-log.sh`); image app `tests/board/imx95_m7/` | `M7P:` (from the image) | SM verdict that the Linux agent may start and stop `CPU_M7P` (feasibility section 8, check (c)); no other item holding the board | tmp, env, m7-stop; weston untouched | not measured. The attempt was skipped 2026-11-28 with nothing changed: [feasibility, "M7 run (skipped 2026-11-28)"](imx95-zephyr-feasibility.md). `remoteproc1` was `offline`, observed 2026-11-27 ([observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt)) |
| 2 | SCMI ownership probe (read-only) | `tests/board/imx95_m7_scmi_probe/` | none. Console lines start `hwlm-imx95-m7-scmi-probe:` and `reg,`; `python3 scripts/imx95-m7-verdict.py --prefix SCMI LOGFILE` would count only lines starting `SCMI:`, which this app does not print, so the script gives `NONE` on its log | Case 1 passes. Expected result is inferred only ([imx95-m7-scmi.md](imx95-m7-scmi.md)) | tmp, env, m7-stop | not measured. The app's README says it has not run on any board |
| 3 | DPU register read (identification registers) | `tests/board/imx95_m7/` (`M7P:` register lines) | `M7P:` | Case 1 passes. Case 2 verdict says the M7 agent may read the DPU, or the read runs behind a fault handler. TRDC rules are unread ([m2-status.md](m2-status.md), M2-09) | tmp, env, m7-stop | not measured. DPU registers were not read on the board ([m2-status.md](m2-status.md)) |
| 4 | Framebuffer scanout | `tests/board/imx95_m7_scanout/` (refuses to run if Linux still owns the display); reduced scope: [imx95-m7-reduced-scope.md](imx95-m7-reduced-scope.md) | none (app prints `imx95_m7_scanout:` lines) | Case 3 passes; an ownership verdict giving the DPU and LDB route to the M7, or a Linux DT release ([imx95-display-handover.md](imx95-display-handover.md)); an LDB driver for the LVDS panel (not in the repository) | tmp, env, m7-stop; weston restored and active if the display was taken | not measured. No scanout ran on the board ([m2-status.md](m2-status.md), M2-03) |
| 5 | VSYNC and latch reporting | `tests/board/imx95_m7_latch/` (CSV `frame,` lines and `first latch:`); timing hooks also in `tests/board/imx95_m7_scanout/`; method: [imx95-m7-latch-measure.md](imx95-m7-latch-measure.md) | none (`imx95_m7_latch:` lines; no `M7x:` prefix) | Case 4 passes | tmp, env, m7-stop; weston as case 4 | not measured. The latch path is inferred, not measured ([m2-status.md](m2-status.md), M2-04) |
| 6 | Overlay (two layers) | `tests/board/imx95_m7_overlay/` | none (`imx95_m7_overlay:` lines) | Cases 4 and 5 pass. Overlay comes only after them (SoW 5.1); otherwise a blocker report | tmp, env, m7-stop; weston as case 4 | not measured. Design only: [imx95-m7-overlay-design.md](imx95-m7-overlay-design.md) |
| 7 | Linux vs Zephyr comparison of the same scene | Zephyr side `tests/board/imx95_m7_scene/`; Linux side `crates/composition-drm/examples/m2scene.rs`; tables `scripts/m2-compare-report.py`, `scripts/trace-to-metrics.py`; check `scripts/check-trace-log.sh` | `VERDICT m2scene-zephyr:` (Zephyr side) | Cases 4 to 6 pass on the M7. The Linux run needs Weston stopped and then restored ([m2-linux-zephyr-comparison.md](m2-linux-zephyr-comparison.md)) | tmp, env, m7-stop; weston restored and active after the Linux run | not measured. The host pipeline test measures nothing ([m2-status.md](m2-status.md), M2-07) |

The engine app `tests/board/imx95_m7_engine/` is not a case of its own. See Open questions.

## Open questions

- `M7E:` lines: `tests/board/imx95_m7_engine/src/main.c` prints `M7E:` lines (engine start, plan, backend and a `verdict B` line). No case above uses `M7E:`.
- Case 1 gate: nothing recorded decides check (c). A single `start` attempt on the offline core as evidence needs a planner decision (feasibility section 8).
- `tests/board/imx95_m7/` is both the hello and the `M7P:` register probe. A separate probe app is not in the repository, so cases 1 and 3 share one app. Is that wanted?
- No script turns a console log into a pass/fail verdict except `python3 scripts/imx95-m7-verdict.py --prefix M7P|M7E|SCMI LOGFILE` (`LOGFILE` may be `-` for stdin). It prints `<PREFIX>-VERDICT: PASS|FAIL|BLOCKED|NONE (<n> lines)` and exits 0 for PASS, 1 for FAIL, 3 for BLOCKED, 4 for NONE, 2 for a usage error.
- Case 7 needs the LVDS panel under both stacks; the LDB driver is not in the repository, so scanout on the panel is not yet reachable. A different sink would be a reduced scope the planner must accept.
- The default rpmsg build of case 1's image needs the open-amp and libmetal modules that `scripts/prepare-zephyr.sh` does not fetch (item zprep-openamp, ready).
