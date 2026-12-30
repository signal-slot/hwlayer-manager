# Board test applications

Board tests in this repository are Zephyr applications (or small programs)
kept in the repository, one directory per app. See
[CONTRIBUTING.md](../../CONTRIBUTING.md) for the rule and
[docs/board-tests.md](../../docs/board-tests.md) for how to write and run one.

## Apps

Status is quoted from each app's own README. Some quotes are older than the
board runs their README records later (the hello app and the link probe);
the app's README is the record.

| Directory | Purpose | Milestone item | What its README says about hardware runs |
|---|---|---|---|
| [imx95_m7](imx95_m7/README.md) | Hello and optional read-only DPU register probe for the i.MX95 Cortex-M7; can announce an rpmsg endpoint. | M2 (WP3), the first board program | "built on the host only. Not run on any board." |
| [imx95_m7_scanout](imx95_m7_scanout/README.md) | Framebuffer scanout through Zephyr's display API, with per-frame timing of `display_write`; the DPU stays untouched unless `CONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y`. | M2 first hardware step (SoW §5.1, WP3) | "nothing here has been run on hardware"; all timing and scanout results are not measured. |
| [imx95_m7_engine](imx95_m7_engine/README.md) | Links the engine's C ABI static library and prints plans for five fixed scenes against a backend that describes the stock Zephyr DPU driver. It does not access the display. | M2, engine on the M7 toolchain and memory budget | "Not done: any run on hardware." An emulation run on a different core (`mps2/an386`) is recorded there, not a hardware run. |
| [am62p_r5f](am62p_r5f/README.md) | Runs the engine's C API and `backends/twoplane` through eight scenes on the Verdin AM62P MCU R5F, printing one `SCENE` line per scene and a final `RESULT` line. Built from this repository's board root `tests/board` and yakogl's `driver/` module (`YAKOGL_DIR`), as its README says. Host checks: [scripts/check-am62p-r5f-c.sh](../../scripts/check-am62p-r5f-c.sh) and the host test `board_scenes_behind_a_fake_panel` in `backends/twoplane/tests/twoplane.rs`. | M3 (WP4), AM62P portability | "the image does not build from this repository, upstream Zephyr and yakogl" (2026-12-11): yakogl's display drivers are built for the Cortex-A53 only. An earlier image, built with the showcase's drivers, ran on a board on 2026-11-30 (`docs/m3-am62p-report.md`). |
| [imx95_m7_scmi_probe](imx95_m7_scmi_probe/README.md) | Read-only SCMI ownership probe: asks the System Manager from the M7's SCMI agent about the clocks and power domains of the display pipeline and prints one line per answer on the M7 console. Sends queries only. Target `imx95_evk/mimx9596/m7`. | M2 (WP3), which core owns the DPU, its clocks and power domains | "host build only. It has not run on any board."; no result in it is a measurement. |
| [am62p_r5f_m3_03](am62p_r5f_m3_03/README.md) | Draft: scenes 9 to 12 of [docs/m3-03-board-test-design.md](../../docs/m3-03-board-test-design.md) (producer stop, flip sweep and the safety layer) on the Verdin AM62P MCU R5F, using the engine's C API and `backends/twoplane`; prints `SCENE` lines and one `RESULT` line. | M3-03 (WP4), AM62P safety layer and producer failure | "The image does not build"; "not run on a board; no hardware result." The host run behind a fake panel is a check of the scenes' logic, not a board result. |
| [am62p_r5f_hello](am62p_r5f_hello/README.md) | Hello for the Verdin AM62P MCU R5F: one line at start, then one line a second with the uptime. Console, system timer and resource table of the board target `verdin_am62p/am62p54/mcu_r5f0_0`, no display. | M3 (WP4), the R5F board target without the display path | "host build only, not run on any board." (2026-12-11) |
| [am62p_r5f_m3_03_link](am62p_r5f_m3_03_link/README.md) | Link probe for the M3-03 app: the scenes 9 to 12, `backends/twoplane` and the engine library linked for the Verdin AM62P MCU R5F with a stub hardware layer instead of the DSS driver binding and yakogl's display drivers; answers which archive member supplies `__aeabi_memclr4`. Draws nothing. | M3-05 (WP4), AEABI helpers in an R5F link; not an M3-03 display result | "This is not a display result." Built, and run through `scripts/am62p-r5f-run.sh` on 2026-12-11 (`RESULT FAIL` from the stub) and, with the fixed stub, on 2026-12-12 (`RESULT PASS`); six more runs, all `RESULT PASS`, scene 10 mid-write in 6 of 6 runs (observed 2026-12-12; [repeat addendum](../../docs/am62p-r5f-link-probe-repeat-run-report-2026-12-12.md)). |
| [am62p_r5f_readiness](am62p_r5f_readiness/README.md) | The two-plane backend's readiness wait (ready, failed and timeout cases of the QEMU readiness scenario) on the Verdin AM62P MCU R5F, with no display: stub hardware layer, the flag set from a `k_timer` interrupt or a second thread, the R5F PMU cycle counter timing flag set to the wait returning; `SCENE`, `TIME` and `RESULT` lines, and a host log check. | X-10 item (3) (`docs/open-issues.md`), readiness flag table on a board; nothing toward M3 | Built, and run four times on the Verdin AM62P MCU R5F through `scripts/am62p-r5f-run.sh`, each run `RESULT PASS` with the host check `VERDICT PASS` (observed 2026-12-12; [report](../../docs/fences/am62p-r5f-readiness-2026-12-12.md)), not toward M3; a QEMU run on another Cortex-R5 model is recorded there, not a hardware run. |
| [imx95_m7_latch](imx95_m7_latch/README.md) | Non-blocking DPU commit with a timeout, latches counted from the ExtDst0 shadow-load interrupt, FrameGen0 frame counter and cycle-counter timestamps on the i.MX95 Cortex-M7. DPU code is off unless `CONFIG_IMX95_M7_LATCH_ENABLE_DPU=y`. Target `imx95_evk/mimx9596/m7/ddr`. | M2-04 (WP3), latch reporting | "not run on any board; no latch time measured." Host builds recorded 2026-11-28. |
| [imx95_m7_overlay](imx95_m7_overlay/README.md) | Primary plane plus an overlay plane on the i.MX95 DPU from the M7, both changed by one commit. DPU code is off unless `IMX95_M7_OVERLAY_ENABLE_DPU` is set. Target `imx95_evk/mimx9596/m7/ddr`. | M2 overlay step (SoW §5.1, WP3) | "not run on hardware"; every scanout, overlay, latch and timing result is not measured. Host builds recorded 2026-11-28. |
| [imx95_m7_scene](imx95_m7_scene/README.md) | The WP3 comparison scene driven through the engine on the i.MX95 M7, writing `CETRACE v=1` event lines for the Linux vs Zephyr comparison. Target `imx95_evk/mimx9596/m7/ddr`. | M2 (WP3), Linux vs Zephyr comparison | "not run on hardware"; host builds and a QEMU run on a different core (`mps2/an386`), recorded 2026-11-28, are not hardware runs. |
| [imx95_m7_rpmsg_echo](imx95_m7_rpmsg_echo/README.md) | Rpmsg echo for the i.MX95 M7: prints `M7R: ready`, announces the endpoint `rpmsg-tty` and echoes each received line. Target `imx95_evk/mimx9596/m7`. | M2 reduced-scope bring-up peer for Linux | "built on the host only. Not run on hardware." (2026-11-29) |
| [imx95_m7_dpu_probe](imx95_m7_dpu_probe/README.md) | Read-only probe: reads eight DPU ComCtrl identification/status registers from the i.MX95 M7 and prints each value, to show which core owns the DPU before any scanout work. Target `imx95_evk/mimx9596/m7`. | M2 (WP3), which core owns the DPU (SoW §5.1) | "host build only. It is not run on the board in this item." (2026-11-29) |
| [rt1170_blend_bench](rt1170_blend_bench/README.md) | Times `composition-blend` through `ce_blend` with the DWT cycle counter on the i.MX RT1170 Cortex-M7 (the cases of `drm-harness precompose-bench`, buffers in SDRAM, OCRAM or DTCM, stated per case) and prints `PRECOMPOSE-BENCH v1` lines; `host/extract.sh` stamps the host date for `scripts/precompose-bench-summary.py`. Targets `mimxrt1170_evk@B/mimxrt1176/cm7` (EVKB) and `mimxrt1170_evk@A/mimxrt1176/cm7`. | `docs/precomposition-design.md` §9, MCU blend timing; portability and timing evidence only, never M1-M3, not the M3-06 choice | "host build only, not run on a board" (2026-12-24) |
| [rt1170_latch_probe](rt1170_latch_probe/README.md) | When the i.MX RT1170's eLCDIF takes a new frame buffer address: stores a second buffer's address in `NEXT_BUF` at chosen offsets around a frame boundary and tells from the frame CRC whether it was taken at that boundary or one frame later. Targets `mimxrt1170_evk@B/mimxrt1176/cm7` and `mimxrt1170_evk@A/mimxrt1176/cm7`. | `g` of [docs/precomposition-latch-budget.md](../../docs/precomposition-latch-budget.md); portability and timing evidence only, never M1-M3, not the M3-06 choice | "host build only, not run on a board" (2026-12-30) |

### Out-of-tree board root

[boards/](boards/README.md) is not an app. It is a Zephyr `BOARD_ROOT` that
holds the board definition for the Cortex-M7 of the Toradex Verdin iMX95
(`verdin_imx95/mimx9596/m7`), which upstream Zephyr does not have, and the
MCU Cortex-R5F target of the Toradex Verdin AM62P
(`verdin_am62p/am62p54/mcu_r5f0_0`), an extension of yakogl's board whose
device tree and SoC boot code are in `dts/` and `soc/` beside it. Its README
says of both: host build only, not run on any board.

Apps added later get a row in this table, with a link to their README.

## Build

Every app builds with `west build` in a Zephyr workspace prepared as
described in [docs/zephyr-workspace.md](../../docs/zephyr-workspace.md).
[scripts/build-zephyr-apps.sh](../../scripts/build-zephyr-apps.sh) builds the
apps in this directory. Each app's README gives its board target, pinned
upstream versions and any extra options (for example the Rust target the
engine app needs).
