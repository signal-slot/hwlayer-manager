# WP5-07 on the OK3572-C without `CONFIG_DRM_IGNORE_IOTCL_PERMIT`: host-only plan

Plan text only, written 2026-12-20. **Nothing was run for this page**: no board, no console, no kernel build, no
boot. No new source was fetched; every row cites a repository page. Portability evidence only; it counts toward
no milestone (not M1, M2 or M3).

It is the roadmap step "WP5-07 on a kernel without the bypass". It builds on the lessee session of
[`wp5-lease-client-runbook-ok3572.md`](wp5-lease-client-runbook-ok3572.md) and does not edit any source note.

Tags: **read from source** (a repository page that itself read a file, named), **observed <date>** (a named dated
record), **inferred**, **not measured**. A statement about the board is a copy of a dated record and may be stale.
No address, host name, credential, serial path or farm id belongs in this page or in anything the session writes.

## 0. Preconditions this plan cannot meet by itself

| # | Precondition | Tag |
|---|---|---|
| 1 | The lessee session (runbook above) has produced a dated page with the patched Weston as a dlm lessee on DSI-1 and the harness on HDMI-A-1, on the **factory** kernel. Without it there is no baseline to compare. | not measured (that session is a separate plan item) |
| 2 | A decision that the console resource may be used for **input**. The runbooks limit console and power to recovery only. | read from source (`wp5-lease-client-runbook-ok3572.md` section 1; `ok3572-oneshot-kernel-boot-source.md` section 3); the decision is **not measured** |
| 3 | A test kernel `Image` plus device tree exists, built outside this plan. | not measured; no such build exists in the repository |
| 4 | U-Boot can be interrupted and has a network device or a card slot (section 2). | not measured |

If 2, 3 or 4 fails, the plan stops at "blocked" and the board is never touched.

## 1. Kernel options and what each is missing

| Option | What it is | Missing / unknown | Verdict |
|---|---|---|---|
| A. Vendor kernel, `CONFIG_DRM_IGNORE_IOTCL_PERMIT` cleared | The factory config (board `/proc/config.gz`, observed 2026-12-20, has `=y`) with only that option off. The option is `bool`, `depends on DRM && NO_GKI`, no help text, no dependents seen; set by `rockchip_linux_defconfig`, not by `rk3572.config` (read from source, `ok3572-kernel-without-permit-bypass-source.md` (a) rows 1-3). Off, `drm_ioctl_permit()` applies the root-only, auth, master and render-node checks (read from source, same, row 5; `rk3572-drm-ignore-ioctl-permit-source.md` section 3). | The Forlinx kernel tree is a packaged SDK, not fetched (not measured). The public pin is 6.12.69 against the board's 6.12.58 (read from source, same note section 0), so a build from the pin is not the factory kernel; whether display, Mali or device-tree files differ: not measured. Which defconfig Forlinx uses: not measured. The Mali kernel driver must match the factory userspace blob (inferred). The vendor's reason for the option: not measured. Whether vendor Weston, `libmali` or `librga` need it: not measured. | **The only route.** |
| B. Mainline kernel | No such option exists; the gate is always on (read from source, `rk3572-mainline-kernel-source.md` section 4, v7.3). | No `rk3572` in the VOP2 match table, the DSI2 or DW-HDMI-QP glue, or the devicetree directory; the RK3576 VOP2 has 3 VPs and no Msmart, the RK3572 has 2 VPs plus Msmart at another base (read from source, same note sections 1-3, 5). Clock, GRF, PHY drivers and block compatibility: not measured. Inferred a real port, not a config change. | **Not a shortcut; excluded.** It cannot bring up a display path today (that note's conclusion, inferred). |

Config for A (inferred from the notes above): take the board's `/proc/config.gz` as the starting config, change
only that option, build `Image` and the board device tree from the closest tree available, keep the factory
module set and Mali. If the Forlinx tree cannot be had, the kernel is a public-pin approximation and the page must
say so; any difference seen would then not be attributable to the option alone (inferred).

A control is needed because of that: **before** the no-bypass run, boot the same build with the option **on** once
(same procedure, section 2). A failure that also shows with the option on is the build, not the bypass (inferred).
Whether the extra boot is affordable: not measured.

## 2. Booting it once without writing flash

All rows are about the public RK3576 U-Boot flow as a stand-in; the tree has no RK3572 file (read from source,
`ok3572-oneshot-kernel-boot-source.md` section 0). Transfer to this board is inferred. Not measured: U-Boot
version and origin, autoboot interruption, network/USB/card support, exact boot container.

1. Read-only first, in an ordinary ssh session: `/proc/cmdline` (keep it out of the repository; it names the
   console UART), `/proc/config.gz`, partition table, whether a card slot is populated (that note section 5 step 1).
2. Power-cycle through the power resource and read the console for the banner. Rockchip's `BOOTDELAY=0` at the
   RK3576 stand-in means autoboot is not stopped by a normal delay (read from source, same note section 1 row 7);
   how it is stopped is not read. **If it cannot be interrupted, stop** (or use the card/network `boot.scr` or
   extlinux entry, which writes nothing to eMMC, inferred).
3. At the prompt, one of: `tftp` the `Image` and dtb into the load addresses, set `bootargs` from the factory
   cmdline, `booti`; a card with `extlinux/extlinux.conf` or `boot.scr`; or `fastboot` with a host-side `boot`
   verb (inferred from U-Boot convention; Rockchip's handler not read). RK3572 load addresses are not measured
   (RK3576 values: read from source, same note row 6).
4. **Never** `saveenv`, `fastboot flash`, `rockusb`, `rkdeveloptool` writes, or a `boot`-partition write; these
   change flash (read from source / inferred, same note sections 2 and 4). A card left in the slot may win boot
   order (read from source, row 5), so the card is removed again at the end if it was used.
5. The factory root device from the factory cmdline is reused, so the eMMC is only mounted as usual (inferred).
6. If the kernel hangs or the device tree is wrong, a power cycle returns to the stored kernel (inferred, not
   measured). A U-Boot that no longer boots at all would need maskrom recovery; no path is recorded (not measured),
   which is why step 0.4 and the ability to stop are preconditions.

## 3. Session steps that differ from the lease-client runbook

The runbook's sections 2-10 stay as written. Differences:

| Runbook step | Difference for this plan | Tag |
|---|---|---|
| 0, preconditions | Add section 0 above. The runbook's "board kernel has `=y`" row is replaced by the test kernel's config. | proposal |
| 2, preflight | Do it **twice**: once on the factory kernel (ssh, read only), once after the one-shot boot. After the boot record `uname -v` (it must differ from the factory build string `Wed Jun 3 17:53:48 CST 2026`, observed 2026-12-20) and `zcat /proc/config.gz \| grep IGNORE_IOTCL_PERMIT`: the line must be **absent or `is not set`**. If it still reads `=y` the run is void. | proposal; factory string observed 2026-12-20 |
| 2.6, libraries | Unchanged userland; the kernel is the only variable. Check the Mali kernel/user pairing loads (`dmesg`, Weston log); a Mali mismatch is a build failure, not a bypass result. | inferred |
| Boot ordering | Factory Weston is **not** running guaranteed: after a one-shot boot `S49weston` has started it on the test kernel, so it may already hold `card0`. Run the runbook's section 4 stop as usual. Its start with the test kernel is itself an observation (section 4 row 6). | inferred |
| 4, dlm first | Unchanged order: dlm opens `card0` first and is master. With the option off, dlm **must** be master to create leases (read from source, `rk3572-drm-ignore-ioctl-permit-source.md` section 4(b)). A `Permission denied` in `dlm.log` is a result to record, not an error to work around. | read from source; outcome not measured |
| 5-6, clients | Unchanged commands. Do **not** add any workaround for a refusal (no `root`-only `SET_MASTER`, no opening `card0` from a client). A Weston that falls back to `card0` is "not a lessee run" (runbook section 12). | proposal |
| 8, bypass dependence | Replaced by section 4 below. | proposal |
| Extra cases | Add the negative controls of section 4 only if time on the leased board allows; each is its own recorded case. | proposal |
| 10, teardown | Replaced by section 5 below (reboot back to the factory kernel is now required, not forbidden). | proposal |

## 4. Observations that would show non-dependence on the option

Each is **not measured** until a dated page records it. They are judged with the existing tools:
`scripts/lease-bypass-judge.py` for the `clients` snapshots (its verdict is inferred from a snapshot plus upstream
semantics, not a kernel test; its README says so), `scripts/coexistence-summary.py` for the verdict lines and
`scripts/check-coexistence-page.sh` for the page.

| # | Observation | What it shows | Tag |
|---|---|---|---|
| 1 | Config line absent or `is not set` on the running kernel (section 3). | The run is on a kernel without the option. Without it nothing below counts. | not measured |
| 2 | dlm is up, its leases for DSI-1 and HDMI-A-1 are created, `clients` shows dlm with `master=y`. | `MODE_CREATE_LEASE` passed the `DRM_MASTER` gate that the option would otherwise skip. | not measured |
| 3 | The patched Weston log names an imported lease fd for DSI-1 (not `card0`); the harness holds the HDMI-A-1 fd; `clients` shows both as `master=y`, `lease-bypass-judge` says `NOT-NEEDED`. | Both clients modeset as lessees. Upstream a lessee is master of its lease (read from source, `rk3572-drm-ignore-ioctl-permit-source.md` section 4(a)). | not measured |
| 4 | HDMI-A-1 KVM pictures judged by `camera-check.py` or the scenario-expect judge pass, as on 2026-12-20. | The harness drew on its lease on this kernel. | not measured (the 2026-12-20 pictures are observed 2026-12-20 on the factory kernel only) |
| 5 | A DSI-1 picture or, failing that, Weston log lines for the DSI-1 output and atomic commits without error. | The lessee modeset on DSI-1. A picture is only possible if the panel is observable; that is a separate source note and is not measured. | not measured |
| 6 | **Negative control, optional:** an unprivileged, non-master client attempts `MODE_CREATE_LEASE` or `MODE_SETCRTC` and gets `EACCES`/`EPERM`. On the factory kernel the same attempt succeeded (observed 2026-12-20, non-master lease and modeset cases). | The option is really off in effect: without this the config line is the only evidence. | not measured |
| 7 | No `EACCES`/`EPERM` in the logs of dlm, Weston, harness, and no new kernel error in `dmesg` beyond the baseline. | Nothing in the run needed a check the option removes. | not measured |
| 8 | The factory `weston` (opens `card0` itself as master, observed 2026-12-20 preflight) starts cleanly on the test kernel. | The image's own stack did not rely on the option. Record either way. | not measured |

Reading the outcomes (inferred):

- 1-5 and 7 pass: the run "does not depend on the option **by observation on a kernel without it**", the strongest
  tag the roadmap can reach. It still says nothing about other kernels, other firmware or the picture on DSI-1
  unless observation 5 was met.
- 2 fails with `Permission denied`: dlm was not master (another fd opened first) or the vendor gate differs from the
  read tree. Record which; do not repeat with a different order unless the runbook allows.
- Weston or harness fail where they worked on the factory kernel: a dependence **on the option** is shown only if
  the option-on control boot of section 1 passes and the option-off boot fails the same case. Otherwise the cause is
  unattributed (build, Mali, device tree).
- The option-on control cannot be run: report "build difference not excluded".

## 5. Restore and Torizon-free safety steps

The Verdin AM62P and Torizon are **not involved**. This board's own factory boot is the thing to restore.

1. Stop only what the session started, by name or pid, in the runbook's section 10 order; remove `$W`, redacted
   logs fetched first (runbook section 10 steps 1-2). Remove the card or network boot entry if one was used.
2. **Return to the factory kernel without writing flash**: power-cycle through the power resource. The stored
   kernel boots again because nothing was written (inferred, not measured). Do not `saveenv`.
3. Over ssh confirm the factory kernel: `uname -v` ends `Wed Jun 3 17:53:48 CST 2026` and `/proc/config.gz` again
   shows `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y` (expected, not measured).
4. Restore Weston through `/etc/init.d/S49weston`: if the boot already started it, check it; otherwise
   `S49weston start`. Confirm over ssh as in runbook section 10 step 4: `weston`, `weston-keyboard`,
   `weston-desktop-shell` and `tee` running with the parents found in preflight, `clients` shows `weston` master
   `y` only, `/var/log/weston.log` shows `Output 'HDMI-A-1' enabled` and `Output 'DSI-1' enabled`, both CRTCs active.
   Print `weston restored by S49weston: yes`.
5. Leave the board on its **factory boot**: stored kernel, stored U-Boot environment, no card, no network boot
   entry, nothing under `/tmp`, no change to `/etc`, DRM, udev or seat configuration (as in the runbook).
6. If the board does not come back on its factory kernel after two power cycles, stop and use the console resource
   for recovery only; record "not restored" and report; do not write flash to fix it, and do not edit any script.
   Maskrom recovery has no recorded path (not measured); that case is a question for the user.
7. State after goes in the dated page as a table: kernel string, config line, processes, holders, CRTCs, `/tmp`
   content, "no flash write, no `saveenv`, no install" (each only if true and observed).

## 6. Not measured, summary

The Forlinx kernel tree and its match with the public pin; the vendor reason for the option; whether any image
component depends on it; U-Boot version, autoboot interruption, network/card/USB support, console input
permission; the boot container; whether a plain power cycle restores the stored kernel; Mali pairing of a rebuilt
kernel; every observation of section 4. The mainline route is excluded by `rk3572-mainline-kernel-source.md`
(inferred); it is not measured on a board.

## Note for the planner

The test-kernel build (section 0.3) and the console-input decision (0.2) are the two items that would have to exist
before this can be scheduled; neither is part of this page.
