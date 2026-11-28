# sm-cfg-owners.py

Lists, per logical machine (LM), who owns the display and M7 resources named
in an NXP imx-sm `.cfg` file. It reads the syntax of `configs/mx95evk.cfg` in
<https://github.com/nxp-imx/imx-sm> at tag `lf-6.6.52-2.2.2`
(`sm/doc/config.md` describes it; [docs/imx95-verdin-sm-config.md](../docs/imx95-verdin-sm-config.md)
summarises it). Python 3, standard library only. It only reads one file and
never touches a board.

## Usage

```
python3 -I scripts/sm-cfg-owners.py FILE.cfg
```

### Exit codes

| code | meaning |
|---|---|
| 0 | table written |
| 1 | file unreadable, not UTF-8, or no `LM<n> name=...` line (not an imx-sm cfg) |
| 2 | usage error: not exactly one argument, or an argument starting with `-` |

## Output

Plain text, two tables.

- **LMs**: LM id, `name`, `did`, `boot` order, and the other LM flags
  (`default`, `skip=`, `rpc=`, `safe=`).
- **Resources**: one row per watched resource and per place it appears:
  group, resource, owning LM, SCMI agent, access. The agent is the last
  `SCMI_AGENTn name=...` line seen before the resource line inside that LM
  (an LM can hold several, for example secure and non-secure A55 agents); `-`
  if none came before it. The access is the permission word as written
  (`OWNER`, `ALL`, `NOTIFY`, ...) with the `perm=`/`api=` it expanded to at
  that point of the file, plus `start=`/`stop=` options. Identical
  `msel=` variants are merged and shown as `[msel ...]`. A resource with no
  line in any LM shows `no entry in any LM`.

The watched names are the `RESOURCES` list at the top of the script: DPU
(`DC`, `DC0`, `DC1`, `DC_*`), blk-ctrl, `LVDS`, DSI, display/camera/LVDS power
domains, display, LDB and video PLL clocks, and `CPU_M7P`, `CPU_M7`, `M7P`,
`PD_M7`, `LMM_1`, `IRQSTEER_M7`. Add a `(group, name)` tuple to extend it.

## Test

```
sh scripts/sm-cfg-owners.test.sh
```

Uses `scripts/testdata/sm-cfg-owners/synthetic.cfg`, a small cfg written for
the test (provenance: synthetic, not copied from NXP or Toradex), compares the
output with `expected.txt`, and checks the three exit codes.

## What it does not do

- It does not follow `include` lines, so resources defined only in an included
  file (for example `devices/MIMX95/configtool/*.cfg`) are not listed.
- It does not evaluate the SM's resolution of overlapping memory or
  permission rules, TRDC settings, `config_scmi.h` tables (the SCMI clock and
  power-domain permission tables) or any board code. A `no entry` row means
  the name does not appear in the file, not that the SM denies it.
- It lists the file's text. For a given board, the result is the cfg's
  content, not a live observation; tag it accordingly when quoting it.
- It does not fetch any cfg. Unknown resource names are ignored.
