# Board test applications

Board tests in this repository are Zephyr applications (or small programs)
kept in the repository, one directory per app. See
[CONTRIBUTING.md](../../CONTRIBUTING.md) for the rule and
[docs/board-tests.md](../../docs/board-tests.md) for how to write and run one.

## Apps

Status is quoted from each app's own README. None of these READMEs records a
run on hardware.

| Directory | Purpose | Milestone item | What its README says about hardware runs |
|---|---|---|---|
| [imx95_m7](imx95_m7/README.md) | Hello and optional read-only DPU register probe for the i.MX95 Cortex-M7; can announce an rpmsg endpoint. | M2 (WP3), the first board program | "built on the host only. Not run on any board." |
| [imx95_m7_scanout](imx95_m7_scanout/README.md) | Framebuffer scanout through Zephyr's display API, with per-frame timing of `display_write`; the DPU stays untouched unless `CONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y`. | M2 first hardware step (SoW §5.1, WP3) | "nothing here has been run on hardware"; all timing and scanout results are not measured. |
| [imx95_m7_engine](imx95_m7_engine/README.md) | Links the engine's C ABI static library and prints plans for five fixed scenes against a backend that describes the stock Zephyr DPU driver. It does not access the display. | M2, engine on the M7 toolchain and memory budget | "Not done: any run on hardware." An emulation run on a different core (`mps2/an386`) is recorded there, not a hardware run. |
| [am62p_r5f](am62p_r5f/README.md) | Runs the engine's C API and `backends/twoplane` through eight scenes on the Verdin AM62P MCU R5F, printing one `SCENE` line per scene and a final `RESULT` line. Built as described in [docs/board-test-am62p-r5f.md](../../docs/board-test-am62p-r5f.md) with `MCUI_SHOWCASE_DIR`, `ZEPHYR_WORKSPACE` and `ZEPHYR_SDK_INSTALL_DIR`. Host checks: [scripts/check-am62p-r5f-c.sh](../../scripts/check-am62p-r5f-c.sh) and the host test `board_scenes_behind_a_fake_panel` in `backends/twoplane/tests/twoplane.rs`. | M3 (WP4), AM62P portability | No board result exists yet. The result will be in `docs/m3-am62p-report.md`. |
| [imx95_m7_scmi_probe](imx95_m7_scmi_probe/README.md) | Read-only SCMI ownership probe: asks the System Manager from the M7's SCMI agent about the clocks and power domains of the display pipeline and prints one line per answer on the M7 console. Sends queries only. Target `imx95_evk/mimx9596/m7`. | M2 (WP3), which core owns the DPU, its clocks and power domains | "host build only. It has not run on any board."; no result in it is a measurement. |
| [am62p_r5f_m3_03](am62p_r5f_m3_03/README.md) | Draft: scenes 9 to 12 of [docs/m3-03-board-test-design.md](../../docs/m3-03-board-test-design.md) (producer stop, flip sweep and the safety layer) on the Verdin AM62P MCU R5F, using the engine's C API and `backends/twoplane`; prints `SCENE` lines and one `RESULT` line. | M3-03 (WP4), AM62P safety layer and producer failure | "Not built for or run on a board; no hardware result." The host run behind a fake panel is a check of the scenes' logic, not a board result. |

### Out-of-tree board root

[boards/](boards/README.md) is not an app. It is a Zephyr `BOARD_ROOT` that
holds the board definition for the Cortex-M7 of the Toradex Verdin iMX95
(`verdin_imx95/mimx9596/m7`), which upstream Zephyr does not have. Its README
says: host build only, not run on any board.

Apps added later get a row in this table, with a link to their README.

## Build

Every app builds with `west build` in a Zephyr workspace prepared as
described in [docs/zephyr-workspace.md](../../docs/zephyr-workspace.md).
[scripts/build-zephyr-apps.sh](../../scripts/build-zephyr-apps.sh) builds the
apps in this directory. Each app's README gives its board target, pinned
upstream versions and any extra options (for example the Rust target the
engine app needs).
