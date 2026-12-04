# STM32MP257 LTDC: RIF and secure-layer ownership, read from source

Date: 2026-11-30. This is portability evidence for mixed criticality (SoW §5.4, §10). It never counts toward M1, M2 or M3.

**Nothing was changed or checked on a board for this note.** No board, KVM or console was touched. No boot, firmware or device-tree file was changed. Every finding is tagged `read from source` or `inferred`. The rows that quote earlier board sessions are tagged `observed` with the date of that session, and they come from the cited files, not from a new run.

## Sources

| Source | Pin | How it was read |
|---|---|---|
| ST OP-TEE `optee_os`, tag `4.8.0-stm32mp-r1` | commit `e7f999a40ee2f81337a8cf74023f03a356da5d6f` | Fetched on 2026-11-30 by a web agent from `https://raw.githubusercontent.com/STMicroelectronics/optee_os/e7f999a40ee2f81337a8cf74023f03a356da5d6f/<path>`. Line numbers are approximate (counted by hand) |
| ST TF-A `arm-trusted-firmware`, tag `v2.14-stm32mp-r1` | commit `2b8feb9eee64107070cb0143931ae659b7b55d0e` | `fdts/stm32mp257f-dk.dts` was fetched. `fdts/stm32mp257f-dk-ca35tdcid-rif.dtsi` returned HTTP 404 at this commit. The `fdts` listing came back cut off |
| ST Linux, branch `v6.18-stm32mp` | commit `3056405e0479330b0889c2a971452bfd10014b70` (the pin of [stm32mp257-ltdc-source-full.md](stm32mp257-ltdc-source-full.md)) | `stm32mp257f-dk.dts`, `stm32mp257f-dk-resmem.dtsi` and `drivers/bus/stm32_firewall.c` were fetched on 2026-11-30. `ltdc.c` and `drivers/bus/stm32_rifsc.c` returned HTTP 429 or 503 on 2026-11-30. The driver rows below therefore cite the earlier read of the same commit in [stm32mp257-ltdc-source-full.md](stm32mp257-ltdc-source-full.md) and [stm32mp257-ltdc-session-c-outputs-2026-11-28.md](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) |

The board runs ST's 6.6.129 kernel. Whether its device tree and RIF setup match these pins is **inferred**, not known. See the note on the 6.6 tip in [stm32mp257-ltdc-source-full.md](stm32mp257-ltdc-source-full.md).

## RIF ids of the LTDC

| Finding | Tag | Citation |
|---|---|---|
| `STM32MP25_RIFSC_LTDC_CMN_ID 80`, `STM32MP25_RIFSC_LTDC_L1L2_ID 119`, `STM32MP25_RIFSC_LTDC_L3_ID 120`, `STM32MP25_RIFSC_LTDC_ROT_ID 121` | read from source | OP-TEE `core/include/dt-bindings/firewall/stm32mp25-rifsc.h` (about lines 87, 125-127) |
| The Linux LTDC node carries `access-controllers = <&rifsc 80>` (`cmn`). It has child nodes `l1l2` (`<&rifsc 119>`), `l3` (`<&rifsc 120>`) and `rot` (`<&rifsc 121>`), each with only `access-controllers` and `access-controller-names` | read from source | Linux `arch/arm64/boot/dts/st/stm32mp251.dtsi:2148-2170`, per [stm32mp257-ltdc-source-full.md](stm32mp257-ltdc-source-full.md) |
| The OP-TEE `stm32mp251.dtsi` LTDC node has the same `cmn` access controller and the same `l1l2`, `l3` and `rot` subnodes, with `status = "disabled"` | read from source | OP-TEE `core/arch/arm/dts/stm32mp251.dtsi` |
| Layers 1 and 2 share one RIF id, so they can only change owner together. Layer 3 has its own id. The rotator has its own id | read from source (ids), inferred (the "together" consequence) | the rows above |
| The board has the same ids: `0x77`, `0x78`, `0x79` on the children and `0x50` on the node | observed 2026-11-28 | [docs/platform-capabilities.md (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) |

## Who owns the layers by default (the DK RIF configuration)

| Finding | Tag | Citation |
|---|---|---|
| In `&rifsc { st,protreg = < ... > }` of the DK, all four LTDC entries are `RIFPROT(<id>, RIF_UNUSED, RIF_UNLOCK, RIF_NSEC, RIF_NPRIV, RIF_UNUSED, RIF_SEM_DIS, RIF_CFDIS)`, for `LTDC_CMN_ID`, `LTDC_L1L2_ID`, `LTDC_L3_ID` and `LTDC_ROT_ID` | read from source | OP-TEE `core/arch/arm/dts/stm32mp257f-dk-ca35tdcid-rif.dtsi` (about lines 82-85) |
| The `RIFPROT` arguments are `(rifid, sem_list, lock, sec, priv, scid, sem_en, cfen)`. `RIF_NSEC`, `RIF_NPRIV`, `RIF_SEM_DIS`, `RIF_CFDIS`, `RIF_UNLOCK` and `RIF_UNUSED` are all `0x0` | read from source | OP-TEE `core/include/dt-bindings/firewall/stm32mp25-rif.h` (about lines 9-60, 105-113) |
| So on the DK every LTDC resource is non-secure and unprivileged, with CID filtering off, no static CID, no semaphore and no lock. Any non-secure master, and with it Linux, has access to all three layers, the common registers and the rotator | inferred from the two rows above (the hardware meaning of CFEN = 0 is from the macro names, not from the reference manual) | |
| Linux owns all three layers on the recorded board: three planes (34, 42, 49) exist, so the `l3` grant succeeded | observed 2026-11-27 (three planes), observed 2026-11-28 (properties) | [stm32mp257-ltdc-session-c-outputs-2026-11-28.md](stm32mp257-ltdc-session-c-outputs-2026-11-28.md), Q4 table |
| The only OP-TEE board files for the 257F-DK are `stm32mp257f-dk-ca35tdcid-{rcc,resmem,rif}.dtsi` and `stm32mp257f-dk.dts`. No `-cm33tdcid-` variant of the DK exists at this pin | read from source | OP-TEE `core/arch/arm/dts/` listing at the pin |
| The TF-A DK device tree includes `stm32mp257.dtsi`, `stm32mp25xf.dtsi`, `stm32mp257f-dk-ca35tdcid-rcc.dtsi`, the LPDDR4 file and the pinctrl file. It has no RIF or resmem include and no `ltdc` text. So in this boot chain the LTDC RIF setup comes from OP-TEE, not TF-A | read from source (includes); inferred (who applies it) | TF-A `fdts/stm32mp257f-dk.dts` |

## Can a layer go to another domain?

| Finding | Tag | Citation |
|---|---|---|
| OP-TEE runs as CID1 (`stm32_rif_semaphore_enabled_and_ok(cidcfgr, RIF_CID1)`, "Save semaphores that were taken by the CID1", the TDCID check against `RIF_CID1`) | read from source | OP-TEE `core/drivers/firewall/stm32_rifsc.c` |
| The M33 (TF-M) side uses CID2: `tfm_code`, `tfm_data` and `tfm_its` use `RIF_CID2_BF` with `RIF_SEC`, and `CRYP2` and `IWDG3` use `RIF_SEC, RIF_PRIV, RIF_CID2`. IPCC CPU2 channels get `RIF_CID2` | read from source | OP-TEE `stm32mp257f-dk-ca35tdcid-rif.dtsi` |
| The Cortex-A35 secure world (OP-TEE) and its non-secure world (Linux) share CID1 and differ only in the SEC bit. No file states "CID1 is the A35" in words | inferred | the two rows above |
| Giving `LTDC_L3_ID` to the M33 would mean a `RIFPROT` entry with `RIF_CFEN` and `scid = RIF_CID2`, or a semaphore list. Giving it to the A35 secure world would mean `RIF_SEC`. No such entry exists in the DK configuration at this pin | inferred (from the macro fields); read from source (absence in the DK file) | OP-TEE `stm32mp25-rif.h`, `stm32mp257f-dk-ca35tdcid-rif.dtsi` |
| OP-TEE has an LTDC driver, `core/drivers/stm32_ltdc.c`, whose header says "This driver provides the interface to control the secure layer". It matches `st,stm32-ltdc` and registers through `display_register_device()`. At probe it reads two alternate firewall configurations, `sec` and `nsec`, via `firewall_dt_get_alternate_conf()`, and starts with "Force the LTDC to non secure access" | read from source | OP-TEE `core/drivers/stm32_ltdc.c` |
| `stm32_ltdc_init()` fails with "CRTC must be started first" unless Linux already runs the CRTC, then forces secure access. `stm32_ltdc_activate()` programs one layer from a `struct frame_buffer` (position, format, alpha, `LTDC_LXCFBAR`) and sets `LXCR_LEN`. `stm32_ltdc_final()` disables the secure layer, waits for the end of frame, and goes back to the `nsec` configuration | read from source | OP-TEE `core/drivers/stm32_ltdc.c` |
| So ST's design is a secure layer on top of a Linux-owned CRTC. The secure world borrows one layer at run time by switching that layer's RIF configuration, and gives it back afterwards. Linux keeps timing, the other layers and the output | inferred from the driver above | |
| The OP-TEE secure layer is at register offset `LAY_OFS(a) (3 * 0x100 + (a))`. Linux places layer *n* (zero-based) at `0x100 * (n + 1)` on MP25 (`layer_ofs` 0x100). If so, the secure layer is Linux's third layer, the one behind `l3` | read from source (the OP-TEE macro); inferred (the mapping, which also depends on the Linux layer register tables, not re-read) | OP-TEE `core/drivers/stm32_ltdc.c` |
| On the DK at this pin the OP-TEE LTDC driver does not run: the OP-TEE `ltdc` node is `disabled`, has no `sec`/`nsec` alternate configuration, and the OP-TEE DK dts does not touch `&ltdc`. Which DT property name `firewall_dt_get_alternate_conf()` reads was not checked | read from source (node state); inferred (the driver does not probe) | OP-TEE `stm32mp251.dtsi`, `stm32mp257f-dk.dts` |

## Reserved memory for the secure layer

| Finding | Tag | Citation |
|---|---|---|
| `ltdc_sec_layer: ltdc-sec-layer@fe800000` (`reg = <0x0 0xfe800000 0x0 0x800000>`, 8 MiB, `no-map`) and `ltdc_sec_rotation: ltdc-sec-rotation@ff000000` (`reg = <0x0 0xff000000 0x0 0x1000000>`, 16 MiB, `no-map`). There is no `compatible` | read from source | Linux `stm32mp257f-dk-resmem.dtsi:174-182`; OP-TEE `stm32mp257f-dk-ca35tdcid-resmem.dtsi` (about lines 133-141) |
| Their RISAF regions are `RISAFPROT(RISAF_REG_ID(13), RIF_CID0_BF\|RIF_CID1_BF, RIF_CID0_BF\|RIF_CID1_BF, RIF_UNUSED, RIF_NSEC, RIF_ENC_DIS, RIF_BREN_EN)` and the same with region 14, both under `&risaf4` (DDR) | read from source | OP-TEE `stm32mp257f-dk-ca35tdcid-rif.dtsi`, `core/include/dt-bindings/firewall/stm32mp25-risaf.h` |
| Despite their names, both regions are non-secure in this configuration. CID0 and CID1 can read and write them, and they are not encrypted | inferred from the `RISAFPROT` arguments | |
| The Linux `&ltdc` node on the DK has no `memory-region`, no `rotation-memory` and no `access-controllers` override. Nothing in the Linux DK files points at the two regions | read from source | Linux `stm32mp257f-dk.dts:645-663`; [stm32mp257-ltdc-source-full.md](stm32mp257-ltdc-source-full.md), "Checkout read" |
| Both nodes exist on the board, and the LTDC node has no `rotation-memory` | observed 2026-11-28 | [docs/platform-capabilities.md (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) |

## What the Linux driver does when a resource is not accessible

| Finding | Tag | Citation |
|---|---|---|
| `stm32_firewall_get_firewall()` reads only the `access-controllers` property of the node it is given, so the driver calls it for the LTDC node and for each child. With no registered controller it returns `-ENODEV`, never `-EPROBE_DEFER`. `stm32_firewall_grant_access_by_id()` forwards to the controller's `grant_access()`. `stm32_firewall_release_access()` returns void | read from source | Linux `drivers/bus/stm32_firewall.c:31-113`, `132-145`, `148-165` |
| In `ltdc_get_caps()` the driver gets the firewalls of the node (`cmn`) and the children, and grants each one by id. If the grant for the entry named `l3` fails, it decrements `caps.nb_layers`, sets an internal secured-layer flag and clears `caps.crc` ("Do not expose the crc to the user if the third layer is secure"). Layer 3 then gets no plane | read from source | `ltdc.c:2425-2470`, per [stm32mp257-ltdc-source-full.md](stm32mp257-ltdc-source-full.md) and [stm32mp257-ltdc-session-c-outputs-2026-11-28.md](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) |
| A refused grant for `cmn`, `l1l2` or `rot` fails the probe | read from source | [stm32mp257-ltdc-session-c-outputs-2026-11-28.md](stm32mp257-ltdc-session-c-outputs-2026-11-28.md), Q4 table |
| A refused `l3` does not change which layers scale. The scaler loop runs over `nb_layers` | read from source | same, Q4 table |
| Access is granted once at probe and released in `ltdc_unload()`. No code was found that re-checks access later or handles a layer taken by the secure world after probe | read from source (probe and unload); inferred (absence in the parts read) | `ltdc.c:2425-2470`, per [stm32mp257-ltdc-source-full.md](stm32mp257-ltdc-source-full.md) |
| ST's OP-TEE design takes the layer only after Linux started the CRTC, and the Linux driver has no run-time hand-over path. So if the secure layer is activated while Linux still has a plane on layer 3, both program the same layer registers, and Linux's next commit to that plane can overwrite the secure layer. Whether a RIF switch to secure makes Linux's writes fault or be silently ignored was not read | inferred | the OP-TEE and Linux rows above |
| Mainline `v6.18` `ltdc.c` has no firewall code, so a mainline kernel would not reduce the layer count for a denied `l3` | read from source | [stm32mp257-ltdc-source-full.md](stm32mp257-ltdc-source-full.md), mainline comparison |

## Answers

1. **Which layers does Linux own by default?** All of them. The DK RIF configuration leaves `cmn`, `l1l2`, `l3` and `rot` non-secure, unprivileged and without CID filtering (read from source). On the recorded board all three planes exist (observed 2026-11-27). That the board's boot chain uses the configuration at this pin is inferred.
2. **Can a layer go to another domain?** Layer 3 is the only layer that can, as one unit with its own RIF id that the Linux driver tolerates losing. Layers 1 and 2 can only move together, and Linux then fails to probe. The RIF fields allow layer 3 to go to the A35 secure world (SEC bit) or to the M33 (CID filtering with CID2). ST's own pattern is the A35 secure world: OP-TEE's `stm32_ltdc.c` switches the LTDC between `nsec` and `sec` configurations at run time. No M33 configuration for the LTDC exists at this pin. Rows tagged per table.
3. **What happens when a layer is not accessible?** At probe: a denied `l3` drops layer 3 and the CRC capability and the probe continues. A denied `cmn`, `l1l2` or `rot` fails the probe (read from source). After probe: Linux has no handling, and OP-TEE takes the layer while Linux still drives the CRTC (inferred).

## Consequences for the backend (inferred)

- The plane count and the CRC capability depend on the boot chain's RIF configuration at probe, not on the SoC. A `Stm32Ltdc` profile should take both from the kernel, not from a constant.
- A mixed-criticality set-up after ST's pattern gives the critical content layer 3. Linux would then need to stop using plane 49 itself, or be built with `l3` denied, so it sees two planes and no CRC. The second case removes the CRC evidence path used in sessions A and B.
- The secure layer depends on a Linux-owned CRTC. A Linux display crash or a modeset stops the output under the secure layer as well. This is the same limit as other "secure plane on a shared CRTC" designs and is not a guarantee of survival.

## Not done

- Linux `ltdc.c` and `drivers/bus/stm32_rifsc.c` were not re-read on 2026-11-30 (HTTP 429 and 503). The `ltdc.c` rows come from the earlier read of the same commit. What `stm32_rifsc.c` checks in `grant_access` (SEC, PRIV, CFEN, semaphore) was not read.
- TF-A's own RIF files at the pin were not found. The `fdts` listing was cut off, and the guessed DK RIF file returned 404.
- The OP-TEE display framework's callers (a PTA or other user of `display_register_device`) were not searched.
- The STM32MP25 reference manual was not read, so the hardware meaning of each RIF bit is taken from macro names only.
