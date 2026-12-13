# M3-03 with the producer on the A53: design draft

Status, 2026-12-09: **this is a design only.** It has no code, nobody built or ran anything for it, no device was used, and it measured nothing. Every timing in it is **not measured**. Every claim carries a tag:

- **read from source**: a file in this repository says it (the file is named). When the named file is a dated board report, the tag passes that report's dated record on. This item did not check it again.
- **inferred**: a design choice, or a conclusion from the lines tagged nearby, or general Arm or Linux knowledge that this item did not re-read. It is a hypothesis for a later item to check.
- **not measured**: only a board run can answer it.

[`m3-remaining-roadmap.md`](m3-remaining-roadmap.md) (a) lists "a producer on the application cores" as not designed (read from source). This page is that design. It is based on [`m3-03-board-test-design.md`](m3-03-board-test-design.md), [`m3-03-test-plan.md`](m3-03-test-plan.md), [`m3-03-cache-coherency-source.md`](m3-03-cache-coherency-source.md), [`m3-03-detection-design.md`](m3-03-detection-design.md), [`twoplane-backend.md`](twoplane-backend.md), [`mcu-memory-trust.md`](mcu-memory-trust.md), [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md), [`am62p-dt-source.md`](am62p-dt-source.md), [`am62p-dss-sharing-source.md`](am62p-dss-sharing-source.md), [`am62p-zephyr-upstream-source.md`](am62p-zephyr-upstream-source.md) and the first session's report [`m3-am62p-report.md`](m3-am62p-report.md) (session of 2026-11-29/30). It also uses the draft firmware [`tests/board/am62p_r5f_m3_03/`](../tests/board/am62p_r5f_m3_03/README.md).

This page has no board address, host name, IP address, serial number or UART path. It also gives no physical memory address: it names regions and leaves their addresses to the source studies linked above.

## 1. What changes, and what stays

| Point | Today (scenes 9 to 12) | In this variant | Tag |
|---|---|---|---|
| Engine, backend, safety layer, GO bit | All four on the MCU R5F: `ce_*` calls through `backends/twoplane`, against the demo module's DSS driver | Unchanged: they stay on the R5F. The R5F stays the only writer of the DSS registers and the only caller of the engine | read from source (`m3_03_scenes.c`, `twoplane-backend.md`) for today; the variant is inferred |
| Producer steps (`ce_begin_write`, draw, `ce_finish_write`) | Run interleaved in the R5F's single loop. The R5F draws the application buffers itself (`fill_app`, then `env->flush`) | **Drawing moves to a Linux process on the A53.** The R5F keeps the engine calls. It makes them when the A53 asks, through the transport of §3 | read from source (`m3-03-board-test-design.md`, "The producer, and what concurrent can mean here"); the split is inferred |
| Concurrency | The vsync interrupt against one firmware thread. "Concurrent" producer steps are a fixed interleaving | Two cores that run truly in parallel. The A53 writes pixels and ring entries at times the R5F does not choose | inferred |
| Who writes the application pixels | R5F, through its own D-cache (write-back if the shared K3 MPU table applies) | Only the A53. In this image the R5F writes **no** application pixel, so every application colour in a photograph comes from the A53 | read from source (`m3-03-cache-coherency-source.md` (a)) for today; the rule is inferred |
| Safety buffers | The driver's, written by the R5F | Unchanged. The A53 never names them and never maps them on purpose (but see §7) | inferred |

The engine's API already has the hooks this split needs. `ce_begin_write` and `ce_finish_write` mark a buffer as being written and as done, and `ce_present` refuses a frame that shows a buffer still in `CE_BUFFER_WRITABLE`. Release comes as `CE_EVENT_RELEASED`, after the latch that replaced the buffer. `ce_finish_write_ready(buffer, token)` hands a buffer over as complete once a token signals. A pending token makes `ce_present` refuse the buffer, unless the backend registered readiness hooks (read from source: `crates/composition-ffi/include/composition_engine.h`, buffer states and readiness section). The two-plane backend registers no readiness hooks (inferred: `ce_twoplane.c` has no `ce_set_readiness_ops` call; a grep for it found none).

## 2. The shared buffers: where they live

### 2.1 Options

| Option | What it is | For | Against | Tag |
|---|---|---|---|---|
| **A. A section in the R5F firmware carve-out** | The R5F image links one aligned section, `.m3_shared`, into the 15 MiB firmware carve-out (memory region 1 of the MCU R5F). The section holds a header, the two rings of §3 and the two application buffers. The A53 maps the section's physical range | The memory exists today, and remoteproc loads it. Linux keeps the carve-out out of its linear map (`no-map`), so Linux has no cacheable alias of it. The device address equals the bus address, so the R5F, the A53 and the DSS all use the same number. It needs no device-tree change | The A53 maps it through `/dev/mem`, or through nothing at all if the Torizon kernel restricts `/dev/mem` (§5). The A53 can then write anywhere in the carve-out, including the R5F's code (§7) | read from source (`am62p-r5f-remoteproc-source.md` §4, `am62p-dt-source.md` "Verdin overrides", `m3-03-cache-coherency-source.md` (d)); for/against inferred |
| B. The vring DMA pool (memory region 0) | The 1 MiB `shared-dma-pool` that remoteproc uses for vrings | It exists, and Linux maps it write-combining | It is too small for two full-panel RGB565 buffers (2 MB each at the board test's 1280 x 800 default). It is not loadable, and remoteproc owns it for vrings | read from source (`am62p-r5f-remoteproc-source.md` §4 region 0; `m3-03-cache-coherency-source.md`, "What the test does today", buffer size); the size verdict is inferred |
| C. A new `reserved-memory` node for the frames | Like TI's 128 MiB shared-display framebuffer region | It keeps the frames apart from the R5F image, and it can be firewalled | It changes the device tree and so the boot chain. The board rule requires a return to the stock Torizon chain, and a device-tree overlay is a boot-chain change this design avoids | read from source (`mcu-memory-trust.md` A.1 for TI's region); the rest inferred |
| D. Linux allocates (dma-heap, udmabuf) and tells the R5F the address | The usual Linux route | The frames sit in Linux memory | Userspace gets no physical address from a dma-heap without a driver. The buffer would then sit in memory Linux can reuse after the producer dies, while the DSS still scans it | inferred |

**Choice: A.** It adds nothing to the boot chain or the device tree, and it uses the region that the first session already loaded an image into. The ELF's load segments all lay inside the 15 MiB region, with the DDR part ending well before its end. (Read from source: `m3-am62p-report.md`, session of 2026-11-29, "ELF against the carve-outs". The choice is inferred.)

### 2.2 Layout of `.m3_shared`

All of this is **inferred** (a proposal).

- Alignment of the section and of each part: 64 KiB for the section, and 64 bytes for each control word. 64 bytes is a multiple of the R5F line (Zephyr's default `DCACHE_LINE_SIZE` for Cortex-A/R is 32, read from source in `m3-03-cache-coherency-source.md` (b)) and of the usual Cortex-A53 line (64 bytes, not re-read: inferred). With this alignment, no line holds words that both cores write.
- Header, one 64-byte line that the R5F writes once at boot, before it maps the buffers into any plane:
  - `magic`, a layout `version` and the image's build id;
  - the offset and size of each ring;
  - the offset, width, height, stride and `CE_FORMAT_*` of each application buffer;
  - an `epoch` that the R5F increments on every producer reset (§4.3).
- Two control lines, one per writer:
  - `a53_beat`, a heartbeat counter that only the A53 writes;
  - `r5f_vsyncs`, a copy of `backend.vsyncs` that only the R5F writes.
- Ring A53 to R5F (commands) and ring R5F to A53 (events), as described in §3.
- `APP_1` and `APP_2`, each `height * stride` bytes, each aligned to 4 KiB.

The section replaces the image's `.bss` application buffers (`app_mem`). Moving them adds no memory to the image (inferred). The A53 learns where the section is from the image the session loads: the host tool reads the symbol `m3_shared` from the ELF's symbol table and passes its physical address to the producer as an argument. The producer refuses to start unless `magic`, `version` and the build id match (inferred). The R5F also prints a `SHARED` line with the section's offset in the carve-out and its size. The console then records which layout was in use (inferred).

## 3. The transport

### 3.1 Options

| Option | For | Against | Tag |
|---|---|---|---|
| **Polled shared rings in `.m3_shared`** | Needs nothing from Linux beyond the mapping of §2. The R5F already wakes at every vsync (the port's `wake`), so it can drain the command ring there and in each scene's loop. Keeps the remoteproc stop behaviour of today's image | Polling. The A53 side sleeps or spins. Latency between a write on one side and its read on the other is **not measured** | read from source (`twoplane-backend.md`, "The port": `wake` at every vsync); for/against inferred |
| rpmsg over the remoteproc vdev (OpenAMP on the R5F, `virtio_rpmsg_bus` and `rpmsg_char` on Linux) | Interrupt-driven through the MCU core's mailbox. It is the standard route | The image's resource table today has only a trace entry, so the image would need a vdev, vrings in region 0 and a Zephyr mailbox driver for the AM62P MCU R5F. Upstream Zephyr has `mbox_ti_omap` and OpenAMP resource-table support for J722S boards, and for the AM62P board definition that support is not read. Whether the Torizon kernel has the rpmsg modules is not read. rpmsg carries messages only, so the frames still need the shared memory of §2. A firmware that acknowledges the shutdown mailbox message also changes the stop path (rows C and D of the remoteproc study) | read from source (`m3-am62p-report.md`, session of 2026-11-29: `resource_table` shows one `trace` entry; `am62p-zephyr-upstream-source.md` (b); `am62p-r5f-remoteproc-source.md` §2 rows C, D); the rest inferred |
| A raw mailbox doorbell plus shared rings | Interrupts without OpenAMP | Linux's mailbox client for the MCU core is the remoteproc driver. Userspace has no access to the mailbox without a new driver | read from source (`am62p-r5f-remoteproc-source.md` §4, `mbox_mcu_r5_0`); the access verdict is inferred |

**Choice: the polled rings for the first variant. rpmsg is a later step** that would replace only the control path and keep the buffers and the message set below (inferred). This keeps the variant inside what the first session's Torizon already provides (§5).

### 3.2 Rings and messages

All of this is **inferred** (a proposal).

- Each ring has one writer and one reader. It has a power-of-two number of fixed 16-byte entries `{op, buf, seq, arg}`, plus a `head` and a `tail` in separate 64-byte lines. The writer fills the entry, issues a barrier (§4), then publishes `head`. The reader reads `head`, issues a barrier, reads the entries, then publishes `tail`.
- Commands from the A53:
  - `HELLO(epoch)`;
  - `ACQUIRE(buf)`, which asks for a buffer to draw into;
  - `DONE(buf, colour)`, which says the drawing is finished and the cache maintenance is done;
  - `SUBMIT(buf, seq)`, which asks for a frame that shows `buf`;
  - `BYE`.
- Events from the R5F:
  - `GRANT(buf)` or `REFUSE(buf, status)`;
  - `PRESENTED(seq)` and `DROPPED(seq)`;
  - `RELEASED(buf)`;
  - `RESET(epoch)`;
  - `LATCH_TIMEOUT(seq)`.

  They map one to one onto the engine's statuses and events.
- Mapping onto the engine:
  - `ACQUIRE` becomes `ce_begin_write`, and the status comes back as `GRANT` or `REFUSE`.
  - `DONE` becomes `ce_finish_write`.
  - `SUBMIT` becomes the scene's `ce_present`, with the safety buffer the scene chooses.
  - Each engine event becomes an event entry.
- The A53 must not write a buffer between `SUBMIT` and its `RELEASED`. The engine enforces this on the R5F's side: `ce_begin_write` of a submitted buffer is refused (read from source: `m3-03-board-test-design.md`, scene 11, negative control). On the A53's side only the protocol enforces it: the R5F cannot stop an A53 store (§7).
- If the event ring is full, the R5F keeps the events in its event log (`evlog` in `m3_03_scenes.c`) and counts the overflow, as the draft does for its own log. A full ring is a test failure, not a lost event (inferred; `evlog` read from source).
- `ce_finish_write_ready` with a token is an alternative to `DONE`. The R5F would call it at `GRANT` time, and `DONE` would signal the token. The two-plane backend has no readiness hooks, so `ce_present` would refuse the buffer until `DONE`. That is the same behaviour as above, with the engine holding the state. This design keeps the plain `DONE`, because the draft's scene 9 checks `CE_ERR_BUFFER_NOT_READY` on a `WRITABLE` buffer (inferred; API read from source).

## 4. Cache maintenance and ordering, both sides

| Agent | What it writes or reads | What it must do | Tag |
|---|---|---|---|
| A53, pixels | Writes `APP_n` | It depends on the mapping. Through a non-cacheable mapping (what `/dev/mem` gives for memory outside the kernel's linear map, Device or Normal-NC), no clean is needed. A barrier is still needed so that the stores complete before the `DONE` entry is published. Through a cacheable mapping (a driver, option D), it must clean to the point of coherency (`DC CVAC` per line; EL0 may issue it when Linux sets `SCTLR_EL1.UCI`), then `DSB` before `DONE`. Which mapping `/dev/mem` gives on the Torizon kernel is **not read** | inferred; the `no-map` property and the absence of a linear-map alias are read from source (`m3-03-cache-coherency-source.md` (d)) |
| A53, ring entries and `head` | Writes command entries, reads event entries | The same barrier between the entry and `head`. On a non-cacheable mapping, a `DMB` restricted to the inner-shareable domain may not order the stores for an observer outside it (the R5F). The design therefore asks for `DSB ST`, or `DMB OSHST` / `DMB SY` before publishing, and `DMB` after reading `head`. Which one is enough is an Arm-manual question that this item did not read | inferred |
| A53, reading `r5f_vsyncs` and events | Reads lines the R5F wrote | On a non-cacheable mapping, a read sees DDR. A cacheable mapping would need an invalidate. This is the reason not to use one for the control lines | inferred |
| R5F, ring and control lines | Reads command entries and `a53_beat`, writes events and `r5f_vsyncs` | If the shared K3 MPU table's write-back region covers `.m3_shared`, a read can return a **stale line** of an A53 write. The R5F must invalidate before it reads and clean (then `DSB`) after it writes. The design instead asks for an MPU region that is **non-cacheable** over `.m3_shared` (a `zephyr,memory-attr` node, or Zephyr's `__nocache` section with `CONFIG_NOCACHE_MEMORY`), and for the R5F to print the region attribute it reads back from its MPU registers in the `SHARED` line | read from source (`m3-03-cache-coherency-source.md` (a): the MPU table and its attribute, `CONFIG_NOCACHE_MEMORY` not set today); the fix is inferred |
| R5F, application pixels | None in this variant | Nothing. The R5F passes the buffer's address to the plane and never reads or writes its pixels | inferred |
| R5F, safety buffers | Writes them, the DSS reads them | Unchanged from today: clean, then `DSB`, before the flip (the cache study's step order) | read from source (`m3-03-cache-coherency-source.md` (b), (c)) |
| DSS | Reads `APP_n` and the safety buffers | Reads DDR. It is not coherent with any CPU cache unless the `dss` node is `dma-coherent`, which the cache study did not find | read from source (`m3-03-cache-coherency-source.md` (c), row `dma-coherent`); the consequence is inferred |

This is the first M3-03 case in which the R5F must **read** memory that another core wrote. That is the open case "12c" in the board-test design, which it gives to M3-05 because no other writer existed (read from source: `m3-03-board-test-design.md`, scene 12).

## 5. What Torizon must provide, without touching DRM, udev or seat configuration

| Need | How, within the rule | Tag |
|---|---|---|
| Load and start the R5F image | As in the first session: the `firmware_class` search path points at a directory under `/tmp`, then `start` goes to the remoteproc `state`. Nothing on the root file system is written | read from source (`m3-am62p-report.md`, session of 2026-11-29, "Run" steps 1 and 4) |
| R5F console | `trace0` in debugfs, as root | read from source (same report, step 5) |
| DSS for the R5F | As in the first session: I2C1 unbound so that the R5F drives the bridge, and `tidss` left bound. The A53 producer **does not use DRM at all**: it opens nothing under `/dev/dri`, starts no compositor and changes no udev rule, seat or Weston configuration. All plane changes come from the R5F | read from source (same report, step 3); the "no DRM" rule is inferred |
| Mapping of `.m3_shared` | `/dev/mem` opened as root with `O_SYNC`, `mmap` of the section's page-aligned range. The kernel must allow it: `CONFIG_DEVMEM` set, and `CONFIG_STRICT_DEVMEM`/`CONFIG_IO_STRICT_DEVMEM` not refusing a `no-map` range that remoteproc holds through `ioremap_wc`. None of these options is read for the Torizon kernel. A later board item can check them read-only (`/proc/config.gz` if present, else the `/dev/mem` open and `mmap` of one page) | inferred; `ioremap_wc` of the carve-out read from source (`m3-03-cache-coherency-source.md` (d)) |
| The producer program | One static aarch64 binary, copied into the same `/tmp` directory as the firmware and run as root over ssh. No package install and no container change. The running containers (the first session found one) are left alone | read from source (`m3-am62p-report.md`, "BEFORE" snapshot: one container running); the rest inferred |
| Restore | The same as today: `am62p-r5f-run.sh restore`, reboot into the Torizon chain, `scripts/am62p-torizon-check.sh` until `TORIZON UP`. The producer leaves nothing behind outside `/tmp` | read from source (`m3-03-session-procedure.md` step 3, `m3-am62p-report.md`, "Restore and Torizon confirmation"); that nothing else is left is inferred |
| Not needed | rpmsg modules, a device-tree overlay, a new `reserved-memory` node, UIO, U-Boot environment writes. Each one would be either a boot-chain change or something this variant can do without | inferred |

If `/dev/mem` turns out to be refused, the variant falls back to rpmsg (§3.1), or to a small out-of-tree kernel module that maps the section. Both need more from the board than this table, and both need a new decision (inferred).

## 6. Scenes 9 to 12 in this variant

The scene numbers and parts stay the same, so that the reports can be compared. The new parts get an `a53-` prefix in their `SCENE` names, so that `am62p-scenes.py` and the camera EXPECT files never mix them with the R5F-only scenes (inferred).

### Scene 9, producer stops and restarts

All rows **inferred**.

| Part | Today | A53 variant |
|---|---|---|
| 9a, stop while drawing | The loop stops between `ce_begin_write` and `ce_finish_write`, and magenta is half drawn | The producer gets `GRANT`, draws magenta over half the buffer, then stops (`SIGSTOP` from the session tool). The R5F presents a frame that names the buffer: it expects `CE_ERR_BUFFER_NOT_READY` and no commit. On `SIGCONT` the producer finishes the buffer in yellow and sends `DONE`, then `SUBMIT` |
| 9b, done and never submitted | `ce_finish_write`, then no present | `DONE`, then the producer is stopped before `SUBMIT`. There is no commit and no event while `r5f_vsyncs` advances |
| 9c, silence after a presented frame | No call for longer than the latch timeout | After `PRESENTED`, the producer is stopped. There is no event and no latch timeout. The safety flip goes on, driven by the R5F |
| **9d, new: producer killed and restarted** | Not possible (one loop) | `SIGKILL` at each of the three stop points, then a new process with `HELLO`. The R5F sees `a53_beat` stop (the staleness monitor of [`m3-03-detection-design.md`](m3-03-detection-design.md), its thresholds counted in vsyncs). It prints `STALE`, keeps the safety layer and the last application frame, and at `HELLO` sends `RESET(epoch+1)`. A buffer left `WRITABLE` is granted again to the new process and never presented with its half-drawn content. A buffer that is `SUBMITTED` or `SCANNING` stays the R5F's until its release |

The host model already exists for the monitor's counters (`backends/twoplane/tests/staleness_monitor_min.rs`) and for stall and resume (`producer_failure_min.rs`). Both are host simulations, not board results (read from source: their file headers). 9d needs a host test of the reset protocol before the board, in the same style (inferred).

### Scene 10, safety flip during an in-flight application commit

All of this is **inferred**.

Two forms:

- **10-r5f-timed.** The A53 draws and submits both frames in advance. The R5F holds each `SUBMIT` and calls `ce_present` at the plan's offsets from the vsync (`m3-03-test-plan.md` §4.2). The pass rules are those of T10. The only difference from today is who drew the pixels. This keeps the offset sweep, which only the R5F can time, because only the R5F sees the vsync.
- **10-free.** The A53 submits at its own free-running times. The R5F calls `ce_present` as soon as it drains the ring, records the phase of each present against `backend.vsyncs` and the timer, and puts it into the same histogram bins as T10. Coverage is a result: an empty bin is INCONCLUSIVE for that case, as the plan's verdict rule says for T10. This is the form that shows real two-core timing.

### Scene 11, back-to-back commits

All of this is **inferred**.

- The A53 sends N `SUBMIT`s back to back, naming `APP_1`, `APP_2`, `APP_1`, ... without drawing again: a ready buffer may be presented again, as in today's burst.
- Whether N submits arrive at the R5F within one frame depends on the ring transfer and the R5F's drain loop. That is **not measured**. As in T11, the R5F's vsync count before and after the burst decides the class (within-frame or split), and the class is not assumed.
- The burst is bounded by the command ring's size. The ring is sized for the plan's largest N (64), plus the `ACQUIRE`/`DONE` traffic.

### Scene 12, cache maintenance

All of this is **inferred**.

| Part | A53 variant |
|---|---|
| 12a | The A53 draws through its mapping, does what §4 says for that mapping, then `DONE` and `SUBMIT`. Expected: the new colour |
| 12b, negative control | Only meaningful if the A53's mapping is cacheable. With the `/dev/mem` non-cacheable mapping of §5, 12b equals 12a by construction. The report then says "not applicable (mapping non-cacheable)" and does not say "no difference measured". If a cacheable mapping is ever used, 12b draws without the `DC CVAC` loop |
| **12c, new: stale control lines on the R5F** | The R5F reads the command ring through a mapping whose attribute it prints. The control run reads it with the designed non-cacheable region. The negative control reads it through a write-back alias without invalidating. The expected symptom is commands seen late or not at all, so the producer appears stopped. The firmware itself can see this, by comparing `a53_beat` with the producer's own log, unlike 12b, which only the camera can judge. Whether a write-back alias of `.m3_shared` can be set up in the R5F's MPU is **not read** |

## 7. Trust and failure modes this variant adds

| Point | Tag |
|---|---|
| With `/dev/mem`, a root process on the A53 can write any byte of the carve-out, including the R5F's code, its stack and the driver's safety buffers. The variant tests behaviour. It is not a protection boundary | inferred; the SoW's limit of an "evidence of one configuration" claim is read from source (`mcu-memory-trust.md` §0) |
| To detect a stray write rather than prevent it, the R5F computes a checksum of both safety buffers at each `HOLD` and prints it. A changed checksum with no R5F write in between is a FAIL | inferred |
| The R5F checks every ring entry: `buf` in range, `seq` increasing, a known `op`. A bad entry is logged (`BADCMD`) and ignored, and nothing goes to the engine | inferred |
| If the A53 kernel crashes or reboots, the R5F is reset with it, because remoteproc runs it. That is not a producer failure the R5F can survive, and this variant does not test it | inferred |
| The A53's ssh session or the producer dies during a hold: the run goes on, and the R5F's staleness monitor and 9d cover it | inferred |

## 8. How the result would be judged

The rule of the first session holds: a photograph is judged together with the console and the register log, never alone (read from source: `m3-remaining-roadmap.md` (a), done criteria). Proposals, all **inferred**:

| Evidence | Source | What it shows |
|---|---|---|
| R5F console | `trace0`, extracted with `am62p-trace-extract.py`: `SCENE`, `SWEEP`, `BURST`, `HOLD`, `RESULT` lines as today, plus `SHARED` (layout and region attribute), `CMD` counts per scene, `STALE`, `RESET`, `BADCMD` | Engine statuses and events, commits against latched count, refusals, staleness |
| Producer log | `stdout` of the producer, read over ssh. One line per command sent and event received (`PROD <host-us> <op> <buf> <seq>`), and its `a53_beat` | The other side of each message. The A53's clock and the R5F's clock are not related; the two logs are matched by `seq` and order, never by time |
| Register log | The session's DSS register dump at each hold (`scripts/am62p-dss-regdump.sh`, whose offsets are still being settled by another item) | The video plane's base-address register equals the physical address of the `APP_n` that the console names. This is the one register check that ties the A53's buffer to the plane. The GO bit and IRQ status are checked as in the R5F-only scenes |
| Photograph | `camera-check.py` with EXPECT files from `am62p-scenes.py`, extended for the `a53-` scenes. Same colours (blue, green, yellow, magenta, white) and safety rectangle as today | The held end state only, with the limits of the board-test design ("What each kind of check can and cannot say"). Because the R5F draws no application pixel in this image, a correct colour also shows that the A53's stores reached DDR |

Verdict per scene: PASS, FAIL or INCONCLUSIVE, as in the plan. The report also states which mapping the A53 used and the R5F's printed region attribute, because 12b and 12c mean nothing without them.

## 9. Open questions

1. Does the Torizon kernel let root `mmap` a range of the R5F carve-out through `/dev/mem` (`CONFIG_DEVMEM`, `STRICT_DEVMEM`, `IO_STRICT_DEVMEM`)? If it does, with which memory attribute? Not read. This decides §5 and 12b.
   **Answer, observed 2026-12-13:** yes. As root, `/dev/mem` opens (`O_RDONLY` and `O_RDWR|O_SYNC`) and one page of the carve-out maps with `PROT_READ` while no image runs. `CONFIG_DEVMEM=y`, `CONFIG_STRICT_DEVMEM=y`, `CONFIG_IO_STRICT_DEVMEM` not set. Attribute: see question 2. Details and commands: [`am62p-r5f-a53-producer-run-report-2026-12-13.md`](am62p-r5f-a53-producer-run-report-2026-12-13.md), "Step 2". A write mapping while the R5F runs is not tested (question 7).
2. Is the A53's `/dev/mem` mapping Device or Normal non-cacheable? Unaligned stores (a `memcpy`) fault on Device memory. The producer must use aligned 32- or 64-bit stores until this is known. Not read.
   **Answer, observed 2026-12-13:** Device. An unaligned 4-byte read and an unaligned 64-byte read through the read-only mapping got SIGBUS; aligned 32-bit and 64-byte reads worked. Aligned 32- or 64-bit accesses only. The Device sub-type (nGnRnE expected) is inferred, not observed. Report: [`am62p-r5f-a53-producer-run-report-2026-12-13.md`](am62p-r5f-a53-producer-run-report-2026-12-13.md).
3. Which barrier on the A53 orders a non-cacheable store before a later one, as the R5F sees them (`DMB OSHST`, `DMB SY`, `DSB ST`)? The Arm manual was not read.
   **Evidence, observed 2026-12-13 (one run, not proof):** with `DSB ST` after the pixels and after each ring entry and head store (and `DMB LD` after reading the R5F's head) on the A53, and `dmb`/`dsb` on the R5F, both 512000-byte buffers arrived with equal checksums and every ring entry was taken in order (`badcmd 0`). Report: [`am62p-r5f-a53-producer-run-report-2026-12-13.md`](am62p-r5f-a53-producer-run-report-2026-12-13.md), "Step 3".
4. Can the R5F's MPU on the Verdin image get a non-cacheable region over `.m3_shared`? With which Zephyr mechanism? The board definition comes from the showcase and was not read (`m3-03-cache-coherency-source.md`, "Not answered").
   **Answer, observed 2026-12-13:** yes, without an MPU change: the section sits in the springboard's existing region 5 (of 16), which the image read back as Normal non-cacheable (`SHARED ... attr=normal-noncacheable,region=5,nreg=16,dracr=0x0308`). That is the configured attribute, not a bus measurement. Report: [`am62p-r5f-a53-producer-run-report-2026-12-13.md`](am62p-r5f-a53-producer-run-report-2026-12-13.md), "Step 3".
5. Is the DSS `dma-coherent` on this kernel? Not found (same study).
6. What is the latency from an A53 ring write to the R5F's read, and from an R5F event to the A53? Not measured. This decides whether 10-free and the scene 11 bursts reach the cases they exist for.
   **Answer, observed 2026-12-13 (one run, 16 samples per group, round trips on the R5F's 800 MHz PMU):** busy-poll round trip median 1.87 µs A53-to-R5F (1.76 to 9.46 µs) and 1.81 µs R5F-to-A53 (1.53 to 26.65 µs); drained once per tick, one 16 ms tick (medians 16000.79 µs and 16002.83 µs). One-way times are only inferred (about half the busy round trip, under 1 µs), because the two clocks are unrelated. The polled rings are fast enough that rpmsg is not needed for latency (inferred). Whether this is enough for 10-free and the scene 11 bursts on the real display path is not measured. Report: [`am62p-r5f-a53-producer-run-report-2026-12-13.md`](am62p-r5f-a53-producer-run-report-2026-12-13.md), "Step 3", "Latency".
7. Does the firewall or TISCI configuration let the A53 write the carve-out while the R5F runs? The loader writes it before start. Writing it during the run is not read anywhere.
   **Answer, observed 2026-12-13:** yes, for the ring variant's `.m3_shared` section (the last 2 MiB of the carve-out): the A53 wrote the rings and 2 x 512000 bytes of pixels through the `/dev/mem` mapping while the R5F ran, and the R5F read them intact. One run. Report: [`am62p-r5f-a53-producer-run-report-2026-12-13.md`](am62p-r5f-a53-producer-run-report-2026-12-13.md), "Step 3".
8. Does rpmsg work on this BSP (modules present, the MCU core's mailbox free)? The other R5F cluster failed to probe with `mbox_request_channel failed` in the first session, and the MCU core's mailbox was not exercised (read from source: `m3-am62p-report.md`, session of 2026-11-29, "Remoteproc").
9. The demo's own link to the A53 (M3-05) is not in this repository. Whether this design's messages resemble it is unknown. Aligning them is a later decision.

## 10. Order of work a later plan could adopt

All of this is **inferred**.

1. Host first: a host program that runs the R5F side (`m3_03_scenes.c` with a ring-driven producer) and a producer process against a shared memory file, behind the fake panel, with 9d and 10-free in it. It shows the protocol and the scene logic, and nothing about caches or timing.
2. One read-only board check of open questions 1 and 2: `/dev/mem` open and `mmap` of one page of the carve-out while no image runs. Then the board rule applies: back on Torizon, confirmed over ssh.
3. The R5F image with `.m3_shared`, the non-cacheable region and the `SHARED` line. Then the board session with the producer, using the procedure of [`m3-03-session-procedure.md`](m3-03-session-procedure.md), and a dated report.
4. rpmsg only if step 2 or open question 6 makes the polled rings unusable.

No code was changed for this document, and no device was used.
