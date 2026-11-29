# i.MX95 SM ownership tables: Verdin iMX95 vs NXP mx95evk

Run date: 2026-11-29. Tags: **read from source**, **inferred**, **observed**.
No board was accessed. This document records a fetch failure, not the
tables: `scripts/sm-cfg-owners.py` was **not run** on either config in this
item, so no ownership table below is a result.

## 1. Sources to fetch (pins)

| Config | URL | Commit | Tag |
|---|---|---|---|
| Toradex `configs/verdin-imx95.cfg` | `https://git.toradex.com/imx-sm-toradex.git` (fork of imx-sm), path `configs/verdin-imx95.cfg` | `9e5555333eb27c75dc670945443a13dfc2760f16` (the `SRCREV` in `imx-sm-toradex_1.0.0.bb`; record in [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.1) | read from source (the pin is taken from that record) |
| NXP `configs/mx95evk.cfg` | `https://github.com/nxp-imx/imx-sm` (raw: `https://raw.githubusercontent.com/nxp-imx/imx-sm/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/configs/mx95evk.cfg`) | `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` = tag `lf-6.6.52-2.2.2`, the tag [scripts/sm-cfg-owners-README.md](../scripts/sm-cfg-owners-README.md) names | read from source (the pin is taken from that README and the record) |

## 2. Why there are no tables (2026-11-29)

This node's tool permissions refused every command that could produce the
two files outside the repository, before any of them ran. Nothing reached a
server. Commands that failed (all refused with "requires approval"; none
produced a file):

```
git --git-dir=<deps>/imx-sm-toradex/.git show 9e5555333eb27c75dc670945443a13dfc2760f16:configs/verdin-imx95.cfg > <deps>/smo-cfg/verdin-imx95.cfg
git --git-dir=<deps>/imx-sm-af1e3702/.git show af1e37026c6ba19cdca98fd6e91494efd3e7b5ec:configs/mx95evk.cfg > <deps>/smo-cfg/mx95evk.cfg
curl -sSfL -o <deps>/smo-cfg/mx95evk.cfg https://raw.githubusercontent.com/nxp-imx/imx-sm/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/configs/mx95evk.cfg
```

`<deps>` is this machine's dependency cache for the project. It already holds
two clones of the two repositories (bare `.git` directories, nothing checked
out), so the files are one `git show` away on a node where that is allowed.
Whether those clones contain the two pinned commits was not checked,
because that check (`git cat-file`) was refused too.

## 3. Commands to run (not run)

```
git --git-dir=<deps>/imx-sm-toradex/.git show 9e5555333eb27c75dc670945443a13dfc2760f16:configs/verdin-imx95.cfg > $TMPDIR/verdin-imx95.cfg
git --git-dir=<deps>/imx-sm-af1e3702/.git show af1e37026c6ba19cdca98fd6e91494efd3e7b5ec:configs/mx95evk.cfg > $TMPDIR/mx95evk.cfg
python3 -I scripts/sm-cfg-owners.py $TMPDIR/verdin-imx95.cfg
python3 -I scripts/sm-cfg-owners.py $TMPDIR/mx95evk.cfg
```

Then trim each output to the display rows (DC, DC0, DC1, `DC_*`,
`BLK_CTRL_DISPLAYMIX`, LVDS, MIPI_DSI, MIPI_PHY, `CLOCK_DISP*PIX`, `LDB_PLL`,
`VIDEO_PLL1`) and the M7 rows (`CPU_M7P`, `M7P`, `PD_M7`, `LMM_1`,
`IRQSTEER_M7`, the M7 MUs), grouped by LM, with LM1 "M7" and LM2 "AP" first.

Caveat to keep when it is run: the script does not follow `include` lines
(see its README, "What it does not do"). Any include that matters for a
display or M7 row (for example `devices/MIMX95/configtool/displaymix.cfg`)
must be read by hand, and the result tagged read from source.

## 4. What the existing record already says

These statements are copied from [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)
§9.2-§9.5 and are not re-derived here; they are the expected content of the
tables, to be confirmed or contradicted when the script is run.

- Diff of `mx95evk.cfg` against `verdin-imx95.cfg`, both at fork commit
  `9e5555333eb27c75dc670945443a13dfc2760f16`: 24 insertions, 21 deletions,
  none touching a `DC*`, `LVDS`, `MIPI_*`, `BLK_CTRL_DISPLAYMIX`, display
  clock, PLL, `CPU_M7P`, `M7P` or `LMM_*` line (read from source, as recorded
  there). NXP's file at `af1e3702` was not diffed against the fork's copy.
- LM1 "M7" owns `M7P`, `CPU_M7P`, `PD_M7`, `IRQSTEER_M7` and has no display
  line; LM2's non-secure agent (Linux) owns the DPU, DISPLAYMIX block control,
  LVDS, DSI and PHY, VIDEO_PLL1, and holds `LMM_1 NOTIFY` only (read from
  source, as recorded there).

## 5. Conclusion

The ownership model of §9.5 is neither confirmed nor contradicted by this
item: the tables were not produced. §9.5 stands as recorded (display with the
AP non-secure LM, remoteproc start of the M7 denied), tagged there as read
from source for the cfg lines and inferred for the generated permissions.
Re-run section 3 on a node where `git show` of the clones, or a fetch of the
two files, is permitted, and replace this section with the tables.
