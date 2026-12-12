# MMIO ordering yakogl's drivers need on the AM62P MCU Cortex-R5F (source study for B6)

Source study, 2026-12-12. It answers blocker B6 of [`am62p-r5f-yakogl-gap.md`](am62p-r5f-yakogl-gap.md): in yakogl,
register access on a non-aarch64 target has no barriers and is marked "never run against hardware". **Nothing here is
observed.** No board was used, nothing was built or run, nothing was measured, and yakogl and this repository's code are
unchanged. No patch is written here; the smallest upstream change is described in words (last section).

Related: [`m3-03-cache-coherency-source.md`](m3-03-cache-coherency-source.md) (cache clean and `DSB`, read earlier),
[`am62p-dss-gobit-source.md`](am62p-dss-gobit-source.md), [`am62p-zephyr-upstream-source.md`](am62p-zephyr-upstream-source.md).

## Tags and pins

- **read from source**: read on 2026-12-12 in the file and lines named.
- **inferred**: concluded from what was read, or Arm architecture knowledge that was **not re-read here**. The Arm
  Architecture Reference Manual (Armv7-A/R, DDI 0406) and the Cortex-R5 TRM were not read. Every statement about what the
  core or the interconnect guarantees is inferred.
- **not measured**: needs the board. All of it is open.

| Source | Pin |
|---|---|
| yakogl (<https://github.com/signal-slot/yakogl>) | commit `cff840fa56bc67393457931325f37719f2044849` (cff840fa56bc), checked out read-only in the dependency cache; paths below are relative to it |
| Zephyr | tag `v4.5.0` in the local workspace (`git describe` printed `v4.5.0`); paths relative to `zephyr/` |
| CMSIS 6 core headers | the `modules/hal/cmsis` of the same workspace |
| This repository | the tip of `main` at 2026-12-12: `tests/board/soc/ti/k3/am62px/`, `tests/board/boards/toradex/verdin_am62p/` |

## 1. What the aarch64 path does

| Statement | Where | Tag |
|---|---|---|
| The `Hw` type implements `Mmio` twice, selected by `target_arch`. The aarch64 one reproduces Zephyr's arm64 `sys_read32` / `sys_write32`. | `driver/rust/src/mmio.rs:3-11`, `:55-56` | read from source |
| `read32` is `ldr w` followed by `dmb sy`. `write32` is `dmb sy` followed by `str w`. Both inline, `options(nostack, preserves_flags)`. | `driver/rust/src/mmio.rs:58-85` | read from source |
| `read8` / `write8` and, through the `Mmio16` trait, `read16` / `write16` have the same shape (`ldrb`/`ldrh` then `dmb sy`; `dmb sy` then `strb`/`strh`). | `driver/rust/src/mmio.rs:88-115`, `:154-184` | read from source |
| `modify32` is a read32 then a write32, so a read-modify-write has a `dmb sy` after the read and one before the write. | `driver/rust/src/mmio.rs:26-29` | read from source |
| The barrier is `dmb sy` (full system, loads and stores) on both sides of the access, not `dsb`. No `isb` anywhere in the file. | `driver/rust/src/mmio.rs` (all `asm!` blocks) | read from source |

## 2. What the 32-bit path does instead

| Statement | Where | Tag |
|---|---|---|
| For every other architecture `Hw` uses `core::ptr::read_volatile` / `write_volatile` on `*const u32`, `u8`, and for `Mmio16` on `u16`. No barrier, no asm. The doc comments say "never run against hardware". | `driver/rust/src/mmio.rs:118-141`, `:186-198` | read from source |
| The non-aarch64 methods lack `#[inline(always)]`; the aarch64 ones have it. | `driver/rust/src/mmio.rs:58`, `:122` | read from source |
| A volatile access is not reordered by the compiler against other volatile accesses. It is not an ordering against ordinary (non-volatile) loads and stores, and not a hardware barrier. | Rust language rule | inferred |
| So on the R5F build a pixel `memcpy` and a cache clean in C, then register writes from Rust, are ordered by the compiler only through the opaque C calls; by the hardware only through whatever the memory type gives (section 4). | `driver/drivers/display/display_am62p_dss_rust.c:236-237` | inferred |
| Zephyr's own `sys_read32` / `sys_write32` for 32-bit Cortex-R and Cortex-A (not the arm64 file) are `ldr`/`str` plus `barrier_dmem_fence_full()`, which is `__DMB()`: a read ends with a `DMB`, a write starts with one. This is the 32-bit counterpart of what the aarch64 `Hw` copies. | `include/zephyr/arch/arm/cortex_a_r/sys_io.h:59-73`; `include/zephyr/arch/arm/barrier.h:23-26`; selected for `CONFIG_CPU_AARCH32_CORTEX_R` at `include/zephyr/arch/arm/arch.h:42-43` | read from source |
| Zephyr's generic `include/zephyr/arch/common/sys_io.h` (plain volatile, no barrier) is used only for Cortex-M. | `include/zephyr/arch/common/sys_io.h:30-65`; `include/zephyr/arch/arm/arch.h:38-40` | read from source |
| Whether the AM62P R5F build selects `CONFIG_CPU_AARCH32_CORTEX_R` was not checked line by line (the board defines a Cortex-R5). | | inferred |
| `Hw` does not call `sys_read32`; the Rust driver is a static library with its own accessors. A `dmb`-based 32-bit `Hw` would therefore have to be added in `mmio.rs`; Zephyr's version is not picked up for free. | `driver/rust/src/mmio.rs:42-141`; no `sys_read32`/`sys_write32` in `driver/drivers/display/display_am62p_dss_rust.c` (grep, no hit) | read from source |
| The Rust atomics in the DSS module are all `SeqCst` (`use core::sync::atomic::{..., Ordering::SeqCst}`). On Armv7-R the compiler emits `dmb` around them. Whether the Rust target for the R5F has 64-bit atomics (`AtomicU64` is used for `app_addr`, `safety_buf` is a plain `[u64; 2]`) was not checked: this is a separate build question for B1 to B4. | `driver/rust/src/soc/am62p/dss.rs:46`, `:112-119` | read from source (use); the codegen is inferred |

## 3. The memory map Zephyr and this repository give the R5F

| Statement | Where | Tag |
|---|---|---|
| The MPU is programmed once by the ATCM springboard before Zephyr starts. Region 0 covers `0x0` to `0x7FFFFFFF` (2 GiB, the whole peripheral half incl. the TCMs) with `DRACR = 0x1304`, commented "AP=011, S=1, strongly-ordered, XN". Bits: TEX=000, C=0, B=0, S=1. | `tests/board/soc/ti/k3/am62px/boot_r5.S:30-31`, `:54` | read from source |
| The DDR carveout of the image is regions 1 to 3 (`0x9ba00000` 2 MiB, `0x9bc00000` 4 MiB, `0x9c000000` 8 MiB), `DRACR = 0x030b`: "TEX=001 C=1 B=1: WB write-allocate". | `boot_r5.S:32`, `:55-57` | read from source |
| Region 4 (`0x9b910000`, 64 KiB, RAM console) is Normal non-cacheable, XN. Region 5 (`0x9c600000`, 2 MiB, link shared memory) is Normal non-cacheable. Region 6 maps the ATCM write-back so the springboard keeps running. | `boot_r5.S:33-34`, `:58-60` | read from source |
| The MPU enable sets SCTLR `BR` (background region) and `M`, with a `dsb` before and an `isb` after the write. | `boot_r5.S:62-68` | read from source |
| The C table is a documentation copy of the same regions; its region 0 is `{MPU_RASR_S_Msk \| NOT_EXEC \| PERM_Msk}`, which Zephyr defines as `STRONGLY_ORDERED_SHAREABLE` (= `MPU_RASR_S_Msk`). The file comment calls it "shareable Device", the bits are strongly-ordered. | `tests/board/soc/ti/k3/am62px/arm_mpu_regions_r5.c:3-13`, `:35`; `include/zephyr/arch/arm/mpu/arm_mpu_v7m.h:50` | read from source |
| `CONFIG_ARM_MPU=n` and `CONFIG_CACHE_MANAGEMENT=y` for the board: Zephyr's own MPU code stays out, the springboard map is the only one; caches are enabled by `sys_cache_*`. | `tests/board/boards/toradex/verdin_am62p/verdin_am62p_am62p54_mcu_r5f0_0_defconfig` | read from source |
| The file comment records why region 0 exists: with caches on, an address not covered by a Device region is fetched as Normal cacheable, and a 32-byte line fill from the secure proxy gave a Synchronous External Abort on the first TISCI access. | `arm_mpu_regions_r5.c:6-11` | read from source (the abort is a claim of the file; not re-measured) |
| The DSS register blocks sit in the peripheral half, so they fall under region 0. | `docs/am62p-dt-source.md` (the bus window of the DSS is below `0x80000000`), not re-read here | inferred |
| In yakogl's shim without an MMU, a register base is the physical address (`*base[i] = phys`); `device_map(..., K_MEM_CACHE_NONE)` is compiled only with `CONFIG_MMU`. So no mapping attribute is chosen by yakogl on the R5F; the springboard region decides. | `driver/drivers/display/display_am62p_dss_rust.c:345-352` | read from source |
| Zephyr v4.5.0 has no AM62P MCU R5F SoC or region table of its own that applies here: this repository supplies the SoC and board under `tests/board`. | `tests/board/soc/ti/k3/soc.yml`; `docs/am62p-zephyr-upstream-source.md` | read from source (the tests tree); the upstream claim is that document's |

## 4. What an Armv7-R R5F guarantees for these memory types

All of this section is **inferred**: the Armv7-A/R architecture manual and the Cortex-R5 TRM were not read, and nothing
was measured.

- **Strongly-ordered** memory (TEX=000, C=0, B=0, as in region 0): accesses to it happen in program order with respect
  to other Strongly-ordered and Device accesses, are not merged, speculated or repeated, and a write is not held in a
  write buffer in the usual sense. So the register-to-register order the DSS driver needs (set the plane registers, then
  write GO, read GO back) is given by the memory type even with no `dmb`. inferred
- **Not ordered by the memory type**: a Strongly-ordered access against a **Normal** access. The pixel buffer is Normal
  write-back write-allocate cached (regions 1 to 3). A Normal store, or a cache clean by MVA, is not ordered against a
  later Strongly-ordered store unless a barrier sits between. That is the case that matters for the flip. inferred
- **`DMB`** orders explicit memory accesses as seen by other observers. **`DSB`** also waits until all earlier memory
  accesses and all earlier cache maintenance operations have completed. A cache clean by MVA (`DCCMVAC`) is complete only
  after a `DSB`. A `DMB` is not documented to wait for it. inferred
- The AXI interface: the R5F reaches DDR and the DSS registers over different ports or paths. A write that was accepted
  by the core is not thereby visible at DDR before a later register write reaches the DSS. Which ports, and whether the
  interconnect orders them, was not read. inferred
- Single core, so `dmb ish` and `dmb sy` differ little here; the shareability bits are Non-shareable for DDR in the table
  above (region attributes `DDR_ATTR`, `arm_mpu_regions_r5.c:25`) and S=1 for region 0. The DSS is another bus master and
  not coherent with the L1 data cache; that is why the clean is needed at all. inferred
  (the same claim is in `m3-03-cache-coherency-source.md`)
- The R5F is not out-of-order in the Cortex-A sense, but it has a write buffer for Normal memory, load/store dual-issue
  and speculative reads of Normal memory. These matter for the Normal-vs-SO case above, not for SO-vs-SO. inferred

**Not measured**: that the springboard map is in force when yakogl runs; the order the DSS sees a buffer write and the GO
write; what happens on the board with no barrier at all.

## 5. Which accesses in the DSS flip path need a barrier

The flip path in yakogl, in order, for the application plane (`set_app_buffer`) and for the safety layer
(`safety_flip`):

1. The producer (C or Rust) writes pixels into the buffer with Normal stores. For the safety layer that is
   `display_write`, a `memcpy` into the front buffer. `driver/drivers/display/display_am62p_dss_rust.c:236`. read from source
2. `sys_cache_data_flush_range(fb, sizeof(safety_fb0))` cleans the whole buffer. `display_am62p_dss_rust.c:237`; the
   same call for both buffers after the boot-time `memset`, `:358-363`. read from source
   - With `CONFIG_CACHE_MANAGEMENT` and `CONFIG_DCACHE`, `z_impl_sys_cache_data_flush_range` calls
     `cache_data_flush_range`, else returns `-ENOTSUP` (`include/zephyr/cache.h:211-220`). The return value is ignored by
     yakogl at both sites. read from source
   - On Cortex-R it ends in `arch_dcache_flush_range()`: a loop of `L1C_CleanDCacheMVA()` per line, with no barrier after
     the loop (`arch/arm/core/cortex_a_r/cache.c:105-121`). Each `L1C_CleanDCacheMVA` is `DCCMVAC` then `__DMB()`
     (`modules/hal/cmsis/CMSIS/Core_R/Include/core_cr.h:951-954`). So the last step of a clean is a `DMB`, not a `DSB`.
     read from source
3. `dss::plane_set_address` writes `BA_0`, `BA_EXT_0`, `BA_1`, `BA_EXT_1` (four register writes), and for the application
   plane `plane_configure` writes attribute, size and stride registers. `driver/rust/src/ip/ti_dss7.rs:297-303`,
   `:308-319`. All go through `Mmio::write32` or `modify32`. read from source
4. `dss::go` reads `CONTROL`, and if `ENABLE` is set and `GOBIT` is clear, does a read-modify-write that sets `GOBIT`. If
   `GOBIT` is already set it does nothing ("RodeAlong"). `driver/rust/src/ip/ti_dss7.rs:353-363`. `commit` brackets it
   with `go_enter` / `go_exit` counters. `driver/rust/src/soc/am62p/dss.rs:253-260`. `write_and_go` runs the writes, the
   GO, and if a vsync passed meanwhile does both again. `dss.rs:273-281`. `safety_flip` is one `write_and_go` with the
   address write inside. `dss.rs:423-430`. read from source
5. At a vsync (interrupt, or `poll_vsync`), `latch_settled` reads `GOBIT`; clear means the shadow registers were latched.
   `dss.rs:466-475`, `:478-484`. read from source

What needs which barrier, **inferred** from section 4 and the code above:

| Access pair | Needs | Why | Today on 32-bit | Tag |
|---|---|---|---|---|
| Last pixel store, then the clean | Nothing extra: the clean reads the cache lines, and the stores are in program order for one core. | Same core, same address. | fine | inferred |
| Last clean (`DCCMVAC` + `DMB`), then the first write to a DSS register (`BA_*`) or the GO write | **`DSB`** | The clean must have completed, i.e. the data left the cache and was accepted by the memory path, before the DSS can be told to scan it. `DMB` does not wait for completion. | none: `arch_dcache_flush_range` ends in `DMB`; the 32-bit `write32` has no barrier at all | inferred |
| `BA_*` / plane registers, then the GO set | Nothing in addition, if both are Strongly-ordered (section 4). A `DMB` before the `str` (what `sys_write32` and the aarch64 `Hw` do) is harmless. | SO accesses keep program order. | no barrier, relies on SO | inferred |
| GO read, then the decision to write GO (`go`), and GO read at the vsync | Nothing beyond SO order; the compiler order is kept by `read_volatile` / `write_volatile`. | A volatile access is not removed or reordered against another volatile access. | fine | inferred |
| Atomic bookkeeping around `commit` (`go_enter`, `app_*` stores) against the register writes | The `SeqCst` atomics already carry `dmb`. They are CPU-to-CPU/ISR ordering, not DSS ordering. | The vsync handler runs on the same core. | fine for one core | inferred |
| A buffer **written by the producer after** the GO write | Not safe whatever the barriers: the buffer may be scanned at any time after the latch. This is the buffer reuse rule of `app_busy`, not an MMIO barrier. | Software protocol of `set_app_buffer`. | out of scope | read from source (`dss.rs:288-303`) |

Summary for the question "which accesses need a DSB/DMB": the one that matters on the R5F is the **`DSB` between the
last cache clean and the first register write that publishes the buffer** (`BA_*` or GO). If the clean is not complete,
the DSS may scan stale DDR. A `DMB` per MMIO access, as in Zephyr's `sys_write32`, is cheap insurance and matches
the aarch64 path, but is not what makes the flip correct. Whether the missing `DSB` shows on the board depends on the
timing between the clean and the latch at the next frame end; **not measured**. Scene 12 of the M3-03 test is built to
show it (`m3-03-cache-coherency-source.md`).

Two gaps in yakogl's call sites, **read from source**:

- The clean's return value is dropped (`display_am62p_dss_rust.c:237`, `:362-363`); with the cache management off, the
  clean silently does nothing and the DSS scans stale data.
- The boot-time clean runs before `dss_power_and_clocks` and `yd_am62p_dss_init`, so a `DSB` between the clean
  and the first register write there is the same case as above (`:358-371`).

## 6. The smallest upstream change

In words only; no patch is written, and yakogl is not changed.

1. In `driver/rust/src/mmio.rs`, replace the `not(target_arch = "aarch64")` impl for `target_arch = "arm"` with one that
   matches Zephyr's 32-bit `sys_io.h`: `ldr` then `dmb`, `dmb` then `str`, for 32, 16 and 8 bits, `#[inline(always)]`. In
   Rust: `core::arch::asm!("ldr {v}, [{a}]", "dmb", ...)` (or `core::arch::arm::__dmb` where the intrinsic is stable), under
   `#[cfg(target_arch = "arm")]`. Keep the volatile fallback for the host. About 40 lines, a mirror of the existing aarch64
   block. inferred
2. In `display_am62p_dss_rust.c`, after each `sys_cache_data_flush_range` that publishes a buffer (`:237`, `:362-363`),
   add `barrier_dsync_fence_full()` (`include/zephyr/sys/barrier.h`), and check the return value. Three lines.
   Alternatively one `dsb` as the first instruction of the Rust `write_and_go` before `f()`, which would also cover
   the application plane whose pixels the C caller cleaned. inferred
3. The change keeps the aarch64 file untouched, so the A53 path does not change. inferred
4. A host test cannot show the effect (the register model has no ordering); the proof is the scene 12 board run, with and
   without the `DSB`. **Not measured.**

Which of (1) and (2) are really needed is the open question: with Strongly-ordered registers, (1) is insurance and (2) is
the correctness fix. That is **inferred** only.

## Limits

- The Arm architecture manual, the Cortex-R5 TRM and the AM62P TRM were not read. Sections 4 to 6 rest on general
  knowledge and on the CMSIS comment.
- The R5F's AXI ports and the interconnect order of a DDR write against a DSS register write are not known here.
- The map of the Zephyr tree was read at the v4.5.0 files named above; the AM62P R5F is supported through this
  repository's own SoC files, not by a Zephyr board.
- Nothing about the board, the DSS or the timing is observed or measured.

## Recheck (2026-12-12, yakogl c5df3a1)

Rechecked against yakogl main, full commit `c5df3a1ad61996a9bce0d0a86a11d20bb71950ff` (81 commits after
`cff840fa56bc`, committed 2026-12-12). The earlier text above is not rewritten; it still names `cff840fa56bc`.

**Unchanged (read from source).** `git log cff840fa56bc..c5df3a1ad619 -- <path>` printed nothing for each of the four
yakogl files this study cites, and the git blob of each is identical at both commits, so every cited line is still
valid at the same line number:

| File | Cited lines | Blob (same at both commits) |
|---|---|---|
| `driver/rust/src/mmio.rs` | `:3-11`, `:26-29`, `:42-141`, `:55-56`, `:58`, `:58-85`, `:88-115`, `:118-141`, `:122`, `:154-184`, `:186-198` | `5aaa2e3704e3` |
| `driver/drivers/display/display_am62p_dss_rust.c` | `:236`, `:237`, `:236-237`, `:345-352`, `:358-363`, `:362-363`, `:358-371` | `62b50508a8a2` |
| `driver/rust/src/ip/ti_dss7.rs` | `:297-303`, `:308-319`, `:353-363` | `6fd0750fff44` |
| `driver/rust/src/soc/am62p/dss.rs` | `:46`, `:112-119`, `:253-260`, `:273-281`, `:288-303`, `:423-430`, `:466-475`, `:478-484` | `e62b97de31a9` |

**Moved or changed:** none of the cited lines. New lines: none needed.

**Also looked at (read from source).** In `driver/rust/src` at that commit there is still no `target_arch = "arm"`
implementation (grep, no hit), so the 32-bit `Hw` is still the barrier-free volatile fallback under
`#[cfg(not(target_arch = "aarch64"))]` (`mmio.rs:120`). `display_am62p_dss_rust.c` still has no `sys_read32` or
`sys_write32` (grep, no hit). No file under `driver/` with `am62` in its path changed in the 81 commits; they touch
other SoCs (STM32MP2 display and boards, GPU shader compilers), tests and CTS logs.

**Not rechecked:** the Zephyr v4.5.0 and CMSIS lines and this repository's `tests/board` lines in this document; they
do not depend on yakogl and were not re-read here.

**Does the B6 conclusion still hold? (inferred)** Yes. The facts it rests on (no barrier in the non-aarch64 `Hw`, the
cache clean ending in `DMB` with its return value ignored, no `DSB` before `BA_*` or GO) are in files that did not
change, so the smallest change described above is still the one needed. This rests only on the unchanged source; it
is no new evidence about the board, and nothing was built or measured.
