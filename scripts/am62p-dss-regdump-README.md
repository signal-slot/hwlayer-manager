# am62p-dss-regdump

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Board-side, **read-only** collector of the AM62P DSS video-port and plane
registers, in the `regdump` line format of `scripts/am62p-dss-regs.py`
(see `am62p-dss-regs-README.md`). Only this format can show the GO bit.

**Board runs.** The `devmem` route ran once on the Verdin AM62P, on
2026-12-11, through a read-only stand-in `devmem` and with the second DSS
instance's bases (`docs/m3-03-am62p-report-2026-12-11.md`, "State before").
The `python3-mmap` route (added 2026-12-16) has **not run on a board**; it is
tested on the host only, against a sparse file. The new scaler, increment,
accumulator, default-colour and `COMMON IRQSTATUS_RAW` lines have not been
read on hardware either.

```
ssh <board> sudo -n sh -s < scripts/am62p-dss-regdump.sh > dss-regs.txt
ssh <board> sudo -n env DSS_BASE_VP0=... sh -s < scripts/am62p-dss-regdump.sh  # overrides
python3 -I scripts/am62p-dss-regs.py dss-regs.txt
python3 -I scripts/am62p-dss-regs.py --irq dss-regs.txt   # + VP IRQSTATUS bits
sh scripts/am62p-dss-regdump.test.sh        # host self-test
```

## Behaviour

- Three read routes, tried in this order; the one used is printed in the
  header as `# route: devmem`, `# route: devmem2` or `# route: python3-mmap`:
  1. busybox `devmem <addr> 32`;
  2. `devmem2 <addr> w`;
  3. **python3-mmap** (fallback, for the Torizon image, which has neither
     tool, observed 2026-12-11): one `python3 -I -c` process for the whole
     dump. It opens the path with `os.O_RDONLY | os.O_SYNC`, maps each page
     (`mmap.PAGESIZE`) that holds a wanted register with
     `mmap(fd, PAGESIZE, flags=MAP_SHARED, prot=PROT_READ, offset=page)`,
     and reads aligned 32-bit words through `memoryview(map).cast("I")`. This
     is the method of `docs/m3-03-am62p/devmem-readonly.py` and
     `gobit-mmap-sample.py` (used read-only on the DSS register page on
     2026-12-11, `CONFIG_STRICT_DEVMEM=y`, `IO_STRICT_DEVMEM` unset), in one
     process instead of one per read. The program is inline in the script;
     nothing is copied to the board.
- Never writes a register, never installs anything, creates no file (the
  read tool's stderr is discarded). The host test fails if the script's text
  contains `O_RDWR`, `O_WRONLY`, `O_CREAT`, a writable mmap protection or a
  writable mmap access mode.
- `/dev/mem` is `root:kmem` 0640 on the Torizon image (observed 2026-12-11):
  run the script under `sudo -n`. `sudo` drops the caller's environment; pass
  overrides through `sudo -n env NAME=value ... sh -s`.
- No route's tool (`REGDUMP SKIP: none of devmem, devmem2 or python3 found`),
  an unreadable path, or a failing first read (`VP0 CONTROL`): prints one
  `REGDUMP SKIP: <reason>` line and exits 0, with nothing before it (the
  python3 route collects its output before printing).
- A later failing read becomes a `# LABEL: read failed` line; the exit status
  stays 0. If the python3 process dies part way (for example `SIGBUS` on an
  address with nothing behind it), every line it did not print becomes
  `# LABEL: read failed`; a bus error at the very first read is a SKIP.
- Names: VP0/VP1 = vp1/vp2, OVR0/OVR1 = ovr1/ovr2 (layers 0 and 1),
  VID0 = vidl1, VID1 = vid.

### Environment

| Variable | Default | Meaning |
|---|---|---|
| `DSS_BASE_*`, `DSS_OFF_*` | the tables below | Base and offset of every line. |
| `DSS_REGDUMP_FORCE_ROUTE` | (unset: devmem, devmem2, python3 in order) | `devmem`, `devmem2` or `python3`: use only that route; SKIP if its tool is missing. Meant for the host test (to exercise the fallback on a host that has `devmem`). |
| `DSS_DEVMEM_PATH` | `/dev/mem` | **For host tests only.** The python3 route opens and maps this path instead of `/dev/mem`, so a sparse regular file with fake registers can stand in. The devmem and devmem2 routes only use it for the readability check; those tools always read `/dev/mem`. |

**Bases on the Verdin AM62P.** The default bases are the first DSS instance
(`dss0` in the device tree). Linux drives the second instance on that board:
with the defaults the first read ended in a bus error on 2026-12-11 (observed,
`docs/m3-03-am62p-report-2026-12-11.md`). Set each `DSS_BASE_*` to its default
plus `0x20000` (the regions `/proc/iomem` listed that day).

### Output lines (37 register lines)

In this order:

```
VP0 CONTROL, VP0 SIZE_SCREEN, VP0 IRQSTATUS, VP1 CONTROL, VP1 SIZE_SCREEN,
VP1 IRQSTATUS, COMMON IRQSTATUS_RAW,
VIDn ATTRIBUTES, POSITION, SIZE, GLOBAL_ALPHA, PICTURE_SIZE, FIRH, FIRV,
     PIXEL_INC, ROW_INC, ACCU_H0, ACCU_V0          (n = 0, then 1)
OVRn.L0 ATTRIBUTES, OVRn.L1 ATTRIBUTES, OVRn DEFAULT_COLOR,
     OVRn DEFAULT_COLOR2                           (n = 0, then 1)
```

Each is `LABEL = 0x%08x` or `# LABEL: read failed`. Comment lines start with
`#`.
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

#### Lines added 2026-12-16 (scaler, increments, default colour, raw IRQ)

Checked 2026-12-16 against TDX-6.6 (`6518833b0f3c`, primary) and v6.12
(`adc218676eef`), both in the table above, fetched sparse
(`drivers/gpu/drm/tidss/` only) into the machine's dependency cache. All
offsets have the same value and the same `tidss_dispc_regs.h` line in both
trees. **read from source**; none of these registers has been read on a board.

| Script line | Register (`tidss_dispc_regs.h` line) | Offset (variable) | Who writes it, TDX-6.6 `tidss_dispc.c` (v6.12) |
|---|---|---|---|
| `VIDn PICTURE_SIZE` | `DISPC_VID_PICTURE_SIZE` (143) | `0x20c` (`OFF_VID_PICTURE_SIZE`) | `dispc_plane_setup`, `(in_w - 1) \| (in_h - 1) << 16` after decimation, every plane: `:2260` (`:2115`) |
| `VIDn FIRH` | `DISPC_VID_FIRH` (114) | `0x5c` (`OFF_VID_FIRH`) | `dispc_vid_set_scaling`, `fir_xinc` = `0x200000 * in / out` (`dispc_calc_fir_inc`, `:1785`), only if the plane scales horizontally: `:2069` (`:1924`) |
| `VIDn FIRV` | `DISPC_VID_FIRV` (116) | `0x64` (`OFF_VID_FIRV`) | same, `fir_yinc`, vertical: `:2076` (`:1931`) |
| `VIDn PIXEL_INC` | `DISPC_VID_PIXEL_INC` (144) | `0x210` (`OFF_VID_PIXEL_INC`) | `dispc_plane_setup`, `pixinc(xinc, cpp)` (`:2156`), every plane: `:2265`/`:2268` (`:2120`/`:2123`) |
| `VIDn ROW_INC` | `DISPC_VID_ROW_INC` (147) | `0x21c` (`OFF_VID_ROW_INC`) | `dispc_plane_setup`, `pixinc(1 + yinc * fb_width - xinc * in_w, cpp)`, every plane: `:2271` (`:2126`) |
| `VIDn ACCU_H0` | `DISPC_VID_ACCUH_0` (96) | `0x00` (`OFF_VID_ACCU_H0`) | **nobody**: no `DISPC_VID_ACCU*` name appears in `tidss_dispc.c` of either tree |
| `VIDn ACCU_V0` | `DISPC_VID_ACCUV_0` (100) | `0x10` (`OFF_VID_ACCU_V0`) | **nobody**, as above |
| `OVRn DEFAULT_COLOR` | `DISPC_OVR_DEFAULT_COLOR` (169) | `0x08` (`OFF_OVR_DEFAULT_COLOR`) | `dispc_vp_set_default_color`, bits 31:0 of the ARGB12121212 value: `:1330-1341` (`:1206-1217`) |
| `OVRn DEFAULT_COLOR2` | `DISPC_OVR_DEFAULT_COLOR2` (170) | `0x0c` (`OFF_OVR_DEFAULT_COLOR2`) | same, bits 47:32 (`(v >> 32) & 0xffff`) |
| `COMMON IRQSTATUS_RAW` | `DISPC_IRQSTATUS_RAW` (61, `REG()` through the common table) | common `0x28` (`OFF_COMMON_IRQSTATUS_RAW`), `tidss_am65x_common_regs` `:117` (`:117`) | **nobody**: tidss neither reads nor writes it |

Notes, **read from source** unless marked:

- **Lite plane (VID0 = vidl1).** `dispc_vid_calc_scaling` returns before the
  scaler set-up for a lite plane (TDX-6.6 `:1902`, v6.12 `:1758`) and
  `dispc_plane_setup` calls `dispc_vid_set_scaling` only `if (!lite)` (TDX-6.6
  `:2296`, v6.12 `:2151`). So `VID0 FIRH` and `VID0 FIRV` are **not written by
  tidss**; `VID0 PICTURE_SIZE`, `PIXEL_INC` and `ROW_INC` are. Whether vidl1
  has these registers at all: not settled by these sources (the TRM was not
  read); **inferred** that a read returns a reset value or 0.
- **Scaling enables and taps** are bits of `VIDn ATTRIBUTES`, written by
  `dispc_vid_set_scaling` (TDX-6.6 `:2030-2048`): bit 7 horizontal resize,
  bit 8 vertical resize, bit 21 vertical 5 taps (set when `in_w` is at most
  the 5-tap line width, TDX-6.6 `:1904-1914`). FIRH/FIRV are written only for
  an axis that scales, so with that axis' resize bit clear they hold a stale
  value.
- **FIRH2 / FIRV2** (`0x60` / `0x68`, lines 115 / 117) are written only for
  YUV formats (TDX-6.6 `:2051-2065`, v6.12 `:1906-1918`), so for the RGB
  framebuffers of the planned cases they are not written by tidss and the
  script does not read them (`VIDn FIRH2` / `VIDn FIRV2` lines do not exist).
- **ACCU.** The source names are `DISPC_VID_ACCUH_0`, `_1`, `ACCUH2_0`, `_1`,
  `ACCUV_0`, `_1`, `ACCUV2_0`, `_1` (lines 96-103); the script reads only
  `ACCUH_0` (`ACCU_H0`) and `ACCUV_0` (`ACCU_V0`). tidss writes none of them,
  so they hold the reset value or what other firmware wrote (**inferred**).
- **Default colour.** `dispc_vp_setup` always passes `0` (TDX-6.6 `:2951`,
  v6.12 `:2661`), so under Linux tidss both registers should read 0
  (**inferred**; not observed).
- **No raw VP IRQ status register.** Neither tree has a per-VP raw status
  (no `DISPC_VP_IRQSTATUS_RAW`); `VPn IRQSTATUS` (`0x7c + 4n`) is the masked
  per-VP status tidss reads and clears. So there is **no `VPn IRQSTATUS_RAW`
  line**. The only raw status in the source is the top-level
  `DISPC_IRQSTATUS_RAW` of the common region, read as `COMMON IRQSTATUS_RAW`.
  Its bit layout is not in tidss (the driver only reads and clears the
  non-raw `DISPC_IRQSTATUS`, `0x2c`, TDX-6.6 `:797`, `:917-920`); decoding it
  needs the TRM. The label starts with `COMMON`, so the current
  `am62p-dss-regs.py` (`REG_RE`: `VP`, `VID`, `OVR`) ignores the line.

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
`DISPC_VID_K2G_POSITION` (`0x214`). The line is kept so the output keeps the
lines the parser expects (18 until 2026-12-16, 37 since); its value is not meaningful on AM62P. The plane
position is in the `OVR ATTRIBUTES` lines. Compare with the TRM before
relying on a value: the TRM was not read for this check.

The environment variables `DSS_BASE_*` and `DSS_OFF_*` override the bases
and offsets without editing the script.

Caveats: a read may return the shadow or the work copy
(`am62p-dss-gobit-source.md`: not established). Reading `/dev/mem` while
Linux's tidss or the R5F owns the DSS only observes; whether the kernel
allows `/dev/mem` access to this range (`STRICT_DEVMEM`) depends on the board.
On the Verdin AM62P Torizon image a read-only mmap of the DSS register page
worked with `CONFIG_STRICT_DEVMEM=y` and `IO_STRICT_DEVMEM` unset (observed
2026-12-11, `docs/m3-03-am62p-report-2026-12-11.md`).
