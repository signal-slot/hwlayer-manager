# i.MX95 SM ownership tables: Verdin iMX95 vs mx95evk

Run date: 2026-11-29. Every finding below is **read from source** (the two
`.cfg` files and the two include files named, at the commits named, read
through `git show` from local clones; no board was accessed), except lines
tagged **inferred**.

## 1. Sources

| Config | URL | Commit | Tag |
|---|---|---|---|
| Toradex `configs/verdin-imx95.cfg` (1025 lines) | `https://git.toradex.com/imx-sm-toradex.git`, path `configs/verdin-imx95.cfg` | `9e5555333eb27c75dc670945443a13dfc2760f16` (the `SRCREV` of `imx-sm-toradex_1.0.0.bb`; [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.1) | read from source |
| The fork's own `configs/mx95evk.cfg` (1022 lines), the EVK stand-in used below | same repository and commit | `9e5555333eb27c75dc670945443a13dfc2760f16` | read from source |
| Included files read by hand: `devices/MIMX95/configtool/device.cfg`, `displaymix.cfg`, `m7mix.cfg` | same repository and commit | `9e5555333eb27c75dc670945443a13dfc2760f16` | read from source |

**Deviation.** The item asked for NXP's `configs/mx95evk.cfg` at
`https://github.com/nxp-imx/imx-sm`, commit
`af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` (tag `lf-6.6.52-2.2.2`, the pin
[scripts/sm-cfg-owners-README.md](../scripts/sm-cfg-owners-README.md) names).
On this node, on 2026-11-29, these were refused ("requires approval") before
running, so that file was **not** read:

```
git --git-dir=<deps>/imx-sm-af1e3702/.git cat-file -t af1e37026c6ba19cdca98fd6e91494efd3e7b5ec
git --git-dir=<deps>/imx-sm-af1e3702/.git show af1e37026c6ba19cdca98fd6e91494efd3e7b5ec:configs/mx95evk.cfg
git -C <deps>/imx-sm-af1e3702 show af1e37026c6ba19cdca98fd6e91494efd3e7b5ec:configs/mx95evk.cfg
curl -sSfL https://raw.githubusercontent.com/nxp-imx/imx-sm/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/configs/mx95evk.cfg
```

The "EVK" column below is therefore the copy of `mx95evk.cfg` that sits in the
Toradex fork at the Verdin pin. Whether it equals NXP's file at `af1e3702` is
not known (it has 1022 lines; the record says `af1e3702`'s has 1019).

## 2. Commands

`<deps>` is the project dependency cache; the files stayed outside the
repository.

```
git --git-dir=<deps>/imx-sm-toradex/.git show 9e5555333eb27c75dc670945443a13dfc2760f16:configs/verdin-imx95.cfg > <deps>/smo-cfg/verdin-imx95.cfg
git --git-dir=<deps>/imx-sm-toradex/.git show 9e5555333eb27c75dc670945443a13dfc2760f16:configs/mx95evk.cfg      > <deps>/smo-cfg/mx95evk-fork.cfg
python3 -I scripts/sm-cfg-owners.py <deps>/smo-cfg/verdin-imx95.cfg
python3 -I scripts/sm-cfg-owners.py <deps>/smo-cfg/mx95evk-fork.cfg
```

## 3. Output, trimmed (read from source)

Logical machines, identical in both configs:

| LM | name | DID | boot | flags |
|---|---|---|---|---|
| LM0 | SM | 2 | 1 | `rpc=none safe=feenv` |
| LM1 | M7 | 4 | 2 | `rpc=scmi skip=1 safe=seenv` |
| LM2 | AP | 3 | 3 | `rpc=scmi skip=1 default` |

Resources, Verdin (`verdin-imx95.cfg`). The `mx95evk.cfg` fork copy gives the
same rows (§4). Rows `DC_2DBLIT`, `DC_BLITINT`, `DC_CMDSEQ`, `DC_DISPENG`,
`DC_DISPENG_INT`, `DC_FL0`, `DC_FL1`, `DC_INT_CTL`, `DC_PIXENGINE`, `DC_XPC`,
`DC_YUV0`..`DC_YUV3` are the same as `DC0`: LM2, AP-NS, `OWNER`.

| Group | Resource | LM | Agent | Access |
|---|---|---|---|---|
| dpu | `DC`, `DC0`, `DC1` and the 14 `DC_*` sub-blocks above | LM2 | AP-NS | OWNER |
| blk-ctrl | `BLK_CTRL_DISPLAYMIX` | LM2 | AP-NS | OWNER |
| ldb/lvds | `LVDS` | LM2 | AP-NS | OWNER |
| ldb/lvds | `LDB`, `LVDS_PHY` | none | — | no entry in any LM |
| dsi | `MIPI_DSI`, `MIPI_PHY` | LM2 | AP-NS | OWNER |
| power | `PD_DISPLAY`, `PD_LVDS`, `PERF_DISP` | none | — | no entry (see §5) |
| clock | `CLOCK_DISP1PIX`, `CLOCK_DISP2PIX`, `CLOCK_DISP3PIX` | LM2 | AP-NS | ALL |
| clock | `LDB_PLL` | LM2 | AP-NS | ALL |
| clock | `VIDEO_PLL1` | LM2 | AP-NS | OWNER |
| clock | `VIDEO_PLL2`, `CLOCK_LDB` | none | — | no entry |
| clock | `CLK_DISPAPB`, `CLK_DISPAXI`, `CLK_DISPOCRAM` | LM0 (SM) | — | ALL |
| m7 | `M7P` | LM1 | M7 | OWNER |
| m7 | `CPU_M7P` | LM1 | — | `start=2 stop=1 [msel 0,1,2]` |
| m7 | `PD_M7` | LM1 | — / M7 | `start=1 stop=2 [msel 0,1,2]`; `test` for the M7 agent |
| m7 | `IRQSTEER_M7` | LM1 | M7 | OWNER |
| m7 | `LMM_1` | LM2 | AP-NS | NOTIFY |
| m7 | `CPU_M7` | none | — | no entry |

`CPU_M7P` has no row in LM2, so neither AP-S nor AP-NS lists it. The M7's
MU rows and `LPUART3` are not on the script's watch list; they are in
[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4 and were not
re-read here.

## 4. Diff, Verdin vs EVK (fork copy)

`diff` of the two script outputs: **empty**. The script's tables for
`verdin-imx95.cfg` and the fork's `mx95evk.cfg` are identical, for the
display rows and the M7 rows. Differences between the two files (GPIO, CAN,
UART pin access, RTC, watchdog action; see §9.2 of the record) do not touch a
watched resource. This compares two files at one fork commit; it does not
compare against NXP's `mx95evk.cfg` at `af1e3702` (§1).

## 5. Includes (the script does not follow `include` lines)

`verdin-imx95.cfg` has one include (line 38), `devices/MIMX95/configtool/device.cfg`,
which includes `displaymix.cfg` (line 41) and `m7mix.cfg` (line 44) among
others. Read by hand at the pin:

- `displaymix.cfg` lists, as resources, `DC` with `PD_DISPLAY, PD_CAMERA,
  PERF_DISP, ...`, every `DC_*`, `DC0`, `DC1`, `BLK_CTRL_DISPLAYMIX`, `LVDS`
  and `GPV_DISPLAY`, each with `PD_DISPLAY`. So the display power domain and
  performance level are bundled into whichever LM owns `DC`, `LVDS` and the
  others: LM2 (AP-NS) here. This is why `PD_DISPLAY` and `PERF_DISP` show "no
  entry" in §3. That the SM grants rights over a bundled domain to the owner
  of the resource is inferred from the file layout, not from a read of the SM
  code.
- `m7mix.cfg` defines `M7P: PD_M7, CLK_M7SYSTICK, PERF_M7, CPU_M7P, ...`, so
  `CPU_M7P` and `PD_M7` follow `M7P`, which LM1 owns. It also sets the
  `M7MIX` memory region as `perm=none` for domains 2-12.
- `MIPI_DSI` and `MIPI_PHY` do not appear in `displaymix.cfg`. Which of the
  other fourteen files `device.cfg` includes defines them was not read, so
  their power-domain bundling is not checked; only their main-file lines were
  used.

## 6. Conclusion, against §9.5 of the record

This agrees with §9.5 of [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)
and does not contradict it; that doc is unchanged.

- **Display.** All display rows (DPU and sub-blocks, DISPLAYMIX block control,
  LVDS, DSI and PHY, pixel clocks, `LDB_PLL`, `VIDEO_PLL1`) belong to LM2's
  non-secure agent (Linux). LM1 (M7) has no display row. The display bus
  clocks stay with LM0 (read from source).
- **M7.** LM1 owns `M7P`, and through the include `CPU_M7P` and `PD_M7`.
  LM2 has only `LMM_1 NOTIFY`, no `CPU_M7P`. Under the SM checks recorded in
  §9.4 (`CpuStart` needs `EXCLUSIVE`, `LmmBoot` needs `PRIV`), a Linux start
  of the M7 would be denied (the denial is inferred from those source
  checks; not observed).
- **Verdin vs EVK.** No display or M7 difference between the two files at this
  commit. A difference from NXP's file at `af1e3702` is not excluded (§1).
