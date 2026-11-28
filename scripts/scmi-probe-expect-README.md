# scripts/scmi-probe-expect.py

Turns the console log of the M7 SCMI ownership probe
([tests/board/imx95_m7_scmi_probe](../tests/board/imx95_m7_scmi_probe/README.md))
into a verdict. It reads a captured log (UART or rpmsg) and runs nothing on a
board. It exists for the later board item that runs the probe.

Status (2026-11-29): host-tested on **synthetic** fixtures only. The probe has
not run on any board, so no verdict from real hardware exists.

```sh
python3 -I scripts/scmi-probe-expect.py LOG [--expect mx95evk|any]
sh scripts/scmi-probe-expect.test.sh
```

## Input: the lines the probe prints

Format taken from `tests/board/imx95_m7_scmi_probe/src/main.c`:

| Line | Source |
|---|---|
| `hwlm-imx95-m7-scmi-probe: read-only SCMI queries, ...` (header) | `main.c:336` |
| `SCMI <proto> id=<n> name=<name> result=<ok\|denied\|not_found\|err=<code>> value=<...>` | `main.c:138` (`line()`) |
| `SCMI-PROBE SUMMARY queries= ok= denied= not_found= err= clocks= power_domains=` | `main.c:344` |
| `hwlm-imx95-m7-scmi-probe: done` | `main.c:349` |

`clock.permissions` carries `state=`, `parent=`, `rate=` bits (`main.c:286`,
bit layout `main.c:246-248`); `power.state` ends in `(on)`, `(off)` or
`(other)` (`main.c:327`). Clock IDs and names are the 16 clocks and two power
domains of `main.c:54-86`, as in
[docs/imx95-dpu-scmi-ids.md](../docs/imx95-dpu-scmi-ids.md); the SCMI
permission model is in [docs/imx95-m7-scmi.md](../docs/imx95-m7-scmi.md).
Text before a line (timestamps, rpmsg prefixes) is ignored; a new header
line starts a new run and the last run is used.

## Output

One line per resource (16 clocks, then 2 power domains):

```
SCMIP: clock id=75 name=DISPAPB status=ok access=none
SCMIP: power id=13 name=DISPLAY status=ok access=on
```

- `status`: the result of `clock.permissions` (clocks) or `power.state`
  (power domains): `ok`, `denied`, `not_found`, `err=<n>`, or `missing`.
- `access` (clocks): `exclusive` (state and rate or parent), `partial`,
  `set` (state only), `none`, or `-` when the query did not succeed.
  Power domains: `on`, `off` or `-` (the SM gives no permission there).

Then optional `SCMIP: note=...` lines and the final line
`SCMIP: verdict=<m7-owns|linux-owns|denied|incomplete>`.

## Verdict (the script's own rule; inferred, not a source claim)

Decided on the core clocks 38 `LDBPLL`, 75 `DISPAPB`, 76 `DISPAXI`,
80 `DISP1PIX`:

- `incomplete`: no header, SUMMARY or done line; SUMMARY `queries` differs
  from the number of `SCMI` lines or its counts do not add up; a
  `clock.permissions` line is missing for any of the 16 clocks or a
  `power.state` line for either domain. Empty, truncated or garbage logs
  land here. It never passes.
- `m7-owns`: all core clocks answered with `exclusive`.
- `denied`: no core clock grants the M7 anything and a core permission query
  was refused or failed, or the display shows no sign of use; also any
  partial grant (with a note).
- `linux-owns`: the SM answered all core permission queries, the M7 has no
  permission on them, and `DISPLAY` is on or a core clock is enabled.

## Exit status

`0` result accepted; `1` expectation not met, or verdict `incomplete`
(also without `--expect`); `2` usage error or unreadable log.

`--expect mx95evk`: NXP's `mx95evk` configuration is **inferred** to give the
M7 agent no display permission, so `denied` or `linux-owns` pass and
`m7-owns` fails. `--expect any`: any verdict except `incomplete` passes.

## Fixtures

`testdata/scmi-probe-expect/*.log` are invented in the probe's format and
hold no board identifiers; `make-fixtures.py` regenerates them. They cover a
full refused log, an all-`none` log, a granted log, a truncated log, an empty
log and garbage.
