# i.MX95 M7: TRDC memory-region rules for a DPU framebuffer (M2-09, part 2)

Date of reads: 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3), M2-09. The
question: which TRDC memory checkers (MRC for DDR and other region-checked
memories, MBC for block-checked on-chip memory) and which of their rules
decide whether (a) the Cortex-M7 can write a scanout framebuffer and (b) the
display controller's bus masters can read it. The answer is given for each
candidate placement.

**This is a source read only. No board was accessed, nothing here was
observed on hardware, and no timing or access result is claimed.** Peripheral
(register) access to the DPU and LDB, and the domain-ID background, belong to
part 1, `docs/imx95-m7-trdc.md` (item trdc-periph). This file covers memory
only.

Tags: **read from source** (the file named, at the pin given, was fetched on
2026-11-29 and the line was seen) and **inferred** (my deduction; no source
read here states it). Line numbers marked `≈` were counted by hand from the
fetched text and may be off by one or two. The text itself was quoted
verbatim.

## 1. Pinned sources

| # | Source | Pin | Files read | Tag |
|---|---|---|---|---|
| S1 | NXP imx-sm, <https://github.com/nxp-imx/imx-sm/tree/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec> | commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` (tag `rel_imx_sm_2025q3` = `lf-6.6.52-2.2.2`, as recorded in [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) P1) | `configs/mx95evk.cfg` (whole file) | read from source |
| S2 | same repository and commit | as S1 | `devices/MIMX95/configtool/`: `device.cfg`, `displaymix.cfg` (whole), `m7mix.cfg`, `ddrmix.cfg`, `nocmix.cfg`, `wakeupmix.cfg`, `megamix.cfg`, `aonmix.cfg` | read from source |
| S3 | same repository and commit | as S1 | `sm/doc/config.md` (whole file) | read from source |
| R1 | This repository: [imx95-m7-memory-map.md](imx95-m7-memory-map.md) §2 | this repository's HEAD | the Verdin iMX95 Linux `reserved-memory` carve-outs (Toradex kernel DT, pinned in that doc) | read from that doc, not re-read here |
| R2 | This repository: [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) | this repository's HEAD | the fact that Toradex builds `configs/verdin-imx95.cfg` from its own fork `imx-sm-toradex` (SRCREV `9e5555333eb27c75dc670945443a13dfc2760f16`), and that this file could not be obtained | read from that doc |

Raw-file URLs used: `https://raw.githubusercontent.com/nxp-imx/imx-sm/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/<path>`.

**Verdin caveat.** The Toradex `configs/verdin-imx95.cfg` (R2) was not
available here either. Every rule below comes from NXP's `mx95evk.cfg` and the
NXP device files. Carrying a rule over to the Verdin iMX95 is **inferred for
Verdin** until the Toradex file is read (Open question Q1). The device files
(S2) describe the SoC, not the board. Toradex probably uses them unchanged,
but that is inferred too.

## 2. How the config tool expresses memory rules (S3)

| Fact | Source | Tag |
|---|---|---|
| `MRC_am=0` = "TRDC *a*, MRCm, *m* is the MRC instance". It takes `perm`, `did`, `begin`, `end`, `size`, `nrgns` ("Number of regions"), `nodbg` ("Do not map to DAP DID"), `clr` | `config.md` ≈L789, ≈L825-832 | read from source |
| `MBC_am=s.b` = "TRDC *a*, MBCm_MEMs, *m* is the MBC instance, *s* is the memory, and *b* is the block". `MBC_am=s` takes `perm`, `did`, `origin`, `begin`, `end`, `size`, `nblks`, `blksize` | `config.md` ≈L787-788, ≈L815-824 | read from source |
| `MDAC_am=r` = "TRDC *a*, MDA_Wr_m, *m* is the master". Keys: `sa` (secure / nonsecure / bypass), `pa` (privileged / user / bypass), `mdid` ("Override LM/DOM DID"), `sid`, `kpa` | `config.md` ≈L786, ≈L808-812 | read from source |
| "DFMT0 will be used by the following CPUs to apply parameters for the TRDC DAC. DFMT1 will be used by the following non-CPU bus masters to apply parameters for their DACs." Both must be defined in each LM/agent section | `config.md` ≈L865-868 | read from source |
| "Each LM is a unique DID and can have multiple agents which all have the same DID." "For RDC, there are unique permission registers for each DID. So each LM must list what that DID should be able to access. When multiple agents are in the same LM, RDC rights can only be divided by secure/non-secure." | `config.md` ≈L836-845 | read from source |
| Permissions are 16 bits, four 0RWX nibbles: secure-privileged, secure-user, nonsecure-privileged, nonsecure-user. `none`=0x0000, `rw`=0x6666, `sec_rw`=0x6600, `sec_rwx`=0x7700, `full`=0x7777, `ro`=0x4444 | `config.md` ≈L872-892 | read from source |
| "Note no memory was given to the M7 as it always has full access to its TCM." (the example config) | `config.md` ≈L951 | read from source |
| A refused access is logged per DID per TRDC component; the debug monitor `trdc` command dumps a TRDC's config for a DID | `config.md` ≈L975-1030 | read from source |
| The doc does not say what happens to a DID with no rule for a region. "Any parameter not specified in a configuration will be assigned to 0" (≈L50) and `none` = 0x0000 suggest that a missing rule means no access | `config.md` | read from source (quotes); **inferred** (default deny) |

## 3. Memory checkers and what each guards

From the device files (S2). The prefix letter is the TRDC instance:
`A` = TRDC_A (AONMIX), `W` = TRDC_W (WAKEUPMIX), `N` = TRDC_N (NOCMIX),
`D` = TRDC_D (DISPLAYMIX), `M` = TRDC_M (MEGAMIX).

| Memory | Checker | Geometry | Default rule in the device file | Source | Tag |
|---|---|---|---|---|---|
| DDR | **MRC_N0** (TRDC_N) | `nrgns=16, big=1` | `DDR did=2-12, perm=none, begin=0x0, end=0x0` | `ddrmix.cfg` ≈55, ≈57 | read from source |
| OCRAM (0x20480000, 352 KiB) | **MBC_N2** (TRDC_N), memories 0 and 1 | `origin=0x20480000, nblks=22, blksize=16K` | `OCRAM did=2-7, begin=0x20480000, size=352K, perm=0` and the same for `did=10-11` | `nocmix.cfg` ≈63-64, ≈72-75 | read from source |
| M7MIX (the M7 TCM windows in the system map) | **MRC_W2** (TRDC_W) | `nrgns=8` | `M7MIX did=2-12, perm=none, begin=0x0, end=0x0` | `m7mix.cfg` ≈48, ≈50 | read from source |
| M33 TCM code / sys | MBC_A1 memories 0 / 1 (TRDC_A) | 32 blocks of 8 KiB each | `perm=0` for DIDs 1, 3-8, 10-12 | `aonmix.cfg` ≈174-198 | read from source |
| FlexSPI1 memory | MRC_W1 (TRDC_W) | `nrgns=8` | `perm=none` for DIDs 2-12 | `wakeupmix.cfg` ≈177-179 | read from source |
| DISPLAYMIX | none: `TRDC_CONFIG_D ndid=16, nmstr=8, nmrc=0, nmbc=1`. MBC_D0 guards only the DC/LDB/BLK_CTRL register blocks (part 1's subject) | — | `TRDC_D did=0-15, perm=0` | `displaymix.cfg` ≈72-73 | read from source |
| TRDC_N totals | `TRDC_CONFIG_N ndid=16, nmstr=7, nmrc=1, nmbc=5` | — | — | `nocmix.cfg` ≈70 | read from source |

So a framebuffer read by the DPU is checked where the memory sits, at MRC_N0
for DDR and at MBC_N2 for OCRAM. TRDC_D has no MRC on the display side. That
memory reach is decided at the target checker is **inferred** from
`nmrc=0` for TRDC_D and from the checkers above. The TRDC hardware
description (SoC RM) was not read.

## 4. Domain IDs and attributes of the two bus masters

| Master | Where configured | DID | Attributes | Source | Tag |
|---|---|---|---|---|---|
| Cortex-M7 (`M7P`) | `m7mix.cfg`: `M7P: ... CPU_M7P, DFMT0, MDAC_W0C=0, MDAC_M8C=0` | 4 if `M7P` is listed in LM1 (`LM1 name="M7", rpc=scmi, boot=2, skip=1, did=4`) | LM1 `DFMT0: sa=secure`, so the M7's transactions are secure | `m7mix.cfg` ≈39-42; `mx95evk.cfg` ≈330, ≈332 | read from source (lines); **inferred** that `M7P` sits in LM1 (the LM1 resource list was not read line by line) |
| DPU fetch units and blit (`DC_FL0`, `DC_FL1`, `DC_YUV0-3`, `DC_2DBLIT`, `DC`) | `displaymix.cfg`: `DFMT1, MDAC_D0=0` … `MDAC_D7=0` (TRDC_D masters D0-D7) | the DID of the LM that lists them. In `mx95evk.cfg` they are `OWNER` in the A55 non-secure part of LM2 (`DC OWNER, test` ≈616, `DC_FL0 OWNER` ≈624, …), and `LM2 ... did=3` (≈430) | the DFMT1 in force there: `DFMT1: sa=nonsecure, pa=privileged` (≈542) | `displaymix.cfg` ≈39-41, ≈52-58; `mx95evk.cfg` ≈430, ≈541-542, ≈616-632 | read from source (lines); **inferred** that the macro in force at the point of use applies, and that no `mdid` override exists (none is on these lines) |
| DPU under a config that lists `DC*` in LM1 instead (the design in [imx95-sm-display-lm.md](imx95-sm-display-lm.md)) | — | 4 | LM1 `DFMT1: sa=secure, pa=privileged` (≈333) | `mx95evk.cfg` ≈333 | **inferred** (hypothetical config, not built) |

None of the `DC*` MDAC lines sets `sid`. Whether the DPU's reads pass through
the SMMU (`TCU_D` exists in DISPLAYMIX, `displaymix.cfg` ≈59) and whether
that changes the address the MRC sees was not determined (Q4).

## 5. The memory rules for the two DIDs (S1, `mx95evk.cfg`)

The memory macros each section defines: LM1 `EXEC: perm=full`,
`DATA: perm=rw` (≈336-337); LM2 secure `EXEC: perm=sec_rwx`,
`DATA: perm=sec_rw` (≈436-437); LM2 non-secure `EXEC: perm=full`,
`DATA: perm=rw` (≈547-548). Read from source.

| DID / section | Memory line | Range | Permission | Line | Tag |
|---|---|---|---|---|---|
| DID 4 (LM1, M7) | `M7MIX DATA, begin=0x020380000, end=0x02047FFFF` | M7 TCM window, 1 MiB | rw (0x6666) | ≈414 | read from source |
| DID 4 | `M7MIX DATA, begin=0x04A060000, end=0x04A09FFFF` | M7MIX window | rw | ≈415 | read from source |
| DID 4 | `DDR EXEC, begin=0x080000000, end=0x089FFFFFF` | 0x80000000-0x89FFFFFF (160 MiB) | full (0x7777) | ≈416 | read from source |
| DID 4 | no `OCRAM` line | — | default `perm=0` (`nocmix.cfg` did=2-7) | — | read from source (absence) |
| DID 3 (LM2, A55 secure part) | `OCRAM EXEC, begin=0x020480000, size=256K` | 0x20480000-0x204BFFFF | sec_rwx (0x7700): no non-secure access | ≈528 | read from source |
| DID 3 (secure part) | `DDR EXEC, begin=0x08A000000, end=0x08DFFFFFF` | 0x8A000000-0x8DFFFFFF | sec_rwx: no non-secure access | ≈529 | read from source |
| DID 3 (non-secure part) | `OCRAM EXEC, begin=0x0204C0000, size=96K` | 0x204C0000-0x204D7FFF | full | ≈1015 | read from source |
| DID 3 (non-secure part) | `DDR EXEC, begin=0x088000000, end=0x089FFFFFF` | 0x88000000-0x89FFFFFF (32 MiB) | full | ≈1017 | read from source |
| DID 3 (non-secure part) | `DDR EXEC, begin=0x08E000000, end=0x87FFFFFFF` | 0x8E000000-0x87FFFFFFF | full | ≈1018 | read from source |
| DID 3 | no rule for 0x80000000-0x87FFFFFF | — | default `perm=none` (`ddrmix.cfg` did=2-12) | — | read from source (absence) |
| DID 0 (`DOM0`, ELE) | `OCRAM DATA ... size=352K`; `DDR DATA, begin=0x080000000, end=0x87FFFFFFF, nodbg` | all OCRAM, all DDR | rw (`DATA: perm=rw`, ≈67) | ≈73-75 | read from source |
| DID 2 (LM0, SM) | `M7MIX DATA, begin=0x04A050000, end=0x04A0AFFFF`; no DDR or OCRAM line | — | sec_rw | ≈319 | read from source |
| DID 12 (`DOM12`, V2X) | `DDR DATA, begin=0x08B000000, end=0x08BFFFFFF, nodbg` | inside DID 3's secure window | — | ≈100 | read from source |

Reading this (**inferred**):

- The rules are kept per DID (S3 ≈842). DID 3 and DID 4 ranges that
  overlap (0x88000000-0x89FFFFFF) are separate rules, not a conflict.
- The one DDR range that **both** DID 4 and DID 3 non-secure may touch is
  **0x88000000-0x89FFFFFF** (32 MiB).
- DID 3 has no non-secure rule anywhere in 0x80000000-0x87FFFFFF. A DPU that
  masters as DID 3 non-secure therefore cannot read the M7-only window.
- No DID other than DID 0 is given the full OCRAM. The M7 gets none of it.

## 6. Per-placement verdict

Placements come from [imx95-m7-memory-map.md](imx95-m7-memory-map.md) and
[imx95-m7-fb-memory.md](imx95-m7-fb-memory.md). Verdicts are for the EVK
config (S1) as written. For the Verdin they are **inferred for Verdin**
(Q1). "Sizes" are for a 1280x800 frame (≈2 MiB at RGB565, ≈3.9 MiB at
32 bpp, from the memory-map doc).

| Placement | (a) M7 writes (DID 4, secure) | (b) DPU reads, owner unchanged (DID 3, non-secure privileged) | (b') DPU reads if `DC*` moved to LM1 (DID 4, secure privileged) | Notes | Tag |
|---|---|---|---|---|---|
| DDR, Verdin `m7_reserved` carve-out 0x80000000-0x80FFFFFF (16 MiB, R1) | **allowed**: MRC_N0, `DDR EXEC` 0x80000000-0x89FFFFFF, `full` | **denied**: no DID 3 rule below 0x88000000; default `perm=none` | **allowed**: same DID 4 `full` rule | Large enough. The recommended placement in the memory-map doc. Under the owner as shipped, the DPU cannot fetch from it | inferred from read-from-source rules |
| DDR, 0x88000000-0x89FFFFFF (vdev vrings/buffer 0x88000000-0x8811FFFF, gap 0x88120000-0x8821FFFF, rsc-table 0x88220000, rest of the 32 MiB unreserved in the Verdin DT, R1) | **allowed** (`full`) | **allowed** (DID 3 non-secure `DDR EXEC` 0x88000000-0x89FFFFFF, `full`) | **allowed** | The only DDR window both DIDs reach in the EVK config. It holds Linux's rpmsg carve-outs, and the space between them sits in `linux_cma`'s alloc range (R1), so a framebuffer there clashes with Linux unless the DT reserves it. Changing the DT on the board is outside the board rules (no rootfs/DTB writes) | inferred |
| DDR, 0x81000000-0x87FFFFFF (M7 window outside `m7_reserved`) | allowed by TRDC | denied | allowed | Inside `linux_cma`'s alloc range (R1): not safe to use, whatever TRDC says | inferred |
| DDR, 0x8A000000-0x8DFFFFFF | **denied** (no DID 4 rule) | **denied** for non-secure (`sec_rwx`) | denied | A55 secure / V2X memory | inferred |
| DDR at or above 0x8E000000 (Linux CMA) | **denied** (no DID 4 rule) | allowed | denied | Linux's own scanout memory. The M7 cannot write it | inferred |
| OCRAM 0x20480000-0x204BFFFF (256 KiB) | **denied**: MBC_N2, DID 4 has `perm=0` | **denied** for non-secure (`sec_rwx`) | denied | Too small for a 1280x800 frame | inferred |
| OCRAM 0x204C0000-0x204D7FFF (96 KiB, Linux `sram1`) | **denied** (DID 4 `perm=0`) | allowed | denied | Too small; only a line buffer or cursor could fit | inferred |
| M7 TCM (system window 0x20380000-0x2047FFFF via MRC_W2) | allowed (LM1 `M7MIX DATA`; local TCM port always allowed, S3 ≈951) | **denied** (no DID 3 rule on MRC_W2) | allowed by MRC_W2 for DID 4, **unknown** whether the DPU can route to the M7MIX at all | 1 MiB: too small for a full frame | inferred |

Summary (**inferred**): under the EVK SM config, no placement is both large
enough and safe in which the M7 can write and the shipped display owner's DID
can read, except the shared 32 MiB at 0x88000000 that Linux already uses for
rpmsg and CMA. If the SM moves the display controller to the M7's LM (DID 4),
`m7_reserved` becomes readable by the DPU under the existing DID 4 DDR rule,
with no new MRC line needed. OCRAM never works for the M7, because DID 4 has
no MBC_N2 permission and the free part is only 96 KiB.

## 7. Open questions

- **Q1** The Toradex `configs/verdin-imx95.cfg` (imx-sm-toradex, SRCREV
  `9e5555333eb2`) was not read. Its DDR/OCRAM lines for the M7 LM and the
  display owner decide the Verdin verdicts. Item sm-config-swh is trying to
  obtain it. Until then every verdict is inferred for Verdin.
- **Q2** Linux's `linux_cma` alloc range starts at 0x80000000, yet the EVK
  config gives DID 3 no non-secure DDR below 0x88000000. Either CMA never
  hands out pages there, the Verdin config grants that range to the A55, or
  Linux would fault. Which one holds was not resolved.
- **Q3** That the DPU masters carry the DID and DFMT1 of the LM that lists
  `DC*` is inferred from how the config tool expands macros. The generated
  `configs/mx95evk/config_trdc.h` (raw register writes) and the SoC RM's TRDC
  chapter were not read to confirm which MDA register and DID value result.
- **Q4** Whether DPU reads go through the SMMU (`TCU_D`), and whether the
  address the MRC_N0 sees is then the IOVA translation result, was not
  checked. No `sid` is set on the `DC*` MDAC lines.
- **Q5** Whether DDR at 0x80000000 reached by the M7 passes MRC_N0 with the
  M7's DID 4 secure attribute or uses a different path (an M7 AXI port with
  its own MDAC, `MDAC_W0C` vs `MDAC_M8C`) was not traced. Both MDACs are
  listed with `DFMT0`.
- **Q6** How the TRDC resolves a DID with several overlapping MRC regions,
  and the region budget (`nrgns=16` for DDR, `clr` default 4 regions left
  for the ELE), matters only if a new config adds a framebuffer region. It
  was not read in the RM.
- **Q7** Nothing here was checked on a board. A read-only check (the debug
  monitor `trdc` dump is disabled in the Toradex build, `PACKAGECONFIG =
  "m0"` per R2), or a TRDC violation log after a DPU fetch from the M7
  window, would be the hardware confirmation. Both belong to a board item.
