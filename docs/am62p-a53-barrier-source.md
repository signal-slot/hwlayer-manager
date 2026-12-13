# A53 barriers for stores the MCU R5F reads (source study, open question 3 of the M3-03 A53 producer design)

Status: source read 2026-12-13. **This document claims nothing about hardware.** No board was used, nothing was built, run or
measured, and no code or design document was changed. Nothing below is `observed`. It answers question 3 of
[`m3-03-a53-producer-design.md`](m3-03-a53-producer-design.md) (§4 and §9): which barrier orders the A53's pixel and ring-entry
stores before the `head` store, as the R5F (outside the A53 cluster's inner-shareable domain) sees them.

## Tags

- **read from source**: read on 2026-12-13 in the file or page named (URL or path and version).
- **inferred**: concluded from what was read, or general knowledge not re-read here.
- **not measured**: only a board run can say. Listed in the last section.

Sources read:

- K1: Linux v6.12, `arch/arm64/include/asm/barrier.h`
  (<https://raw.githubusercontent.com/torvalds/linux/v6.12/arch/arm64/include/asm/barrier.h>).
- K2: Linux v6.12, `arch/arm64/include/asm/io.h`, "IO barriers" block (same path under `.../v6.12/`).
- K3: Linux v6.12, `Documentation/memory-barriers.txt`, "Consistent memory" (the `dma_rmb()`/`dma_wmb()` descriptor example) and
  "Kernel I/O barrier effects" (<https://raw.githubusercontent.com/torvalds/linux/v6.12/Documentation/memory-barriers.txt>).
- K4: Will Deacon and Catalin Marinas, "Should we use dsb or dmb between write to buffer and write to register", linux-arm-kernel,
  2022-09-08 (<https://lists.infradead.org/pipermail/linux-arm-kernel/2022-September/773104.html>).
- A1: Arm A64 instruction reference, DMB page, release 2026-03
  (copy at <https://www.scs.stanford.edu/~zyedidia/arm64/dmb.html>; Arm's own pages are JavaScript-only and gave no text to this item).
- A2: Leif Lindholm, "Memory access ordering part 3", Arm Community blog, 2013-09-11
  (<https://developer.arm.com/community/arm-community-blogs/b/architectures-and-processors-blog/posts/memory-access-ordering-part-3---memory-access-ordering-in-the-arm-architecture>).

**Not read:** the Arm Architecture Reference Manual itself (DDI0487) and the Cortex-A53 TRM, the AM62P TRM, and
`Documentation/arch/arm64/` (no page there defines barrier choice for `/dev/mem`). Statements about what A53 silicon or the AM62P
interconnect does are therefore `inferred`.

## What the sources say

1. **read from source (K1):** arm64 Linux defines `__mb()=dsb(sy)`, `__rmb()=dsb(ld)`, `__wmb()=dsb(st)`;
   `__dma_mb()=dmb(osh)`, `__dma_rmb()=dmb(oshld)`, `__dma_wmb()=dmb(oshst)`; `smp_*` use `ish`/`ishld`/`ishst`.
   So the kernel uses DSB for "mandatory" barriers (`wmb`) and the outer-shareable DMB for barriers against non-CPU observers.
2. **read from source (K3):** `dma_wmb()` orders descriptor writes in coherent memory before the ownership flag; it "does not
   provide any ordering guarantees for accesses to MMIO regions" (K3 says so right after the example). Ordering against
   a device register uses `wmb()`/`writel()`.
3. **read from source (K2):** `writel()` expects `__iowmb()`, which on arm64 is `dma_wmb()` (`dmb oshst`), before the register store.
   (Linux relies on this only for normal-memory data followed by an MMIO store.)
4. **read from source (K4):** Linux maintainers say `wmb()` is `dsb st`; that `dmb st` (they say "We use OSHST in Linux in case the
   memory buffer is mapped as non-cacheable") is sufficient in a multi-copy-atomic model for normal buffer then device register store,
   but that the argument is subtle and "CPU-private peripherals may well need additional ordering". A third-party observer is what
   gives the argument meaning.
5. **read from source (A2):** DMB: all of this core's data accesses before it are visible to all other masters **within the specified
   shareability domain** before any after it; "Outside of this domain, observers might not see the same order of memory accesses as
   inside it." DSB "enforces the same ordering as the DMB, but it also blocks execution of any further instructions until
   synchronization is complete." The default DMB domain is the full system.
6. **read from source (A2):** Normal memory (cached or not) has "no implicit ordering ... beyond pure address dependencies and
   control dependencies", and accesses can be merged. Device memory accesses happen exactly as many times as written, but "no guarantee
   about ordering between memory accesses to different devices, or usually between accesses of different memory types". (This is the
   Armv7 text; the Device-nGnRnE subtype is not described there.)
7. **read from source (A1):** in the 2026-03 A64 reference, the `OSH`/`ISH`/`NSH` options of `DMB` are listed "same behavior as
   SY/LD/ST ... deprecated", and `ST` means writes before and after. `LD` means reads before; reads and writes after.

## Reasoning for the A53 to R5F case

- **inferred:** The R5F is not in the A53 cluster's inner-shareable domain. DMB `ISH*` is therefore not enough by definition (point 5).
  `DMB OSHST`/`DMB ST`/`DMB SY` cover wider domains. Whether the SoC interconnect propagates the domain to the R5F's port is
  an implementation matter that the architecture documents do not answer.
- **inferred:** The R5F does not observe through the A53's coherency fabric at all if the mapping is Device or Normal-NC and the R5F
  mapping is non-cached (design §4). Then "observer" means "when the store has left the A53 into the interconnect". Only `DSB` waits
  for that (point 5: DSB blocks until the accesses complete); `DMB` only orders. Order of arrival at the DRAM controller from one
  master is plausible but not guaranteed by a document read here.
- **inferred:** Device-nGnRnE stores to one device are kept in program order, but a ring in the carve-out is not "one device" to
  the architecture. Pixels and `head` are in one mapping, so for Device-nGnRnE the barrier is belt and braces; for Normal-NC it is
  required (point 6).
- **inferred:** Cost is not a concern: one `DSB ST` per published batch of entries, not per pixel. The cost of DSB is the only
  argument for DMB, and K4 itself calls the difference "doubtful ... practical".

## Recommendation

**Writer (A53 producer), after writing pixels and ring entries, before storing `head`:** `DSB ST`. This is the kernel's `wmb()` (point 1)
and the strongest store-only choice. Store `head` with one aligned 32-bit store through a `volatile` pointer, then issue a second `DSB ST` so
that the head store is not left in a write buffer while the producer spins on events (inferred: the second barrier is for latency, not
for order).

    static inline void a53_wmb(void) { __asm__ volatile("dsb st" ::: "memory"); }

    for (i = 0; i < n; i++) entry[(h + i) & MASK] = e[i];  /* volatile or aligned 64-bit stores */
    a53_wmb();                                           /* pixels + entries complete first   */
    *(volatile uint32_t *)head_p = h + n;
    a53_wmb();                                           /* push head out, do not sit buffered */

Pixel stores also go before the first `a53_wmb()`; no `DC` is needed for a Device or Normal-NC mapping (design §4, inferred).

**Reader on the A53 (events from the R5F), after reading the R5F's `head`:** `DMB LD`.
(Kernel `dma_rmb()` is `dmb oshld`, read from source point 1; with point 7 `ld` is the architecturally current spelling.
`DSB LD` is the kernel `rmb()` and also acceptable, slower.)

    static inline void a53_rmb(void) { __asm__ volatile("dmb ld" ::: "memory"); }

    uint32_t h = *(volatile uint32_t *)r5f_head_p;
    a53_rmb();                                   /* entry reads may not move above the head read */
    for (t = tail; t != h; t++) use(entry[t & MASK]);
    /* then: a53_wmb(); store tail */

**Reader on the R5F (commands from the A53):** the R5F is a Cortex-R5 (Armv7-R). **inferred**: after reading `head`, `DMB` (full system, the
default; read from source, A2 point 5. That Armv7-R needs nothing narrower is inferred) before reading entries, and a `DSB` before writing `tail`
or an event `head`. If the `.m3_shared` MPU region is cacheable, a barrier does not help: the reads need an invalidate first (design §4,
open question 4, handled by `mpu-nocache-source`, not here).

**Compiler side (inferred):** use the `"memory"` clobber as above, volatile or `__atomic_*` relaxed for the index words. Do not use
`memcpy` on a `/dev/mem` mapping. **inferred** (general knowledge, not re-read): glibc's `memcpy` may use unaligned or vector accesses,
which fault on Device mappings, so use plain aligned 32/64-bit loops.

Why not `DMB OSHST`: by point 7 it behaves as `DMB ST` in the current reference, and by point 4 Linux itself calls the case subtle.
It is the fallback if `DSB ST` ever proves too slow (not expected; not measured).

## What only a board run can confirm (all not measured)

- That `DSB ST` before `head` is sufficient: a pixel-integrity run in which the R5F reads the pixels after seeing the new `head` and
  compares them (the plan's board item). A clean run shows no violation, it does not prove the guarantee (inferred).
- Whether `DMB ST`/`DMB OSHST` would also pass. Do not use that as evidence that they are safe.
- The attribute `/dev/mem` really gives (Device or Normal-NC) and the R5F MPU attribute; the answers decide whether the above is
  belt and braces or required (open questions 1, 2, 4).
- Latency of the store as the R5F sees it, and of the R5F events as the A53 sees them (open question 6).
- That the interconnect to the R5F port propagates `DSB` completion (not answered by any source read here).
