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
