# Board session matrix

One row per recorded first board session: a short summary of what was observed on that board's display path (KMS planes, fence properties, fence sources, GPU driver, the A1-A6 board regression and the picture check). A row only points at the board's own pages (the last column) and does not replace them.

A row is portability evidence only. It says what a board's kernel and driver exposed and what the repository's tools did on it on the stated date. It is never an M1, M2 or M3 claim.

For the host and vkms fence planning matrix, see [`fences/test-matrix.md`](fences/test-matrix.md). That matrix claims no hardware; this one has board rows only.

## Tags

The tags are those of [`platform-capabilities.md`](platform-capabilities.md):

- **observed `<date>`**: measured on the board on that date, with the repository's tools (`probe`, `drm-harness`, the board scripts) or by reading the board's own `/proc`, `/sys` or kernel config. Nothing else is called observed.
- **read from source `<page>`**: read from driver or tool source, not run; the cell names the page that holds the pinned tree and commit.
- **inferred**: a conclusion drawn from source or from other observations, not stated by either.
- **not measured**: no run measured it. The cell may say what the source predicts, with its own tag.

Every measurement cell carries its date (`YYYY-MM-DD`); a cell without a date is not a measurement. A value measured on several dates gets one date per value.

## Matrix

| Board | SoC / display driver | Kernel | Planes / zpos / alpha | IN_FENCE_FD / OUT_FENCE_PTR | Fence sources (SW_SYNC, vgem, udmabuf) | GPU driver | A1-A6 regression | Picture | Date | Pages |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NXP i.MX 8M Nano EVK (8MNANOD4-EVK) | i.MX 8M Nano, `imx-drm` with NXP vendor `imx8mm-lcdif` (LCDIF -> DSI -> ADV7535 -> `HDMI-A-1`, 1920x1080@60): observed 2026-12-24; driver code read from source (`linux-imx` `lf-6.18.20-2.0.0` `b096ce610e95`) | `6.18.20-2.0.0-gb096ce610e95` (NXP vendor): observed 2026-12-24 | 1 plane (primary, no overlay, no cursor), zpos immutable 0, no alpha/blend/rotation, 12 formats, linear only: observed 2026-12-24 | `IN_FENCE_FD` on plane 33 and `OUT_FENCE_PTR` on CRTC 35 present: observed 2026-12-24; behaviour not measured | `SW_SYNC` off, vgem off (no modules), `UDMABUF` on: observed 2026-12-24 | galcore 6.4.11.p4.1190909, etnaviv not built: observed 2026-12-24; GPU model not measured | A1-A6 log FAIL, trace FAIL, row FAIL on the one-plane limit (`NoPlane`), judge exit 1, baseline SAME: observed 2026-12-24 | NOT-RUN for every row (no commit; KVM live but lagging 1-2.5 min): observed 2026-12-24 | 2026-12-24 | [board facts](observed/imx8mn-board-facts-2026-12-24.md), [probe](observed/imx8mn-probe-2026-12-24.md), [regression](board-regression-imx8m-nano-evk-2026-12-24.md), sources: [vendor driver](observed/imx8mn-mxsfb-source.md), [mainline](observed/imx8mn-mxsfb-mainline-source.md), [DSI](observed/imx8mn-dsi-bridge-source.md), [DT](observed/imx8mn-evk-dt-source.md), [GPU](observed/imx8mn-gpu-source.md); [section](platform-capabilities.md#nxp-imx-8m-nano-lcdif-observed). Portability evidence only; F1-F5 and Q7 later |
