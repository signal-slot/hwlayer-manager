# The two-plane backend and what a board test still needs

`backends/twoplane/` holds the engine's backend for a display driver with two planes on one output (`ce_twoplane.h`, `ce_twoplane.c`). The engine reaches it through `ce_twoplane_ops` (a `ce_backend_ops` with `capabilities`, `check`, `commit` and `poll_event`; `backends/twoplane/ce_twoplane.h:131`, `ce_twoplane.c:233-258`), whose `ctx` is a `struct ce_twoplane` set up by `ce_twoplane_init(b, hw, port, dev)` (`ce_twoplane.h:137`, `ce_twoplane.c:260`) and passed to `ce_engine_init` (`crates/composition-ffi/include/composition_engine.h:310`). It was taken from the MCU firmware of the AM62P demo, where it was written against Zephyr, and the Zephyr calls were replaced by a port table. It is C, uses no C library beyond `<stdbool.h>`, `<stddef.h>` and `<stdint.h>`, and is compiled by the firmware that uses it.

## What is tested, and where

`cargo test -p composition-twoplane` (part of `cargo test --workspace`):

- compiles the backend and `backends/twoplane/tests/c/twoplane_test.c` with the system C compiler, links them with `libcomposition_engine.a`, and runs them. The test's fake driver has shadow registers, a commit count, a latched count and a frame start the test triggers, at any point of the backend's writes, with or without running the vsync interrupt.
- compiles the backend alone with `-ffreestanding -nostdinc` and the compiler's own headers only, checks that it reads no other system header, and that the object needs no symbol other than those a compiler may call for structure copies (`memcpy`, `memset`, `memmove`, `memcmp`).

Both run on the host only. The tests do not compile for Arm. Done by hand once (2026-11-26, clang 23, `-ffreestanding -nostdinc` with clang's own headers, `-O2`), the backend compiled without warnings for `thumbv7em-none-eabihf` (`-mcpu=cortex-m7`) and `armv7r-none-eabihf` (`-mcpu=cortex-r5`). Both objects need one outside symbol, `__aeabi_memclr4`, an Arm EABI helper the compiler calls to clear structures; the toolchain's runtime library (libgcc, compiler-rt) provides it. CI now compiles the backend for both cores and links each into a freestanding image with the engine's static library (job `arm-backend`, `scripts/check-arm-link.sh`, `backends/twoplane/arm/`; see `docs/ci.md`): `__aeabi_memclr4` is resolved there from `compiler_builtins` inside that library (with Arm GCC the object calls `memset` instead, which the same library defines; `docs/ci.md`). Nothing is run, on a device or in an emulator.

## What a board test needs and does not have yet

No board run has been made from this repository. Nothing about the backend on hardware has been measured here. `tests/board/am62p_r5f/` is the board test's application for the AM62P's R5F. Its binding to the demo's driver is written, the image has not been built from this repository's `main`, and the test has run only on the host ([board-test-am62p-r5f.md](board-test-am62p-r5f.md)).

A board test needs a firmware that provides the following. Read from source (2026-11-28; `tests/board/am62p_r5f/src/{hw_am62p.c,main.c,scenes.c}`, `backends/twoplane/src/imx95.rs`): for the AM62P, the port, the table of registered buffers (`lookup`) and the producer are in this repository as the board test's application, and `hw_am62p.c` fills `struct ce_twoplane_hw` against the demo module's DSS driver, which is not in this repository. For the i.MX 95 only data exists: `backends/twoplane/src/imx95.rs` holds the DPU's format, alignment and latch tables (host-tested, [imx95-twoplane-port.md](imx95-twoplane-port.md)); there is no `ce_twoplane_hw` binding, no `display_port_imx95.c` and no i.MX 95 use of `ce_twoplane.c` in this repository.

### The driver: `struct ce_twoplane_hw`

The members are declared at `backends/twoplane/ce_twoplane.h:67-83`. The demo firmware fills this table for the AM62P DSS and the i.MX 95 DPU (`display_port_<soc>.c` there, Zephyr; not in this repository. Read from source: this repository's AM62P binding is `tests/board/am62p_r5f/src/hw_am62p.c`, and no i.MX 95 binding exists). Calls that write the planes each count as one commit; the writes of a commit reach the panel together at a frame start.

| Call | What the backend expects of it |
| --- | --- |
| `app_format_ok(format)` | Whether the application plane takes this `CE_FORMAT_*` |
| `set_app_buffer(dev, buf)` | Points the application plane at `buf`, a `struct ce_twoplane_buf` (`seq`, `pa`, `width`, `height`, `stride_bytes`, `format`; `ce_twoplane.h:45-52`). Nonzero: refused, nothing written |
| `enable_app_plane(dev, on)` | Switches the application plane on or off |
| `safety_flip(dev)` | Presents `safety_buffer()` at the next frame start |
| `safety_buffer(dev, &w, &h, &stride)` | The safety buffer that is not on the plane, and the panel's size |
| `safety_front(dev)` | The safety buffer the plane scans at start-up |
| `safety_premultiplied(dev, on)` | The safety plane's blending of premultiplied pixels |
| `commit_count(dev)` | Commits written so far (32 bits, wraps) |
| `latched_count(dev)` | Commits the hardware has latched so far (32 bits, wraps); reaches `commit_count` once a commit's writes are on the panel |
| `set_vsync_callback(dev, cb, user)` | Has `cb` run in the driver's interrupt once a frame |

### The port: `struct ce_twoplane_port`

| Member | Zephyr equivalent in the demo |
| --- | --- |
| `irq_lock()`, `irq_unlock(key)` | `irq_lock`, `irq_unlock`: keeps the vsync callback out. `irq_lock` returns the `unsigned int` key that `irq_unlock` takes; the backend does not nest them |
| `wake(wake_arg)`, `wake_arg` | `k_sem_give` on the semaphore of the thread that polls the engine; called at every vsync |
| `lookup(lookup_arg, id)`, `lookup_arg` | `fw_comp_get`: the firmware's table of registered buffers. Returns a `const struct ce_twoplane_record *` (`id`, `seq`, `pa`, `width`, `height`, `stride_bytes`, `format`; `ce_twoplane.h:55-63`) or NULL |
| `device_ready(dev)` | `device_is_ready`. If it says no, `ce_twoplane_init` returns `-CE_TWOPLANE_ENODEV` (19) and calls nothing on the driver (`ce_twoplane.h:42,133-138`) |

Every member is required (`ce_twoplane.h:85-108`). The port members are declared at those lines.

### Also missing

- For the i.MX 95: a firmware, build files and board configuration that use this copy of the backend (none; `tests/board/imx95_m7_engine/src/main.c` links the engine with its own one-plane fake backend, not `ce_twoplane.c`). For the AM62P they exist (`tests/board/am62p_r5f/`), and the demo still builds its own copy of the backend.
- For the i.MX 95: the table of registered buffers and the producer that fills it. For the AM62P the test's own fixed buffers and scenes (`tests/board/am62p_r5f/src/scenes.c`) stand in for the demo's compositor and its link to the A53.
- A way to flash, run and observe a board from this repository, and a test that judges what the panel shows.

### What the host test cannot show

- Real concurrency: the fake runs the vsync callback synchronously, at points the test picks, and defers it while the port's lock is held.
- That a driver's `latched_count` really follows its hardware (the GO bit on the AM62P, ExtDst0's sync busy bit on the i.MX 95), and the timing of latches.
- Memory ordering and caches between the R5F/M7, the display controller and the producer.

## Readiness

Host-tested (`backends/twoplane/tests/twoplane_readiness.rs`: `ready`, `never_ready`, `failed`, `token_reused_after_release`, `failed_after_flag_set`; fake driver); one QEMU run on 2026-12-12 (Cortex-M4, [`fences/qemu-twoplane-readiness-2026-12-12.md`](fences/qemu-twoplane-readiness-2026-12-12.md); a QEMU result, not hardware). Not measured: any board, interrupt latency, real DMA-done interrupts, any timing.

- **Hooks.** `ce_twoplane_readiness_ops` (`set_readiness`, `clear_readiness`, `readiness_failed`) is installed with `CE_SET_READINESS_OPS(engine, &ce_twoplane_readiness_ops)` after `ce_engine_init`. A frame is queued with `ce_finish_write_ready(engine, buf, token)`.
- **Flag table.** A token is an index from 1 to `CE_TWOPLANE_READY_SLOTS - 1` into `b->ready`. A flag is cleared when a frame showing it latches, on `clear_readiness` and on `readiness_failed`, so a token can be used again. `CE_TWOPLANE_READY_SLOTS` and `CE_TWOPLANE_READY_BUFFERS` can be overridden and must be defined the same in every file.
- **Interrupt-safe set call.** `ce_twoplane_token_ready(b, token)` sets the flag and calls `port->wake`; it writes no register, so the producer or its DMA-done interrupt may call it. It returns `-CE_TWOPLANE_EINVAL` for a token outside the table.
- **Who writes.** Only the engine thread, in `commit` or `poll_event`: a frame waiting on an unset flag is held by `commit` without a driver call, and `poll_event` writes it once the flags are set. There is still one owner of the GO bit and of commits. The integrator must call `ce_poll_event` after the wake-up. A held frame is dropped unwritten by `readiness_failed` or the engine's readiness timeout.
- **Not shown.** The Cortex-M7 and R5F targets, and the QEMU versions of `token_reused_after_release` and `failed_after_flag_set`. Nothing here is claimed for M1, M2 or M3.

## Latch semantics and evidence

What the sources say, **read from source** (no board was involved; details, line references and open points are in the studies):

- [`am62p-dss-gobit-source.md`](am62p-dss-gobit-source.md): plane registers are shadowed. Software writes them, then sets one bit, the GO bit (bit 5 of the video port's control register, one per video port), to validate the configuration. The hardware copies the shadow values to the active registers once, and clears GO when it has done so. The Linux `tidss` driver describes the copy as happening at the vertical front porch, before the vertical blank interrupt, and treats "GO reads 1" as "not latched yet". What the hardware does if GO is set again while it is still 1, or if a shadow register is written between GO and the copy, is not answered by any source read; the study marks the torn-configuration and merged-commit cases as inferred.
- [`am62p-dss-sharing-source.md`](am62p-dss-sharing-source.md): when Linux and a remote core both program one video port, they share its GO bit, so one core's commit can latch the other's half-written registers and the latched count no longer matches the commits.

Host tests that pin the backend's latch and release behaviour. They run on a fake driver in which the test decides when a frame start happens. They are **host references, not board results**:

- `backends/twoplane/tests/twoplane.rs`: builds and runs the C test (`tests/c/twoplane_test.c`) with a fake driver that has shadow registers, a commit count and a latched count; also the freestanding-compile check.
- `backends/twoplane/tests/latch_props.rs`: seeded property test of commit/latch accounting: latched count never above commits, a submission presented at most once, a superseded one dropped, every buffer released once, refused calls change nothing.
- `backends/twoplane/tests/m3_03_host.rs`: host simulation of the M3-03 cases (producer stops and restarts, safety flip over an in-flight commit, back-to-back commits, latch timeout).

Not measured: no AM62P board measurement of the GO bit, the latch, or its timing exists yet. Every timing in this section is read from a source or modelled on the host, not measured. The board result will be in docs/m3-am62p-report.md.

## GO-bit timing cases (host behaviour only)

`backends/twoplane/tests/late_commit.rs` runs three timing cases on the host, with a fake panel that models the GO bit as its commit count: every hardware write counts one commit, and a frame start (vsync) makes the latched count equal the commit count. This section states what the backend does in each case. It is **host behaviour only**: nothing here was measured on a board. The AM62P board observation is pending in docs/m3-am62p-report.md. In the cases below one commit of the test is a safety-layer write plus an application-layer write, so it counts two.

- **A late commit** (`late_commit_after_go_set`): a commit that arrives after a frame was latched and before the next vsync is counted but not latched. Nothing is presented or released for it, and its buffers stay submitted. It latches at the next vsync, which reports its presentation and releases the buffers of the earlier frame that it replaces. It does not latch at the vsync that already happened.
- **Two commits in one frame** (`two_commits_one_frame`): only the second commit's state is latched, as one latched value that then equals the commit count. In the engine the second supersedes the first at once, before the vsync: the first commit's buffers are idle (release queued) and the second's are submitted. At the vsync the backend reports DROPPED for the first commit, releases its buffers, and then reports PRESENTED for the second only. The test marks the DROPPED event and the release order as current behaviour; the documents do not specify them.
- **A commit without vsync** (`commit_without_vsync`): the commit is counted and not latched (commits 2, latched 0). No event is reported and nothing is released. Its buffers stay submitted. The commit is held back, not lost: the test's final frame start latches it.

The test's comments mark the DROPPED-then-release order of the second case as current behaviour. The doc did not contradict the test before this section, because it had no statement on these cases.

## Safety buffer release rule

The safety guarantee is that the safety buffer on screen is never handed back to its producer while it is shown. A safety buffer that a newer one has replaced on screen is no longer shown, and it is released back to its producer like any other superseded buffer. `backends/twoplane/tests/release_accounting.rs` checks this on the host for the eight board scenes in `tests/board/am62p_r5f/src/scenes.c`: SAFETY_B is released in scene 2 and SAFETY_A in scene 4, each when the other buffer replaces it, and the buffer on screen is never released. Host behaviour only; no board observation is claimed.
