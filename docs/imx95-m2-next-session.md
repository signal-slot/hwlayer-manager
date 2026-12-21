# Verdin iMX95: runbook for the next M2 board session

Written 2026-12-15 from the repository tip, with no device. **Nothing in this
file has been run. Every step is "not run".** It is a plan for one future board
session, not a result, and it claims no M2 hardware result.

The Verdin iMX95 has been powered off since 2026-12-10. The steps below need
it powered on again, with a lease for the board (ssh) and, for the UART route,
the serial resource.

Tags: **read from source** (a file of this repository, named in the line),
**inferred** (my deduction from them), **not run** (nothing here was executed).
There is no *observed* statement in this file; the only observed board facts it
quotes are dated and cited from their own documents.

Placeholders: `<board>` is the ssh destination, `<uart>` the serial device, `<repo>` this
repository, `<bd>` a build directory outside `/tmp` and outside the tracked
tree, `<date>` the session date. All of them come from the lease or the
session; **never write a real host name, address, user, serial path or
credential into a file or commit** (`scripts/check-no-board-secrets.sh`).

Sources used: [imx95-m7-runbook.md](imx95-m7-runbook.md),
[imx95-board.md](imx95-board.md) (board rules),
[imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) sections 7 and 8,
[imx95-m2-test-cases.md](imx95-m2-test-cases.md),
[open-issues.md](open-issues.md) (M2-01 to M2-12), the scripts
`scripts/imx95-m7-rproc.sh`, `imx95-m7-log.sh`, `imx95-m7-uart-capture.sh`,
`imx95-observe.sh`, `imx95-session.sh`, `imx95-m7-verdict.py` with their
READMEs, and the READMEs of `tests/board/imx95_m7`, `imx95_m7_scanout`,
`imx95_m7_latch`, `imx95_m7_overlay`, `tests/board/boards` and
`zephyr-drivers/imx95_ldb`.

## 0. Summary and what blocks what

| Step | What | Status | Blocked by |
|---|---|---|---|
| 1 | Gate: remoteproc, M2-08 | not run | check (c) is **no-go on the shipped SM** by the source reading; needs a recorded planner decision (G1) |
| 2 | M7 boot: `tests/board/imx95_m7` | not run | step 1 met; G2, G3, G4 |
| 3 | Scanout: `tests/board/imx95_m7_scanout` | not run | step 2; G5, G6, G7 |
| 4 | Latch: `tests/board/imx95_m7_latch` | not run | step 3; G5, G6, G7 |
| 5 | Overlay: `tests/board/imx95_m7_overlay` | not run | steps 3 and 4 (SoW 5.1 order) |

Order is fixed. A step that returns no-go, BLOCKED or FAIL ends the session
after its restore steps; do not go on to the next one (steps 3 to 5 each list
the earlier step as a precondition in
[imx95-m2-test-cases.md](imx95-m2-test-cases.md), read from source).

### Gaps that still block a step

| # | Gap | Blocks | Source |
|---|---|---|---|
| G1 | **Gate check (c) is closed as no-go on the shipped SM** by the Toradex `verdin-imx95.cfg` reading (neither AP-S nor AP-NS has `CPU_M7P`; `CpuStart`/`CpuStop` need `EXCLUSIVE`). The "no go" is read from source, and that the board runs that SM build is inferred (SM version 0x23e names no cfg). **The repository disagrees with itself on this:** [open-issues.md](open-issues.md) M2-08 (written 2026-11-28 in the row) still says `verdin-imx95.cfg` is *unread*, while feasibility sections 7 item 1 and 8 record the S12 reading at pin `9e5555333eb27c75dc670945443a13dfc2760f16` (2026-11-29). Read the cfg once more at the board's SM build before relying on either. A `start` attempt only tests the inferred denial, and **no planner decision accepting one attempt is recorded** | step 1 (all of it) | read from source: feasibility sections 7 and 8, open-issues M2-08 |
| G2 | The M7 boot address is unknown (M2-12): `imx_rproc` takes the address of the ELF section named `.interrupts`, and Zephyr's vector table section is not named that. Whether a Zephyr ELF boots at all through `imx_rproc` is open. Also not tested: writability of the `firmware_class` path | step 2 | read from source: feasibility section 2 "Boot address" (an inference from `imx_rproc` source), open-issues M2-12 |
| G3 | Where the M7 log appears is not established (M2-11): LPUART3 pads on Mallow are possibly not routed to a header, so expect no UART output; the rpmsg and trace route is designed only | step 2 (log), all later steps | read from source: [imx95-m7-console-uart.md](imx95-m7-console-uart.md) section 1, `tests/board/boards/README.md` (console row), open-issues M2-11 |
| G4 | The Verdin overlay of the rpmsg parts is not settled: `tests/board/imx95_m7/README.md` describes only the EVK overlay (mailbox `MU7`, shared memory `0x88000000`, resource table `0x88220000`) and says to compare them with the board's `/proc/device-tree`. At the time of writing no `boards/verdin_*` overlay exists in `tests/board/imx95_m7`, and the `verdin_imx95` board leaves `mu7` disabled. Whether the default (rpmsg on) build links for `verdin_imx95/mimx9596/m7` is settled by item hb-imx95-m7 of the same plan, not here. The fallback the README names is `-DCONFIG_HWLM_RPMSG=n` (UART only, which then has the G3 problem) | step 2 build and log | read from source: `tests/board/imx95_m7/README.md`, `tests/board/boards/README.md` |
| G5 | **Linux owns the DPU, LDB, display clocks and power domain on the Verdin** (observed 2026-11-27; the M7 logical machine has none under `mx95evk`, and none under the cited Toradex cfg, read from source). Scanout, latch and overlay all program the DPU from the M7. The app READMEs say not to run the DPU-enabled image where Linux owns the DPU. Until a record shows the DPU belongs to the M7 in the boot flow used (or a Linux DT release, [imx95-display-handover.md](imx95-display-handover.md)), steps 3 to 5 are no-go | steps 3 to 5 | observed 2026-11-27, read from source: feasibility section 1, the READMEs |
| G6 | **No image of the three display apps is buildable for `verdin_imx95/mimx9596/m7`.** The board has no `dpu` node or display labels and no `ddr` variant. The latch README (host build 2026-12-15) records `-DCONFIG_IMX95_M7_LATCH_ENABLE_DPU=y` failing to compile there by design. The scanout and overlay apps have only an `imx95_evk_mimx9596_m7_ddr` overlay (the overlay app has no `boards/` directory; its README names only the EVK DDR target). The EVK DDR image maps RAM at `0x80000000`, 42 MiB, while Linux on the Verdin reserves only 16 MiB (`m7_reserved`) there | steps 3 to 5 | read from source: latch README "Host build 2026-12-15", `tests/board/boards/README.md` ("Targets" row), the scanout, overlay README |
| G7 | No LVDS/LDB route exists for the Verdin panel: `zephyr-drivers/imx95_ldb` is a skeleton. `CONFIG_IMX95_LDB_HW_ACCESS` is off by default, `prepare`/`enable`/`disable` return `-ENOTSUP` in the sample, the PLL rate is not set, `PD_DISPLAY` is not powered, the PHY channel-enable bit has no default, and the register words were never checked against a device. The scanout, latch and overlay apps themselves set up no clock, pixel link, LDB or panel and use a placeholder 640x480@60 timing, so **no picture on the Verdin panel can come out of them** | steps 3 to 5 (any visible result) | read from source: `zephyr-drivers/imx95_ldb/README.md`, scanout/latch/overlay READMEs |
| G8 | `imx95-m7-verdict.py` gives `NONE` (exit 4) for a boot-ok image: it counts a line as PASS only if it contains the word `PASS`, and the `imx95_m7` app prints `M7P: verdict A READABLE`, not PASS. Checked on the host with the two sample lines `M7P: boot ok ...` and `M7P: verdict A READABLE` (host check, not a board result). Read the `M7P:` lines yourself; use the script only for `BLOCKED`/`FAIL` | step 2 verdict | read from source: `scripts/imx95-m7-verdict.py`, `tests/board/imx95_m7/src/main.c` header comment |
| G9 | The rpmsg echo app and the engine/scene/`dpu_probe`/`scmi_probe` apps are not part of this session. The `scmi_probe` app prints `hwlm-imx95-m7-scmi-probe:` lines, not `SCMI:`, so the verdict script's `--prefix SCMI` finds none (read from source, imx95-m2-test-cases.md case 2) | none (scope) | imx95-m2-test-cases.md |

If G1 is not settled, **stop after step 1's read-only checks** and report. If G5
or G6 is not settled, stop after step 2.

## 1. Gate (M2-08): can Linux remoteproc start the M7?

**Status: not run.**

### Precondition

- Lease for the board held; no other item holds it for an exclusive capability
  ([imx95-m7-runbook.md](imx95-m7-runbook.md) section 0).
- The board boots, answers over ssh, and runs Linux (kernel 6.6.157-7.8.0 was
  seen 2026-11-28, observed). Weston is active (`systemctl is-active weston`).
- Board rules ([imx95-board.md](imx95-board.md)): write only under `/tmp`;
  install no packages; no `fw_setenv`/`saveenv`/`update_uboot`; never write
  `mmcblk0boot0` or `mmcblk0boot1`; restore everything; no addresses or
  credentials in files. There is no remote power control for this board: if ssh
  stops answering, do not power-cycle or retry in a loop; report what ran and
  that the M7, firmware name, `firmware_class` path and Weston are unknown
  (runbook, "If the board stops answering").

### Checks (the gate's checks, from feasibility section 8)

| Check | Rule | Prior result |
|---|---|---|
| (a) a `remoteproc` named `imx-rproc` | present; select by `name`, not index (there is also `neutron-rproc`) | met, observed 2026-11-27 and 2026-11-28 |
| (b) its state | `offline` | met, observed 2026-11-27 and 2026-11-28 |
| (c) evidence the SM lets the agent TF-A uses start `CPU_M7P` | **go only with evidence**; source reading says **no-go** (G1) | not met (read from source) |
| Linux side writes nothing persistent | only the sysfs `firmware`, `state` and the `firmware_class` path, all restored; plus files under `/tmp` | plausible (inferred); path writability untested |
| No M7 image installed | `/lib/firmware` has no M7 file, so the image comes from a path under `/tmp` | observed 2026-11-27 |

**Go/no-go rule.** Go to step 2 only if (a), (b) and (c) are met, or if the
planner has recorded a decision that one `start` attempt of the harmless
`imx95_m7` image on the offline core is the evidence for (c) (feasibility
section 8, "M7 run (skipped 2026-11-28)"). Without that decision, steps 1.1
to 1.3 (read-only) are the whole session. Not met means no-go: report as
"blocked with a reproducible investigation report" (open-issues, blocks
paragraph), do not declare M2 passed.

### Commands (all read-only; `<board>` from the lease)

1.1 Record the starting state (on the host, saved under `<date>`):

```sh
ssh <board> 'ls -la /tmp; touch /tmp/imx95-m7-run.marker' > tmp-before.txt
ssh <board> sh -s < scripts/imx95-observe.sh > observe-before.txt
python3 -I scripts/imx95-observe-summary.py < observe-before.txt
ssh <board> 'systemctl is-active weston'
```

Read from `observe-before.txt` (sections `### remoteproc`, `### device tree`,
`### dmesg`, the two `### debugfs` sections; `imx95-observe.sh` has no pass/fail
lines): the `imx-rproc` entry exists and is `offline`, its `firmware:` value
(`rproc-imx-rproc-fw` was seen), and in `### dmesg` whether `imx-rproc` logged
anything beyond "is available". `imx95-observe.sh` redacts address-like values,
the host name and the serial number, but run the secrets check anyway.
(read from source: runbook section 2, observe README.)

1.2 Evidence for (c) beyond the cfg file: the SM boot banner on the console
(feasibility section 7 item 1), only with a power cycle when no other item holds
the board, and not as part of this runbook's default flow. Compare the cfg
read at the board's SM build with the S12 reading (G1). Record which.

1.3 Decision point. Quote the planner decision (G1) or stop here and write the
no-go report (dated file below).

### How it is loaded and stopped

Not in this step. A refused `start` leaves the core as it was (inferred,
feasibility section 8). The `start` attempt itself is step 2.

### Verdict prefix

None for the gate. The gate verdict is a written statement of checks (a), (b),
(c) with the evidence line for each.

### What to record and where

- Before and after snapshots, `start`/`stop` output and dmesg lines: a dated
  file under `docs/imx95-zephyr/` (for example
  `docs/imx95-zephyr/observed-<date>.txt`), tagged observed only with the run
  date (runbook, "Where the outputs go").
- The gate conclusion: [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md)
  section 8 with the date and a pointer to the dated file; M2-08 and M2-12 rows
  of [open-issues.md](open-issues.md). Run `scripts/check-no-board-secrets.sh`
  and `scripts/check-doc-links.sh` before committing; both must print nothing.

### Restore

Nothing was changed in 1.1 to 1.3 except `/tmp/imx95-m7-run.marker` and
`tmp-before.txt` (host). Remove the marker at the end of the session (step 6).

## 2. M7 boot: `tests/board/imx95_m7` through remoteproc

**Status: not run.** Case 1 and 3 of [imx95-m2-test-cases.md](imx95-m2-test-cases.md).

### Precondition

Step 1 gave go (or the recorded planner decision). Remoteproc `offline`;
`firmware_class` path read and recorded. G2, G3, G4 understood: the run may end
in a refused `start`, a boot that never prints, or no log at all, and each of
those is a result to record, not a failure of the session.

### Image to build

The image's Zephyr is v4.5.0 at `/opt/zephyrproject`, SDK 1.0.1, west
`/opt/zephyr-venv/bin/west` (task statement; the repository pins the same in
`scripts/prepare-zephyr.sh`, read from source). The board definition is
`verdin_imx95/mimx9596/m7` from `tests/board/boards/toradex/verdin_imx95`,
which is in the `BOARD_ROOT` `<repo>/tests/board`.

```sh
cd /opt/zephyrproject
/opt/zephyr-venv/bin/west build -p always -b verdin_imx95/mimx9596/m7 -d <bd> \
    <repo>/tests/board/imx95_m7 -- \
    -DBOARD_ROOT=<repo>/tests/board -DZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1
```

The artefact is `<bd>/zephyr/zephyr.elf` (read from source:
`tests/board/boards/README.md`, "Use"). Add `-DCONFIG_HWLM_DPU_PROBE=y` for the
register read (default `n`; enable it only while Weston keeps the display, per
the app README); add `-DCONFIG_HWLM_RPMSG=n` for a UART-only build (G4).
First check the build in the app README's section for 2026-12-15 (item
hb-imx95-m7); if the build there needed other flags, use those. Then
`scripts/imx95-m7-elf-check.sh <bd>/zephyr/zephyr.elf` on the host
(host check of the file contents, `READELF` may be the SDK's
`arm-zephyr-eabi-readelf`; it does not say the image runs). Its section list
is the M2-12 input: check the ELF has a section the loader can use as boot
address (G2).

### Load, run, stop

Copy to `/tmp` only (`scp`, one file at a time): `scripts/imx95-m7-rproc.sh`,
`scripts/imx95-m7-log.sh` and the ELF as `/tmp/<name>.elf`. Then:

```sh
ssh <board> sh /tmp/imx95-m7-rproc.sh start /tmp/<name>.elf
# capture the log (below) while the core runs; keep it short
ssh <board> sh /tmp/imx95-m7-rproc.sh stop
```

Use only `start IMAGE` and `stop`. Never `--force-stop` (it would stop a core
someone else started). `start` prints `recorded: rproc=... state=offline
firmware=... firmware_class.path=...`, `start: running firmware=<name>`, a final
`state=running ...` line; failures print `FAIL <check>: ...`. Exit codes:
0 ok, 1 failure (rolled back, still run `stop`), 2 usage or path outside `/tmp`,
3 no M7 remoteproc, 4 core not offline (nothing changed), 5 earlier `start` not
stopped. `stop` prints `OK core-offline`, `OK firmware-restored`,
`OK firmware-class-path-restored`, `OK weston-active`, or `FAIL <check>` with
exit 1; the state directory is deleted only if all four are OK (read from
source: `scripts/imx95-m7-rproc-README.md`).

Log, by route:

- rpmsg and trace: `ssh <board> sh -s -- <secs> /tmp/<name>.log < scripts/imx95-m7-log.sh`,
  then `ssh <board> cat /tmp/<name>.log > <name>.log`. Output must be under
  `/tmp`; exit 1 means neither an rpmsg tty nor a trace file exists; the
  rpmsg endpoint cannot send first, so on Linux write something to the tty to
  get the report (`imx95_m7` README).
- UART: `sh scripts/imx95-m7-uart-capture.sh --seconds <n> <uart> <out>` on the
  host, with `<uart>` from the serial lease. Start it before `start`. Expect it
  to be empty (G3).

### Verdict line prefix

`M7P:` lines. Machine lines to expect: `M7P: boot ok board=<target> core=<core>
cpuid=<hex> zephyr=<ver>`, `M7P: probe off`, `M7P: gate <resource> off |
query-fail=<errno>`, `M7P: reg <name> <hex>` or `... FAULT precise|imprecise`,
`M7P: verdict A READABLE` or `M7P: verdict A BLOCKED <n>`; the host adds `M7P:
verdict A HUNG` when no verdict arrives (read from source: header comment of
`tests/board/imx95_m7/src/main.c`).

```sh
python3 -I scripts/imx95-m7-verdict.py --prefix M7P <name>.log
```

prints `M7P-VERDICT: PASS|FAIL|BLOCKED|NONE (<n> lines)`; exit 0 PASS, 1 FAIL,
3 BLOCKED, 4 NONE, 2 usage. Because of G8, `READABLE` reads as NONE: judge
`boot ok` and `verdict A READABLE` by hand and quote the lines.

### Record

Log, `start`/`stop` output, the dmesg lines of the run and the observed boot
address (M2-12): dated file under `docs/imx95-zephyr/` (as step 1); conclusions
in feasibility section 8 and M2-08, M2-11, M2-12 of open-issues. A load that
the SM refused is a result: record the `FAIL` line and the dmesg lines.

### Restore (M7 stopped, settings restored)

`stop` as above; then section 6 below. If `start` rolled back itself, still
run `stop`.

## 3. Scanout: `tests/board/imx95_m7_scanout`

**Status: not run.** Case 4. Blocked by G5, G6, G7.

### Precondition and go/no-go

- Step 2 passed: the M7 boots and can read the DPU (`M7P: verdict A READABLE`),
  or the run is behind a fault handler.
- An ownership verdict that gives the DPU and LDB route to the M7, or a Linux
  DT release ([imx95-display-handover.md](imx95-display-handover.md)); an LDB
  driver for the LVDS panel (G7). **Without these: no-go.** The app itself
  refuses unless `CONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y`, and the README says not
  to run it where Linux owns the DPU (read from source).
- If the display is taken from Weston, it must be restored before leaving
  (board rules). Prefer a configuration that does not stop Weston.

### Image

Not defined for the Verdin (G6). The only documented build is for the EVK DDR
target, from the app README (build, not for loading on the Verdin):

```sh
cd /opt/zephyrproject
/opt/zephyr-venv/bin/west build -p always -b imx95_evk/mimx9596/m7/ddr -d <bd> \
    <repo>/tests/board/imx95_m7_scanout -- -DCONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y \
    -DZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1
```

A Verdin variant needs a board change that is not in this session (a `dpu`
node and a DDR region within the 16 MiB Linux leaves, and the LDB node). Do not
add one on the board.

### Load and stop

As in step 2, with the scanout ELF. Stop with `imx95-m7-rproc.sh stop`. The app
runs `IMX95_M7_SCANOUT_FRAMES` frames (default 600) and ends; the last frame
stays on screen.

### Verdict line

None. The app prints `imx95_m7_scanout:` lines, and per frame a CSV line with
the frame number, two cycle stamps, the write duration (µs) and the time since
the previous write returned. `display_blanking_off` returns `-ENOSYS`, which
the app accepts. The return of `display_write` is the nearest latch signal; that
its interval equals the refresh period is inferred (read from source:
scanout README). `imx95-m7-verdict.py` has no prefix for this app.

### Record

The CSV and the lines, plus a photo or camera note of what the panel shows, in
the dated file; pass/fail judged by hand as "a picture appeared / did not
appear", with the fault or hang lines quoted. Update M2-03.

### Restore

`stop`; if Weston was stopped,
`IMX95_SSH=<board> scripts/imx95-session.sh display-owner start`, then
`systemctl is-active weston` must print `active`; section 6.

## 4. Latch: `tests/board/imx95_m7_latch`

**Status: not run.** Case 5. Blocked by G5, G6, G7 and by step 3.

### Precondition and go/no-go

Step 3 showed a frame. Otherwise no-go. The DPU option is `n` by default; with
it off the image only prints `VERDICT imx95_m7_latch: SKIP DPU access disabled
at build time`. With it on, the app programs the whole DPU pipeline and would
corrupt Linux's display, so it needs the same ownership precondition as step 3.

### Image

```sh
cd /opt/zephyrproject
/opt/zephyr-venv/bin/west build -p always -b imx95_evk/mimx9596/m7/ddr -d <bd> \
    <repo>/tests/board/imx95_m7_latch -- -DCONFIG_IMX95_M7_LATCH_ENABLE_DPU=y \
    -DZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1
```

This builds for the EVK DDR target (host build 2026-12-15, in the latch README).
For `verdin_imx95/mimx9596/m7` the DPU variant does not compile by design (G6),
and the default (SKIP) build does. A SKIP run proves only that the M7 boots and
prints, nothing about latch.

### Load and stop

As in step 2. The run is bounded by `CONFIG_IMX95_M7_LATCH_FRAMES` (default 600)
and the 1000 ms timeout; output comes **after** the run, so keep the log capture
long enough for the run.

### Verdict line prefix

`VERDICT imx95_m7_latch:` followed by `PASS`, `FAIL`, `BLOCKED` or `SKIP`, and
a `RESULT imx95_m7_latch:` counter line; trace lines start `CETRACE v=1`. No
`M7x:` prefix, so `imx95-m7-verdict.py` does not apply. Meaning (read from
source, latch README): `PASS` = every commit latched through the ExtDst0
shadow-load interrupt, busy probe refused, no loss; `BLOCKED` = the flag was
set but no interrupt reached the M7 (interrupt routing; the display IRQSTEER
is not set up by the app); `FAIL` = timeout with the flag clear or any count
mismatch. A bus fault after `imx95_m7_latch: programming the DPU` and before
`run start` means the M7 may not access the DPU. The first line of a real
trace log must carry a date (`docs/trace-format.md`); add it by hand if the
capture lacks one.

### Record

The `CETRACE` lines and the `RESULT`/`VERDICT` lines as one dated file; compare
clock rates from the `hdr` line (`freq_hz`, `dwt_hz`) and convert on the host,
as [imx95-m7-latch-measure.md](imx95-m7-latch-measure.md) describes. M2-04.
Latch values stay "not measured" until a log exists.

### Restore

As step 3.

## 5. Overlay: `tests/board/imx95_m7_overlay`

**Status: not run.** Case 6. Blocked by G5, G6, G7 and by steps 3 and 4.

### Precondition and go/no-go

Cases 4 and 5 pass; overlay comes only after them (SoW 5.1), otherwise a
blocker report instead (read from source: imx95-m2-test-cases.md case 6;
feasibility section 7 item 5). Same ownership precondition as step 3.

### Image

```sh
cd /opt/zephyrproject
/opt/zephyr-venv/bin/west build -p always -b imx95_evk/mimx9596/m7/ddr -d <bd> \
    <repo>/tests/board/imx95_m7_overlay -- -DIMX95_M7_OVERLAY_ENABLE_DPU=ON \
    -DZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1
```

(`-DIMX95_M7_OVERLAY_PLACEMENT=POSITION` selects the second placement method;
default `LAYEROFFSET`.) EVK DDR target only (G6); this is a CMake option, not a
Kconfig symbol.

### Load and stop

As step 2. The app polls the latch with a 100 ms timeout (no ISR) and stops if
it finds `sync_busy` set. The last frame stays on screen; the app does not
stop the display.

### Verdict line prefix

None (no `M7x:` prefix, no `VERDICT` line). Lines: `config,...`,
`reg,<when>,<name>,<value>` (at `reset`, `after_first_trigger`,
`after_first_latch`, `end`), `first latch: ...`, and one CSV line per commit
(`commit,ov_x,ov_y,status_before,...,frame_step,seen_by`). Judge by hand: both
counter strips (primary low 16 bits, overlay low 8 bits) must agree on every
frame, and `frame_step` 1 means no missed frame. `seen_by` shows which interrupt
block reported the shadow load (1 at DPU base + `0x380000`, 2 at the DPU base,
3 both); which is real is open (read from source: overlay README).

### Record

The log as a dated file, the placement method used, a camera note for the
single-commit check. Without a camera the single-commit claim stays "not
measured". M2 overlay row. Design only until then:
[imx95-m7-overlay-design.md](imx95-m7-overlay-design.md).

### Restore

As step 3.

## 6. Restore and post-run checks (every session, last)

Run after the last `stop`, in this order. Any other result than the stated one
means the board is not restored: report it as it is, do not retry in a loop.
(read from source: runbook section 6.)

1. `ssh <board> 'systemctl is-active weston'` prints `active`. If not: 
   `IMX95_SSH=<board> scripts/imx95-session.sh display-owner start`, or
   `ssh <board> 'systemctl start weston'`, then check again. If it cannot be
   restored, say so in the report.
2. M7 stopped, firmware name restored:
   `ssh <board> 'for d in /sys/class/remoteproc/*; do echo "$(cat $d/name) $(cat $d/state) $(cat $d/firmware)"; done'`
   prints the `imx-rproc` entry as `offline` with the `firmware=` value of the
   `recorded:` line of `start`.
3. `ssh <board> 'cat /sys/module/firmware_class/parameters/path'` equals the
   `firmware_class.path=` value of the `recorded:` line (it was empty on
   2026-11-27, observed).
4. Nothing written outside `/tmp`:
   `ssh <board> 'find /etc /usr /boot /lib /opt -xdev -newer /tmp/imx95-m7-run.marker 2>/dev/null'`
   prints nothing; the `/tmp` listing differs from `tmp-before.txt` only by the
   files you copied; `/tmp/imx95-m7-rproc` does not exist. The `find` is a
   heuristic: also state that no `fw_setenv`, `saveenv`, `update_uboot` or write
   to `mmcblk0boot0`/`mmcblk0boot1` was run.
5. After snapshot and diff:
   `ssh <board> sh -s < scripts/imx95-observe.sh > observe-after.txt`, then
   `scripts/imx95-observe-diff.sh` or a plain diff against the first: the
   `### remoteproc` entry is `offline` with the original `firmware:`; the
   `### dmesg` section shows the rproc start and stop lines of the run.
6. Remove what you copied and confirm `/tmp` is clean:
   `ssh <board> 'rm -f /tmp/imx95-m7-rproc.sh /tmp/imx95-m7-log.sh /tmp/imx95-observe.sh /tmp/<name>.elf /tmp/<name>.log /tmp/imx95-m7-run.marker'`,
   then `ssh <board> 'ls -la /tmp'` matches `tmp-before.txt`. If
   `imx95-session.sh` was used, `scripts/imx95-session.sh cleanup` also, with
   `display-owner start` first.
7. `scripts/check-no-board-secrets.sh` and `scripts/check-doc-links.sh` print
   nothing before any commit of the records. Release the lease.

## 7. What this file does not do

- No step was run; no result of any kind is claimed. The M2 status
  ([m2-status.md](m2-status.md)) stays as that file says.
- No script, app, board or other doc was changed.
- The scene and Linux comparison (case 7), the rpmsg echo, engine,
  `dpu_probe` and `scmi_probe` apps are out of this session.
