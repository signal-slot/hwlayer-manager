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

The offset of each register inside its region is read from the kernel source
`drivers/gpu/drm/tidss/tidss_dispc_regs.h` at tag v6.6, not observed on
hardware: VP CONTROL 0x04, SIZE_SCREEN 0x50; VID ATTRIBUTES 0x20, GLOBAL_ALPHA
0x1fc, SIZE 0x220; OVR ATTRIBUTES 0x20 plus 4 per layer (each named after its
define in the script). v6.6 has no `DISPC_VID_POSITION` for AM62P: the POSITION
line reads `DISPC_VID_K2G_POSITION` (0x214, a K2G define), so treat it as
undecoded. The environment variables `DSS_BASE_*` and `DSS_OFF_*` override all
of these without editing the script.

Caveats: a read may return the shadow or the work copy
(`am62p-dss-gobit-source.md`: not established). Reading `/dev/mem` while
Linux's tidss or the R5F owns the DSS only observes; whether the kernel
allows `/dev/mem` access to this range (`STRICT_DEVMEM`) depends on the board.
