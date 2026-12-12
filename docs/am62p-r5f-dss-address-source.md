# B7: is the MCU R5F's buffer address the DSS bus address?

Source study, 2026-12-12. No build and no board run is behind this file. Every statement is tagged **observed** (with its date and report), **read from source** (file and line) or **inferred**. No address of the live board is written beyond what the cited reports already hold.

Question: `docs/am62p-r5f-yakogl-gap.md` (B7) says yakogl's AM62P DSS driver stores the safety buffers' CPU address as the DSS bus address, on the grounds that "the A53 maps DDR 1:1". Is that also true for the MCU R5F?

## Verdict

**B7 is not a real problem for the MCU R5F as the images are built here, for the DDR carve-out. It would be a problem only for a buffer placed in an R5F-local memory (TCM) or for a future core with a programmed address translator.** [inferred, from the rows below]

- The R5F's address of a byte in the DDR carve-out equals the bus address the DSS fetches from. [read from source: `docs/am62p-r5f-remoteproc-source.md` line 134, and observed 2026-11-30, `docs/m3-am62p-report.md` "Two-plane composition"]
- The case that still needs a check is the new driver build of the M3-03 image (not the one that ran on 2026-11-30): the buffers must really land in the carve-out. [inferred]

## 1. The yakogl code (what B7 says)

All at yakogl commit `cff840fa56bc67393457931325f37719f2044849`, read, not changed.

| Statement | Tag and source |
|---|---|
| The two safety buffers are `static uint32_t` arrays, `__noinit`, `__aligned(64)`, sized by the devicetree's width times height | read from source: `driver/drivers/display/display_am62p_dss_rust.c:73-74` (the `__noinit` comment is at line 67). No section attribute names a memory |
| The driver stores the CPU address of each array, widened to 64 bits, as the buffer's bus address | read from source: `driver/drivers/display/display_am62p_dss_rust.c:364-365` |
| The Rust side calls the field "bus addresses; the A53 maps DDR 1:1" | read from source: `driver/rust/src/soc/am62p/dss.rs:112` |
| The driver does no translation; the address goes to the plane unchanged | read from source: `dss.rs:189-194` (`safety_buf` indexed and returned); `driver/rust/src/ip/ti_dss7.rs:298-302` splits it into `BA` (low 32 bits) and `BA_EXT` (bits 47:32, written from `addr >> 32`) |
| On a 32-bit core the cast to `uintptr_t` is 32 bits, so the extended word is 0 | inferred (`uintptr_t` is 4 bytes on the R5F; `(uint64_t)` zero-extends) |
| Without `CONFIG_MMU` the register bases are the devicetree's physical addresses, unmapped. This is the same identity assumption for registers | read from source: `display_am62p_dss_rust.c:350-353` |
| The driver flushes the data cache of both buffers after clearing them, so the DSS does not read stale DDR | read from source: `display_am62p_dss_rust.c:360-361` (`sys_cache_data_flush_range`) |

The comment names the A53 as the reason. For the A53, Linux's own view of DDR is the bus view (Linux's `tidss` does the same). [inferred; not read in this study]

## 2. What the R5F sees

| Statement | Tag and source |
|---|---|
| The R5F has no MMU. A region address translator (RAT) can map 32-bit R5F addresses to 64-bit bus addresses, but it is programmable only by the R5F, and the Linux `k3-r5` driver does not support it. The driver therefore limits regions to 32-bit bus addresses and treats the device address as equal to the bus address | read from source: `docs/am62p-r5f-remoteproc-source.md` line 134 (comment in `k3_r5_reserved_mem_init`, TI `a7758da1`) |
| For the DDR firmware carve-out the device address is the physical address | read from source: `docs/am62p-r5f-remoteproc-source.md` line 144 |
| For the SRAM, the device address equals the bus address | read from source: `docs/am62p-r5f-remoteproc-source.md` line 142 |
| The R5F device tree places its DDR regions at the physical addresses of the Linux reserved regions: vrings, resource table, RAM console, a 12 MiB `DRAM` region for the image, and the link shared memory. The image's `.bss` and `__noinit` data therefore link at those addresses | read from source: `tests/board/boards/toradex/verdin_am62p/verdin_am62p_am62p54_mcu_r5f0_0.dts` (header comment and the `memory@9ba00000` node, `zephyr,sram = &ddr1`) |
| This repository's SoC linker script adds only the resource-table and boot sections on top of Zephyr's common ARM script; it does not move `.bss` out of the `DRAM` region | read from source: `tests/board/soc/ti/k3/am62px/linker_r5.ld` |
| Neither the dtsi, the board file nor the overlay of the M3-03 app programs a RAT or sets a bus offset for DDR | read from source: `tests/board/dts/arm/ti/am62p54_mcu_r5.dtsi`, the board file above, `tests/board/am62p_r5f_m3_03/boards/verdin_am62p_am62p54_mcu_r5f0_0.overlay` (no such node or property in any of them) |
| Whether the MCU R5F's boot ROM or the system firmware leaves a RAT region programmed that offsets DDR | not recorded: no document of this repository reads it. Nothing in the 2026-11-30 run suggests it (next section) |

## 3. The 2026-11-30 observation

- The application plane's address in the DSS register dump was the first test buffer's address in scene 2, the start of the image's `.bss`, and the second buffer's address (one RGB565 1280x800 buffer, 0x1f4000 bytes, later) in scene 3. The report reads that as "the addresses the R5F sees are the addresses the DSS reads". [observed 2026-11-30, `docs/m3-am62p-report.md`, "Two-plane composition", fourth bullet]
- The safety plane's address alternated between the driver's two buffers at each flip, and the photographs showed the application colour with the red rectangle on top. The rectangle's pixels came from the safety buffers the R5F had drawn, so the DSS fetched the bytes the R5F wrote. [observed 2026-11-30, `docs/m3-am62p-report.md`, "Two-plane composition"; the reading "so the DSS fetched what the R5F wrote" is inferred]
- All of the image's DDR part (load segment at the start of the `DRAM` region, ending inside the 15 MiB carve-out) lay inside the carve-out. [observed 2026-11-30, `docs/m3-am62p-report.md`, "Firmware image"]
- The register addresses in the dump are in the carve-out's numeric range, and the same numbers are the ones the R5F's `.bss` symbols have. A translated bus address would differ from the symbol's value. [inferred from the three points above]

Limit of that evidence: the image of 2026-11-30 was built with yakogl `7468578be43b` and the showcase's drivers (`docs/m3-am62p-report.md`, "Firmware image"), not with the driver of the pinned commit above. The identity comes from the SoC and the memory layout, not from the driver, so it carries over. [inferred] That the new driver's buffers sit in the carve-out is not observed. [not measured]

## 4. Where the M3-03 app puts its buffers

| Item | Tag and source |
|---|---|
| The two application frames `app_mem[2]` (RGB565, `__aligned(64)`) are a plain static array, no section attribute. Zephyr's linker puts it in `.bss`, in the `DRAM` region | read from source: `tests/board/am62p_r5f_m3_03/src/main.c:41`; region inferred from the absence of an attribute and the board file above |
| The scenes pass `app_mem[n]`'s CPU address as the record's `pa`, unchanged | read from source: `tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c:655-657` |
| The comment in the app says the MPU attribute of this region is "to be read on the board". Whether the R5F caches it is what scene 12 asks | read from source: `tests/board/am62p_r5f_m3_03/src/main.c:37-40` |
| The safety buffers are the driver's (section 1), also `.bss`/`__noinit` in the same region; they are not in the TCM | inferred (same linker script, no attribute) |
| TCM is unsuitable: ATCM and BTCM are 32 KiB each, the buffers are megabytes. The TCM's R5F address (BTCM at R5F address 0) is not a bus address at all: the bus sees it at its SoC address | read from source: `docs/am62p-r5f-memory-fit.md` section 1 (sizes), `docs/am62p-r5f-remoteproc-source.md` line 141 (BTCM at R5F address 0); the consequence is inferred |
| A 1024x600 panel (the Verdin board file's size): the safety buffers are about 2.4 MB each, the app frames about 1.2 MB each. All of it fits the 12 MiB `DRAM` region by the figures of `docs/am62p-r5f-memory-fit.md` section 3 | inferred (products from the board file's width and height; margin from the memory-fit study, itself a desk study) |

## 5. Is B7 a real problem for the R5F?

- **DDR carve-out buffers: no.** The R5F's address is the bus address (sections 2 and 3). The existing observation was made with different drivers, but the property that matters (no translation) does not depend on the driver. [inferred]
- **A buffer in TCM or any R5F-local memory: yes, and the driver would not notice.** It would put the R5F-view address into `BA`, which the DSS would read as a different bus address. No M3-03 buffer is there. [inferred]
- **A programmed RAT window on the R5F: yes.** Nothing in this repository programs one; the Linux driver does not support it (section 2). [inferred]
- **Not covered here:** the `BA_EXT` word is zero for a 32-bit address [inferred]; a carve-out above 4 GiB would need a translator. The Verdin carve-out is below 4 GiB by its device-tree addresses. [read from source: the board file above]
- The cache side of a buffer in DDR (stale or not-yet-written lines) is a separate question, scene 12 of M3-03; it is not an address problem. [inferred]

## 6. The board observation that settles it

For the new image (M3-03, once it builds), read after the first commit of each plane:

1. The application plane's `BA_0` and `BA_EXT_0` and the safety plane's `BA_0` and `BA_EXT_0` from the DSS register dump (`scripts/am62p-dss-regdump.sh`), and from the same image's map file the addresses of `app_mem` and of the driver's two safety buffers. Pass if every `BA_0` equals a map symbol's address, every `BA_EXT_0` is 0, and all lie in the `DRAM` region (`0x9ba00000` to its end per the board file). [inferred as the criterion]
2. Judge the photograph together with the console and the register log, never alone: the application colour must fill the panel except the safety rectangle, and a flip must change what is shown. A wrong bus address would show a different content or a fault, not a clean colour. [inferred; follows the rule of `docs/m3-am62p-report.md`]
3. Optional, to see a translator directly: read the MCU R5F's RAT registers from the R5F at start (not read by anything in this repository; the register addresses are not recorded here). Not needed if step 1 passes. [inferred]

If step 1 shows the addresses equal the symbols and the picture is correct, B7 is closed for the R5F with a new observation. If an address differs from its symbol, B7 is real and the shim needs a CPU-to-bus hook. [inferred]

## What this study did not do

- It did not build the image or read the new image's map; no link of the pinned yakogl driver exists. [not measured]
- It did not read the TI technical reference for the RAT or the MCU R5F's boot state. [not measured]
- It did not read Zephyr's `arm_mpu` regions for the `DRAM` region (the cached or non-cached attribute). [not measured]

## Recheck (2026-12-12, yakogl 686abdc82c3d466482f9967b96ca2a3e1ad8cba1)

Question: do the yakogl lines cited in section 1 still say the same at yakogl `main`? The head read is `686abdc82c3d466482f9967b96ca2a3e1ad8cba1` (2026-12-11), 80 commits after the pinned `cff840fa56bc67393457931325f37719f2044849`. The earlier text above is not rewritten.

- None of the three cited files changed between the two commits: `git log` and `git diff --stat` over `driver/drivers/display/display_am62p_dss_rust.c`, `driver/rust/src/soc/am62p/dss.rs` and `driver/rust/src/ip/ti_dss7.rs` are empty for the range. [read from source]
- Lines that match at the new head as cited: `display_am62p_dss_rust.c:73-74` (the two `static uint32_t` buffers with `__noinit __aligned(64)`; the `__noinit` comment at 67), `:364-365` (CPU address widened to `uint64_t` and stored as `safety_buf`), `:350-353` (`CONFIG_MMU` or `*base[i] = phys`), `dss.rs:112` (the comment "bus addresses; the A53 maps DDR 1:1"). [read from source]
- Cited lines that were slightly off already at the pinned commit, and are the same at the new head: the cache flush of both buffers after the clear is at `display_am62p_dss_rust.c:362-363`, not 360-361 as section 1 says (the `memset` calls are at 358-359); `safety_back` and `safety_front_addr` are at `dss.rs:188-191` and `193-196`, not 189-194; `plane_set_address` with the `BA_0`/`BA_EXT_0` writes (`addr as u32`, `addr >> 32`) is at `ti_dss7.rs:297-303`, not 298-302. The statements in section 1 are right; only these line numbers are off by one to two. [read from source]
- No line moved or changed its content because of the 80 commits. Nothing in these three files was moved, renamed or edited. [read from source]
- Does the B7 conclusion still hold? Yes: the driver still stores the CPU address of each buffer as the DSS bus address with no translation, so on the 32-bit R5F the extended word is 0, and whether that equals the real bus address still depends on the R5F's DDR view, which this recheck did not read. The conclusion of the study, and the board observation of section 6 that settles it, are unchanged. [inferred]
- Not measured: whether any other file of the 80 commits adds a translation hook outside the three cited files (only the cited paths were checked); the R5F side (section 2) was not re-read. [not measured]
