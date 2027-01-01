# Does the RT1170's eLCDIF display_write return early after an underflow? (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170. Section 6 of
[`docs/rt1170-elcdif-latch-source.md`](../../../docs/rt1170-elcdif-latch-source.md)
("the page") finds a path in Zephyr's eLCDIF driver by which `display_write`
may return before the new frame is latched: the frame-done flag sets while its
interrupt is off, a later TX FIFO underflow runs the handler, the handler gives
the semaphore with nobody waiting, and the next `display_write` takes that old
count. The source does not say whether the hardware does this. The app calls the
**unmodified upstream driver** and records what a board run needs to show it.

**Status: host build only, not run on a board** (2026-12-31). **Nothing is
measured**; no number in this file is a board figure.

**Portability and timing evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target; that stays the owner's decision. There
is no display backend and no link to the composition engine here.

## Build

Needs a Zephyr v4.5.0 workspace with `hal_nxp` and `cmsis_6`
(`scripts/prepare-zephyr.sh`) and the Zephyr SDK with `arm-zephyr-eabi`. From
the workspace (`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 --shield rk055hdmipi4ma0 -d <build>/underflow_A <repo>/tests/board/rt1170_elcdif_underflow_probe
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 --shield rk055hdmipi4ma0 -d <build>/underflow_B <repo>/tests/board/rt1170_elcdif_underflow_probe
```

Without `--shield`, `CMakeLists.txt` selects the same shield. The panel is only
written to, so the run should not need one attached (inferred, as for
[`../rt1170_latch_probe`](../rt1170_latch_probe/README.md)).

| Option (`-- -DCONFIG_...=...`) | Default | Meaning |
|---|---|---|
| `CONFIG_ELCDIF_UF_FLAG_REPEATS` | 20 | Trials of part 1 |
| `CONFIG_ELCDIF_UF_FLAG_WAIT_FRAMES` | 5 | Frame periods waited in part 1 (half a period is added) |
| `CONFIG_ELCDIF_UF_DELAY_REPEATS` | 20 | Trials per delay in parts 2 and 3 (8 delays each) |
| `CONFIG_ELCDIF_UF_FOLLOW_REPEATS` | 20 | Sequences per gap in part 4 (2 gaps, 5 writes each) |
| `CONFIG_ELCDIF_UF_NATURAL_WRITES` | 600 | Writes in part 5 |
| `CONFIG_BOOT_DELAY` | 45000 | ms of uptime before the header, to attach the console again after a power cycle; `main` waits for it itself, as the latch probe does |

With the defaults expect about 2 to 4 minutes from reset to `ELCDIF-UF-DONE`
and about 0.25 MB of log (inferred, 115200 baud). Give the capture script
`--done ELCDIF-UF-DONE --timeout 600`
([runbook](../../../docs/rt1170-session-runbook.md)).

### Host build 2027-01-01 (task image)

Zephyr v4.5.0, Zephyr SDK 1.0.1. Both commands exited 0 with no compiler
warning. Kconfig prints the upstream warning about `LV_Z_VDB_SIZE` that
[`../rt1170_vsync_probe`](../rt1170_vsync_probe/README.md) describes.

| Revision | FLASH | RAM (SDRAM) |
|---|---|---|
| A | 61720 B of 16 MB | 3728960 B of 64 MB |
| B | 61916 B of 64 MB | 3728960 B of 64 MB |

On 2026-12-31 `src/main.c`, still without the event callback of part 5, ran on
the host against a small model of the controller and the driver, outside this
repository. The model was set each way the hardware might behave, and each
setting gave a different log; a write that hangs ended in `status=fail`. On 2027-01-01 the source with the callback ran
[in an emulator](../mps2_an500_elcdif_underflow_probe/README.md) against a
simulated eLCDIF. Both check the app's logic and say nothing about the RT1170.

## Buffers and `CONFIG_MCUX_ELCDIF_FB_NUM`

`buf_a` and `buf_b` are 720 x 1280 RGB565, 64-byte aligned, in the board's
external SDRAM (`zephyr,sram`), written once and used in turn. They differ in
the 64 x 64 block at the top left, which flickers on an attached panel.

`prj.conf` sets `CONFIG_MCUX_ELCDIF_FB_NUM=0`. The driver scans a full-screen
buffer directly with any count (`display_mcux_elcdif.c:104-109`); with 0 it has
no buffer of its own to copy into and refuses partial writes. Two consequences,
both read from source:

- The controller starts at the first `display_write`, not at init
  (`Kconfig.mcux_elcdif`, `CONFIG_MCUX_ELCDIF_START_ON_INIT`).
- Init leaves address 0 in `CUR_BUF` (`:495-500`), so the first frame may be
  fetched from there. The app makes 8 writes before it measures anything and
  prints `CTRL1` after them.

The other two eLCDIF probes use the default of 2, and no upstream configuration
was found that uses 0. **If the display does not start or the first writes
hang**, build with `-- -DCONFIG_MCUX_ELCDIF_FB_NUM=2`: the same direct scan, but
the controller runs from init on a valid buffer. That variant also builds
(revision B). `fb_num` in the header says which one ran.

## Every register the app writes

| Register | When | Value |
|---|---|---|
| eLCDIF `CTRL1_SET` | parts 3 and 4 only, once per trial or sequence (`inject`) | `UNDERFLOW_IRQ`, bit 10 |
| `DEMCR`, `DWT->LAR` (only if locked), `DWT->CYCCNT`, `DWT->CTRL` | once, before the first write (`dwt_init`) | cycle counter on, count 0 |
| `SCB->DCCMVAC` | calibration, through the HAL's `DCACHE_CleanByRange` | D-cache clean of the two buffers |

**That one `CTRL1_SET` store is the only write the app itself makes to the
eLCDIF.** Its flags are never cleared by the app, and no interrupt is enabled
through the HAL, in any part. The event callback of part 5 writes no register.
Everything else is written by upstream code: the display drivers (init,
`display_write`, their handler, `display_blanking_off` for the backlight pin),
the kernel and the console.

## Method

- **Threads:** `main` has the highest priority and is the watcher, the probe
  thread calls `display_write`, and a background thread keeps the core out of
  WFI, which could stop `CYCCNT`.
- **Early return, the direct evidence:** `CUR_BUF` just after the return is not
  the buffer that was queued (`cur_out` differs from `buf`). The logs call this
  **not latched**. The duration alone is weaker: `display_write` first cleans
  the whole buffer from the D-cache, so even an early return takes `clean_ns`.
- **Period `T`:** median interval of 120 back-to-back writes of the *same*
  buffer. `CUR_BUF` already matches, so each frame-done event ends one call.
  The same with the *other* buffer gives the latch time, `latch_frames`
  periods.
- **In step (`lock`):** before each trial the app writes back to back until two
  writes in a row returned with their own buffer newly in `CUR_BUF`, the
  frame-done interrupt off and no underflow seen. This uses up an old semaphore
  count. The last return is the **anchor**, just after a frame-done event. After
  16 writes it goes on anyway with `locked=0`, and the summaries leave that
  trial out.
- **Underflow seen:** the underflow flag is set, or its enable is clear. Every
  `display_write` sets the enable and only the handler clears it, after an
  underflow.
- **Underflows counted by the handler (part 5 only):** the driver's event
  callback for `DISPLAY_EVENT_FIFO_UNDERFLOW` adds 1 to a counter. The driver
  calls it in each run of its handler that finds the underflow flag set, after it
  has cleared the flag and the enable (`display_mcux_elcdif.c:418-457`).
  `display_write` sets the enable again after its D-cache clean, so an underflow
  during the clean leaves no trace in `CTRL1`; the counter has it.
- **The callback is registered before part 5 and removed after it.**
  Registering changes no register and no interrupt enable
  (`display_mcux_elcdif.c:350-410`), but a handler that calls it takes longer, and
  parts 3 and 4 time the handler (`inj_ns`). They and parts 1 and 2 run without
  it.
- **Injection:** read `CTRL1`; if no underflow was seen, set the flag and read
  `CTRL1` for up to 100 us. The handler ran if the enable went from set to
  clear.

| Part | What one trial does |
|---|---|
| 1 `flag` | In step, wait 5 1/2 `T`, read `CTRL1` once |
| 2 `control` | In step, then one write 2, 6, 10, 14, 18, 22, 28 or 36 eighths of `T` after the anchor |
| 3 `injected` | The same, with the injection 1/8 `T` before the write. At 2 and 6 eighths no frame-done event has come since the anchor, so these are a second control |
| 4 `follow-long`, `follow-short` | In step, injection at 17/8 `T`, a write at 18/8 `T`, then four more. Long: entries `latch_frames + 1` periods apart. Short: 1/8 `T` after the previous return |
| 5 `natural` | 600 writes, each followed by 2 1/4 `T` of waiting and a read of `CTRL1` and of the callback's counter |

**The parts run in the order 1, 2, 5, 3, 4**, so that part 5 comes before the
first injected flag.

A hang of `display_write`, or any 2 s without progress, ends the run with
`ELCDIF-UF-ERROR` and `ELCDIF-UF-DONE status=fail`. So does a stopped cycle
counter; each trial is compared with the uptime.

## Console output

Angle brackets are placeholders; all times are in ns unless named `_ms`.

```
ELCDIF-UF-BOOT v1 app=rt1170_elcdif_underflow_probe starting display drivers
ELCDIF-UF-PROBE v1 board=<target> panel=<compatible> output=720x1280 fb_num=<n> flag=<repeats>x<frames>_frames delay=<points>x<repeats> follow=2x<repeats>x5 natural=<writes>
ELCDIF-UF-INFO display=<name> ready=<0|1> panel=<name> ready=<0|1>
ELCDIF-UF-INFO core_hz=<n> lcdif_root_hz=<n> period_ns_from_root=<n> (computed, not measured)
ELCDIF-UF-INFO dwt lsr=<hex> unlocked=<0|1> ctrl=<hex> count_check_cycles=<n>
ELCDIF-UF-INFO buffers a=<hex> b=<hex> bytes=<n>
ELCDIF-UF-INFO display_blanking_off returned <n>
ELCDIF-UF-INFO at=start uptime_ms=<n>
ELCDIF-UF-INFO settled calls=8 ctrl1=<hex> cur_buf=<hex> next_buf=<hex>
ELCDIF-UF-CAL clean_ns_min=<n> clean_ns_median=<n> clean_ns_max=<n>
ELCDIF-UF-CAL buffers=<same|other> calls=120 ns_min=<n> ns_median=<n> ns_max=<n> irregular=<n>
ELCDIF-UF-CAL period_ns=<n> latch_frames=<n>
ELCDIF-UF-FLAG rep=<n> locked=<0|1> wait_ns=<n> ctrl1_out=<hex> ctrl1=<hex> fd=<0|1> fd_en=<0|1> vs=<0|1> vs_en=<0|1> uf=<0|1> uf_en=<0|1>
ELCDIF-UF-DELAY part=<control|injected> delay8=<n> rep=<n> locked=<0|1> entry_ns=<n> to_boundary_ns=<n> <call> <uf_seen=<0|1> | injection>
ELCDIF-UF-FOLLOW gap=<long|short> rep=<n> seq=<0..4> locked=<0|1> gap_ns=<n> to_boundary_ns=<n> <call> [<injection>, seq=0 only]
ELCDIF-UF-NATURAL n=<n> <call> ctrl1_after=<hex> uf_call=<0|1> uf_wait=<0|1> cb_call=<n> cb_wait=<n>
ELCDIF-UF-INJECTION part=<injected|follow-long|follow-short> n=<n> ran=<n> no_effect=<n> not_armed=<n>: <text>
ELCDIF-UF-SUMMARY part=flag n=<n> unlocked=<n> uf_seen=<n> fd_set_en_clear=<n> fd_clear_en_clear=<n> fd_en_set=<n>
ELCDIF-UF-SUMMARY part=<control|injected> n=<n> unlocked=<n> uf_seen=<n|na> used=<n> latched=<n> not_latched=<n> before_boundary=<n> fd1=<n> fd1_not_latched=<n> fd0=<n> fd0_not_latched=<n> latched_dur_ns_min=<n|none> latched_dur_ns_max=<n|none> not_latched_dur_ns_min=<n|none> not_latched_dur_ns_max=<n|none>
ELCDIF-UF-SUMMARY part=<follow-long|follow-short> n=<n> first_not_latched=<n> not_latched_by_seq=<n>,<n>,<n>,<n>,<n>
ELCDIF-UF-SUMMARY part=natural n=<n> locked=<0|1> ms=<n> underflow_writes=<n> uf_call=<n> uf_wait=<n> not_latched=<n> dur_ns_min=<n> dur_ns_max=<n> cb_writes=<n> cb_call=<n> cb_wait=<n>
ELCDIF-UF-ERROR <what went wrong>
ELCDIF-UF-INFO at=end uptime_ms=<n> calls=<n>
ELCDIF-UF-DONE status=<ok|fail> cases=<n> errors=<0|1>
```

`<call>` is
`buf=<a|b> dur_ns=<n> cur_in=<a|b|?> next_in=<a|b|?> cur_out=<a|b|?> next_out=<a|b|?> ctrl1_in=<hex> ctrl1_out=<hex>`.
`<injection>` is
`inj=<ran|no_effect|not_armed> inj_before=<hex> inj_after=<hex> inj_ns=<n>`.

`ELCDIF-UF-BOOT` comes before the display drivers start and may be lost if the
console is attached late. The `display_blanking_off` line appears only if that
call did not return 0.

Header, information and calibration:

| Field | Meaning |
|---|---|
| `board`, `panel`, `output`, `fb_num` | Build target, panel controller, size, `CONFIG_MCUX_ELCDIF_FB_NUM` |
| `flag`, `delay`, `follow`, `natural` | Size of each part |
| `display`, `panel`, `ready` | Device names, and whether each is ready |
| `core_hz`, `lcdif_root_hz`, `period_ns_from_root` | Clock roots from the CCM; the frame period computed from the second |
| `lsr`, `unlocked`, `ctrl`, `count_check_cycles` | State of the cycle counter; cycles counted over a short loop |
| `a`, `b`, `bytes` | Buffer addresses and size |
| `uptime_ms`, `calls` | For a check of the clock against the host's arrival times; `display_write` calls made |
| `settled` line | `CTRL1`, `CUR_BUF` and `NEXT_BUF` after the first 8 writes |
| `clean_ns_*` | D-cache clean of one buffer, 9 runs |
| `buffers`, `ns_*`, `irregular` | Back-to-back writes: interval between returns; how many were more than 1/64 off the median |
| `period_ns`, `latch_frames` | `T`; periods per back-to-back write of the other buffer |

Trial lines:

| Field | Meaning |
|---|---|
| `rep`, `n`, `delay8`, `gap`, `seq` | Repeat, write number, delay in eighths of `T`, kind of gap, position in the sequence |
| `locked` | 1: calls were in step before the trial |
| `wait_ns` | From the anchor to the read of `CTRL1` |
| `fd`, `vs`, `uf`, and `_en` | Frame-done, VSYNC-edge and underflow flag in `ctrl1`, and their enables |
| `entry_ns` | Entry after the anchor |
| `to_boundary_ns` | From the entry to the next frame-done event, predicted from the anchor and `T` |
| `gap_ns` | Entry after the return before it (for `seq=0`, after the anchor) |
| `buf`, `dur_ns` | Buffer queued; length of the call |
| `cur_in`, `next_in`, `ctrl1_in` | `CUR_BUF`, `NEXT_BUF`, `CTRL1` just before entry. `?`: neither buffer |
| `cur_out`, `next_out`, `ctrl1_out` | The same just after the return |
| `uf_seen` | An underflow was seen in `ctrl1_in` |
| `inj` | `ran`: the handler ran. `no_effect`: the enable stayed set for 100 us. `not_armed`: a real underflow came first, so nothing was injected |
| `inj_before`, `inj_after`, `inj_ns` | `CTRL1` before the store and at the last read; time between store and last read |
| `ctrl1_after` | `CTRL1` at the end of the wait |
| `uf_call`, `uf_wait` | `CTRL1` first showed an underflow at the return, or in the wait. Blind during the D-cache clean |
| `cb_call`, `cb_wait` | Underflows the driver's handler reported from the end of the wait before to the return, and in the wait |

Bits of `CTRL1`: flags 8 VSYNC edge, 9 frame done, 10 underflow; enables 12, 13
and 14 in the same order; 25 bus master error.

Summary lines:

| Field | Meaning |
|---|---|
| `ran`, `no_effect`, `not_armed`, text | Counts of `inj`. The text is `the handler ran`, **`injection had no effect`**, `injection had no effect in some trials` or `injection was never tried` |
| `unlocked`, `uf_seen` | Trials with `locked=0`; trials with an underflow seen |
| `fd_set_en_clear`, `fd_clear_en_clear`, `fd_en_set` | Part 1, the remaining trials: frame-done flag set or clear with its enable clear; enable set |
| `used` | Trials counted in the rest of the line. Control: locked and no underflow seen. Injected: locked and `inj=ran` |
| `latched`, `not_latched` | `cur_out` was, or was not, the queued buffer |
| `before_boundary` | Calls that ended more than `T`/16 before `to_boundary_ns` had passed |
| `fd1`, `fd0`, `..._not_latched` | `used` split by the frame-done flag at the injection (control: at the entry), and how many of each were not latched |
| `..._dur_ns_*` | Range of `dur_ns` for each kind |
| `first_not_latched` | Sequences, locked and with `inj=ran`, whose first write was not latched |
| `not_latched_by_seq` | Of those sequences, how many were not latched at each position |
| `ms` | Length of part 5 |
| `underflow_writes` | Writes with `uf_call` or `uf_wait` set. **0 does not mean that there was none**: read `cb_writes` |
| `cb_writes` | Writes with `cb_call` or `cb_wait` above 0. In this line `cb_call` and `cb_wait` are sums of underflows, `uf_call` and `uf_wait` numbers of writes |

`cases` counts finished trials: one per `FLAG`, `DELAY` and `NATURAL` line and
one per follow-on sequence, 980 with the defaults. **`status=ok` means only that
every part ran.** `errors` is 1 if the run stopped early. If the log stops after
`ELCDIF-UF-BOOT`, a display driver hung in its init. If it stops elsewhere
without `ELCDIF-UF-DONE`, look for a Zephyr fault report.

## Reading the outcomes

The app prints no verdict. The conclusions below are inferred from the driver
source. (a) is the page's condition: the frame-done flag sets while its
interrupt is off.
[`scripts/rt1170-elcdif-underflow-report.py`](../../../scripts/rt1170-elcdif-underflow-report-README.md)
`--date YYYY-MM-DD console.log` checks a run's log and prints its tables with
these readings (portability and timing evidence only).

**Part 1, flag**

| Result | Meaning |
|---|---|
| `fd_set_en_clear` in all counted trials | (a) holds |
| `fd_clear_en_clear` in all counted trials | (a) does not hold: the path does not exist on this hardware. Parts 3 and 4 should then show no early return |
| both | (a) holds sometimes; compare `ctrl1` in the single lines |
| `fd_en_set` above 0 | The interrupt was not off, which the driver source does not predict for a call in step. Settles nothing for that trial |
| `uf_seen` or `unlocked` in most trials | Not settled: the handler may have cleared the flag just before the read |

**Part 2, control**

- `not_latched=0`: without an underflow each write waited for its latch. This is
  what makes part 3 readable.
- `not_latched` above 0: early returns without an underflow seen, so another
  cause exists (page §6.2, "Other ways to a spurious give"). Part 3 then proves
  nothing about underflows on its own.

**Part 3, injected.** Read the `ELCDIF-UF-INJECTION` line first.

| Result | Meaning |
|---|---|
| `injection had no effect` | The hardware does not raise the interrupt for a flag set by software. **Parts 3 and 4 then say nothing about the path**, for or against it. Bit 10 of `inj_after` shows whether the flag was set at all |
| `injection was never tried` | Real underflows came first every time. Read part 5 |
| `ran`, and `fd1_not_latched` = `fd1` above 0, `fd0_not_latched` = 0 | **The path exists:** a handler entry from the underflow flag, with frame-done pending, makes the next `display_write` return early. The not-latched `dur_ns` should be close to `clean_ns` |
| `ran`, `fd1` above 0, `not_latched` = 0 | The handler ran with the flag pending and no early return followed. This contradicts the page's reading. Check `inj_after`: bit 9 should have been cleared by the handler |
| `ran`, `fd1` = 0, `not_latched` = 0 | **The path does not exist:** the flag was never pending. Part 1 should show `fd_clear_en_clear` |
| `fd0_not_latched` above 0 | An early return without a pending frame-done flag: not the page's path |

`before_boundary` supports `not_latched`. It can be lower, because the clean may
last past the boundary.

**Part 4, follow-on.** Only sequences whose first write was not latched count, so
`first_not_latched=0` means there was nothing to follow.

- `follow-long` with all five counts equal: one underflow keeps the caller out of
  step for at least four more writes, as the page expects. Counts that fall to 0
  mean it gets back in step by itself.
- `follow-short` with `n,0,0,0,0`: the second write waited and the calls were in
  step again, as the page expects. **Exception to know:** with two buffers, that
  second write queues the address `CUR_BUF` still holds (`cur_in` = `buf`), so
  its `cur_out` matches whether or not it waited. Look at its `dur_ns` against
  `to_boundary_ns`, and at the third write. The buffer of the first write is
  then never shown.

**Part 5, natural**

- `cb_writes=0`: the driver's handler reported no underflow in `ms`, during the
  D-cache cleans either. **That is a result**, for this panel, format and an idle
  core only. The path, if part 3 shows it, was then not triggered by itself.
  (If `underflow_writes` is above 0 all the same, the two contradict each other
  and nothing is settled.)
- Above 0: underflows happen. The count is a lower bound: the handler switches
  its interrupt off until the next write has done its clean, and several
  underflows in that time are reported once, in `cb_call` of that write.
- `cb_writes` above `underflow_writes`: the difference is writes whose
  underflows `CTRL1` did not show, such as those during the clean. One during the
  clean comes after the driver has taken the new buffer as the active one, so it
  cannot cause an early return by the page's path.
- `not_latched` above 0 here is an early return without any injection: the whole
  path on real hardware events. Look for a line with `cb_wait` above 0 before the
  first one.

**No injection effect and no natural underflow** leaves the question open. Part 1
still says whether condition (a) holds.

## Limits

- **An injected flag is not a real underflow.** The handler cannot tell them
  apart, but a real one may come with other effects.
- **A real underflow during the 100 us after the store** would look like
  `inj=ran`. Part 5 shows how likely that is.
- **Idle core and bus.** Underflows under load are not tested.
- **`cur_out` is read a few instructions after the return.** A latch in between
  would hide an early return; the entries are placed far from a boundary unless
  the clean takes long.
- **Registers, not glass.** That `CUR_BUF` is the buffer being scanned is
  inferred (page §2.4).
- **No debugger until `ELCDIF-UF-DONE`:** disconnecting one can stop `CYCCNT`; the
  app then ends with `status=fail`.

Flash path and console are facts of the board session and are not recorded
here.
