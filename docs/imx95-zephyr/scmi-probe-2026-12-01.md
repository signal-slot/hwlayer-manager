# SCMI ownership probe run on the Verdin iMX95 M7: 2026-12-01 (load not done)

Item `scmi-probe-run2`, the time-boxed replacement for `scmi-probe-run`.
Board: Toradex Verdin iMX95 on a Mallow carrier, Reference Multimedia Image
7.8.0 (not Torizon), kernel `6.6.157-7.8.0`.

**Outcome:** the board answered over ssh. The probe image was **not loaded**
and **not built**, so this file has **no probe output and no ownership
reading from the M7**. The reasons are in section 3. Nothing on the board was
changed.

## 1. Reachability (observed, 2026-12-01 16:42 UTC)

The first ssh command answered at once (`uname -r` gave `6.6.157-7.8.0`).
The 5-minute skip rule did not apply.

## 2. Pre-run state (observed, 2026-12-01 16:42 UTC)

```
$ systemctl is-active weston
active
remoteproc0 neutron-rproc offline rproc-neutron-rproc-fw
remoteproc1 imx-rproc     offline rproc-imx-rproc-fw
firmware_class.path = (empty)
```

This matches the 2026-11-28 snapshot recorded in
[../open-issues.md](../open-issues.md).

## 3. Why the load was not done

1. **The output could not have been captured.** The README of
   [tests/board/imx95_m7_scmi_probe](../../tests/board/imx95_m7_scmi_probe/README.md)
   ("Board target and limits") says the app has no resource table and no
   rpmsg, and that output goes to the M7 `LPUART3` only (read from source).
   - With no `.resource_table`, Linux remoteproc creates no trace buffer and
     no rpmsg tty. `scripts/imx95-m7-log.sh` would have had nothing to read
     (inferred from the app source and the script).
   - This turn did not lease the board's serial console, so the UART could
     not be read either.
   - So the run could not produce the "captured probe lines" this item asks
     for.
2. **The start is expected to be denied.** The remoteproc gate is recorded as
   **no-go on the shipped SM** in
   [../imx95-verdin-sm-config.md](../imx95-verdin-sm-config.md) §9.5
   (inferred from a source read, not observed).
   - In Toradex's `verdin-imx95.cfg`, neither A55 agent has a `CPU_M7P`
     right, and AP-NS holds only `LMM_1 NOTIFY`.
   - So the best a run could show is that start is denied. It could show no
     SCMI answer from the M7.
3. **A failed load could not be recovered.** The board has no remote power
   control, and this lease does not allow power-cycling.
   - `imx_rproc` writes the ELF segments into M7 TCM from the A55 before it
     asks the SM to start the core.
   - It is not known whether the A55 can access that memory under this SM.
     If it cannot, the kernel could fault or hang (inferred, not checked),
     leaving the shared board unusable until someone recovers it by hand.
   - The risk was not worth taking for a run whose output could not be read
     anyway (points 1 and 2).

The host build of the app was also skipped. A build cannot change any of
these three points. It would also mean fetching the Zephyr workspace and SDK
for the first time on this machine, which is too slow for this item's time
box.

## 4. Post-run checks (observed, 2026-12-01 16:43 UTC)

```
$ systemctl is-active weston
active
remoteproc0 neutron-rproc offline rproc-neutron-rproc-fw
remoteproc1 imx-rproc     offline rproc-imx-rproc-fw
firmware_class.path = (empty)
```

- Weston: `active` (unchanged).
- remoteproc state and firmware names: the same as before the run (both
  `offline`).
- `firmware_class.path`: still empty.
- Nothing was written on the board: no file under `/tmp` or anywhere else,
  and no sysfs write. Only read commands ran over ssh.

## 5. Ownership answers

None. The M7 side of the display ownership question stays as recorded in
[../imx95-verdin-sm-config.md](../imx95-verdin-sm-config.md) §9.4-§9.5:
read from source and inferred, **not observed**.

## 6. What a useful run needs

- **A way to read the output.** Either:
  - lease the board's serial console as well and capture `LPUART3`, after
    checking which connector it reaches on Mallow
    ([../imx95-m7-console.md](../imx95-m7-console.md)); or
  - add a resource table with a trace buffer to the app, so that
    `scripts/imx95-m7-log.sh` can read it over ssh.
- **A way to start the M7.** Linux remoteproc cannot start it under the
  shipped SM (§9.5, inferred). The M7 starts only if something with the
  right to boot LM1 starts it, for example a boot container that holds an M7
  image. The board rules forbid that change on the shared board.
