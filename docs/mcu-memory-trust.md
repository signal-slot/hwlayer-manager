# MCU memory protection, cache, DMA visibility and producer trust (desk note)

**This note claims nothing observed.** It is a desk note. No board was used, nothing was built or run, and no figure was measured. It is written for SoW.md §7, bullet "On MCU platforms, explicitly document memory protection, cache clean/invalidate, DMA visibility, and shared-memory producer trust boundaries".

## Method and tags

The note reads only these repository files: `SoW.md` (requirement text), `docs/twoplane-backend.md`, `docs/imx95-m7-fb-memory.md`, `docs/imx95-m7-memory-map.md`, `docs/am62p-dss-source.md`, `docs/am62p-dss-gobit-source.md`, `docs/am62p-dss-sharing-source.md`, `docs/m3-am62p-risks.md` and `docs/wp4-difference-matrix.md`. Nothing else was read. It adds no new source reading. It restates what those files say, and says where they are silent.

Each statement line ends with exactly one tag:

- `(read from source: <doc>, <section>)`: the named repository document says it. The tag does not mean the underlying driver, firmware or manual was re-read here. Each document carries its own limits.
- `(inferred)`: a conclusion from the tagged lines near it. It is a hypothesis to check later.
- `(not measured)`: no source answers it, or only a board run could. It is an open point.

Where a cited document marks a fact as taken from a dated snapshot of a board, this note passes it on as `read from source` of that document and does not re-check it.

## 0. Requested priority is not enforced protection

SoW §7's safety paragraph separates the priority the engine is asked to give a layer from the ownership and protection the SoC actually enforces. This note keeps the two apart.

- The SoW requires that the engine's requested priority is separated from enforced ownership and protection on the actual SoC (read from source: SoW.md, §7 safety paragraph).
- The SoW says an R5F safety plane that survives an A53 application crash is evidence of one configuration, not a general safety guarantee (read from source: SoW.md, §7 safety paragraph).
- The SoW puts functional-safety certification, freedom-from-interference certification and an ASIL claim out of scope for the initial release, and describes the optional safety-layer priority as a policy mechanism, not a safety certification claim (read from source: SoW.md, §2 "Out of scope for initial release" and "In scope").
- A priority flag in the engine is a request. It stops no write by another core to memory or registers (inferred).
- Every "protection" statement below names who enforces it: a core's own MPU, a firewall, or the System Manager. Where no enforcer is named in the sources, the note says so (inferred).

## A. AM62P, MCU R5F two-plane path

The path: an A53 produces the application frame (RGB565); the R5F owns the safety plane (ARGB8888) and the GO/commit; the DSS overlays safety above application (read from source: SoW.md, §5.2 for the RGB565 application frame beneath the R5F-owned ARGB8888 safety plane using DSS hardware overlay, and for single ownership of GO/commit as an invariant; that the R5F is the GO/commit owner is inferred from that and from docs/twoplane-backend.md, intro). The engine side is `backends/twoplane`, which runs on the R5F against a driver table (read from source: docs/twoplane-backend.md, "The driver: `struct ce_twoplane_hw`").

### A.1 Memory protection

- No source says what enforces the split between the A53 and the R5F on the demo's hardware (read from source: docs/wp4-difference-matrix.md, "Matrix", row "Core that owns the display").
- No AM62P R5F MPU region table, attribute set or region count is documented in the files read (not measured).
- TI's shared-mode design protects by partition, not by arbitration: one register region per core, one write owner per video port, one pipeline per core, and a firewall that makes the other core read-only (read from source: docs/am62p-dss-sharing-source.md, "(d) Risks if both cores program the DSS").
- In TI's example, a firewall function gives the RTOS core read, write, cache and debug access to the DSS regions and gives the Linux core read-only access (read from source: docs/am62p-dss-sharing-source.md, "(b) What the remote core owns").
- In TI's shared-mode overlay, the framebuffer is a reserved 128 MiB `no-map` region at `0x93500000`, firewalled so that only the DSS and the remote core reach it, and Linux does not map it (read from source: docs/am62p-dss-sharing-source.md, "(a)" item 8 and the table in "(b)"; docs/am62p-dss-source.md, "Shared mode" row).
- That region belongs to a TI evaluation board and a TI firmware, not the Verdin (read from source: docs/am62p-dss-source.md, "Shared mode" row).
- TI's documented remote core is the Device Manager R5, not the MCU R5F that this repository's board test targets (read from source: docs/am62p-dss-sharing-source.md, "(b) What the remote core owns").
- An MCU R5F that needs DSS clocks or firewall access would need its own TISCI host assignment and firewall entry (inferred).
- Whether the MCU R5F may reach the DSS registers and the framebuffer memory at all (firewall, TISCI host) is the main open question (read from source: docs/am62p-dss-sharing-source.md, "(c)" item 3).
- In shared mode, Linux's tidss skips the global DSS init, power management and clock handling for a video port it does not own, and uses no GO bit for it (read from source: docs/am62p-dss-source.md, "Shared mode" row).
- The Verdin AM62P device trees in the read Toradex tree contain no enabled DSS node, so which Linux configuration the board runs is not known from the sources (read from source: docs/am62p-dss-source.md, "Verdin device trees" row).
- Whether the Toradex kernel carries `ti,dss-shared-mode` was left open in the sharing study; the later source study read a Toradex tree and lists the shared-mode code as present there (read from source: docs/am62p-dss-source.md, "Shared mode" row).
- With stock tidss owning the whole DSS, nothing in the sources stops Linux from writing the registers the R5F uses (inferred).
- The risk register treats "Linux tidss still owns the DSS" as a medium-likelihood risk for the R5F run (read from source: docs/m3-am62p-risks.md, row R3).

### A.2 Cache clean and invalidate

- The two-plane backend's driver table has no clean or invalidate call, and its port table has only interrupt lock, wake, lookup and device-ready (read from source: docs/twoplane-backend.md, "The driver" and "The port").
- The backend says nothing in the files read about who cleans the A53-written application frame before the display reads it (not measured).
- The host test cannot show memory ordering or caches between the R5F, the display controller and the producer (read from source: docs/twoplane-backend.md, "What the host test cannot show").
- The registered-buffer table (`lookup`) returns address, size, stride and format. It has no cache attribute, so the backend cannot learn whether a buffer is cached (read from source: docs/twoplane-backend.md, "The port").
- The R5F, A53 and DSS cache and coherency rules for the application frame are not described in any file read (not measured).
- On a producer on another core, a clean must happen on the producer's side after its last write and before the commit that names the buffer, unless the buffer is never cached (inferred).
- If the R5F only reads the application frame to blend it, it needs no clean. Its own safety buffer is written by the R5F and read by the DSS, so the R5F must clean it before `safety_flip` (inferred).
- Invalidate matters only for buffers a device writes. The DSS here only reads the frames (inferred).
- The i.MX95 M7 note makes the same argument for a CPU-written, display-read buffer, and Arm cache rules for the R5F are the same kind (inferred).
- Whether the R5F's data cache is on for the framebuffer region, and its attribute, is not recorded (not measured).
- The latch rule matters for release. A buffer may be released to the producer only after a later latch replaced it (read from source: docs/twoplane-backend.md, "Latch semantics and evidence"; docs/imx95-m7-fb-memory.md, section 6 states the same release rule for the M7).

### A.3 DMA visibility

- The display controller reads the frames as a bus master in DSS. Which path it uses (a cache-coherent port or plain memory) is not stated in the files read (not measured).
- No file read gives the DSS alignment rule for a framebuffer base address or pitch. The Linux plane check has no pitch or base-address alignment check (read from source: docs/am62p-dss-source.md, "Plane check (DRM level)" row).
- Whether the hardware needs an alignment that the Linux driver does not check is not known (not measured).
- The DSS fetches from the address written to a plane's registers. Those plane registers are shadowed and take effect when the video port's GO bit latches at the vertical front porch (read from source: docs/am62p-dss-gobit-source.md, "(a)").
- So "visible to the display" means two things: the pixels are in memory (clean done) and the address register is latched (GO copy done). The second is a register matter, not a cache matter (inferred).
- A plane address written while the GO bit still reads 1 can be copied in two parts across two frames. The Linux driver avoids this by never writing planes while GO reads 1 (inferred; docs/am62p-dss-gobit-source.md, "(c)" tags the torn-configuration risk inferred, and reads the driver's GO check from source).
- The backend's rule "released only after the latch" protects the display from a producer that rewrites a buffer too early. It does not protect against a producer that never cleans (inferred).
- The AM62P errata advisory i2097 says disabling a layer can cause a synclost and a blank or corrupted frame depending on the timing of the GO bit (read from source: docs/am62p-dss-gobit-source.md, "(c)").
- The shared-mode reserved framebuffer is 128 MiB at `0x93500000` in TI's overlay. Which DDR the DSS may read for the demo's frames is not stated for the Verdin (read from source: docs/am62p-dss-source.md, "Shared mode" row for the overlay; the Verdin case is not covered there).
- The DSS maximum memory bandwidth check in tidss assumes 4 bytes per pixel (read from source: docs/am62p-dss-source.md, "Memory bandwidth check" row).
- No bus-level reach of the DSS into the R5F's tightly coupled memory is documented (not measured).

### A.4 Shared-memory producer trust boundaries

- The application frame comes from the A53 through the demo's compositor and its link, and the engine's lookup table of registered buffers is filled by that producer. The demo's compositor and its link are not in this repository; the board test's own fixed buffers and scenes stand in for them (read from source: docs/twoplane-backend.md, "Also missing").
- A producer on the A53 that writes into a buffer the DSS is scanning can show a torn or wrong frame on the application plane (inferred).
- A producer that writes into the R5F's safety buffer would corrupt the safety plane (inferred).
- The sources name only firewall read-only access for Linux on the DSS registers and framebuffer region in TI's example, not for the demo (read from source: docs/am62p-dss-sharing-source.md, "(b) What the remote core owns").
- Whether the demo's safety buffer lies in memory the A53 cannot write is not recorded (not measured).
- The backend validates a buffer through `lookup` and the driver's `app_format_ok` and `set_app_buffer`. A nonzero return refuses the buffer and writes nothing (read from source: docs/twoplane-backend.md, "The driver").
- The engine can check format, size and id of a registered buffer against its table. It cannot check that the producer left the contents alone, that the address is outside the safety region, or that the memory behind the address is the memory the producer says (inferred).
- The engine cannot check which core wrote a buffer last, or whether the producer cleaned its cache (inferred).
- The SoW lists resilience when the rich-UI producer stops as an operational invariant of the existing AM62P path to preserve (read from source: SoW.md, §5.2). Its §7 safety paragraph calls an R5F safety plane surviving an A53 application crash evidence of a particular configuration, not a general safety guarantee (read from source: SoW.md, §7 safety paragraph). Applying that limit to the producer-stops invariant is inferred, since SoW.md does not say it in those words (inferred).
- When Linux and the R5F both write one video port's registers, they share its GO bit, and one core's commit can latch the other's half-written registers (inferred; docs/twoplane-backend.md, "Latch semantics and evidence" and docs/am62p-dss-sharing-source.md, "(d)" state it, and the sharing study tags it inferred).
- The safe configurations in the sources are TI's partitioned shared mode, or Linux fully detached from the DSS during the R5F run (inferred; docs/am62p-dss-sharing-source.md, "(d)", last line, tags it inferred).
- A producer crash is a different failure from a producer that writes bad data. The crash case is covered by the demo's behaviour; the bad-data case has no stated defence in the files read (inferred).

## B. i.MX95, Cortex-M7 path

The path: a Zephyr app on the M7 scans out through the DPU. Linux on the A55 holds the display in the dated snapshot that the matrix records. No M7 image has been run (read from source: docs/wp4-difference-matrix.md, "Matrix", rows "Core that owns the display" and "Zephyr support"). The notes below are design notes for the M2 app (read from source: docs/imx95-m7-fb-memory.md, intro).

### B.1 Memory protection

- Zephyr selects the M7 MPU (`ARM_MPU`) and D- and I-cache for this SoC. The SoC provides no MPU region table (read from source: docs/imx95-m7-fb-memory.md, section 4, rows "Cache support" and "MPU region set").
- The generic MPU code programs the chosen `zephyr,sram` region (and flash with XIP). Its attribute is Normal, write-back, write/read allocate, non-shareable (read from source: docs/imx95-m7-fb-memory.md, section 4, rows "MPU region set" and "SRAM attribute").
- On v7-M the region size rounds up to a power of two, so the 42 MiB DDR window of the `m7/ddr` board becomes a 64 MiB cacheable region at `0x80000000` (read from source: docs/imx95-m7-fb-memory.md, section 4, row "Region size on v7-M"; the 64 MiB figure is inferred there).
- That region is larger than the window the board believes it owns (inferred; docs/imx95-m7-fb-memory.md, section 7 lists it among its inferred consequences).
- The M7 MPU is a local protection of the M7's own accesses. It does not decide system-level ownership (inferred; docs/imx95-m7-fb-memory.md, section 7 lists it among its inferred consequences).
- The system-level owner is the System Manager on the M33, which assigns resources per logical machine from a static config compiled into its firmware (read from source: docs/wp4-difference-matrix.md, "Matrix", row "Firmware / resource manager").
- In NXP's EVK config, the M7 logical machine is granted M7MIX data windows and DDR execute access `0x080000000-0x089FFFFFF` (160 MiB), and the display resources belong to the Linux logical machine (read from source: docs/imx95-m7-memory-map.md, section 1.2; docs/wp4-difference-matrix.md, "Matrix", row "Core that owns the display").
- The Verdin's own System Manager config was not read, so what the M7 may touch on this board is open (read from source: docs/imx95-m7-memory-map.md, section 3 and section 6).
- In the Verdin kernel device tree, `m7_reserved` is a 16 MiB `no-map` carveout at `0x80000000`. Vring and shared-buffer carveouts sit from `0x88000000`, and the `rsc_table` at `0x88220000` is 4 KiB in the source (read from source: docs/imx95-m7-memory-map.md, section 2 table).
- `no-map` means Linux neither maps nor allocates the region. It is a convention in the Linux device tree and does not stop the M7 or the DPU (inferred; docs/imx95-m7-memory-map.md, section 2 "Further facts" reads `no-map` and `alloc-ranges` from source and infers the consequence, and the second clause rests on section 7 of docs/imx95-m7-fb-memory.md).
- The rest of `0x80000000-0x8FFFFFFF` is not carved out and lies in Linux's CMA allocation range. That includes the 26 MiB of the Zephyr `m7/ddr` window beyond `m7_reserved` (read from source: docs/imx95-m7-memory-map.md, section 2 "Further facts" for the node list; the 26 MiB figure is inferred there, in the "Reading" paragraph).
- A Zephyr image or framebuffer placed there can corrupt Linux or be corrupted by it (inferred; docs/imx95-m7-fb-memory.md, section 7, tagged inferred there).
- A framebuffer therefore has to sit inside a `no-map` carveout that Linux does not allocate (inferred; docs/imx95-m7-fb-memory.md, section 7 and docs/imx95-m7-memory-map.md, section 5, both tagged inferred there).
- The recommended placement is the 16 MiB `m7_reserved` region, two ARGB8888 frames of 1280x800 (7.813 MiB), with the M7 image in TCM (inferred; docs/imx95-m7-memory-map.md, section 5, tagged inferred there).
- Linux's running device tree can differ from the kernel source. docs/imx95-m7-memory-map.md records a 4 KiB `rsc-table` in the 7.8.0 kernel source and in the 2026-11-27 snapshot, so no mismatch is known for it. An earlier 1 MiB figure for it in docs/imx95-m7-fb-memory.md is not supported by either (read from source: docs/imx95-m7-memory-map.md, section 2 "Further facts").
- The M7 and Linux ownership of the display, and the System Manager rights of the M7 over the DPU, clocks and memory, are open (read from source: docs/imx95-m7-fb-memory.md, section 9).
- The optional catch-all no-access MPU region (`ARM_MPU_CM7_UNMAPPED_REGION`) should be set only after the buffer and DPU registers are mapped (inferred; docs/imx95-m7-fb-memory.md, section 8, item 8, listed among that doc's inferred recommendations; the option itself is read from source in `arch/arm/core/mpu/Kconfig` per that item).

### B.2 Cache clean and invalidate

- The M7's caches are enabled at boot by `soc_early_init_hook()` (read from source: docs/imx95-m7-fb-memory.md, section 4, row "Cache enabled at boot").
- The cache line size defaults to 32 bytes, since the M7 node gives none (read from source: docs/imx95-m7-fb-memory.md, section 4, row "Line size").
- Range operations map to the CMSIS clean, invalidate and clean-invalidate by address. `arch_dcache_invd_all` returns `-ENOTSUP` (read from source: docs/imx95-m7-fb-memory.md, section 4, row "Cache backend").
- The stock DPU driver performs no cache maintenance. Nothing in the driver or the board files cleans the buffer (read from source: docs/imx95-m7-fb-memory.md, section 4, row "Stock DPU driver").
- With the stock driver on the write-back region, the DPU can fetch stale DDR contents unless the caller flushes the buffer first (inferred; docs/imx95-m7-fb-memory.md, section 4, after the table, draws it from the driver source and says whether it works on hardware is not known).
- The engine's order is: finish write, clean the buffer's lines, barrier, write the DPU address register, wait for the shadow-load event, then release (inferred; docs/imx95-m7-fb-memory.md, sections 2 and 6, tagged inferred there).
- After the clean, the CPU must not write the buffer until it is released (inferred; docs/imx95-m7-fb-memory.md, section 6, item 1, tagged inferred there).
- No invalidate is needed for a buffer the CPU writes and the DPU only reads. An invalidate is needed only if a device writes the buffer (inferred; docs/imx95-m7-fb-memory.md, section 6, item 3, tagged inferred there).
- A clean of a neighbour's partial line is harmless, since clean never discards data. An invalidate of a non-line-aligned range would be unsafe (inferred; docs/imx95-m7-fb-memory.md, section 5, row "Risk", rests on Arm cache rules that doc did not re-read).
- The first bring-up option is a non-cacheable region by device tree (`zephyr,memory-attr` with `ATTR_MPU_RAM_NOCACHE`), which removes cache maintenance as a variable (inferred; docs/imx95-m7-fb-memory.md, section 8, item 3, tagged inferred there).
- The later option is cacheable buffers with an explicit range flush before every commit (inferred; docs/imx95-m7-fb-memory.md, section 8, item 4, tagged inferred there).
- The cost of flush versus the non-cacheable region is not measured (not measured).
- Whether the stock driver shows correct output with a cacheable, uncleaned buffer has not been run (not measured).
- A dropped submission was already cleaned. The producer must clean again after rewriting its buffer (inferred; docs/imx95-m7-fb-memory.md, section 6, item 5, tagged inferred there).

### B.3 DMA visibility

- The DPU fetch unit takes a 64-bit base address, and the Linux driver sets a 40-bit DMA mask (read from source: docs/imx95-m7-memory-map.md, section 3).
- The Zephyr DPU driver passes the CPU pointer as a 32-bit value with no translation, so the scanout buffer must lie below 4 GiB (inferred; docs/imx95-m7-memory-map.md, section 3 reads the 32-bit cast from source and infers the limit).
- The DPU node in the Linux device tree has no `iommus`, `memory-region` or `dma-ranges`, so the DPU sees system addresses unchanged (inferred; docs/imx95-m7-memory-map.md, section 3 reads the absence of those properties from source and infers the reading).
- Whether the DPU reads through a cache-coherent path is not stated in any file read. The notes assume it does not snoop the M7's cache, and so require a clean or a non-cacheable region (inferred).
- The stock driver's alignment rule is a 32-byte base and pitch. The driver adopts a caller's buffer only if it is 32-byte aligned, full-frame, at x=0, y=0 and with the panel's pitch. Otherwise it copies into its own static buffer (read from source: docs/imx95-m7-fb-memory.md, section 3 and section 8, item 7; docs/imx95-m7-memory-map.md, section 1.1).
- For a 1280x800 panel the pitches are 5120 B (ARGB8888) and 2560 B (RGB565), both multiples of 32 (inferred; docs/imx95-m7-memory-map.md, section 4, tagged inferred there).
- Only DDR holds a 1280x800 frame. TCM (256 KiB each) and OCRAM (96 KiB) are too small (inferred; docs/imx95-m7-memory-map.md, section 4, tagged inferred there).
- The buffer must not be placed in TCM. DPU master reach of the M7 TCM and OCRAM is not found in any source read (inferred; docs/imx95-m7-fb-memory.md, section 3 and section 9 record the reach as "not found" and state the TCM rule as a consequence).
- The M7's local TCM address `0x20000000` is not a system address the DPU can use. The system alias is `0x20400000` (inferred; docs/imx95-m7-memory-map.md, section 3, verdict table, tagged inferred there).
- Whether the DPU's bus transactions may read `0x80000000-0x80FFFFFF` depends on whose domain they carry in the System Manager config. In the EVK config the A55's grants do not list `0x80000000-0x87FFFFFF` (inferred; docs/imx95-m7-memory-map.md, section 3, tagged inferred there).
- "Latched" is the DPU shadow-load event the driver reports, not the register write. Until it fires, the old buffer is still fetched (inferred; docs/imx95-m7-fb-memory.md, section 6, item 2, tagged inferred there).
- The stock driver gives one semaphore for any shadow-load flag, and it keeps no frame counter or timestamp. This is enough for one plane (read from source: docs/wp4-difference-matrix.md, "Matrix", row "vblank / latch reporting"; docs/imx95-m7-fb-memory.md, section 6, item 6).
- The driver's interrupt handler uses a hard-coded DPU register base, not the devicetree address (read from source: docs/imx95-m7-memory-map.md, section 1.1).
- Which interrupt-steering lines reach the M7 on this board is not recorded (read from source: docs/wp4-difference-matrix.md, "Matrix", row "vblank / latch reporting").

### B.4 Shared-memory producer trust boundaries

- The engine's buffers on this path are in DDR, shared with Linux as neighbour of a CMA pool and with any producer that writes into the carveout (inferred).
- A producer on another core or domain (an A55 process, or another M7 task) that writes into a buffer in the carveout can change pixels the DPU scans. Nothing in the sources read stops that (inferred).
- The M7 MPU stops the M7's own stray writes only. It does not stop an A55 write or a DPU access (inferred; docs/imx95-m7-fb-memory.md, section 7 gives the local-scope statement among its inferred consequences, and the A55 and DPU part is not stated there).
- Whether the System Manager restricts what the A55 can write in `m7_reserved` is not read. The EVK config grants the M7 DDR execute access in a window that contains it (read from source: docs/imx95-m7-memory-map.md, section 1.2 and section 3).
- Linux's own DPU driver also uses DDR for scanout. The two must never use the same display at once (inferred; docs/imx95-m7-fb-memory.md, section 7, listed among its inferred consequences).
- The rpmsg vring, shared-buffer and resource-table carveouts are the Linux-defined channel with the M7. They are `no-map` regions (read from source: docs/imx95-m7-memory-map.md, section 2 table).
- Which side can corrupt which of those carveouts is not documented in the files read (not measured).
- The stock Zephyr driver passes a raw CPU pointer to the fetch unit and does not check that the address is reachable by the DPU (read from source: docs/imx95-m7-memory-map.md, section 1.1; docs/wp4-difference-matrix.md, MCU-core table, row "Scanout memory for the MCU image").
- The engine can check size, format and registration of a buffer id. It cannot check that the address is inside the carveout, that Linux has not reused it, or that no other core writes it (inferred).
- The engine cannot check whether the producer cleaned its cache before submit. A missing clean shows up as stale pixels, not as an error (inferred).
- A change of the carveout contract (address or size) is a change in two places: the Zephyr board device tree and the Linux device tree (inferred; docs/imx95-m7-memory-map.md, section 5, last rows of the table, tagged inferred there).

## C. What the engine requests and what the SoC enforces

| Item | Requested by the engine | Enforced by | Tag |
|---|---|---|---|
| Layer priority or protected layer | a policy request in the core | nothing in the engine itself | (inferred; SoW.md §2 describes the safety-layer priority as a policy mechanism and the §7 safety paragraph separates requested priority from enforced ownership/protection, but neither says the engine enforces nothing) |
| AM62P DSS register ownership | R5F owns the safety plane and GO | TI's shared mode, with a firewall, in the TI example; for the demo not stated | (read from source: docs/am62p-dss-sharing-source.md, "(b)"; docs/wp4-difference-matrix.md, "Matrix") |
| AM62P framebuffer memory | `lookup` table of ids | a reserved, firewalled region in the TI example; for the demo not stated | (read from source: docs/am62p-dss-sharing-source.md, "(b)") |
| i.MX95 M7 memory | a buffer id and a registered region | the M7 MPU for the M7's own accesses; the System Manager config for the system; the Linux `no-map` carveout for Linux | (inferred; docs/imx95-m7-fb-memory.md, section 7 and docs/imx95-m7-memory-map.md, section 2 give the parts, section 7 among its inferred consequences) |
| Cache clean before submit | a rule in the backend or the app | nothing in the stock driver or board files does it for the M7; for the R5F not stated | (read from source: docs/imx95-m7-fb-memory.md, section 4, for the M7 half; docs/twoplane-backend.md, "The driver", for the R5F half) |

## Open questions / not measured

All items below are open. None was answered by a board run (not measured).

1. AM62P: the MCU R5F's MPU regions and the cache attribute of the application frame and the safety buffer (not measured).
2. AM62P: whether the DSS reads the frames through a cache-coherent path, and its base-address and pitch alignment rule (not measured).
3. AM62P: whether the MCU R5F can reach the DSS registers and the framebuffer memory (firewall, TISCI host assignment) (not measured).
4. AM62P: whether the safety buffer lies in memory the A53 cannot write, and what enforces it in the demo (not measured).
5. AM62P: what the hardware does when GO is set while it still reads 1, and whether a plane register read returns the shadow or the work value (not measured).
6. AM62P: whether advisory i2097 shows up as a synclost on scenes that remove the application plane (not measured).
7. i.MX95: the Verdin System Manager config: which memory the M7 may access, which memory the DPU may read, and whether Linux may start and stop the M7 (not measured).
8. i.MX95: whether the DPU can fetch from `m7_reserved` under that config, and whether it can reach any M7 TCM or OCRAM address (not measured).
9. i.MX95: whether the DPU reads through a cache-coherent path (not measured).
10. i.MX95: the cost of a range flush against a non-cacheable region (not measured).
11. i.MX95: whether the stock DPU driver shows stale pixels with a cacheable, uncleaned buffer (not measured).
12. i.MX95: whether a `zephyr,memory-region` over DDR, `CONFIG_DPU_FB_NUM=0` and the linker placement build and run (not measured).
13. i.MX95: whether the running board's device tree matches the kernel source (not measured).
14. Both: what an A55 or A53 producer can overwrite in the shared buffer, and what the engine could do about it beyond checking size, format and id (not measured).
15. Both: the AM62P and i.MX95 fields of this note are not compared by a board run. The WP4 difference matrix says no AM62P cell is confirmed by a board and the generic constraints are not yet answerable (read from source: docs/wp4-difference-matrix.md, "What the matrix does and does not support").
