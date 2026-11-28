# STM32MP257: can the Cortex-M33 drive an LTDC layer? (public sources, short)

Date: 2026-11-29. Time-boxed desk read, no board, KVM or console access.
Portability context for SoW §5.4 only; it makes no claim toward M1, M2 or M3.

Question: on the STM32MP257, can the Cortex-M33 own or drive an LTDC layer
while Linux on the Cortex-A35 owns the other layers?

## Sources

1. This repository: `docs/stm32mp257-ltdc-rif-source.md` is not on this
   branch yet (another item is writing it). `docs/stm32mp257-ltdc-board.md`
   and `docs/design/stm32mp257-backend.md` contain no RIF, RISAF, secure-layer
   or M33 notes. Nothing was taken from the repository.
2. ST wiki, "How to use LTDC layers from CM33 and CA35 simultaneously",
   https://wiki.st.com/stm32mpu/wiki/How_to_use_LTDC_layers_from_CM33_and_CA35_simultaneously
   (wiki revision: approved 2024-11-02, oldid=110728; applies to "STM32MP25x
   lines"; no OpenSTLinux release number). Read via a web fetch on 2026-11-29.
   The tail of the page (about the last 14k characters) came back only as a
   summary, so the RISAF and RIMU details below come partly from that summary.
3. ST wiki, LTDC pages, https://wiki.st.com/stm32mpu/wiki/LTDC_internal_peripheral
   and https://wiki.st.com/stm32mpu/wiki/LTDC_device_tree_configuration: only
   the menu was readable (titles "RIFSC device tree configuration", "How to
   use the secure display feature"). No body text on layers was read.
4. STM32CubeMP2, https://github.com/STMicroelectronics/STM32CubeMP2/tree/v1.4.0
   tag v1.4.0, commit a2259d7e86b1f55f371f1a21861871a9361b174d (2026-10-27).
   Only directory listings were read:
   `Drivers/STM32MP2xx_HAL_Driver/Src`, `Projects/STM32MP257F-DK` and its
   `Examples`.
5. Not read (rate limit / time box): ST's Linux `drivers/gpu/drm/stm/ltdc.c`,
   the RIF overview wiki pages (`RIF_overview` returned 404), the EV1 LTDC
   example sources.

## Findings

| Question | Finding | Tag |
|---|---|---|
| LTDC reachable from the M33 (RIF/RISAF assignment) | Yes, on the EV1 reference setup. The wiki states the LTDC layer-2 resource (`LTDC_L2_ID`) is statically allocated under RIFSC to the M33 (CID2 at reset), non-secure. The LTDC AXI master is set as CID4, non-secure. A 4 MB framebuffer region is opened in RISAF region 12 for CID2 and CID4 (read and write list). The setup uses an OP-TEE external DT with the A35 in TD-CID mode (`CA35TDCID`). RISAF and RIMU details are partly from the page summary. | read from source |
| Per-layer ownership split between the A35 and the M33 | Common registers plus layers 1 and 2 (RIFSC `LTDC_L0L1`, CID1) stay with the A35. The third layer (`LTDC_L2`, CID2) goes to the M33. The M33 only reads the panel size from the common registers. The panel and LTDC are initialised by Linux on the A35. The M33 layer uses RGB565 with constant alpha so the Linux picture stays visible, and an immediate reload with no reload trigger. The page says this is not a secure use case. | read from source |
| Existence of an M33 LTDC driver or example | The CubeMP2 v1.4.0 HAL has `stm32mp2xx_hal_ltdc.c`, `stm32mp2xx_hal_ltdc_ex.c` and `stm32mp2xx_hal_dsi.c`, and no LVDS file. The wiki points to an example `Projects/STM32MP257F-EV1/Examples/LTDC` on the `main` branch (firmware name `LTDC_Display_3rdLayer_CM33_NonSecure_sign.bin`, from the summary), for the EV1 board. The STM32MP257F-DK `Examples` folder of v1.4.0 has no LTDC, DSI or display folder (some entries were collapsed paths, so a sibling could be missed). The EV1 example tree itself was not opened. | read from source |
| What Linux's ltdc driver does with a layer it does not own | Not found. The wiki's DT changes are all in the OP-TEE external DT, not in Linux. The page implies Linux drives only the layers it owns. How `ltdc.c` handles the M33's layer (skips it, or registers a plane that faults) was not read. | open |
| Conclusion | The M33 can drive one LTDC layer (the third) while Linux owns the common registers and the other layers, but only with the RIFSC, RIMU and RISAF assignment in the secure-world (OP-TEE) device tree, and the page documents it for the EV1. That the same works on the STM32MP257F-DK is likely, because it is the same SoC, but no DK-specific source was read. The DK has no M33 display example in v1.4.0. What this means for the engine's plane count on Linux is untested: Linux would see two of three layers. | inferred |

## Caveats

- The wiki page is two years old; the CubeMP2 example it cites sits on `main`
  and was not pinned to a commit.
- The Linux plane count on a board with the third layer given to the M33 is
  not read from any source here; the board's current RIF layout is not
  covered either.
- Nothing here comes from a board run.
