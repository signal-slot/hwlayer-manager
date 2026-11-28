# AM62P DSS: where SYNC_LOST and underflow are reported (source study)

Date of the study: 2026-11-29. No device was used and nothing here is measured. Every claim is tagged:

- **read from source**: read in a public document or repository; version and place are given.
- **inferred**: the author's conclusion; a hypothesis for the board run to test.

Companion studies: [GO bit and latch](am62p-dss-gobit-source.md), [sharing the DSS with a remote core](am62p-dss-sharing-source.md), [device tree](am62p-dt-source.md). Only SoC register offsets appear here.

## What was read, and what was not

| Source | Version | Reached? |
| --- | --- | --- |
| Linux `drivers/gpu/drm/tidss/tidss_irq.h`, `tidss_irq.c`, `tidss_crtc.c` | mainline tag `v6.12` (75, 126, 450 lines) | Yes, GitHub `blob/v6.12/...?plain=1` pages. Line numbers were not pairable with the code, so places are given as function names. |
| Linux `tidss_dispc.c` | `v6.12` (2959 lines) | Only the first ~1000 lines (IRQ helpers, register maps, device data). The rest was not read. |
| Linux `tidss_dispc_regs.h` | `v6.12` (243 lines) | Yes. |
| [docs/am62p-dss-gobit-source.md](am62p-dss-gobit-source.md), [docs/am62p-dss-sharing-source.md](am62p-dss-sharing-source.md), [docs/am62p-dt-source.md](am62p-dt-source.md) | this repository | Yes. They carry the AM67 TRM snippets, the errata advisory i2097 and the DSS register regions. |
| TI AM62P TRM (`SPRUJ83`), DSS chapter | | **Not reached** (see the GO-bit study). No bit number below is quoted from the AM62P TRM. |
| TI's `ti-linux-6.12.y` tidss | | **Not read for this study.** Whether it differs from mainline in the IRQ code is unknown. |

Version caveat: the mainline `v6.12` device data read has `am625` and `am62a7`; both use the `tidss_am65x_common_regs` table. The AM62P compatibles (`ti,am62p51-dss`, `ti,am62p52-dss`) were read in TI's tree (see the sharing study), and TI's tree names a `tidss_am62_common1_regs` table. **Inferred**: the AM62P IRQ register offsets equal the `am65x` table below. That was not read for the AM62P and the board run must check it against a register dump.

## 1. Registers and bits

All offsets are relative to the DSS `common` region (the first `reg` entry; its SoC base is in [docs/am62p-dt-source.md](am62p-dt-source.md)). Index `n` is the hardware index: VP `n` = 0 for `vp1`, 1 for `vp2`; plane `m` = 0 for `vid`, 1 for `vidl1` (the order of `vid_name` in `dispc_am625_feats`).

| Register | Offset | Source |
| --- | --- | --- |
| `DISPC_IRQSTATUS_RAW` | `0x28` | **read from source**: `tidss_am65x_common_regs`, `tidss_dispc.c` `v6.12`. The driver does not use it (see section 4). |
| `DISPC_IRQSTATUS` (top level) | `0x2c` | **read from source**, same table. |
| `DISPC_IRQENABLE_SET` | `0x30` | **read from source**, same table. |
| `DISPC_IRQENABLE_CLR` | `0x40` | **read from source**, same table (the `j721e` table has `0x34`). |
| `DISPC_VID_IRQENABLE(m)` | `0x44 + 4*m` | **read from source**: macro `DISPC_VID_IRQENABLE(n)` in `tidss_dispc_regs.h` plus the table. |
| `DISPC_VID_IRQSTATUS(m)` | `0x58 + 4*m` | **read from source**, same. |
| `DISPC_VP_IRQENABLE(n)` | `0x70 + 4*n` | **read from source**, same. |
| `DISPC_VP_IRQSTATUS(n)` | `0x7c + 4*n` | **read from source**, same. |

Bits, as `tidss` decodes them (`dispc_vp_irq_from_raw`, `dispc_vid_irq_from_raw`, `tidss_dispc.c` `v6.12`):

| Event | Register | Bit | Source |
| --- | --- | --- | --- |
| VP SYNC_LOST | `DISPC_VP_IRQSTATUS(n)` | **4** | **read from source**: `if (stat & BIT(4)) vp_stat \|= DSS_IRQ_VP_SYNC_LOST(hw_videoport)`. |
| VP FRAME_DONE | same | 0 | **read from source**, same function. |
| VP VSYNC even / odd | same | 1 / 2 | **read from source**, same function. |
| Plane FIFO underflow | `DISPC_VID_IRQSTATUS(m)` | **0** | **read from source**: `if (stat & BIT(0)) vid_stat \|= DSS_IRQ_PLANE_FIFO_UNDERFLOW(hw_plane)`. |
| Top-level summary | `DISPC_IRQSTATUS` | VP `n` at bit `n`; plane `m` at bit `4+m` | **read from source**: `dispc_k3_clear_irqstatus` writes `BIT(i)` and `BIT(4 + i)`. |

Notes:

- **read from source**: `tidss_irq.h` packs the events into a driver-internal word (VP `ch` uses bits `4+4*ch ... 7+4*ch`, SYNC_LOST is packed bit 3). That is *not* the register bit. The register bit for SYNC_LOST is 4. Do not read a packed number as a register bit.
- **read from source**: `tidss` decodes only VP raw bits 0, 1, 2 and 4, and only plane raw bit 0. Other bits of these registers are ignored by the driver; whether the hardware defines them was not read.
- **read from source**: there is no VP-level underflow bit in `tidss`; underflow is a per-plane event, in the plane's own status register. A sample for underflow must therefore read both planes' registers (`vid` and `vidl1`), not the VP's.
- **Conflict with the AM67 TRM, unresolved.** The GO-bit study quotes the AM67 TRM table as `VPSYNC_IRQ` at bit 11 and `FRAMEDONE_IRQ` at bit 0, and the AM69 table as `VSYNC_IRQ` at bit 1. Bit 4 for SYNC_LOST is what Linux decodes for K3. **Inferred**: Linux's map is right for the AM62P because the driver runs on it, but the AM62P TRM table was not read. Check with the first board dump: a bit set only after a scene that should lose sync.
- **inferred**: the plane in the AM62P that the two-plane backend uses as the "application" plane is `vid` (m = 0) or `vidl1` (m = 1) depending on the board test's routing; take it from the test, not from this study.

## 2. Does a status bit clear on write?

- **read from source**: yes, by writing the bit. `dispc_k3_vp_write_irqstatus` and `dispc_k3_vid_write_irqstatus` write the raw event mask (`stat = dispc_vp_irq_to_raw(...)`; `dispc_write(dispc, DISPC_VP_IRQSTATUS(hw_videoport), stat)`) with no read-modify-write. The write contains only the bits to clear.
- **inferred**: this is write-1-to-clear. The driver never writes zeros as a clear and never reads before writing, which fits W1C, but the TRM's access type was not read.
- **read from source**: the driver clears the top-level bit as well: `dispc_write(dispc, DISPC_IRQSTATUS, top_clear)` with `top_clear |= BIT(i)` for a VP and `BIT(4 + i)` for a plane, then reads `DISPC_IRQSTATUS` back to flush the posted write.
- **read from source**: a plain read does not clear anything in the driver: `dispc_k3_vp_read_irqstatus` and `dispc_k3_vid_read_irqstatus` are `dispc_read` calls only. **Inferred**: a read of the register from another master does not clear it either (no read-to-clear behaviour is in the code, and none was found in the sources).
- **read from source**: before enabling newly enabled events, `dispc_k3_set_irqenable` clears their status, so events that happened while disabled are dropped at enable time.

## 3. Is the status set when the event is not enabled?

- **Not answered by the sources read.** `DISPC_IRQSTATUS_RAW` exists at `0x28` (**read from source**); the name suggests it shows events regardless of the enable bits, which the per-VP status register may not (**inferred**; the usual meaning of RAW versus enabled status, not read for this block). The board run should read both and not assume.

## 4. Does Linux's tidss consume them? (the race)

- **read from source** (`tidss_irq_install`, `tidss_irq.c` `v6.12`): the enable mask is `DSS_IRQ_DEVICE_OCP_ERR`, plus per CRTC `DSS_IRQ_VP_SYNC_LOST` and `DSS_IRQ_VP_FRAME_DONE`. VSYNC even and odd are added only while vblank is enabled (`tidss_irq_enable_vblank`).
- **read from source**: `DSS_IRQ_PLANE_FIFO_UNDERFLOW` is not in the enable mask. In the three files read (`tidss_irq.c`, `tidss_irq.h`, `tidss_crtc.c`) nothing tests or enables it. Not checked in `tidss_plane.c` or the rest of `tidss_dispc.c`.
- **read from source** (`tidss_irq_handler`): the handler calls `dispc_read_and_clear_irqstatus`, which reads every VP and plane status register and then clears what it read. So for a VP that Linux owns and has enabled, a SYNC_LOST status is read and cleared by the kernel within the interrupt latency. For the handler's reaction: only SYNC_LOST calls `tidss_crtc_error_irq`, which logs `CRTC%u SYNC LOST: (irq %llx)` with `dev_err_ratelimited` and takes no action.
- **read from source**: `dispc_k3_read_and_clear_irqstatus` also reads and clears every plane's status register, whether or not the driver enabled the event. **Inferred**: if the hardware sets the status only for enabled events (section 3), an unenabled underflow never appears there.
- **inferred**: consequences for the board run.
  - A VP that Linux drives (tidss bound, vblank or SYNC_LOST enabled): a devmem read after the scene will usually see SYNC_LOST already cleared. Reading races with the kernel and loses. The kernel log (`dmesg`, the line `SYNC LOST` above) is the better evidence, and is rate-limited, so a count is not exact.
  - A VP the R5F drives with tidss unbound or stopped: nobody clears the status, so a sticky bit set by a scene survives until the firmware or the sampler clears it. This is the case the board run uses.
  - Plane underflow: if the tidss driver does not enable it, the bit is not set while Linux owns the plane and stays set if the R5F (or the sampler) enabled it. The board test has to enable it in the plane's `DISPC_VID_IRQENABLE(m)` for the status to show (**inferred**; see section 3), or the run reads `DISPC_IRQSTATUS_RAW`.
- **read from source** ([sharing study](am62p-dss-sharing-source.md)): in TI's shared-mode overlay the DSS interrupt is routed to Linux only. **Inferred**: if the R5F runs the VP while tidss is bound to other VPs or planes, tidss's handler still reads and clears all VP and plane status registers (the loop in `dispc_k3_read_and_clear_irqstatus` covers `num_vps` and `num_planes` of the feature table; the shared-mode pruning of that table, see the sharing study, means a pruned VP or plane is not visited). Which applies on the Torizon kernel was not read.
- **inferred** (from [the GO-bit study](am62p-dss-gobit-source.md), advisory i2097): scenes that disable the application plane may raise SYNC_LOST (mainline `tidss_crtc_atomic_disable` carries the same workaround comment, **read from source**: layers are disabled before the VP so the DSS does not report sync lost). A SYNC_LOST after such a scene is not by itself a failure of the backend.

## 5. A read-only way to sample from Linux

- **inferred**: busybox `devmem <phys-addr>` (default width 32) reads one register with no write. For one VP and the two planes, the sample is, with `C` the DSS `common` base from the device tree:
  - `C+0x2c` top-level, `C+0x7c+4n` VP `n`, `C+0x58` and `C+0x5c` planes `vid` and `vidl1`, and for the enables `C+0x70+4n`, `C+0x44` and `C+0x48`, plus `C+0x28` raw.
  - Read the top-level register first, then the per-block ones, and keep all in one list, so a decoder can see which registers disagree.
- **inferred**: only 32-bit reads; a narrower access to a device region can fault.
- Caveats, all **inferred**:
  - **Clocks and power.** If the DSS power domain or functional clock is off (tidss unbound, runtime PM), a read can hang or return an error. Sample only while the DSS is running, and only after the firmware has started it.
  - **`/dev/mem` access.** Kernel options (`STRICT_DEVMEM`, `IO_STRICT_DEVMEM`) can refuse a region that a driver has claimed with `request_mem_region`; tidss maps its regions through the platform device, so a refusal while tidss is bound is possible. Whether the Torizon kernel refuses was not read.
  - **Not atomic.** The reads are separate bus accesses; a bit can be set between two of them. Sample twice and use the union.
  - **Racing with the kernel** is in section 4. A sample taken while tidss owns the VP shows what the kernel left, not what happened.
  - **Never write** from the sampler: a write of 1 clears the status the firmware or the kernel may still need.
- **inferred**: where the R5F owns the VP, the firmware can read and report the same registers itself (it owns the clear), which avoids the Linux side entirely. The board test's own console is the trace buffer; this is a design option for the test, not a result.

## 6. Open points for the board run

1. Confirm the IRQ register offsets of section 1 against the first register dump (the AM62P uses TI's tree, which names an extra `common1` table).
2. Confirm that bit 4 of `DISPC_VP_IRQSTATUS(n)` is SYNC_LOST on the AM62P (TRM table not read).
3. Decide for each scene, before the run, who clears the status (firmware, sampler or none) and whether the plane underflow enable is set.
4. Whether Linux's tidss is bound while the R5F runs, which fixes whether section 4's race applies.
5. Read the AM62P TRM `DISPC_VP_IRQSTATUS`, `DISPC_VID_IRQSTATUS` and `DISPC_IRQSTATUS_RAW` text when a copy is reachable; replace the **inferred** tags above.
