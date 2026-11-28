# Upstream Zephyr changes since our pin that matter for i.MX95 M7 display

Host-only source read, 2026-11-29. No board was touched and nothing here is a hardware
result. Every finding is tagged **read from source** or **inferred**.

## 1. The compared range

| End | Commit | Date | Source |
|---|---|---|---|
| Our pin: tag `v4.5.0` (`ZEPHYR_TAG` in `scripts/prepare-zephyr.sh`) | `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` (tag object `d6e5dc6ae358a6bbe05d040e0428e4161f09d006`) | 2026-10-28 | https://github.com/zephyrproject-rtos/zephyr/commit/41d10b59730406bbab4ca9f1fbbe9e96aafb4966 |
| Comparison end: upstream `main` | `d68a7808acd01fbe03838c8bb3218c1b0ebd9159` | 2026-11-28 | https://github.com/zephyrproject-rtos/zephyr/commit/d68a7808acd01fbe03838c8bb3218c1b0ebd9159 |

*Read from source:* both hashes and dates come from a partial clone of
the upstream Zephyr repository (commit d68a7808acd01fbe03838c8bb3218c1b0ebd9159); the pin tag was read from the local
checkout the repository's `scripts/prepare-zephyr.sh` produces, the end by hash from
upstream, fetched on 2026-11-29. `main` was resolved with `git ls-remote` that day.

Commands (paths in the listed set only):

```
git log --format='%h %cs %s' v4.5.0..d68a7808acd0 -- <paths>
git diff --stat v4.5.0 d68a7808acd0 -- <paths>
```

Paths: `drivers/display/display_socionext_dpu.c`, `drivers/display/Kconfig.socionext_dpu`,
`dts/bindings/display/` (the DPU binding and the NXP display bindings),
`dts/bindings/mipi-dsi/nxp,*`, `soc/nxp/imx/imx9/`, `boards/nxp/imx95_evk/`,
`dts/arm/nxp/imx/nxp_imx95_m7.dtsi`. The i.MX95 DPU driver is
`display_socionext_dpu.c` at both ends (*read from source*: present in both trees, bound by
`compatible = "socionext,dpu"` on node `dpu@4b400000` of `nxp_imx95_m7.dtsi` at the end).
There is no NXP LDB or LVDS binding under `dts/bindings/` at either end (*read from
source*: `git ls-tree` of the end commit lists none).

## 2. DPU driver and binding: nothing changed

*Read from source:* `git diff --stat v4.5.0 d68a7808acd0 --
drivers/display/display_socionext_dpu.c dts/bindings/display/socionext,dpu.yaml
dts/bindings/mipi-dsi/nxp,mipi-dsi-dwc.yaml` prints nothing, and `git log` over
`display_socionext_dpu.c`, `Kconfig.socionext_dpu` and `socionext,dpu.yaml` lists no commit in
the range. So the scanout, vblank and latch code is byte-identical at the end. Nothing in
the range alters the DPU's M7 scanout or its VSYNC/latch reporting.

## 3. Per-commit table

Each hash below is a commit of the upstream Zephyr repository, pinned by hash.
Only commits in the range that touch the listed paths are rows; the range has no other.

| Commit | Date | Subject | Listed path changed | Effect for the M7 display (tag) |
|---|---|---|---|---|
| `7de43c79bb0c9c14e687ff0b123f97d551552845` | 2026-11-02 | drivers: mipi_dsi: add the NXP split MIPI-DSI controller driver | `dts/bindings/mipi-dsi/nxp,mipi-dsi-split.yaml` (new, 96 lines) | Adds a DSI controller binding with HOST/DPI/DBI/APB/D-PHY regions. Not the i.MX95 DSI (that stays `nxp,mipi-dsi-dwc`) and not LVDS; no effect on our LVDS panel route. *read from source* |
| `01d544e9dbd4e4d116df3783f84ab03b6704aae0` | 2026-11-13 | drivers: display: add the NXP dcif driver | `dts/bindings/display/nxp,dcif.yaml` (new, 65 lines) | New display controller for i.MX RT266x; unrelated to the i.MX95 DPU. *read from source* (commit body names RT266x) |
| `84a1367c8759ef888be2854e9e9ca225c1b435f5` | 2026-11-18 | drivers: dma: mcux: fix per-instance error IRQ handling | `dts/arm/nxp/imx/nxp_imx95_m7.dtsi` (+2/-1) | Adds interrupt 95 as an extra error IRQ to the `edma1` node (disabled by default). No display effect; interrupt budget on the M7 NVIC is unaffected until eDMA is enabled. *read from source* |
| `06eadb3517ad18ace893ecdc5c1992485ffc886e` | 2026-11-24 | boards: nxp: remove GIC ITS heap default | `boards/nxp/imx95_evk/Kconfig.defconfig` (+2/-3) | Only a comment changes in the hunk; `INTC_INIT_PRIORITY` stays 31. The `GIC_V3_ITS` block is under `SOC_MIMX9596_A55`, so M7 builds are not affected. *read from source* for the hunk, *inferred* that the commit message's heap migration concerns A55 only |
| `c2a898dd7d222d250293613e44bb5d876f394a16` | 2026-11-24 | doc: document GIC ITS capacity and heap migration | `boards/nxp/imx95_evk/doc/index.rst` | Documentation only. *read from source* |
| `c85db27d18935ffb4115a54c432d8b9c522d296a` | 2026-10-28 | style: Sorting nodes in dts | `dts/arm/nxp/imx/nxp_imx95_m7.dtsi` (842 lines moved) | Reordering of nodes; no semantic change intended, but it makes line-based anchors into the dtsi stale. *read from source* for the stat, *inferred* for "no semantic change" (not diffed with a DT compiler) |
| `988d2b3fb61936f5ae5d2c99a62ac7c432c6cc51` | 2026-10-28 | style: Sorting properties in dts | `dts/arm/nxp/imx/nxp_imx95_m7.dtsi` | Property reordering, same caveat. *read from source*; *inferred* no semantic change |
| `89596859634` (full hash `8959685963448d1192cb21f48991eaddfdde89bb`) | 2026-10-28 | style: Sorting nodes in boards | `boards/nxp/imx95_evk/imx95_evk_mimx9596_{a55,m7}.dts` | Node reordering in the M7 board DTS; same caveat. *read from source* |
| `2474327b9de2b77d9dc6877541716a1d3fee58ec` | 2026-10-28 | style: Sorting properties in boards | `boards/nxp/imx95_evk/imx95_evk_mimx9596_{a55,a55_smp,m7,m7_ddr}.dts` | Property reordering, same caveat. *read from source* |

Note on the 2026-10-28 style commits: their date equals the pin's date. They are in
`v4.5.0..end` by ancestry, so they landed after the tag in history. *Read from source*:
`git log v4.5.0..d68a7808acd0` lists them; I did not check whether the tag already contains
equivalent text.

### Other i.MX9 SoC commits in `soc/nxp/imx/imx9/` and `dts/arm/nxp/imx/`

*Read from source:* the range also has i.MX94x/943 and i.MX952 changes (for example
`5242ae961c2`, `080ddd615ff`, `e489fcf7eb7`, `6e2f59ae48c`, `fb8cf128f75`, `7315accb655`,
`9540ab50191`, `d79f1e13b37`, `316b584dcd5`) and ROMSTART comment edits for i.MX6/7
(`a1c3e64cdfb`, `1f78d47bb9c`). None touches `imx95/` (the directory listing in the end tree has
`m7/linker.ld`, `m7/soc.c`, `scmi_cpu_soc.h` and no commit in the range changes them). They
are not part of the i.MX95 M7 and are not rows above; the full hashes are not recorded.

## 4. Impact on our apps and drivers

*Read from source* (grep of the repository, 2026-11-29): the apps under `tests/board/imx95_m7*`
disable `edma1` and `edma2` in their `imx95_evk_mimx9596_m7.overlay` (for example
`tests/board/imx95_m7/boards/imx95_evk_mimx9596_m7.overlay`), and the out-of-tree board is
`tests/board/boards/toradex/verdin_imx95/verdin_imx95_mimx9596_m7.dts`. There is no top-level
`zephyr-drivers/` directory in this snapshot; the LDB driver module is another item's
work and was not read.

| Upstream change | Needs a change in our apps, board or drivers? |
|---|---|
| DPU driver, binding, Kconfig: none in range | No. *read from source* |
| `84a1367c875` eDMA error IRQ | No: our apps disable `edma1`/`edma2`. *inferred*: the added interrupt only matters if an app enables eDMA |
| Board DTS and dtsi reordering | No functional change expected; if the pin moves, rebuild each app and compare the generated `zephyr.dts`. *inferred* |
| Board `Kconfig.defconfig` comment change | No. *read from source* |
| Split-DSI and DCIF bindings | No: other SoCs. *read from source* |

None of the listed commits requires an edit in `tests/board/imx95_m7*` or the driver code.
That is a statement about the listed paths only.

## 5. Recommendation

Do **not** bump the pin for display reasons. *Read from source:* the DPU driver and its
binding are identical at the end, and the i.MX95 M7 changes are one eDMA interrupt and
style reordering. A bump would not give us scanout, vblank/latch, LVDS, SCMI or resource-table
changes through the listed paths. Reasons to bump would have to come from outside these
paths (see Open questions). Moving to an untagged `main` commit would also leave the pin
reproducible only by hash, unlike `v4.5.0`.

## 6. Open questions

1. SCMI clock and power-domain code (`drivers/firmware/scmi/`, `drivers/clock_control/`,
   `drivers/pm_cpu_ops/`, `soc/nxp/imx/imx9/imx95/scmi_cpu_soc.h`) is outside the listed paths. Did
   upstream change the SCMI protocol or clock drivers that the M7 needs for the display clocks
   in the range? Not searched.
2. Resource tables and remoteproc support (`include/zephyr/`, `subsys/ipc/`) were not surveyed.
3. `drivers/display/` outside the DPU file (other display drivers, the display API in
   `include/zephyr/drivers/display.h`) was not compared; a change to the API would affect our
   scanout apps even if the DPU driver is unchanged.
4. Do the 2026-10-28 style commits, which carry the pin's date, change the devicetree output
   in any way? Needs a build of one app at both ends and a diff of `zephyr.dts`.
5. Whether LDB/LVDS support exists in upstream under another name (no binding was
   found in the listed directories); a search of `drivers/` outside `display` and `mipi_dsi` is
   undone.
6. The `hal_nxp` module revision changes with `west.yml`; any DPU register or SM-related
   HAL change at the end was not examined.
