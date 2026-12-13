# AM62P MCU R5F: why a second image needs a reboot (source study)

Desk study for SoW §9 M3 (WP4, [`open-issues.md`](open-issues.md) M3-01, M3-02). The AM62P board test runs a Zephyr
image on the MCU Cortex-R5F, installed as its firmware through Linux remoteproc ([`board-test-am62p-r5f.md`](board-test-am62p-r5f.md)).
That page says a second stop of the remote processor fails, so a second image needs a reboot. This page asks why, from
the kernel the Verdin AM62P BSP builds, and what a reload without a reboot would take.

**Nothing here is observed.** No board was touched and no board result is claimed. "A second stop fails" is the board
document's statement. It is not confirmed here.

## Tags

- **read from source (file, commit or version)**: the statement is in the named file at the named pin. For the kernel,
  the pin is in the next section. File:line numbers refer to the files as fetched.
- **inferred**: derived from what was read, or from general kernel knowledge. It was not read as text.
- **not read**: a gap. The gaps are listed at the end.

## Source pins

| Tree | Pin | Read here |
|---|---|---|
| Toradex `linux-toradex`, branch `toradex_ti-linux-6.6.y` ("TDX") | tip `8915e8e087dd0711b5b25c50074ef8af7f3d7863`, from `git ls-remote` on 2026-12-03, before and after the fetch. The files were fetched through cgit's `plain/<path>?h=toradex_ti-linux-6.6.y`; the `plain/<path>?id=<sha>` form returned an anti-bot page, the `patch/?id=<sha>` form worked | `drivers/remoteproc/ti_k3_r5_remoteproc.c`, `remoteproc_core.c`, `remoteproc_sysfs.c`, `drivers/mailbox/mailbox.c`, `drivers/mailbox/omap-mailbox.c`, the cgit log of `ti_k3_r5_remoteproc.c`, and the patches of commits `8ddd6f5dfa96`, `a04282dfaa0a`, `e1df6bbf4771`, `acec5e45c2ad` |
| TI `ti-linux-kernel`, branch `ti-linux-6.6.y` ("TI") | `a7758da17c2807e5285d6546b6797aae1d34a7d6`, the pin of [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md) | `drivers/remoteproc/ti_k3_r5_remoteproc.c`, compared line by line with TDX |
| Mainline | `v6.6` `ffc253263a13`, `v6.12` `adc218676eef` | `ti_k3_r5_remoteproc.c` (both), `remoteproc_core.c`, `remoteproc_sysfs.c` and `mailbox.c` (`v6.6`), `Documentation/devicetree/bindings/remoteproc/ti,k3-r5f-rproc.yaml` (`v6.12`) |

The merged study [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md) read the TI tree, because the Toradex host
returned an anti-bot page on 2026-11-28 (read from source: that page, "Source pins"). On 2026-12-03 the branch-form URLs
worked, so this page reads the TDX tree directly. The board's kernel comes from the TDX line (read from source:
[`am62p-torizon-boot-source.md`](am62p-torizon-boot-source.md), layer pins). Which TDX commit the board's BSP image was built
from is **not read**: the board's `uname -r` and BSP version belong to the board run.

## 1. Facts that decide whether stop and start work

| # | Fact | Tag |
|---|---|---|
| 1 | The AM62P R5F subsystems use `ti,am62-r5fss` with `am62_soc_data`, which has `is_single_core = true` and `single_cpu_mode = false`. With no `ti,cluster-mode`, probe sets `CLUSTER_MODE_SINGLECORE`, and it requires exactly one core child (`num_cores != 1` fails) | read from source: TDX `ti_k3_r5_remoteproc.c:1995-2023, 2082-2087, 2094` |
| 2 | Lockstep and split are not choices on this SoC. The binding requires `ti,cluster-mode = 3` (single-core, also the default) for the AM62 family, and says the AM62 family has a single R5F core | read from source: mainline `v6.12` `ti,k3-r5f-rproc.yaml:24-25, 67-80` |
| 3 | The mode is decided once per core, at probe, in `k3_r5_rproc_configure_mode`, from the TI-SCI state of the core's device (`dev_ops.is_on`) and the processor status. **IPC-only** if the device is on (`c_state`) and the core is not halted. The state is then `RPROC_DETACHED` and `prepare`, `unprepare`, `start` and `stop` are set to NULL. **Remoteproc mode** if the device is off. Anything else logs `mismatched mode: ...` and returns `-EINVAL` | read from source: TDX `ti_k3_r5_remoteproc.c:1361-1452`, called from `k3_r5_cluster_rproc_init` at `:1518` |
| 4 | In that check, the local-reset status read by `reset_control_status` is overwritten by the return value of `ti_sci_proc_get_status` before the test `c_state && !ret && !halted`. In practice, IPC-only means "device on and not halted" | read from source: TDX `ti_k3_r5_remoteproc.c:1388-1426` (the overwrite); the "in practice" reading is **inferred** |
| 5 | In IPC-only mode `stop` cannot work. `state_store("stop")` calls `rproc_shutdown`, which needs `RUNNING`, `ATTACHED` or `CRASHED` (from `detached`: `-EINVAL`). `rproc_stop` returns `-EINVAL` when `ops->stop` is NULL (from `attached`). `detach` calls the no-op `k3_r5_rproc_detach`, which leaves the core running | read from source: TDX `remoteproc_sysfs.c:188-208`, `remoteproc_core.c:2153-2195` (`rproc_shutdown`), `:1845-1880` (`rproc_stop`), `ti_k3_r5_remoteproc.c:928-937` |
| 6 | `firmware` can be written only in state `offline` (`-EBUSY` otherwise). `start` runs `rproc_boot`, which attaches in state `detached` and otherwise calls `request_firmware(rproc->firmware)` | read from source: TDX `remoteproc_core.c:2336-2360` (`rproc_set_firmware`), `:2073-2120` (`rproc_boot`) |
| 7 | `recovery_disabled` is true, so a firmware crash is only logged | read from source: TDX `ti_k3_r5_remoteproc.c:1505`, `:276` |
| 8 | After a stop, `rproc_resource_cleanup` removes the `traceN` debugfs files, so `trace0` must be copied before `stop` | read from source: TDX `remoteproc_core.c:1354-1364`, called from `rproc_shutdown` |
| 9 | Remoteproc-mode start: `k3_r5_rproc_prepare` releases the core through `k3_r5_split_release` (single-core takes the split path): TI-SCI `get_device`, then local-reset deassert. `k3_r5_rproc_start` programs the boot vector (`ti_sci_proc_set_config`) and clears the halt bit | read from source: TDX `ti_k3_r5_remoteproc.c:630-680`, `:340-362`, `:791-832` |
| 10 | Remoteproc-mode unprepare (on stop): `k3_r5_split_reset` **only asserts the local reset**. It does not call `put_device`, so the TI-SCI device stays on after a stop. Mainline `v6.6` `k3_r5_split_reset` also calls `put_device` | read from source: TDX `ti_k3_r5_remoteproc.c:326-338`, `:728-775`; mainline `v6.6` `ti_k3_r5_remoteproc.c:235-256` |
| 11 | That difference is TI's commit `a04282dfaa0a` "remoteproc: k3-r5: keep the device on during stop" (2024-10-09). Its message says that on a stop the core is halted and held in reset, so each core can be stopped and loaded with new firmware on its own | read from source: TDX commit `a04282dfaa0a` (patch) |

## 2. The TDX stop path: the mailbox is released and never requested again

| # | Fact | Tag |
|---|---|---|
| M1 | TDX requests the core's mailbox channel **once, in probe** (`k3_r5_cluster_rproc_init` -> `k3_r5_rproc_request_mbox`). `k3_r5_rproc_prepare` and `k3_r5_rproc_start` do not request it | read from source: TDX `ti_k3_r5_remoteproc.c:466-484`, `:1514`; no other call of `k3_r5_rproc_request_mbox` in the file |
| M2 | That is the upstream change "remoteproc: k3-r5: Acquire mailbox handle during probe routine" (TDX `e1df6bbf4771`, upstream `f3f11cfe8907`). Its message says the handle is no longer released in stop or detach and no longer requested again in start or attach | read from source: TDX commit `e1df6bbf4771` (patch) |
| M3 | In the non-lockstep stop path, TDX `k3_r5_rproc_stop` sends `RP_MBOX_SHUTDOWN`, **then calls `mbox_free_channel(kproc->mbox)`**, then waits up to 5000 ms for `shut_comp`. If the wait completes it polls `is_core_in_wfi` for up to 2000 us; either way it then halts the core | read from source: TDX `ti_k3_r5_remoteproc.c:858-916` (free at `:892`) |
| M4 | The TI tree at `a7758da1` has the same stop path **without** that `mbox_free_channel`: there the channel is freed only in the suspended-state branch | read from source: TI `ti_k3_r5_remoteproc.c:820-866` (free only at `:843`) |
| M5 | The extra free is Toradex's commit `8ddd6f5dfa96` "remoteproc: ti_k3_r5_remoteproc: free mailbox channel during stop" (2025-08-07). It fixes system suspend on the AM62P when the firmware does not read the shutdown message. Its message marks it `Upstream-Status: Inappropriate` and says the mainline stop sends no message | read from source: TDX commit `8ddd6f5dfa96` (patch) |
| M6 | `mbox_free_channel` runs the controller's `shutdown`, sets `chan->cl = NULL` and aborts queued sends. `mbox_send_message` returns `-EINVAL` when `chan->cl` is NULL | read from source: TDX `drivers/mailbox/mailbox.c:486-504`, `:258-263` (mainline `v6.6` `mailbox.c:257-262` is the same check) |
| M7 | The OMAP/K3 mailbox controller's `shutdown` disables the receive interrupt and frees the IRQ | read from source: TDX `drivers/mailbox/omap-mailbox.c:248-252`, `:269-278` |
| M8 | `k3_r5_rproc_kick` (vring notifications) sends on the same `kproc->mbox` and only logs a failure | read from source: TDX `ti_k3_r5_remoteproc.c:312-324` |
| M9 | Mainline `v6.6` requests the channel in `start`/`attach` and frees it in `stop`/`detach`, which is symmetric. Mainline `v6.12` requests it once at probe, frees it only at driver removal, and sends no shutdown message in `stop` | read from source: mainline `v6.6` `ti_k3_r5_remoteproc.c:549, 634, 661, 682`; `v6.12` `ti_k3_r5_remoteproc.c:627-668, 1258, 1377` |

### What follows for stop, start, stop

All of these are **inferred** from rows M1 to M9 and section 1, for a core in remoteproc mode on a TDX kernel that
contains `8ddd6f5dfa96`:

1. **First stop.** The shutdown message is sent. The channel is then released, so the receive interrupt is off (M3, M6, M7)
   and a `RP_MBOX_SHUTDOWN_ACK` from the firmware can no longer reach `k3_r5_rproc_mbox_callback`. The wait always runs the
   full 5 s, logs `k3_r5_rproc_stop: timeout waiting for rproc completion event` and halts the core. The WFI check is never
   reached. The stop succeeds and the state becomes `offline`.
2. **Write `firmware`, then `start`.** Neither prepare nor start requests a channel (M1). The second image boots, with no
   Linux mailbox channel. A vring kick fails with `failed to send mailbox message, status = -22` (M8). The Zephyr test
   image is expected to use only the trace buffer, so it may run normally (inferred; whether it uses vrings is a property of
   the image, not read).
3. **Second stop.** `mbox_send_message` returns `-EINVAL` (M6). `k3_r5_rproc_stop` logs `PM mbox_send_message failed: -22`
   and returns before halting. `rproc_stop` logs `can't stop rproc: -22`. `rproc_shutdown` restores the power count and
   the state stays `running` (section 1, row 5's functions). The second image keeps running and holds what it took, the DSS
   for example, until a reboot. The shell sees `Invalid argument`.

This matches the board page's statement "a second stop of the remote processor fails" exactly. It is the most likely
cause on the board's kernel line (inferred). Strictly, the second **image** can be started. The second **stop** is what
fails, so the board cannot be restored after a second image without a reboot.

## 3. Ownership: the boot chain, IPC-only mode and TI-SCI

| Statement | Tag |
|---|---|
| On AM62P the Device Manager (the TI-SCI server) runs on the wakeup R5F. The test uses the MCU R5F (`r5f@79000000`, TI-SCI device id 9, proc ids `0x03 0xff`, firmware name `am62p-mcu-r5f0_0-fw`), a separate core | read from source: [`am62p-dt-source.md`](am62p-dt-source.md) section (c), TDX 6.6 `k3-am62p-mcu.dtsi`. That the DM is on the wakeup core is that page's inference, and the merged remoteproc study's ("Which R5F runs the Device Manager") |
| If a bootloader started the MCU R5F before Linux probed, the driver finds the device on and the core running, and chooses IPC-only mode. In that case no `stop` works (section 1 rows 3 and 5), and Linux cannot load any image, first or second | inferred from rows 3 and 5 |
| Torizon's boot script runs the U-Boot variable `m4boot` (a no-op when unset) before the kernel. Whether it is set on the Verdin AM62P is not in any file read | read from source: `meta-toradex-bsp-common` `boot.cmd.in`, via [`am62p-torizon-boot-source.md`](am62p-torizon-boot-source.md) "Boot script read"; whether it is set: **not read** |
| `meta-toradex-ti` at `fe6bdf3` has no recipe that installs R5F firmware, and the TDX driver never sets `auto_boot`, so Linux does not start the MCU R5F by itself | read from source: [`am62p-torizon-boot-source.md`](am62p-torizon-boot-source.md) b.1; TDX `ti_k3_r5_remoteproc.c` has no `auto_boot` assignment (checked by search). The conclusion is **inferred** |
| After a successful stop, the TI-SCI device is still on and the core is halted with its local reset asserted (row 10). If the driver is unbound and bound again, `k3_r5_rproc_configure_mode` finds `c_state` true and the core halted: `mismatched mode`, `-EINVAL`, and probe fails, so there is no `remoteprocN` for the core until reboot | inferred from rows 3, 4 and 10. Merged study row H says the same from the TI tree |
| The driver holds the TI-SCI device through `get_device` from the first prepare on. Whether the DM firmware tracks ownership per host, and whether the R5F image can claim other devices (such as the DSS) from the DM so that Linux cannot take them back, is DM policy that was not read | the TI-SCI calls: read from source (row 9). The DM policy: **not read**. The effect on a reload: **inferred**, weak |
| "Single-CPU vs lockstep" is not a factor on AM62P. The driver takes the single-core/split path, so stop halts one core and reset is the local reset only | read from source: rows 1, 2 and 10 |

## 4. Why a second image needs a reboot: the causes in order

All **inferred** from the rows named. None is observed. The first board run's `state` values and `dmesg` lines tell
them apart.

1. **The mailbox channel is freed at the first stop and never requested again** (section 2). This is the expected cause on
   a TDX kernel with `8ddd6f5dfa96`. Signature: the first stop takes about 5 s and logs `timeout waiting for rproc
   completion event`. The second stop logs `PM mbox_send_message failed: -22` and `can't stop rproc: -22`, and `state`
   stays `running`.
2. **IPC-only mode** (section 3). Signature: `configured R5F for IPC-only mode` at boot, and `state` `detached` or
   `attached`. Then not even the first image can be loaded.
3. **Unbind and rebind instead of stop and start** (section 3). Signature: `mismatched mode: ...` and no `remoteprocN`.
4. **Not in WFI after an ack** (row M3). This applies only to a kernel without `8ddd6f5dfa96` (the TI tree, or an older
   TDX). An acking firmware that keeps running fails with `-ETIMEDOUT` (`can't stop rproc: -110`). On TDX with the patch
   the ack is never seen, so this case cannot happen.
5. **A second `stop` on an `offline` core** is a benign `-EINVAL` with no log line (row 5). It is not a fault, but it also
   prints `Invalid argument` in a shell.

A reboot clears all five. The mailbox channel is requested again at probe, the mode is decided again, the TI-SCI device
starts off, and `rproc->firmware` returns to the DT `firmware-name` (inferred; `rproc_alloc` copies the name at probe, read
from source: TDX `remoteproc_core.c`, `rproc_alloc_firmware`).

## 5. What a reload without a reboot would need

These requirements are **inferred** from the facts above.

- **A kernel whose stop leaves the channel usable for the next start.** Any one of these would do:
  - drop `8ddd6f5dfa96`;
  - request the channel again in `prepare`/`start` when `chan->cl` is NULL, the pre-`e1df6bbf4771` symmetry of mainline
    `v6.6` (M9);
  - a mainline-style stop that sends no shutdown message (`v6.12`, M9).

  Each is a kernel change. This project does not change the board's kernel, and the boot chain is kept as it is (owner
  rule, 2026-11-25), so on the board as it stands **no reload without a reboot is available** (inferred).
- **Remoteproc mode at probe.** The MCU R5F must be off when the driver loads: `m4boot` unset, and no bootloader start of
  the core.
- **A stop that halts the core.** On TDX with the patch, any firmware is halted after the fixed 5 s wait (section 2,
  step 1). On a kernel without the patch, the image must either never ack the shutdown, or ack it and reach WFI within
  about 2 ms (row M3, read from source).
- **The sequence `stop`, `firmware`, `start`,** never unbind and rebind (section 4, cause 3).
- **Hand back what the image took.** The DSS and any other device the R5F image drives must be released or reset before
  the next image takes them, or before Linux's display stack takes them back. Neither the image's DSS teardown nor DM
  ownership was read.
- **A firmware the loader can find.** A file under the firmware search path, or a run-time `firmware_class.path`, and a
  valid ELF with a `.resource_table` whose `PT_LOAD` segments lie in TCM, MCU SRAM or the carve-outs. Read from source in
  [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md) section 4 and
  [`am62p-torizon-boot-source.md`](am62p-torizon-boot-source.md) b.3. Not re-read here.

## 6. What the board run must do between runs

These are requests to the board item, not findings. They are **inferred** from sections 2 to 4. The restore steps
themselves are in [`am62p-torizon-recovery.md`](am62p-torizon-recovery.md).

1. Before the first change, record `uname -r` and the BSP version (to place the kernel against `8ddd6f5dfa96`), and the
   `state`, `firmware` and `name` of every `remoteprocN`. Also record the `dmesg` line that names the mode (`IPC-only` or
   `remoteproc`), the value of `m4boot` (read only) and `firmware_class.path`.
2. Copy `trace0` out before writing `stop` (row 8).
3. Write `stop` **once** per boot, and time it. Record the result, `state` afterwards, and the `remoteproc` and `k3_r5`
   `dmesg` lines: `timeout waiting for rproc completion event`, `PM mbox_send_message failed`, `can't stop rproc`. A stop
   of about 5 s with the timeout line confirms section 2, step 1.
4. Do not start a second image in the same boot, and do not unbind or bind the driver. If the run nevertheless starts a
   second image, that image cannot be stopped (section 2, step 3) and only a reboot ends it.
5. Between images: restore what was stopped or unbound, reboot into the Torizon boot chain, and confirm over ssh that
   Torizon is up (owner rule, 2026-11-25). Then repeat step 1 as on a fresh boot.

## What was not read

- Which TDX commit the board's kernel was built from, and so whether it contains `8ddd6f5dfa96` (2025-08-07). This comes
  from the board run, step 1.
- The Zephyr side: whether the test image uses vrings, acks `RP_MBOX_SHUTDOWN`, or enters WFI.
- The DM firmware's TI-SCI ownership policy, and whether DSS ownership moves to the R5F.
- The TI AM62P Technical Reference Manual (SPRUJ83). It is publicly reachable as a 144 MB PDF, but this machine has no
  PDF text tool, so the PSC/LPSC, reset and halt chapters were not read. The hardware statements above come from the
  driver and the device tree only.
- TI's IPC and remoteproc documentation pages for AM62P (the merged remoteproc study found no working URL).
- Whether `m4boot` is set on the board.
