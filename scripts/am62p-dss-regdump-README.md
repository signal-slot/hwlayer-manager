# am62p-dss-regdump

Board-side, **read-only** collector of the AM62P DSS video-port and plane
registers, in the `regdump` line format of `scripts/am62p-dss-regs.py`
(see `am62p-dss-regs-README.md`). Only this format can show the GO bit.

**Not run on a board.** It has only been tested on the host with a fake
`devmem`. No value it prints has been observed on hardware.

```
ssh <board> sh -s < scripts/am62p-dss-regdump.sh > dss-regs.txt
python3 -I scripts/am62p-dss-regs.py dss-regs.txt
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

Region bases (DSS0 at `0x30200000`: vidl1 +0x2000, vid +0x6000, ovr1 +0x7000,
ovr2 +0x8000, vp1 +0xa000, vp2 +0xb000) come from `docs/am62p-dss-source.md`
(device tree `k3-am62p-main.dtsi:1188-1197`, `tidss_dispc.c:276-286`). The GO
bit is `DISPC_VP_CONTROL` bit 5 (`docs/am62p-dss-gobit-source.md`).

**The offsets of each register inside its region** are those of the script,
read from `drivers/gpu/drm/tidss/tidss_dispc_regs.h` at Linux tag `v6.6`
(`tidss_dispc_regs.h @ v6.6`), the same major version as the 6.6.163 Toradex
tree the block bases come from. Not checked: the vendor tree's own copy of the
header, and the AM62P feature-table bases rest on an earlier study
(`tidss_dispc.c` was not re-read).

Offset sources (**read from source**): Linux `torvalds/linux` tag `v6.6`
(commit `ffc253263a1375a65fa6c9f62a893e9767fbebfa`) and tag `v6.12` (commit
`adc218676eef25575469234709c2d87185ca223a`); `tidss_dispc_regs.h` is
byte-identical in both. Paths are under `drivers/gpu/drm/tidss/`. All offsets
below were checked on 2026-12-09 and match what the script had.

| Register (script line) | Offset | Source (`tidss_dispc_regs.h`, same line at v6.6 and v6.12) |
|---|---|---|
| `DISPC_VP_CONTROL` (`VPn CONTROL`; GO = bit 5) | `0x04` | line 180; GO bit: `tidss_dispc.c:1155-1164` @ v6.12 (`VP_REG_GET(..., DISPC_VP_CONTROL, 5, 5)`) |
| `DISPC_VP_SIZE_SCREEN` | `0x50` | line 192 |
| `DISPC_VP_IRQSTATUS(n)` (`VPn IRQSTATUS`, new) | common region `0x7c` + 4 per VP | macro line 68 (`REG(DISPC_VP_IRQSTATUS) + n*4`); value `tidss_am65x_common_regs[DISPC_VP_IRQSTATUS_OFF] = 0x7c`, `tidss_dispc.c:124` @ v6.12 (the table `dispc_am625_feats` uses, `tidss_dispc.c:303`) |
| `DISPC_VID_ATTRIBUTES` | `0x20` | line 104 |
| `DISPC_VID_GLOBAL_ALPHA` | `0x1fc` | line 139 |
| `DISPC_VID_SIZE` | `0x220` | line 148 |
| `DISPC_VID_K2G_POSITION` (the `VID POSITION` line) | `0x214` | line 145 (marked K2G) |
| `DISPC_OVR_ATTRIBUTES(n)` | `0x20` + 4 per layer `n` | line 175 |

`VPn IRQSTATUS` is read at the **common** region (`DSS_BASE_COMMON`, default
`0x30200000`), not the VP region, and is read only; the driver clears it by
writing, the script never does. Its bit meanings are not decoded by
`am62p-dss-regs.py` (it parses the line and ignores it).

Region bases: `0x30200000` and the region offsets come from
`docs/am62p-dss-source.md` line 37 (device tree, TDX tree). **Not verified
here**: the Toradex tree itself (`9764efd3...`, 6.6.163) could not be fetched
in this session, so that AM62P (`dispc_am62p51_feats`, absent from mainline
v6.12) uses the same `tidss_am65x_common_regs` table as `dispc_am625_feats`
is **inferred**, not read. The region bases and the cited line `tidss_dispc.c:276-286`
(which in v6.12 is `dispc_am625_feats` scaling data, not a region table) were
not re-derived from a device tree. Compare with the TRM before relying on a
value.

**These values are read from source, not observed on a board.**

`VID POSITION`: `v6.6` has no AM62P `VID_POSITION`, only the K2G
`DISPC_VID_K2G_POSITION` (`0x214`). The line is kept so the output keeps
its 18 lines for the parser; its value is not meaningful on AM62P. The
plane position is in the `OVR ATTRIBUTES` lines.

The environment variables `DSS_BASE_*` and `DSS_OFF_*` override the bases
and offsets without editing the script.

Caveats: a read may return the shadow or the work copy
(`am62p-dss-gobit-source.md`: not established). Reading `/dev/mem` while
Linux's tidss or the R5F owns the DSS only observes; whether the kernel
allows `/dev/mem` access to this range (`STRICT_DEVMEM`) depends on the board.
