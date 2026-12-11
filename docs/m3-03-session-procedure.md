# M3-03 board session procedure (Verdin AM62P)

Status, 2026-11-29: **a desk procedure. It is not a report and has no results.** Nothing here was run, no board was used, and every timing is either cited to the file that gives it or marked *not measured*. The M3-03 app it runs is a host-checked draft that has never been built ([`tests/board/am62p_r5f_m3_03/README.md`](../tests/board/am62p_r5f_m3_03/README.md)).

It is for the future session of [`open-issues.md`](open-issues.md) M3-03 (safety layer and producer failure under real R5F and DSS concurrency; [`m3-roadmap.md`](m3-roadmap.md)). What the scenes are: [`m3-03-board-test-design.md`](m3-03-board-test-design.md). Pass criteria and parameters: [`m3-03-test-plan.md`](m3-03-test-plan.md). How an R5F producer fails and what Linux sees: [`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md). The route and the restore are those of the first session: [`board-test-am62p-r5f.md`](board-test-am62p-r5f.md), [`m3-am62p-test-plan.md`](m3-am62p-test-plan.md) section 7, [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md).

Console line names (checked 2026-12-01 against the `printf`, `printk` and `env->log` formats under [`tests/board/am62p_r5f_m3_03/`](../tests/board/am62p_r5f_m3_03/)): `BEGIN`, `SETUP`, `SCENE <n> <name>`, `HOLD <n> <name>`, `SWEEP 10`, `BURST 11`, `FLUSH 12 <name>`, `DRAW`, `PANEL`, `HOST` (host program only), `RESULT PASS|FAIL`. **Missing from the sources:** `HIST`, `STEP`, `RESULT M3-03`, `T_us` and `tick_ns`: an earlier version of this document used them and no source prints them. The test plan may still name them; this document does not.

Tags: **source** = stated in the linked file; **inferred** = follows from it; **not measured** = no document gives a value.

## 1. Order of the session

One image is one remoteproc start. A second start needs a reboot, because a second stop fails on this board (source: [`board-test-am62p-r5f.md`](board-test-am62p-r5f.md); reasons in [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md) section 2). So the order is a list of images, each followed by a reboot.

| Step | What | Why here |
|---|---|---|
| 0 | Record the "before" state of the board (section 4, row "session start"), on Torizon, core offline | The snapshot must be taken before anything is stopped or unbound ([`am62p-state-snapshot-README.md`](../scripts/am62p-state-snapshot-README.md)) |
| 1 | Image A: the eight base scenes, if the first session has not already passed them | M3-03 is blocked by the first session: the real GO-bit behaviour is the input of the timing sweeps ([`m3-roadmap.md`](m3-roadmap.md)). If the first session passed, skip A and the reboot after it |
| 2 | Reboot into Torizon (only if A ran) | A second image needs a reboot |
| 3 | Image B: [`am62p_r5f_m3_03`](../tests/board/am62p_r5f_m3_03/README.md), scenes 9 (producer-stop), 10 (flip-sweep), 11 (burst), 12 (cache), in the order the image runs them | The four scenes stop and restart the producer inside the firmware. None of them forces a core fault, so none leaves the core halted (inferred from the README's scene table) |
| 4 | Reboot into Torizon | Same reason |
| 5 | **Optional, last:** fault-forcing steps (a deliberate fatal fault in the R5F, image C), then Linux-side stop experiments | See the next paragraph. No such image exists in the repository; it would be new work |
| 6 | Closing restore (section 6) | Owner rule, 2026-11-25 |

**Why fault-forcing comes last.** After a fatal fault the default Zephyr handler prints the dump and `Halting system`, and `arch_system_halt` locks interrupts and spins in a loop. It is not a wait-for-interrupt, and it sends no message to Linux, so remoteproc `state` stays `running` and nothing new appears in `dmesg` (source: [`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md), sections 1, 4 and 6). Linux can only stop it: the K3 stop sends a shutdown message, waits 5000 ms for an answer that never comes, logs the timeout and halts the core anyway (source: [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md) section 2, row C; the combination with a spinning core is inferred in [`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md)). So budget a stop of about 5 s, and a second start after that needs a reboot. Whether that stop succeeds on the board's kernel is open question 8 of that study: *not measured*. The Toradex kernel was not read there either. Because the halted core also stops the vsync callback and so the latch counting (source: same study, section 2), no scene can follow a fault in the same image.

Inside image B the scenes cannot be reordered without changing the firmware, which this procedure does not do. The scene 12b (draw without the cache clean) is an observation, not a fault.

## 2. Image configuration (recommendation)

These are recommendations for whoever builds image B (or C). This document changes no `prj.conf`.

| Setting | Recommendation | Source |
|---|---|---|
| `CONFIG_FAULT_DUMP=2` | Set it before any fault is forced. The fault status text (`Synchronous External Abort @ ...` and so on) is printed only at this level | [`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md), section 1 row 3 and "Next steps for the board items" |
| `CONFIG_EXCEPTION_DEBUG=y` | Set it together with the above | same, "Next steps" |
| `CONFIG_RAM_CONSOLE_BUFFER_SIZE` | Large enough that the whole run does not wrap, small enough for the R5F's carve-out. The ring wraps and overwrites from byte 0, and the text shown after a wrap starts mid-stream | [`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md) (trace row of section 4). The current value is in [`prj.conf`](../tests/board/am62p_r5f_m3_03/prj.conf) (16384 bytes); the app's README says it is *to be chosen on the board*. The scenes print about 80 lines, some 7 KB on the host run, more with `M3_SWEEP_*` raised (comment in `prj.conf`). The size the board's carve-out allows: *not measured* |
| `CONFIG_RESET_ON_FATAL_ERROR` left off | With it, Zephyr calls `sys_reboot`, which on this tree ends in `Failed to reboot: spinning endlessly` (no K3 `sys_arch_reboot` found), so the core would still spin | [`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md), sections 1 and 3a |

A fault dump is only useful if it is read before the ring is overwritten. Read `trace0` as the last action before the stop (section 3, step "after, core halted").

## 3. What a failure mode does, and when to record

Recordings: *before* = after the image is running and healthy at the point just before the step; *after* = after the step and, where the core is halted or restarted, again after the stop. Timestamps come from the host that runs the ssh commands, not from the board.

Merged scripts that collect each item:

- `am62p-state-snapshot.sh` ([README](../scripts/am62p-state-snapshot-README.md)): remoteproc name, state and firmware, bound display and remoteproc drivers, unit states, DRM connector status, `ostree=` and OS version. Read-only, on the board.
- `am62p-r5f-run.sh` ([README](../scripts/am62p-r5f-run-README.md)): loads the image, copies new `trace0` lines and new kernel lines into its log every `--interval` seconds. It leaves the core running on purpose.
- `am62p-trace-extract.py` ([README](../scripts/am62p-trace-extract-README.md)): turns a raw `trace0` dump into the run's own console lines (drops NULs, finds the last run).
- `am62p-dss-regdump.sh` ([README](../scripts/am62p-dss-regdump-README.md)): a board-side, read-only collector of the DSS video-port and plane registers in the `regdump` format (`ssh <board> sh -s < scripts/am62p-dss-regdump.sh`). It has the GO bit (`VP CONTROL` bit 5) but **no interrupt status registers**. Its default offsets were written from memory and were not verified when its README was written; its values, the GO bit included, are not evidence until the offsets are checked. It may print `REGDUMP SKIP: <reason>` (no `devmem`, `/dev/mem` unreadable, `STRICT_DEVMEM`). Not run on a board.
- `am62p-dss-regs.py` ([README](../scripts/am62p-dss-regs-README.md)): a host parser for a saved register text. It does **not** read the board.
- `am62p-torizon-check.sh` ([README](../scripts/am62p-torizon-check-README.md)): read-only ssh check that Torizon is up, used at the end only.

| Failure mode | Remoteproc state | `dmesg` | `trace0` | DSS VP status | DSS VP IRQ status |
|---|---|---|---|---|---|
| **Producer stop** (scene 9 a, b, c: stop in the firmware, core healthy) | Before and after: `am62p-state-snapshot.sh`, expect `running` both times (inferred: the core is healthy) | Manual: `dmesg` before and after, kept in full. Expect nothing new (inferred, no message goes to Linux) | `am62p-r5f-run.sh` log, then `am62p-trace-extract.py`; the `SCENE 9 ...` lines and the `HOLD 9 ...` lines mark each stop | Manual: save the VP control and size registers in the `regdump` format per hold, then read with `am62p-dss-regs.py`. No board-side collector is merged | Manual: no merged collector reads them. Registers, bits and per-scene expectations: [`am62p-dss-irq-source.md`](am62p-dss-irq-source.md) and [`am62p-dss-irq-scene-plan.md`](am62p-dss-irq-scene-plan.md) (desk notes, nothing observed). The board test code does not read, enable or clear them; the sampler must never write (scene plan section 2) |
| **Flip sweep and burst** (scenes 10, 11: refusals, drops, race at a frame start) | As above | Manual, as above. Any new line is a finding | `am62p-r5f-run.sh` log and `am62p-trace-extract.py`; the `SCENE 10 flip-sweep`, `SWEEP 10`, `SCENE 11 burst`, `SCENE 11 burst-long` and `BURST 11` lines and the final `RESULT PASS` or `RESULT FAIL` line are the verdict input | Regdump (read-only, offsets unverified) before the scene and at the end hold | Manual, before and after: **`SYNC_LOST` and plane underflow after the scenes that disable the application plane** (advisory i2097; [`am62p-dss-irq-scene-plan.md`](am62p-dss-irq-scene-plan.md) table 2). The bit 4 identity of SYNC_LOST is unconfirmed for the AM62P ([`am62p-dss-irq-source.md`](am62p-dss-irq-source.md)); status bits are sticky unless cleared, and tidss, if still bound, clears them, so they are untrustworthy then |
| **Cache test** (scene 12a, 12b) | As above | Manual, as above | As above; the `FLUSH 12 cache-flush` line prints the clean's size and alignment, and `FLUSH 12 cache-no-flush` marks the scene without the clean | Manual, as above | Manual, as above. The camera, not the registers, judges 12b |
| **Fatal fault, core halted** (image C, optional) | Before: snapshot. After: snapshot again, expect `running` while the core spins (source: [`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md) section 4). Then a stop of about 5 s, and a snapshot again | Manual: `dmesg` before; after the fault (expect nothing new); after the stop (expect the 5 s timeout line; the exact text is in [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md) section 2 row C). The state `crashed` is not expected, as the driver never reports one | `trace0` dump read **before** the stop (the file is removed at stop, source: [`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md)); save the raw bytes, then `am62p-trace-extract.py`. The extractor looks for a `RESULT` line, so a faulted run may need the raw dump read by hand | Manual: read before the fault, immediately after, and after the stop. The DSS keeps scanning out the last latched configuration read from memory each frame (inferred, [`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md) section 5); the photograph is the primary evidence | Manual: before, after the fault, after the stop. Whether the VP raises sync or underflow bits with nobody writing: *not measured* |
| **Hung thread or stalled producer** (optional, image C) | As the producer stop: `running` | Manual, expect nothing | As above; the vsync count keeps rising for a hung thread (inferred, same study section 6) | Manual | Manual |
| **Linux-side stop of a healthy core** (the restore itself) | `am62p-state-snapshot.sh` after | Manual: keep any `can't stop rproc` line | Read `trace0` before the stop | Manual | Manual |

"Manual" means the item has no merged collector: type the read-only commands by hand over ssh, keep the output unedited and file each next to the matching trace and photograph. The board-side DSS register dump is merged but has no IRQ registers (follow-up F4 of the IRQ scene plan), so the IRQ columns stay manual.

Also per test, from the plan: the photographs with their EXPECT and `camera-check.py` output, the `SCENE 10 flip-sweep: period ... us` line (the frame period), and the dropped-trace-line count ([`m3-03-test-plan.md`](m3-03-test-plan.md) section 9).

## 4. Recordings at fixed points

| Point | Record |
|---|---|
| Session start, Torizon, core offline | `am62p-state-snapshot.sh snapshot` into a file; `dmesg`; DSS VP status and IRQ status (manual); the board, BSP, kernel and panel identifiers through [`am62p-board-info-README.md`](../scripts/am62p-board-info-README.md) |
| Each image, running | The `am62p-r5f-run.sh` log; a raw `trace0` copy at the end (a stale copy is not enough) |
| Each failure-mode step | The table in section 3 |
| After the last image, before the stop | Raw `trace0`, `dmesg`, state, DSS status |
| After the closing reboot | `am62p-torizon-check.sh`, and `am62p-state-snapshot.sh snapshot` for `compare` with the first one |

## 5. Reboots

| Plan | Reboots |
|---|---|
| Image B only (the first session already passed the eight scenes) | **1**: the closing reboot |
| Image A, then image B | **2**: between A and B, and the closing one |
| A, B and fault image C | **3** |
| B and C, no A | **2** |

The count follows from "one image per start" (source: [`board-test-am62p-r5f.md`](board-test-am62p-r5f.md)). A repeat of an image after a fix is another start and costs another reboot ([`m3-am62p-test-plan.md`](m3-am62p-test-plan.md) item 8). Time per reboot: *not measured*. Run time of image B: about 100 s (estimate, not measured; the plan marks it *inferred, not measured*) ([`m3-03-test-plan.md`](m3-03-test-plan.md) section 9); the 5 s stop is from the same section's restore text.

## 6. Closing restore

Owner rule, 2026-11-25: before the task ends the board is put back on the Torizon boot chain and Torizon is confirmed up over ssh. This applies to every session, even though the remoteproc route does not change the boot chain. Source: [`m3-am62p-runbook.md`](m3-am62p-runbook.md) steps 9 and 10, [`am62p-torizon-recovery.md`](am62p-torizon-recovery.md), [`am62p-torizon-check-README.md`](../scripts/am62p-torizon-check-README.md).

1. Read `trace0`, `dmesg` and, while a scene is still on the display, the optional register dump for the last time (the trace file goes away at stop; the runbook takes the dump before its step 9). Run the session-directory check before the restore.
2. If the remote processor is running, stop it (up to 5000 ms, read from source). A failed stop (`can't stop rproc`) is recorded; the reboot in step 5 is what restores it.
3. On the board: `sh /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state`. It rebinds what the state file records as bound, starts what it records as active and deletes the state file. A unit that does not come back is recorded and left to the reboot. If the state file is gone, go on to step 5: the reboot restores the boot chain. The list of what to stop or unbind comes from the demo's `remoteproc-bringup.md`, which is not in this repository.
4. No U-Boot variable, boot medium or boot area is written. A U-Boot or boot-area "fix" is never made, in any step.
5. Reboot the board the way the lease allows (ssh `reboot`; a power cycle only if the lease grants it). It comes back on its normal boot chain.
6. Confirm over ssh: `AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh` (destination from the lease, never written to a file). Right after the reboot ssh fails or systemd reports `starting`: retry until the last line is `TORIZON UP` (exit 0), or a time limit of a few minutes passes. Put the dated output in the report's restore section. Then `am62p-state-snapshot.sh compare` of the start snapshot against a new one: `SAME` passes; a difference in `ostree=` alone may be a legitimate slot change: judge it and record it, do not hide it.
7. If the verdict is `TORIZON NOT-UP <reason>` (exit 1), retry, power-cycle if the lease allows, and follow [`am62p-torizon-recovery.md`](am62p-torizon-recovery.md) section 5. **The session does not end until Torizon is confirmed up over ssh**, or the report says plainly that it is not and why. Repeated runs of an image need this reboot and check each time, not only at the end.

## 7. What this procedure does not decide

- The values of the sweep, burst and hold parameters: [`m3-03-test-plan.md`](m3-03-test-plan.md).
- Whether an image C exists, and what it does: new work.
- The A53 as producer and the link in a real firmware build: M3-05 and the rest of M3-03 ([`m3-roadmap.md`](m3-roadmap.md)).
- Board addresses, credentials and the serial path: they come from the lease and stay out of every file.

## 8. Tools for the session

Host tools added after this procedure was written, in session order. Nothing in this section is a board observation: each tool was only run on the host (fake sysfs, fake `devmem`, synthetic maps or the host console behind the fake panel), and each README says so. *Host* means run on the machine that holds the repository; *board* means piped to the board over ssh with the destination taken from the lease, never written to a file. The report field is that of the dated report that [`check-m3-03-report.sh`](../scripts/check-m3-03-report-README.md) checks. Tags: **source** = stated in the linked README; **inferred** = follows from it.

| When | Tool | Where | Input, output | Report field |
|---|---|---|---|---|
| After the build, before step 0 | [`map-symbol-provider.py`](../scripts/map-symbol-provider-README.md) | host | Input: the build's `zephyr.map` and the symbol names. Output: per symbol the archive member, section and address, any `DUPLICATE`, and what pulled it in (source). Base names only by default | `memclr4`: the object that supplies `__aeabi_memclr4` (M3-05 item C3) |
| Step 0 and step 3, while a scene is on the display | [`am62p-dss-regdump.sh`](../scripts/am62p-dss-regdump-README.md) | board, read-only | Output: `regdump` lines, or `REGDUMP SKIP: <reason>` with exit 0 when `/dev/mem` or a `devmem` tool is not usable (source). Read it with [`am62p-dss-regs.py`](../scripts/am62p-dss-regs-README.md); its `--irq` flag adds the `VP IRQSTATUS` value and decoded bit names (FRAMEDONE, VSYNC_EVEN, VSYNC_ODD, SYNC_LOST, others as `bit<N>`) to the Markdown table, and the JSON always carries `irqstatus_raw` and `irqstatus` (source: its README; the bit names are read from the Linux `tidss` driver). Use `--irq` when the register log is meant to show a sync-lost or frame-done bit next to a photograph. The register offsets offsets were corrected against the study after the first version; the README says which parts are still unchecked | Register log that goes with each photograph |
| Before image B | [`am62p-gobit-sample.sh`](../scripts/am62p-gobit-sample-README.md) | board, read-only | Output: `GOSAMPLE <ns> <hex>` lines, or `GOSAMPLE SKIP: <reason>` (source) | Raw input of the next row |
| Right after the sampling | [`am62p-gobit-stats.py`](../scripts/am62p-gobit-sample-README.md) | host | Input: the sample file, and with `--commits` a commit-time file plus `--commit-clock-offset-ns`. Output: `SETPERIODS`, `SETUS`, `INTERVAL` and `BOUND:` lines (source). A sampled set time is shorter than the real one; the bound is the figure to use. Whether a read returns the shadow or the working copy is not established there, so say so next to the number | `go-bit` and `commit-to-latch` (a number with unit, or `not measured: <reason>`) |
| After the two numbers | [`am62p-m3-03-params.py`](../scripts/am62p-m3-03-params-README.md) | host | Input: `--frame-us`, `--go-set-max-us`, `--commit-to-latch-us`, optional `--set M3_NAME=VALUE`. Output: a table and one `-DEXTRA_CFLAGS=...` argument for `west build --` (source). The values are inferred starting points, not results | `m3-params`: which `M3_*` values and `--set` overrides were applied, tagged inferred |
| Before the build of image B | [`check-am62p-m3-03-params.sh`](../scripts/check-am62p-m3-03-params-README.md) | host | Input: none (a fixed matrix of `-D` sets; it does not take the params tool's line). Output: `PARAMS <set>: PASS\|FAIL`, then `PARAMS PASS\|FAIL` (source). Run it as a guard that the source still builds and its `_Static_assert`s still bite | Not a report field; mention it in the host-time line |
| Step 3, around the run | [`am62p-r5f-run.sh`](../scripts/am62p-r5f-run-README.md) | board | Input: the image under `/tmp`, the remoteproc index and a stop file. Output: a log of `trace0` copied until a `RESULT` line, plus the state file used by `restore` (source). Rehearse it on the host first with [`am62p-r5f-run-m3-03.test.sh`](../scripts/am62p-r5f-run-m3-03.test.sh), a dry run against a fake sysfs and a host console; it shows the script's flow, not the board's. In the log, read the console up to `RESULT` | `r5f-run-script`, `RESULT`, the `SCENE 9` to `SCENE 12` lines |
| After step 3, on the log | [`am62p-m3-03-console-compare.py`](../scripts/am62p-m3-03-console-compare-README.md) | host | Input: the board console and the host reference from [`check-am62p-m3-03-c.sh`](../scripts/check-am62p-m3-03-c.sh). Output: `MATCH`, `DIFF` or `MISSING` per scene and HOLD, then `COMPARE PASS\|FAIL`; exit 0, 1 or 2 (source). It reads no photograph | Console-versus-host line of the scene results |
| Before the photographs, per HOLD | `am62p-scenes.py expect --hold` ([README](../scripts/am62p-scenes-README.md)) and [`camera-check.py`](../scripts/camera-check-README.md) | host | Output: the EXPECT JSON of one HOLD line. For `HOLD 12 cache-flush` (12a) it now also has an `absent` list: the other one of blue and green, the colour of the frame before, must stay below the threshold in every region that expects the new colour, and `camera-check.py` judges it as `PASS\|FAIL absent ...` (source). It catches the old frame staying on the panel; it is not a cache-miss detector, since in 12a the buffer already holds the new colour from scene 11 (source: the scenes README). `HOLD 12 cache-no-flush` (12b) has no `absent` entry on purpose: the cache study allows white, old-colour bands or black there (source: [`m3-03-cache-coherency-source.md`](m3-03-cache-coherency-source.md)). Whether the board shows any of this is *not measured* | The per-HOLD photo verdicts |
| After the photographs, before they are committed | [`check-photo-metadata.py`](../scripts/check-photo-metadata-README.md) and [`check-photo-metadata.sh`](../scripts/check-photo-metadata.sh) | host | Run `python3 -I scripts/check-photo-metadata.py --strip raw.jpg docs/m3-03-am62p/<name>.jpg` for each picture, then `sh scripts/check-photo-metadata.sh` over the tracked pictures. They find and remove EXIF, XMP, IPTC, comments and PNG text chunks that can carry device serials, owner names, host names or GPS (source). Pixels are not decoded, so a serial visible in the picture is not found. Stripping changes the file: take the SHA-256 for the manifest from the stripped file (inferred from its README) | Not a report field; the committed pictures |
| After the photographs | [`am62p-photo-manifest.py`](../scripts/am62p-photo-manifest-README.md) with `--scenes 9-12` | host | Input: `sceneN-<hold>.jpg\|png` photographs and `sceneN-<hold>.txt\|json` [`camera-check.py`](../scripts/camera-check.py) outputs. Output: one `Scene N (hold NAME)` line per HOLD with the verdict and a SHA-256 (source). It cannot tell whether a HOLD is missing: compare the names with the console. A picture is judged together with the console and the register log, never alone | The per-HOLD photo lines |
| Step 6, restore | [`am62p-torizon-check.sh`](../scripts/am62p-torizon-check-README.md) | host, over ssh | Output: a last line `TORIZON UP` (exit 0) or `TORIZON NOT-UP <reason>` (exit 1) (source). Paste it verbatim | `TORIZON UP` line |
| After every input above exists, to start the report | [`am62p-m3-03-report-skeleton.py`](../scripts/am62p-m3-03-report-skeleton-README.md) | host | Input: `--date` and the session's own files (`--console`, `--gobit-stats`, `--params-file`, `--map-symbols`, `--photo-manifest`, `--camera-check`, `--torizon-check`, repeatable `--host-time LABEL=TEXT`). Output on stdout: a draft of `docs/m3-03-am62p-report-<date>.md`; every missing input becomes `not measured: <reason>` (source). Redirect it to the dated file. A draft is not a result: the tool cannot fill `torizon-up`, `m3-params` or `host-time` without their inputs, and the sections for board, BSP, kernel, panel, image and repeat runs are added by hand (source) | The report draft |
| Last, before the report is committed | [`check-m3-03-report.sh`](../scripts/check-m3-03-report-README.md) | host | Input: `docs/m3-03-am62p-report-<date>.md`. Output: `REPORT <check>: ok\|MISSING` lines, then `REPORT PASS\|FAIL` (source). The line forms it needs (`SCENE <n>` and `RESULT` at line start; a reason after every `not measured`) are listed in its README | The whole report |

The report skeleton is run after the manifest and the Torizon check, and then [`check-m3-03-report.sh`](../scripts/check-m3-03-report-README.md) runs on the finished file (inferred from the two READMEs).

Order inferred from the data flow: the sampling and its statistics feed the parameters, the parameters feed the build, and the run feeds the comparison and the manifest. The sampler itself does not change the boot chain, so by itself it does not trigger the restore rule of section 6 (source: its README); the run of image B does.

The Torizon check, the register dump and the sampler need the board's ssh destination from the lease. None of these tools may print an address, host name or serial path into a file that goes into the repository.
