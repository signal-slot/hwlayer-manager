# M3: what remains after the first AM62P R5F board session

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-11-29. This page lists what is left of SoW §9 M3 (WP4, "AM62P portability regression") once the first AM62P R5F board session is done. It is a plan. It claims nothing about hardware and marks no row done.

The session report, [m3-am62p-report.md](m3-am62p-report.md), exists: the eight base scenes passed on the Verdin AM62P on 2026-11-30 (read from source: that file). Later board sessions are in `am62p-r5f-run-report-2026-12-11.md`, [am62p-r5f-run-report-2026-12-11-b.md](am62p-r5f-run-report-2026-12-11-b.md) and [m3-03-am62p-report-2026-12-11.md](m3-03-am62p-report-2026-12-11.md). What those reports do not show stays "not measured" below. Where a later plan cites a report, it should cite its date.

The wording of the rows comes from [open-issues.md](open-issues.md) (M3-03, M3-05, M3-06, X-05), [sow-traceability.md](sow-traceability.md) (M3 rows) and [SoW.md](../SoW.md) §9. This page changes none of them. An earlier, shorter list is [m3-roadmap.md](m3-roadmap.md); this page adds inputs, needs and done criteria per piece.

The M3 acceptance conditions (SoW §9): two-plane composition, correct VSYNC latch tracking, safe frame release, no visible intermediate-state regression, a recorded difference matrix versus i.MX95. The first session targets the base scenes ([board-test-am62p-r5f.md](board-test-am62p-r5f.md), [m3-am62p-test-plan.md](m3-am62p-test-plan.md)). Its risks are in [m3-am62p-risks.md](m3-am62p-risks.md).

Suggested order: (a) and (b) can proceed in parallel after the first session; (c) has its section written (plan 462 is closed) and waits only for the dated reports for its observed rows; (d) waits for M1.

## (a) M3-03: safety layer and producer failure under real R5F/DSS concurrency

Row wording: priority-layer transitions and producer restart have host tests with a fake driver only; real concurrency, caches and memory ordering between the R5F, the DSS and the producer are untested.

**Inputs (merged, on this tip)**

- Design and plan: [m3-03-board-test-design.md](m3-03-board-test-design.md), [m3-03-test-plan.md](m3-03-test-plan.md).
- Fault study: [m3-03-r5f-fault-source.md](m3-03-r5f-fault-source.md).
- Hardware sources: [am62p-dss-gobit-source.md](am62p-dss-gobit-source.md), [am62p-dss-sharing-source.md](am62p-dss-sharing-source.md), [am62p-dss-source.md](am62p-dss-source.md), [am62p-r5f-remoteproc-source.md](am62p-r5f-remoteproc-source.md).
- Draft board scenes 9 to 12, host-checked and not run: [tests/board/am62p_r5f_m3_03/](../tests/board/am62p_r5f_m3_03/README.md); script [check-am62p-m3-03-c.sh](../scripts/check-am62p-m3-03-c.sh).
- Link probe: [tests/board/am62p_r5f_m3_03_link/](../tests/board/am62p_r5f_m3_03_link/README.md) links the scenes, the two-plane backend and the engine for the R5F without display drivers (host link only, nothing run). It also answers M3-05's `__aeabi_memclr4` question for the probe: the `compiler_builtins` member of `libcomposition_engine.a` supplies it.
- Host simulation (not a board result): [m3_03_host.rs](../backends/twoplane/tests/m3_03_host.rs), [late_commit.rs](../backends/twoplane/tests/late_commit.rs), [twoplane-backend.md](twoplane-backend.md) ("What the host test cannot show").
- Judging: [camera-check.py](../scripts/camera-check.py), [camera-check-README.md](../scripts/camera-check-README.md), [am62p-scenes.py](../scripts/am62p-scenes.py); run and restore tools [am62p-r5f-run.sh](../scripts/am62p-r5f-run.sh), [am62p-trace-extract.py](../scripts/am62p-trace-extract.py), [am62p-console-compare.py](../scripts/am62p-console-compare.py).

**State on 2026-12-11**

- Blocked (read from source): the M3-03 image does not build because yakogl's display drivers are 64-bit only; the blockers B1 to B7 are in [am62p-r5f-yakogl-gap.md](am62p-r5f-yakogl-gap.md). B1 to B4 stop the build, B5 (TISCI) needs an owner decision, B6 and B7 can only be confirmed on the board. (Dated history; see the 2026-12-12 block below for the later patch trial.)
- The link probe links scenes, backend and engine for the R5F (observed on the host, 2026-12-11; see its README). Once yakogl links in, its archive also defines weak `__aeabi_memclr4` and other helpers, so the supplier may change (inferred).
- The first board use of `am62p-r5f-run.sh` found the `trace0` bug: the script requires `trace0` while the core is offline, but the kernel creates it only at boot (observed 2026-12-11; `am62p-r5f-run-report-2026-12-11.md`). The fix (`run-trace0-fix`) is merged: the script now waits for `trace0` after the start. Its first full runs on the board, with the hello app and the link probe, exited 0 (observed 2026-12-11; [am62p-r5f-run-report-2026-12-11-b.md](am62p-r5f-run-report-2026-12-11-b.md)). Those runs used an empty stop file, so the stop path with a real stop file was not exercised then (read from source: that report). A third board session ran it with a stop file of two `stop` lines: the script stopped both units, started the core, captured the trace buffer and exited 0, and `restore` started both units again and both were `active` afterwards (observed 2026-12-12; [am62p-r5f-stop-run-report-2026-12-12.md](am62p-r5f-stop-run-report-2026-12-12.md)). The stop-file part of M3-02 was closed then. The `unbind` path and the non-zero exits were open at that time; the 2026-12-12 block below records their board run.
- The GO bit was measured under Torizon with `tidss` as producer: set at the first sample after a commit, cleared at the next frame boundary, latch within one frame (about 16960 us) (observed 2026-12-11; [m3-03-am62p-report-2026-12-11.md](m3-03-am62p-report-2026-12-11.md)). The firmware's own GO-bit and latch-to-callback figures are not measured: no image.

**State on 2026-12-12**

- Patch trial (observed 2026-12-12, host only, not run): with B1 to B4 patched in a scratch copy of yakogl `main` (not an upstream change; this repository holds no yakogl patch), the M3-03 image reached the link, and B5 (no implementation of the TISCI poll interface) was the only link blocker; a stub satisfied the linker and `zephyr.elf` linked ([am62p-r5f-yakogl-patch-trial.md](am62p-r5f-yakogl-patch-trial.md)). What the stub does at run time is not measured.
- B5 (TISCI) options for the MCU R5F display path are listed as input for the owner's decision; the study chooses none (read from source: [am62p-r5f-tisci-options-source.md](am62p-r5f-tisci-options-source.md)); the board's TISCI host ID and secure-proxy threads are in [am62p-r5f-tisci-board-facts-source.md](am62p-r5f-tisci-board-facts-source.md) (read from source). The secure-proxy interrupt line on the MCU R5F's interrupt controller is in [am62p-r5f-secproxy-irq-source.md](am62p-r5f-secproxy-irq-source.md) (read from source).
- B6 (MMIO ordering): yakogl's 32-bit register access has no barriers; what the R5F needs is concluded from Arm knowledge that was not re-read, and all of it is open on the board (inferred; not measured: [am62p-r5f-mmio-barriers-source.md](am62p-r5f-mmio-barriers-source.md)).
- B7 (buffer address against the DSS bus address): for the DDR carve-out the R5F address equals the bus address, so B7 is not a problem there; a buffer in TCM or behind an address translator would be (inferred: [am62p-r5f-dss-address-source.md](am62p-r5f-dss-address-source.md)).
- Scene parameter candidates come from the 2026-12-11 Torizon GO-bit figures (`tidss` as producer, not the firmware). They are candidates, not chosen; D, the firmware's latch-to-callback offset, is not measured, so the fine sweep keeps the source placeholders (inferred; not measured: [m3-03-param-candidates-2026-12-12.md](m3-03-param-candidates-2026-12-12.md)).
- Patch-trial link (observed 2026-12-12, host only, not run): with B1 to B5 all scratch-patched, the M3-03 image links; the B7 map check passes (`app_mem` and the two safety buffers lie inside the carve-out, below 4 GiB, 64-byte aligned). The board half of B7 still needs an image built from an approved yakogl, not a scratch patch ([am62p-r5f-patch-trial-link-2026-12-12.md](am62p-r5f-patch-trial-link-2026-12-12.md)).
- D, the firmware's latch-to-callback offset, is 320 to 620 us (inferred, not measured: [m3-03-latch-callback-source.md](m3-03-latch-callback-source.md)). The 620 us setting (step 70 us, window 1260 us) covers the whole range.
- The image is still not built from yakogl `main` and no scene 9 to 12 has run on the board (not measured).
- M3-02 is closed on the board (observed 2026-12-12). The stop path of `am62p-r5f-run.sh` is in [am62p-r5f-stop-run-report-2026-12-12.md](am62p-r5f-stop-run-report-2026-12-12.md). The `unbind` path and its `restore` worked, and exits 1, 2, 3 and 5 were each caused and seen on the board; the board ended on its Torizon boot chain with `TORIZON UP` ([am62p-r5f-unbind-run-report-2026-12-12.md](am62p-r5f-unbind-run-report-2026-12-12.md)). Still not measured, as that report states: exit 4 (core restore failed), the signal exits (129, 130, 143), and the other exit-1 causes (an `unbind` that fails because the device stays bound, a failed start write, and a `--timeout` expiry with the core not reaching `running`); also a stop file that mixes `stop` and `unbind` lines, and which devices a display image needs unbound.
- The M3-03 link probe, run through `am62p-r5f-run.sh` with the fixed burst stub, gave `RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3349)` on the board, with all four `BURST 11` lines `ok` (`released 3 (expected 3)`); one run (observed 2026-12-12; [am62p-r5f-link-probe-run-report-2026-12-12.md](am62p-r5f-link-probe-run-report-2026-12-12.md)). Its scene 10 saw a single mid-write (offset 15950 us, `before 24 mid-write 1 dropped 23`), the first board evidence of one (observed 2026-12-12; same report). This is not a display result: the probe's hardware layer is a stub that touches no display register, so what a viewer sees is not measured (read from source: that report). One run does not give a rate (not measured).
- Later on 2026-12-12, three more board sessions, none counting toward M3 and none a display result (observed 2026-12-12):
  - Two-plane readiness wait on the R5F, display-less: 4 runs, all `RESULT PASS`; flag set to wait return (`set-to-wake`) 1184 to 3026 cycles (1.5 to 3.8 µs) over 512 repetitions ([fences/am62p-r5f-readiness-2026-12-12.md](fences/am62p-r5f-readiness-2026-12-12.md)). Not measured: real DMA-done interrupts and the display.
  - Run-script exits closed on the board: statuses 129, 130 and 143 (signals), a failed unbind (status 1), a failed start write (status 1) and status 4 (caused only by an injected read-only bind mount, not a natural condition) were observed. A `--timeout` expiry was not caused (the core reads `running` as soon as the start write returns); it is host-covered only. One script bug (signal during the stop file) was found and fixed ([am62p-r5f-exit-paths-run-report-2026-12-12.md](am62p-r5f-exit-paths-run-report-2026-12-12.md)).
  - Link probe, six more runs: all six `RESULT PASS`, scene 10 mid-write in 6 of 6 (1, 3, 3, 2, 2 and 3 frames, offsets 15930 to 15950 us); this contradicts items 1 and 2 of [am62p-r5f-scene10-mid-write-source.md](am62p-r5f-scene10-mid-write-source.md) ([am62p-r5f-link-probe-repeat-run-report-2026-12-12.md](am62p-r5f-link-probe-repeat-run-report-2026-12-12.md)).
  - What stays: scenes 9 to 12 on the display path wait for yakogl B1 to B5 and the owner's B5 TISCI decision; the i.MX95 fence check (plan #453) waits for that board; M3-06 waits for M1.
- Host recheck of yakogl `main`, latest is Recheck 6 (observed 2026-12-19; [am62p-r5f-yakogl-recheck-6-2026-12-19.md](am62p-r5f-yakogl-recheck-6-2026-12-19.md), [gap page, Recheck 6](am62p-r5f-yakogl-gap.md#recheck-6-2026-12-19)): unmodified yakogl `main` at `b3d5a3c0877b` still has blockers B1 to B5 (check script verdict `YAKOGL R5F NOT READY (5 blockers)`). `tests/board/am62p_r5f_m3_03` stops at configuration on B1 (`depends on ARM64`, `driver/zephyr/Kconfig.am62p:58`); `tests/board/am62p_r5f` stops on B2 (yakogl's CMake `FATAL_ERROR`, aarch64 only, `driver/zephyr/CMakeLists.txt:185`). B5 (the TISCI client) is not settled in yakogl: no polling client for the R5F exists in the tree (read from source, 2026-12-19). The AM62P board work therefore stays blocked on upstream yakogl (inferred). No board session ran and nothing on the board was measured: the M3-01 open items (GO bit right after a commit, commit-to-latch latency, R5F-side SYNC_LOST and underflow counts) and scenes 9 to 12 of M3-03 stay unmeasured. Earlier rechecks, kept as history: Recheck 3 (observed 2026-12-12, yakogl `8e808cf7ffaa`, [section](am62p-r5f-yakogl-gap.md#recheck-3-2026-12-12)) and Recheck 5 (`a7e36f79ccab`, 2026-12-14).

**State on 2026-12-13**

- M3-03 with the producer on the A53, §10 steps 1 to 3 of [m3-03-a53-producer-design.md](m3-03-a53-producer-design.md), none a display result and none an M3 pass:
  - Step 1, host only: the R5F side with a ring-driven producer and a separate producer process over a shared memory file, behind the fake panel, scenes 9d and 10-free ([tests/board/am62p_r5f_m3_03_a53/](../tests/board/am62p_r5f_m3_03_a53/README.md)); it shows the protocol and the scene logic, nothing about caches or timing (observed 2026-12-13, host).
  - Step 2, read-only on the board: root can open `/dev/mem` and map the MCU R5F carve-out; the mapping is Device (`DEVMEM ALLOWED`, `MAPPING: Device`; observed 2026-12-13; [am62p-r5f-a53-producer-run-report-2026-12-13.md](am62p-r5f-a53-producer-run-report-2026-12-13.md), "Step 2").
  - Step 3, on the board: the link probe's ring variant with a static aarch64 producer, one run. Ring phase complete, both 512000-byte buffers written by the A53 arrived with equal checksums, busy-poll round trip median 1.87 µs (A53 to R5F) and 1.81 µs (R5F to A53), vsync-drained one 16 ms tick; one-way inferred only; the probe touches no display register; board back on Torizon with `TORIZON UP` (observed 2026-12-13; same report, "Step 3").
  - What stays: scenes 9 to 12 with the A53 producer on the real display path wait for yakogl B1 to B5 and the owner's B5 TISCI decision; rpmsg comes in only if `/dev/mem` is refused or the polled rings are too slow (neither seen on 2026-12-13); M3-06 waits for M1.

**Not measured on hardware**

- Anything about the safety-layer flip during commits, producer stop and restart, caches and memory ordering between the R5F, the DSS and a producer, and the real GO-bit timing under that load.
- That scenes 9 to 12 build and run on the R5F at all. They are a host-checked draft.
- Whether a viewer sees an intermediate state. Host simulation and fake-driver tests cannot show it.

**Needs (by kind)**

- The Verdin AM62P and its camera.
- Build environment: YAKOGL_DIR, ZEPHYR_WORKSPACE, ZEPHYR_SDK_INSTALL_DIR. As of 2026-12-12 the image did not build from yakogl `main`, and still does not at Recheck 6 (observed 2026-12-19, [am62p-r5f-yakogl-recheck-6-2026-12-19.md](am62p-r5f-yakogl-recheck-6-2026-12-19.md)): its display drivers are built for the Cortex-A53 only (read from source: `tests/board/am62p_r5f/README.md`, [am62p-r5f-yakogl-gap.md](am62p-r5f-yakogl-gap.md)). With B1 to B4 fixed, B5 (no implementation of the TISCI poll interface) is the only link blocker, and it needs an owner decision (observed on the host in a scratch copy: [am62p-r5f-yakogl-patch-trial.md](am62p-r5f-yakogl-patch-trial.md); options in [am62p-r5f-tisci-options-source.md](am62p-r5f-tisci-options-source.md); board facts for B5 (host ID, secure-proxy threads) in [am62p-r5f-tisci-board-facts-source.md](am62p-r5f-tisci-board-facts-source.md), read from source). B6 (MMIO ordering) and B7 (buffer address against the DSS bus address) are correctness matters, not link blockers; they can only be confirmed on the board (inferred).
- A way to read the R5F console (the remoteproc trace buffer; the serial console only as an optional extra when free).
- A producer: only an R5F-internal second thread is in reach of this repository.
- A producer on the application cores: design in [m3-03-a53-producer-design.md](m3-03-a53-producer-design.md); the ring transport and pixel path ran on the board without a display (observed 2026-12-13: [am62p-r5f-a53-producer-run-report-2026-12-13.md](am62p-r5f-a53-producer-run-report-2026-12-13.md)). On the real display path it waits for yakogl B1 to B5 and the owner's B5 TISCI decision.

**Preconditions and ordering**

1. The first session report exists (2026-11-30, [m3-am62p-report.md](m3-am62p-report.md)) and shows the eight base scenes run, with the latched count against commits (read from source).
2. The GO-bit behaviour the reports record is used to choose the timing parameters of scenes 9 to 12. The `tidss` figures exist now (see above); the firmware's latch-to-callback offset does not. Candidate values from the `tidss` figures are in [m3-03-param-candidates-2026-12-12.md](m3-03-param-candidates-2026-12-12.md) (inferred, not chosen). Until then they are parameters, not results.
3. Each image needs a reboot to be replaced; the board is returned to its Torizon boot chain and checked over ssh before the session ends (owner rule).

**Done criteria a later plan could adopt**

- Scenes 9 to 12 run on the board; a dated report records SCENE/RESULT lines, latched count against commits, releases, and refusals per scene.
- For each scene a photograph and a camera-check result, with the picture-and-log rule kept (a picture alone is not proof).
- Producer failure: the safety layer stays visible, and recovery after producer restart is shown, or the report states exactly what failed.
- Anything not shown is written as "not measured"; host results stay labelled as host.

## (b) M3-05: linking composition-ffi-staticlib and the C header in a real Zephyr firmware build

Row wording: CI compiles the C backend for the two Arm targets and links it into a freestanding image (host only, nothing run). Not done: the link in a real firmware build.

**Inputs (merged, on this tip)**

- Plans and design: [m3-05-firmware-link-plan.md](m3-05-firmware-link-plan.md), [m3-05-zephyr-module-design.md](m3-05-zephyr-module-design.md), [m3-05-evidence-checklist.md](m3-05-evidence-checklist.md), [zephyr-workspace.md](zephyr-workspace.md), [twoplane-backend.md](twoplane-backend.md).
- Zephyr upstream study: [am62p-zephyr-upstream-source.md](am62p-zephyr-upstream-source.md).
- Host checks: [check-armv7r-build.sh](../scripts/check-armv7r-build.sh), [check-ffi-r5f-link.sh](../scripts/check-ffi-r5f-link.sh), [check-am62p-r5f-elf.sh](../scripts/check-am62p-r5f-elf.sh), [check-am62p-r5f-c.sh](../scripts/check-am62p-r5f-c.sh), [check-ffi-header.sh](../scripts/check-ffi-header.sh), [check-ffi-header-sync.sh](../scripts/check-ffi-header-sync.sh), [measure-ffi-staticlib-size-armv7r.sh](../scripts/measure-ffi-staticlib-size-armv7r.sh), [measure-ffi-staticlib-size.sh](../scripts/measure-ffi-staticlib-size.sh).
- The board test app that consumes the engine's C API: [tests/board/](../tests/board/README.md), [board-test-am62p-r5f.md](board-test-am62p-r5f.md).

**Not measured on hardware**

- That the static library and the header link and run inside a real Zephyr firmware on the R5F. Host links and size measurements are host results.
- Run-time stack use, memory fit and timing of the engine on the R5F.
- Anything that depends on the first session's image booting; the first session's own image is the first real-build data point, once the report exists.

**Needs (by kind)**

- Build environment: YAKOGL_DIR, ZEPHYR_WORKSPACE, ZEPHYR_SDK_INSTALL_DIR, plus the Rust targets for the Arm cores.
- For a run: the Verdin AM62P.
- This repository does not refer to the showcase (the owner, 2026-12-11). The R5F board files #6502 copied from it are under `tests/board`; nothing else of it is copied.

**Preconditions and ordering**

1. Decide where the firmware build lives (this repository, or pinned), per the design and the open-issues row.
2. The module skeleton from the design is host-checked first; the evidence checklist's host-checkable steps run before any board step.
3. The first session report shows whether the image runs; a failed boot is a finding for this item, not for M3-03.

**Done criteria a later plan could adopt**

- A firmware build in this repository (or pinned) links composition-ffi-staticlib and the header, and the checklist's evidence items are recorded with the command and its output.
- The image runs on the board and the console shows the expected SCENE/RESULT lines, with a dated report.
- Host-only evidence stays labelled; open-issues M3-05 is updated only in the traceability item.

## (c) The AM62P section of docs/platform-capabilities.md

Row wording: the AM62P section of [platform-capabilities.md](platform-capabilities.md) was "Not researched yet" (open-issues M3-04). It has since been written and replaced that paragraph (plan 462, closed). This page does not edit it.

**Inputs (merged, on this tip)**

- The AM62P section, written from merged studies only, is in [platform-capabilities.md](platform-capabilities.md#ti-am62p-dss-toradex-verdin-am62p). The staging draft is deleted.
- Source studies: [am62p-dss-source.md](am62p-dss-source.md), [am62p-dss-limits-source.md](am62p-dss-limits-source.md), [am62p-dss-gobit-source.md](am62p-dss-gobit-source.md), [am62p-dss-sharing-source.md](am62p-dss-sharing-source.md), [am62p-dt-source.md](am62p-dt-source.md), [am62p-r5f-remoteproc-source.md](am62p-r5f-remoteproc-source.md), [am62p-torizon-boot-source.md](am62p-torizon-boot-source.md), [am62p-zephyr-upstream-source.md](am62p-zephyr-upstream-source.md).
- Matrices: [am62p-imx95-matrix.md](am62p-imx95-matrix.md), [wp4-difference-matrix.md](wp4-difference-matrix.md); check [check-am62p-matrix.sh](../scripts/check-am62p-matrix.sh).

**Not measured on hardware**

- Every cell a board run would turn into a value: plane and format limits as seen at run time, GO-bit latch behaviour, blend and z-order behaviour, panel mode. They stay "not measured" until a dated merged report supplies them.

**Needs (by kind)**

- No device for the source-derived rows.
- The dated session report and its observed AM62P document, for the rows that become observed.

**Preconditions and ordering**

1. Plan 462 landed in main before the section was written.
2. For observed rows: the first session report is merged ([m3-am62p-report.md](m3-am62p-report.md), 2026-11-30). A row becomes observed only with a citation of a dated report; the rest stays source-tagged.
3. Tags follow the existing file's convention; no row is upgraded to "observed" without a cited dated report.

**Done criteria a later plan could adopt**

- The "Not researched yet" paragraph was replaced by the section; every cell carries a tag and a source link that exists.
- Cells from the board run cite the dated report; the rest say "not measured".
- The staging draft was removed in the same change; [sow-traceability.md](sow-traceability.md) and [open-issues.md](open-issues.md) M3-04 are updated in the traceability item, not here.
- `sh scripts/check-doc-links.sh` passes.

## (d) M3-06: the optional third target, decided after M1

Row wording: optional third target (i.MX RT1170 or RA8P1) is not started; implementation is optional until i.MX95 is demonstrated; decision recorded after M1, not required for M3 (SoW WP4 last bullet, §5.4).

**Inputs (merged, on this tip)**

- Decision inputs collected from repository documents: [m3-06-third-target-options.md](m3-06-third-target-options.md). It makes no decision.
- Related platform notes: [platform-capabilities.md](platform-capabilities.md), [wp4-difference-matrix.md](wp4-difference-matrix.md), [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md), [m2-linux-zephyr-comparison.md](m2-linux-zephyr-comparison.md).

**Not measured on hardware**

- Everything about a third target. Nothing is started and no such board has been used in this repository.
- The M1 result (i.MX95 Linux) is the input that gates the decision; it is not restated here.

**Needs (by kind)**

- To decide: the merged M1 report and the options document. No device.
- To implement, if chosen: the third target's board, its vendor SDK, and a way to observe its display output. Not specified until chosen.

**Preconditions and ordering**

1. M1 has produced its dated report.
2. The decision is recorded (owner decision), including the "not pursued" outcome.
3. Not required for M3 acceptance; it must not block (a) to (c).

**Done criteria a later plan could adopt**

- A dated decision is recorded in the repository, naming the target, or recording that none is pursued, with the reasons taken from the options document and the M1 report.
- If a target is chosen: a separate plan with its own inputs, needs and done criteria; this page is not extended for it.
