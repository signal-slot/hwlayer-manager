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

| Register | Offset |
|---|---|
| `DISPC_VP_CONTROL` | `0x04` |
| `DISPC_VP_SIZE_SCREEN` | `0x50` |
| `DISPC_VID_ATTRIBUTES` | `0x20` |
| `DISPC_VID_GLOBAL_ALPHA` | `0x1fc` |
| `DISPC_VID_SIZE` | `0x220` |
| `DISPC_VID_K2G_POSITION` (the `VID POSITION` line) | `0x214` |
| `DISPC_OVR_ATTRIBUTES(n)` | `0x20` + 4 per layer `n` |

**These values are read from source, not observed on a board.** Compare
them with the TRM before relying on a value.

`VID POSITION`: `v6.6` has no AM62P `VID_POSITION`, only the K2G
`DISPC_VID_K2G_POSITION` (`0x214`). The line is kept so the output keeps
its 16 lines for the parser; its value is not meaningful on AM62P. The
plane position is in the `OVR ATTRIBUTES` lines.

The environment variables `DSS_BASE_*` and `DSS_OFF_*` override the bases
and offsets without editing the script.

Caveats: a read may return the shadow or the work copy
(`am62p-dss-gobit-source.md`: not established). Reading `/dev/mem` while
Linux's tidss or the R5F owns the DSS only observes; whether the kernel
allows `/dev/mem` access to this range (`STRICT_DEVMEM`) depends on the board.
