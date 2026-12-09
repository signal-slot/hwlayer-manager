# am62p-dss-regdump

Board-side, **read-only** collector of the AM62P DSS video-port and plane
registers, in the `regdump` line format of `scripts/am62p-dss-regs.py`
(see `am62p-dss-regs-README.md`). Only this format can show the GO bit.

**Not run on a board.** It has only been tested on the host with a fake
`devmem`. No value it prints has been observed on hardware.

```
ssh <board> sh -s < scripts/am62p-dss-regdump.sh > dss-regs.txt
python3 -I scripts/am62p-dss-regs.py dss-regs.txt
python3 -I scripts/am62p-dss-regs.py --irq dss-regs.txt   # + VP IRQSTATUS bits
sh scripts/am62p-dss-regdump.test.sh        # host self-test
```

## Behaviour

- Reads with busybox `devmem <addr> 32`, or `devmem2 <addr> w` if `devmem`
  is absent. Never writes a register, never installs anything, writes no
  files (the tool's stderr is discarded).
- No tool, unreadable `/dev/mem`, or a failing first read: prints
  `REGDUMP SKIP: <reason>` and exits 0.
- A later failing read becomes a `#` comment line; the exit status stays 0.
- Names: VP0/VP1 = vp1/vp2, OVR0/OVR1 = ovr1/ovr2 (layers 0 and 1),
  VID0 = vidl1, VID1 = vid.

## Addresses and their source

**These values are read from source, not observed on a board.** The GO bit
is `DISPC_VP_CONTROL` bit 5 (`docs/am62p-dss-gobit-source.md`).

### AM62P table (checked 2026-12-09)

The table was checked on 2026-12-09 against these public trees (paths under
`drivers/gpu/drm/tidss/` unless a device-tree path is given). The sources were
fetched into a temporary directory for the check; no kernel code is in this
repository.

| Short name | Tree | Branch or tag | Commit |
|---|---|---|---|
| TDX-6.6 | Toradex `linux-toradex` | `toradex_ti-linux-6.6.y` (Makefile 6.6.164) | `6518833b0f3c3f00392fba77bfc63ca1688dd5e4` |
| TDX-6.18 | Toradex `linux-toradex` | `toradex_ti-linux-6.18.y` (Makefile 6.18.63) | `95bf6164f8e75f09f5b8a58253f3c208dfe3b369` |
| v7.3 | Linux `torvalds/linux` | tag `v7.3` | `c03c1a14507dfaf8b856c2608f9ac216021fc222` |
| v6.6 | Linux `torvalds/linux` | tag `v6.6` | `ffc253263a1375a65fa6c9f62a893e9767fbebfa` |
| v6.12 | Linux `torvalds/linux` | tag `v6.12` | `adc218676eef25575469234709c2d87185ca223a` |

TDX-6.6 is the primary source: it is the 6.6 vendor kernel family the
Torizon image runs (`docs/am62p-dss-source.md`), and it is the only one of
these trees with an AM62P-specific feature table. Read from source:

- TDX-6.6 `tidss_drv.c:383` binds `"ti,am62p51-dss"` to
  `dispc_am62p51_feats` (`tidss_dispc.c:391-438`), and
  `arch/arm64/boot/dts/ti/k3-am62p-main.dtsi:1186-1197` gives `dss0`
  that compatible. **read from source**
- `dispc_am62p51_feats`: `.common = "common"`, `.common_regs =
  tidss_am65x_common_regs` (`tidss_dispc.c:417-418`), `.num_vps = 2`,
  `vp_name` `vp1`, `vp2`, `ovr_name` `ovr1`, `ovr2` (`:420-422`),
  `.num_planes = 2`, `.vid_name = { "vid", "vidl1" }`, `.vid_lite = { false,
  true }`, `.vid_order = { 1, 0 }` (`:433-437`). **read from source**
- The feature table holds region **names**, not addresses; `dispc` maps each
  name through the device tree's `reg-names` (`tidss_dispc.c:3288`, vid
  regions). **read from source**
- v7.3 has no AM62P table and no AM62P DSS node; TDX-6.18 binds
  `"ti,am62p-dss"` to `dispc_am625_feats` (`tidss_drv.c:558`), which also uses
  `tidss_am65x_common_regs` (`tidss_dispc.c:344`), the same two VPs and the
  same `vid_name` order. **read from source**. So the regdump defaults hold
  for both vendor kernels.

Region bases (DSS0), each from the `dss0` node of TDX-6.6
`k3-am62p-main.dtsi:1186-1197` (`reg` and `reg-names`, same values in
TDX-6.18 `k3-am62p-j722s-common-main.dtsi:1127-1138`). **read from source**:

| Script variable | reg-name | Base |
|---|---|---|
| `BASE_COMMON` | `common` | `0x30200000` |
| (not read) | `common1` | `0x30201000` |
| `BASE_VID0` | `vidl1` | `0x30202000` |
| `BASE_VID1` | `vid` | `0x30206000` |
| `BASE_OVR0` | `ovr1` | `0x30207000` |
| `BASE_OVR1` | `ovr2` | `0x30208000` |
| `BASE_VP0` | `vp1` | `0x3020a000` |
| `BASE_VP1` | `vp2` | `0x3020b000` |

Offsets inside a region. `tidss_dispc_regs.h` of TDX-6.6 is byte-identical to
v6.6; the defines below have the same value in v6.12, v7.3 and TDX-6.18 (line
numbers differ: v7.3 and TDX-6.18 add `*_MASK` macros). **read from
source**; all match what the script had:

| Register (script line) | Offset | TDX-6.6 `tidss_dispc_regs.h` | v7.3 `tidss_dispc_regs.h` |
|---|---|---|---|
| `DISPC_VP_CONTROL` (`VPn CONTROL`) | `0x04` | line 180 | line 231; `GOBIT_MASK` `GENMASK(5, 5)` line 233, `ENABLE_MASK` `GENMASK(0, 0)` line 234 |
| `DISPC_VP_SIZE_SCREEN` | `0x50` | line 192 | line 255; masks 11:0 and 27:16, lines 256-257 |
| `DISPC_VP_IRQSTATUS(n)` (`VPn IRQSTATUS`) | common `0x7c` + 4 per VP | macro line 68; `tidss_am65x_common_regs[DISPC_VP_IRQSTATUS_OFF] = 0x7c`, TDX-6.6 `tidss_dispc.c:124` | macro line 73; `tidss_dispc.c:127` |
| `DISPC_VID_ATTRIBUTES` | `0x20` | line 104 | line 118; `FORMAT_MASK` 6:1, `ENABLE_MASK` 0:0, lines 125-126 |
| `DISPC_VID_GLOBAL_ALPHA` | `0x1fc` | line 139 | line 167; mask 7:0 line 168 |
| `DISPC_VID_SIZE` | `0x220` | line 148 | line 184; masks 11:0 and 27:16, lines 185-186 |
| `DISPC_VID_K2G_POSITION` (the `VID POSITION` line) | `0x214` | line 145 (marked K2G) | line 181 (marked K2G) |
| `DISPC_OVR_ATTRIBUTES(n)` | `0x20` + 4 per layer | line 175 | line 214; `POSY` 30:19, `POSX` 17:6, `CHANNELIN` 4:1, `ENABLE` 0:0, lines 215-218 |

GO bit: TDX-6.6 `tidss_dispc.c:1279-1288` (`dispc_vp_go_busy`, `dispc_vp_go`,
`VP_REG_GET`/`VP_REG_FLD_MOD` on `DISPC_VP_CONTROL` bits 5:5). **read from
source**

### Findings that changed `am62p-dss-regs.py`

- **Plane numbering in `OVR ATTRIBUTES`.** The CHANNELIN field (bits 4:1)
  holds the driver's `hw_plane`, an index into `vid_name = { "vid", "vidl1" }`:
  TDX-6.6 `tidss_crtc.c:161` passes `tplane->hw_plane_id` to
  `dispc_ovr_set_plane`, `tidss_dispc.c:1500-1510` writes it to bits 4:1, and
  `tidss_dispc.c:3288` maps `base_vid[i]` from `vid_name[i]`. **read from
  source**. The newer trees name the value: TDX-6.18 and v7.3
  `dispc_am65x_ovr_set_plane` write `vid_info[hw_plane].hw_id` into
  `DISPC_OVR_ATTRIBUTES_CHANNELIN_MASK` (TDX-6.18 `tidss_dispc.c:1596-1599`,
  v7.3 `tidss_dispc.c:1447-1454`), and `dispc_am625_feats` (used for AM62P by
  TDX-6.18) gives `vid` `hw_id = 0` and `vidl1` `hw_id = 1` (TDX-6.18
  `tidss_dispc.c:360-371`, v7.3 `:345-352`). **read from source**. So
  CHANNELIN 0 is the `vid` region (`VID1` here) and 1 is `vidl1` (`VID0`
  here). The parser compared CHANNELIN with the VID number and so
  swapped the two planes' zorder, layer flag and overlay position; it now
  translates (`CHANNELIN_TO_VID`). The fixture
  `scripts/testdata/am62p-dss-regs/regdump.txt` was adjusted to the same
  numbering.
- **`VID SIZE` widths.** v7.3 and TDX-6.18 define
  `DISPC_VID_SIZE_SIZEX_MASK` `GENMASK(11, 0)` and `SIZEY` `GENMASK(27, 16)`
  (v7.3 `tidss_dispc_regs.h:185-186`). The parser used 13:0 and 29:16 (its
  own widths); now 11:0 and 27:16. **read from source**
- **`VID0 SIZE`.** TDX-6.6 `dispc_plane_setup` writes `DISPC_VID_SIZE` only
  `if (!lite)` (`tidss_dispc.c:2296-2299`), and `vidl1` is lite. Linux never
  writes the `VID0 SIZE` register. **read from source**. What the R5F firmware
  writes there: **not settled by these sources**.

### VP IRQSTATUS bits

`VPn IRQSTATUS` is read at the **common** region (`DSS_BASE_COMMON`), not the
VP region, and is read only; the driver clears it by writing
(`dispc_k3_read_and_clear_irqstatus`, TDX-6.6 `tidss_dispc.c:924-937`), the
script never does.

Bit meanings, from `dispc_vp_irq_from_raw` (TDX-6.6 `tidss_dispc.c:668-682`;
v7.3 `tidss_dispc.c:613-627`; same body in TDX-6.18 `:647-661`), which maps
raw register bits to the `DSS_IRQ_VP_*` names of `tidss_irq.h:53-56` (same
lines in all three). **read from source**:

| Bit | Name (`tidss_irq.h`) | Use in TDX-6.6 `tidss_irq.c:71-78` |
|---|---|---|
| 0 | `DSS_IRQ_VP_FRAME_DONE` | `tidss_crtc_framedone_irq` |
| 1 | `DSS_IRQ_VP_VSYNC_EVEN` | vblank (`tidss_crtc_vblank_irq`), with bit 2 |
| 2 | `DSS_IRQ_VP_VSYNC_ODD` | vblank, with bit 1 |
| 4 | `DSS_IRQ_VP_SYNC_LOST` | `tidss_crtc_error_irq` |

`python3 -I scripts/am62p-dss-regs.py --irq FILE` adds the raw value and the
names (`FRAMEDONE`, `VSYNC_EVEN`, `VSYNC_ODD`, `SYNC_LOST`; `none` for 0) to
the video-port table; `--json` always carries `irqstatus_raw` and
`irqstatus`.

**Not settled by these sources:**

- Bit 3 and bits 5-31: the driver ignores them. They decode as `bit<N>`.
- Which of `VSYNC_EVEN` and `VSYNC_ODD` a progressive mode raises: the driver
  treats either as the vblank.
- Whether `VP_IRQSTATUS` shows events with their enable bit clear (raw or
  masked status): the driver has no per-VP raw-status register in this table.
- Which common region the R5F firmware uses. TDX-6.6 has a second table,
  `tidss_am62_common1_regs` (`tidss_dispc.c:276-286`), with `VP_IRQSTATUS` at
  the same `0x7c` and used when the TI shared mode names `common1`
  (`tidss_dispc.c:2938-2939`). To read that region set
  `DSS_BASE_COMMON=0x30201000`. **read from source** for the offset;
  **inferred** that a firmware owning the DSS uses either region.
- In the TI shared mode of TDX-6.6 the driver's plane list comes from the
  device tree (`ti,dss-shared-mode-planes`, `tidss_dispc.c:2863-2945`) and the
  6.6 code writes the list index, not a hardware id, into CHANNELIN; whether
  that differs from the hardware numbering in that mode is not settled. The
  normal mode and the TDX-6.18 and v7.3 `hw_id` tables agree with the
  numbering above. What the R5F firmware writes into CHANNELIN is not in
  these sources either.

**Inferred:** while Linux tidss handles the DSS interrupt, a dump mostly
shows bits set since its last clear. A set bit says the event happened at
least once since then, not when.

### Earlier notes

The first offset check (2026-12-09, item regdump-offsets) used v6.6 and v6.12
only and left the AM62P table open; this section replaces that. The line
`tidss_dispc.c:276-286` cited by `docs/am62p-dss-source.md` is, in TDX-6.6,
`tidss_am62_common1_regs`, not the region table: region addresses are in the
device tree only.

`VID POSITION`: no AM62P `VID_POSITION` exists, only the K2G
`DISPC_VID_K2G_POSITION` (`0x214`). The line is kept so the output keeps its
18 lines for the parser; its value is not meaningful on AM62P. The plane
position is in the `OVR ATTRIBUTES` lines. Compare with the TRM before
relying on a value: the TRM was not read for this check.

The environment variables `DSS_BASE_*` and `DSS_OFF_*` override the bases
and offsets without editing the script.

Caveats: a read may return the shadow or the work copy
(`am62p-dss-gobit-source.md`: not established). Reading `/dev/mem` while
Linux's tidss or the R5F owns the DSS only observes; whether the kernel
allows `/dev/mem` access to this range (`STRICT_DEVMEM`) depends on the board.
