# M2 i.MX95 board report: template

Fill-in template for the report of an M2 board run. M2 means Zephyr on the
Cortex-M7 of a Verdin iMX95 doing DPU scanout and VSYNC/latch reporting, then
overlay, with a Linux vs Zephyr comparison of the same scene. Background is in
[imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md).

Rules for filling it in:

- Replace every `<angle-bracket text>` with the real content, or with
  "not done" and the reason.
- Every claim carries one of the three tags: observed, read from source,
  inferred.
- Every observation carries a date (YYYY-MM-DD).
- Every timing value is marked `measured <date>` or `not measured`.
- Board access details (addresses, host names, users, serial numbers, UART
  paths, credentials) never go into this file or its commit. Write "from the
  lease".
- Never claim parity from another SoC.

## Summary

<Two to five sentences: what was run, the overall verdict, the biggest blocker.
Tag each claim and give its date.>

## Environment

- Board: <board and carrier, panel; details from the lease>
- BSP image: <name and version>
- Kernel: <version>
- System Manager version: <SM version and how it was read, with date>
- Zephyr pin: <tag or commit>
- SDK: <name and version>
- App: <directory under tests/board/ and its commit>
- Repository commit: <commit>

## Ownership and boot flow

<Which core owns the DPU, LVDS/LDB, clocks, power domains and scanout memory.
How the M7 image was started (remoteproc, files under /tmp only). Tag each
statement.>

## Procedure

<Numbered steps actually run, with the commands or scripts from the
repository. Say which steps were skipped and why.>

## Results

| case | verdict (PASS/FAIL/SKIP) | evidence | date |
| --- | --- | --- | --- |
| <case id and name> | <PASS/FAIL/SKIP> | <log or file reference, tagged> | <YYYY-MM-DD> |

## Scanout

<Whether the M7 scanned out a framebuffer: buffer address and memory,
format, panel timing as used, what was seen. Tag and date. Timing values:
measured <date> or not measured.>

## VSYNC / latch

<How VSYNC and latch were reported: interrupt used, counts, period, late or
missed latches. Timing values: measured <date> or not measured.>

## Overlay

<Number of layers, blend mode, result. If not reached, write "not reached"
and point to Blockers.>

## Linux vs Zephyr comparison

<Same scene on both sides. Table of metrics with the Linux value, the Zephyr
value, the unit, and for each "measured <date>" or "not measured". Say how the
trace logs were produced.>

## Board restore checks

- Weston active: <observed, date, how checked>
- remoteproc state offline: <observed, date>
- No file written outside /tmp: <observed, date, how checked>
- No U-Boot environment or eMMC boot-area write: <observed, date, how checked>

## Blockers

<Each blocker: what, evidence (tagged and dated), what would unblock it.
Write "none" if none.>

## Evidence tags

<List of the evidence used, one line each, with its tag
(one of: observed, read from source, inferred), its date, and for source reads the
URL with a commit or tag.>
