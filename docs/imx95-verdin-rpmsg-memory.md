# Verdin iMX95: rpmsg shared memory and resource table vs the repository overlays

Every value below is **read from source, 2026-12-15**. No board was used and
nothing here is an observation or a hardware result.

## Sources

| Tag | Tree | Revision |
|---|---|---|
| V | Toradex kernel, <https://git.toradex.com/linux-toradex.git>, branch `toradex_6.6-2.2.x-imx` | `64f85d65c112c45ceb6c7e0566885afc62b1a551`, the BSP 7.8.0 `SRCREV` named in [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) section 1. The branch head `8ad2b7ff` has identical Verdin DT files (same note). Fetched blob-less on 2026-12-15, read with `git show <rev>:<path>`. |
| E | Same tree and revision, `arch/arm64/boot/dts/freescale/imx95-19x19-evk.dts` (NXP EVK) | `64f85d65` |
| Z | Zephyr `v4.5.0`, `/opt/zephyrproject/zephyr` (VERSION 4.5.0), `samples/subsys/ipc/openamp_rsc_table/boards/imx95_evk_mimx9596_m7.overlay` | v4.5.0 |
| R | This repository at `e6ed75de` | see table |

V files: `arch/arm64/boot/dts/freescale/imx95-verdin.dtsi` (V1) and, for the
SMARC carrier family, `imx95-toradex-smarc.dtsi` (V2). Neither the
`imx95-verdin-{dev,dahlia,ivy,mallow,yavia,zinnia}*` nor `-wifi`/`-nonwifi`
files declare any of these nodes; they only include V1.

## Linux side: the cm7 node and its memory-region list

| Item | Verdin (V1) | SMARC (V2) | EVK (E) |
|---|---|---|---|
| `cm7` node, `compatible = "fsl,imx95-cm7"` | `imx95-verdin.dtsi:44-45` | `imx95-toradex-smarc.dtsi:46-47` | `imx95-19x19-evk.dts:262-263` |
| mailbox | `mboxes = <&mu7 0 1 &mu7 1 1 &mu7 3 1>` (tx, rx, rxdb), `:47-50`; `&mu7` enabled `:569-571` | same, `:49-52` | same, `:265-267` |
| `memory-region` | `vdevbuffer, vdev0vring0, vdev0vring1, vdev1vring0, vdev1vring1, rsc_table, m7_reserved`, `:51-52` | same, `:53-54` | the same list **without** `m7_reserved`, `:268-269` |

## Region comparison

"Overlay" is `shmem` / `rsc_table` in
`tests/board/imx95_m7_rpmsg_echo/boards/verdin_imx95_mimx9596_m7.overlay`
(`:25-27`, `:30-32`). Z and the other repository overlays carry the same two
nodes (below).

| Region | Verdin Linux DT (V1; V2 line in brackets), read from source, 2026-12-15 | EVK Linux DT (E) | Zephyr v4.5.0 EVK overlay (Z) | Repository overlay | Verdict |
|---|---|---|---|---|---|
| `vdev0vring0` | `0x88000000`, `0x8000`, no-map: `imx95-verdin.dtsi:187-190` [V2 `:196-199`] | `0x88000000`/`0x8000`: `imx95-19x19-evk.dts:75-78` | inside `shmem` `0x88000000`+`0x500000`, `overlay:17-20` | inside `shmem` (`0x88000000`, size `0x500000`) | match (EVK = Verdin; overlay shmem starts at the vring) |
| `vdev0vring1` | `0x88008000`, `0x8000`: `:192-195` [`:201-204`] | `0x88008000`/`0x8000`: `:80-83` | inside `shmem` | inside `shmem` | match |
| `vdev1vring0` | `0x88010000`, `0x8000`: `:197-200` [`:206-209`] | `:85-88`, same | inside `shmem` | inside `shmem` | match |
| `vdev1vring1` | `0x88018000`, `0x8000`: `:202-205` [`:211-214`] | `:90-93`, same | inside `shmem` | inside `shmem` | match |
| `vdevbuffer` (shared-dma-pool) | `0x88020000`, `0x100000` (1 MiB), ends `0x8811FFFF`: `:207-211` [`:216-220`] | `:100-104`, same | inside `shmem` | inside `shmem` | match |
| shared memory as a whole | carved out: `0x88000000-0x8811FFFF` (vrings + vdevbuffer, 1.125 MiB) | same | `shmem` `0x88000000`, `0x500000` (5 MiB): `overlay:17-20` | `shmem` `0x88000000`, `0x500000` | **partial mismatch in size**: address matches, but the overlay's 5 MiB exceeds the 1.125 MiB Linux reserves. `0x88120000-0x8821FFFF` and `0x88221000-0x884FFFFF` are not carved out in V1 and lie in `linux,cma` (`alloc-ranges 0x80000000`, size `0x3c000000`, `:162-168`). The same is true on the EVK, so this is inherited from the sample, not a Verdin-specific error. |
| `rsc_table` | `0x88220000`, `0x1000` (4 KiB), no-map: `:182-185` [`:191-194`] | `imx95-19x19-evk.dts:95-98`, same | `0x88220000`, `0x100`: `overlay:22-25` | `0x88220000`, `0x100` | **match** on address; size `0x100` is a subset of the Linux `0x1000` region (not a conflict) |
| `m7_reserved` | `0x80000000`, `0x1000000` (16 MiB), no-map: `:170-173` [`:179-182`] | **absent** in E | not in the sample overlay (the plain `imx95_evk` m7 board is TCM based) | no overlay node; the DDR board variants (see below) place the M7 image at `0x80000000` | Verdin-only region; no EVK counterpart to compare |
| mailbox | `mu7` channels 0, 1, 3 (`:47-50`) | same | `mboxes = <&mu7 1>, <&mu7 1>` (Z overlay `:27-31`) | same as Z | match (Zephyr uses MU7 channel 1; Linux's cm7 node lists 0/1/3) |

Summary: **the Verdin Linux DT uses exactly the EVK addresses for the vrings,
`vdevbuffer` and `rsc-table`** (`0x88000000`, `0x88000000..0x8801FFFF`,
`0x88020000`, `0x88220000`). The repository's Verdin overlay is address-correct
for all of them. Nothing in the vdev or rsc-table addresses has to change.

## What differs and what the M7 would need

1. **`shmem` size (all overlays, EVK and Verdin).** The overlay claims
   `0x88000000-0x884FFFFF`. Only `0x88000000-0x8811FFFF` plus the table at
   `0x88220000` is reserved for the M7 by either Linux DT. The overlay's
   unreserved parts are not touched by the app code in the sense of the
   vring/buffer layout (see [imx95-m7-memory-map.md](imx95-m7-memory-map.md),
   "Overlay `shmem` and `rsc_table` against the carve-outs", which reached the
   same conclusion on 2026-12-08), but Linux may give those pages to a driver.
   If the M7 must stay strictly inside the carve-outs, the Verdin overlay's
   `shmem` would shrink to `reg = <0x88000000 0x120000>` (vrings + vdevbuffer).
   The `rsc_table` node would stay at `0x88220000` and, if the table is ever
   enlarged, could grow up to `0x1000`. Whether shrinking is safe for the
   rpmsg-virtio buffer pool that Zephyr sets up from `zephyr,ipc_shm` was not
   analysed here.
2. **`m7_reserved` (Verdin only).** The Verdin DT reserves the first 16 MiB of
   DDR (`0x80000000-0x80FFFFFF`) for the M7 and lists it in `memory-region`, so
   an M7 image linked there is loadable by `imx_rproc`. The repository's DDR
   board variants use a 42 MiB `ddr` node at `0x80000000`
   (see [imx95-m7-memory-map.md](imx95-m7-memory-map.md), line on the
   `imx95_evk/mimx9596/m7/ddr` board). An image larger than 16 MiB, or any
   code/data above `0x80FFFFFF`, would not be carved out on the Verdin and
   would need either a smaller `ddr` node or a bigger `m7_reserved` in a
   Verdin DT overlay. Whether any app is that large is the subject of the
   footprint document, not this one.
3. **Other apps.** Only `tests/board/imx95_m7_rpmsg_echo` has a Verdin overlay
   with these nodes. `tests/board/imx95_m7` and `tests/board/imx95_m7_engine`
   have only `imx95_evk_mimx9596_m7.overlay` with the same values
   (`imx95_m7/boards/...overlay:35-42`, `imx95_m7_engine/boards/...overlay:37-44`);
   a Verdin build of those apps would not pick them up by name. Which overlay
   each app actually selects for Verdin is the overlay audit's question and was
   not decided here. The verdin board definition
   (`tests/board/boards/toradex/verdin_imx95/`) declares no shmem nodes.

## Caveats

- Everything is the kernel source at the BSP 7.8.0 `SRCREV`. That the running
  board's DT equals it (U-Boot may patch it) was not checked: no board was
  used.
- The `imx_rproc` loader rules for which of these regions an ELF segment may
  target are in [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md) and
  [imx95-m7-memory-map.md](imx95-m7-memory-map.md); not repeated here.
- Line numbers in the bracketed V2 column come from `git show` of the SMARC
  dtsi at the same revision.
