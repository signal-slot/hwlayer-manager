# SoW §6/§7 cases that a host test cannot settle (desk note for the M1 to M3 board plans)

Written 2026-11-29 from `SoW.md` and the existing `docs/*.md`. It lists the cases of `SoW.md` §6 (items 1 to 7) and §7 (the eight bullets and the safety paragraph) whose answer depends on real silicon, firmware, a kernel driver or an SoC configuration, so a host test (fake backend, core tests) cannot settle them. It is a case list for the M1, M2 and M3 board plans. **Nothing in it was run, and no result is claimed.** Every case is *not measured*.

Row ids follow `docs/sow-6-7-coverage.md` (6.1 to 6.7, 7.1 to 7.8, 7.S). The bullets of §7 are numbered there in the order of `SoW.md` §7: 7.1 unready buffer, 7.2 buffer reuse, 7.3 accepted/latched/released, 7.4 dropped frames, 7.5 VSYNC, missing interrupts, commit failure, hotplug, modeset, lease revocation, stale producers, backend reset, 7.6 format, premultiplication, pitch, layout validation, 7.7 MCU memory documentation, 7.8 deterministic fallback; 7.S is the safety paragraph.

## Tags

- **read from source**: stated in `SoW.md` or in an existing `docs/*.md` file named in the same row. The statement says what that text says, not what a board does. Where a doc itself read a driver, the doc is named and that is what is meant.
- **inferred**: a conclusion drawn from those texts, or a plan choice made here.
- **not measured**: no result exists in the files read; the case is what a later board run would settle. Every case in this file carries this tag for its outcome.

No statement here carries a hardware-run tag. A host test, a vkms run, a QEMU or `native_sim` run and a Zephyr image that only builds are never hardware results (read from source: `docs/board-tests.md`, "What does not count as a hardware result").

## Milestone mapping (read from `SoW.md` §9)

- **M1**: i.MX95 Linux DRM / AGL; at least two real hardware planes, submission/latch/release separately observable (acceptance 3 to 5), leased output (acceptance 6), and a test report that lists errors, frame loss and latency (acceptance 7).
- **M2**: i.MX95 Zephyr (M7); "consistent buffer and synchronization semantics", explicit ownership model, documented limitations.
- **M3**: AM62P R5F/DSS; "correct VSYNC latch tracking, safe frame release, no visible intermediate-state regression", preserved safety-layer and producer-failure behaviour.
- **i.MX8MP LCDIF** and **vkms** have no milestone in §9. i.MX8MP is the "contrasting design" of §5.3 (read from source). A case on them is placed with the nearest milestone and marked *inferred*; vkms never meets a milestone.

## Platform facts the cases lean on

| Platform | Fact | Tag | Where |
| --- | --- | --- | --- |
| AM62P DSS | Only the full `vid` pipe scales; a lite plane with `src != dst` is refused by the driver | read from source | `docs/am62p-dss-limits-source.md` §2 |
| AM62P DSS | No rotation property in any tidss file read | read from source | `docs/am62p-dss-limits-source.md` |
| AM62P DSS | Per-plane maximum size, pitch alignment and base-address alignment were not read; the TRM was not read | read from source (as a gap) | `docs/am62p-dss-limits-source.md` |
| AM62P DSS | New settings are taken at vertical front porch when GO is set, before the vblank interrupt | read from source (tidss, as read by the doc) | `docs/m3-03-test-plan.md` §3 |
| i.MX95 DPU (Linux 6.6) | Scaling: upscale up to 2048x, no downscale; scaled source at most 2048 per axis, unscaled at most 8192; pitch at most `0x10000` | read from source | `docs/imx95-dpu-source-6.6.md` |
| i.MX95 DPU (Linux 6.6) | One HScaler and one VScaler shared by both CRTCs; a second user is refused | read from source | same |
| i.MX95 DPU (Linux 6.6) | On silicon rev 1.0/1.1 there is no VScaler4, so any vertical scaling is refused; the board's revision is not known from source | read from source; revision unknown | same |
| i.MX95 DPU (Linux 6.6) | No rotation property is created | read from source | same |
| i.MX95 M7 (Zephyr) | Stock DPU driver does no cache maintenance; zero-copy needs x = y = 0, full panel size, driver pitch (`ROUND_UP(width x bytes, 32)`) and a 32-byte-aligned pointer, else the driver copies | read from source | `docs/imx95-m7-fb-memory.md`, `docs/imx95-m7-dpu-formats.md` |
| i.MX8MP LCDIF (mainline) | One plane per CRTC, no scaling, no alpha format, no zpos; pitch register 16 bits with no alignment rounding in the driver; a pitch change forces a modeset | read from source | `docs/imx8mp-lcdif-source.md` |
| i.MX8MP LCDIF | A vblank counts only when the shadow-load enable bit was cleared; no fence or frame-done register other than `VS_BLANK` is used | read from source | `docs/imx8mp-lcdif-source.md` §5 |
| vkms | Used by `crates/composition-drm/tests/vkms.rs` for lease revocation; a stand-in for logic, not for hardware | read from source | `docs/board-scenarios.md` |

## Cases

Each case: id, SoW row, platform, what to run, what to observe, pass criterion, milestone. "Planned" tools are named in the docs cited; whether they exist at the time of a run must be checked then. The pass criteria are proposals taken from the cited plans where a plan exists (read from source) and marked *inferred* where this note chose them. No criterion has been evaluated.

### A. VSYNC, latch and missing interrupts (7.3, 7.5, 6.5)

**HW-01. Real missed or late VSYNC / latch interrupt, i.MX95 Linux.** SoW 7.5, 7.3. Milestone M1.
- Run: a steady rotation scene through the DRM backend (scenario `rotate`, then a long hold; `docs/board-scenarios.md` A2, planned harness) with the engine latch timeout armed. Provoke a late flip by loading the CPU or by a commit-heavy interval.
- Observe: per submission the three events (accepted, `Presented`, `Released`), any `Dropped`, any `LatchTimeout`, and the kernel's own flip-event timestamps.
- Pass (inferred from the M1 plan's A2 rule that the latched count equals the commit count minus stated drops): every submission ends in exactly one of presented-then-released or dropped; no `LatchTimeout` fires on a healthy run; if one fires, the engine's state afterwards matches the host-test behaviour of the latch-timeout scenario and no buffer is reused before release.
- Status: not measured.

**HW-02. Latch timing against the submit offset, AM62P R5F.** SoW 7.3, 7.5. Milestone M3.
- Run: the planned T10 and T11 of `docs/m3-03-test-plan.md` (offset sweep of a second commit relative to the VSYNC callback; bursts within one frame and split across frames).
- Observe: commit count, latched count, event order, latch timeouts per trial.
- Pass: the criteria of those tests as written in the plan (read from source: `latched == commits` after settle, one `PRESENTED` per accepted commit, no unexpected `DROPPED`, no spurious latch timeout). Host fake runs do not stand for this: where the DSS takes the new values relative to the interrupt is silicon behaviour (read from source as a tidss comment; inferred for this board).
- Status: not measured.

**HW-03. Latch timing on the M7, i.MX95 Zephyr.** SoW 7.3, 7.5. Milestone M2.
- Run: the design of `docs/imx95-m7-latch-measure.md` (frame interval, submit-to-latch, missed frames; metrics M-1, M-2a, M-3 of `docs/m2-comparison-plan.md`).
- Observe: vsync count over a fixed window, submit-to-latch delay, count of frames with no latch.
- Pass: not fixed by the design beyond "design only"; this note proposes (inferred) that the vsync count is steady within the plan's stated tolerance and that every submission is latched or dropped, none silently lost. The values are board results, not measured.
- Status: not measured.

**HW-04. A latch interrupt that really never arrives (any real controller).** SoW 7.5. Milestones M2 and M3.
- Run: only if a safe way to suppress the interrupt exists on the target; the AM62P plan states "9c's `CE_EVENT_LATCH_TIMEOUT` is **not** tested on the board" because no safe way is known (read from source: `docs/m3-03-test-plan.md`). So the case is a question for the plan, not a run: decide whether an interrupt-mask fault injection is acceptable.
- Observe: whether the engine reports `LatchTimeout`, and what it does to the buffer states.
- Pass (inferred): the engine reports the timeout, never reports `Presented` without a latch event, and does not reuse the pending buffer until the backend reports it safe or the policy says the device is lost.
- Status: not measured; the host model of this case lives in the fake backend.

**HW-05. Backend `check` agrees with the real driver's final validation.** SoW 6.5, 6.3. Milestone M1.
- Run: the capability-detection comparison of M1 acceptance 4: the same layer combinations through the planner and through `DRM_MODE_ATOMIC_TEST_ONLY` on the i.MX95 board (`docs/m1-imx95-test-plan.md`).
- Observe: for each combination, planner verdict versus kernel verdict, including the `-EINVAL` cases of the scaler, size and fetch-unit rules (`docs/imx95-dpu-source-6.6.md`).
- Pass: no combination the planner accepts is refused at the real commit without `check` having refused it first; any disagreement is listed as a planner model gap (inferred). Read from source: that doc lists rules the planner profile does not model (scaler binding to a stream), so refusals the planner did not predict are expected in some cases and must be recorded, not hidden.
- Status: not measured.

### B. Commit failure, modeset, hotplug, lease (6.5, 7.5)

**HW-06. Lease revoked while a kernel commit is in flight.** SoW 7.5 (lease revocation). Milestone M1 (acceptance 6).
- Run: the `revoke` scenario with `--lease kernel-lease`, and optionally `--lease dlm`, revoking mid-rotation (`docs/m1-imx95-test-plan.md`, `docs/board-scenarios.md` A4; harness planned). Repeat with the revoke issued at varying offsets against the commit.
- Observe: the engine's lease-loss report, any commit after the revoke, buffer states, process exit, kernel log errors.
- Pass (read from source, M1 plan): lease loss reported within one second, no further commits after it, resources released, documented exit status, no kernel error that needs a reboot. The race itself (revoke against a commit already in the kernel) is *inferred* as the part vkms cannot decide.
- Status: not measured; vkms covers the logic path only and is not a result.

**HW-07. Atomic commit failure from the real driver after `TEST_ONLY` passed.** SoW 7.5, 6.5. Milestones M1 and M3.
- Run: sequences near the real limits (see HW-15 to HW-18) and a modeset-needed change (a pitch change forces a modeset on LCDIF, read from source) committed without `ALLOW_MODESET`.
- Observe: the errno, the backend's mapped error (`Rejected`, `Busy`, `DeviceLost`, `Platform`), the engine's state and the trace events.
- Pass (inferred): a failed commit leaves the previously displayed frame in place, no buffer is left in a pending state, and the failure is visible in the trace.
- Status: not measured.

**HW-08. Partial loss on hotplug.** SoW 7.5. Milestone M1.
- Run: connect and disconnect the panel or connector while a rotation scene runs. `docs/m1-imx95-test-plan.md` lists hotplug and modeset as "later" (read from source), so this case is outside the first M1 run unless the plan changes.
- Observe: connector status change, engine reaction (`DeviceLost` or modeset), which layers and buffers survive, whether any output not unplugged keeps running.
- Pass (inferred): the engine reports the loss, drops or releases every pending buffer once, and a second output is not disturbed.
- Status: not measured.

**HW-09. Modeset while planes are active.** SoW 7.5. Milestone M1 for i.MX95 Linux; M3 for AM62P.
- Run: change the mode with planes on, as in the recovery rows of `docs/m1-imx95-test-plan.md` (modeset and recovery are "later" there).
- Observe: plane state after the modeset, buffer release, event sequence.
- Pass (inferred): the frame after the modeset is the engine's current plan or an explicit failure; no stale buffer is scanned out.
- Status: not measured.

### C. Producers, fences, backend reset, fallback (7.1, 7.5, 7.8)

**HW-10. Fence signalled late by a real producer.** SoW 7.1, 7.2. Milestone M1.
- Run: an external producer (GPU or video decoder) that signals completion after the engine's submit, once the DRM backend uses fence properties. Read from source: at the time of `docs/sync-fences.md` the core had a producer-declared readiness state and no fences, and the DRM backend had no fence properties; plan 474 is changing that. This case waits for that work.
- Observe: scanout of the buffer against the time the fence signals; any frame where a partly written buffer is on screen.
- Pass (inferred from SoW 7.1): no scanout of a buffer before its fence signals, with the camera or a CRC check as the observer where one exists.
- Status: not measured; the case cannot be written down in more detail until the fence interface is merged.

**HW-11. Stale producer and producer crash, i.MX95 Linux.** SoW 7.5, 7.8. Milestone M1, "later" per its plan.
- Run: kill an external producer while its buffer is on a plane (`docs/m1-imx95-test-plan.md`, which calls this a natural extension once external producers exist).
- Observe: engine fallback (readiness failure, timeout), what stays on screen, buffer release.
- Pass (inferred): the deterministic fallback the engine takes on the host (blank or keep the last good plane, per the tests) and no scanout of the unfinished buffer.
- Status: not measured.

**HW-12. R5F producer stops mid-sequence and restarts; safety layer keeps scanning out.** SoW 7.8, 7.S, 7.5 (stale producers, backend reset). Milestone M3.
- Run: T9 of `docs/m3-03-test-plan.md` (9a half-drawn buffer, 9b finished buffer never presented, 9c presented then silent), plus the fault study in `docs/m3-03-r5f-fault-source.md` for what Linux sees when the R5F fails.
- Observe: console lines per sub-test, vsync count during the stop, commit and latch counts, restart result, camera photograph of the panel.
- Pass (read from source, plan §5): the criteria of T9, e.g. `commit_count` and `latched_count` unchanged during the stop, vsync interrupt kept running, after restart status `CE_OK`, exactly one `PRESENTED`, no `DROPPED`, previous buffer released once.
- Status: not measured.

**HW-13. Owner crash: does the display stay up?** SoW 7.8, 7.S. Milestone M3.
- Run: stop or crash the A53 side (or the R5F) while the other plane's content is on screen, as in the M3-03 design and `docs/m3-03-r5f-fault-source.md`; M3 requires the "safety-layer/producer-failure behavior" preserved.
- Observe: whether the display stays operational, which plane remains, for how long, and what Linux logs.
- Pass (SoW 7.8, 7.S): record the outcome as evidence of this configuration only. The result is never a general safety guarantee (read from source: SoW §7). The note `docs/mcu-memory-trust.md` already separates requested priority from enforced ownership; this case supplies the missing configuration evidence and no more.
- Status: not measured.

**HW-14. Backend reset on a real controller.** SoW 7.5. Milestones M1 and M3.
- Run: where a safe trigger exists (a controller reset through a debug interface, a remoteproc restart for the AM62P R5F per `docs/am62p-r5f-remoteproc-source.md`).
- Observe: `DeviceLost` events, buffer states after reset, engine recovery by a fresh commit.
- Pass (inferred): every pending frame is reported dropped with device-lost, no buffer is left Submitted or Scanning, and the next commit after reset succeeds or fails explicitly.
- Status: not measured; no safe trigger is documented for the i.MX95 DPU.

### D. Cache, DMA and memory visibility (7.1, 7.7)

**HW-15. Cache maintenance for shared buffers, AM62P R5F.** SoW 7.7, 7.1. Milestone M3.
- Run: T12 of `docs/m3-03-test-plan.md`: 12a drawn and flushed, 12b drawn and not flushed. The MPU attributes of the buffer region are an unknown the plan keeps.
- Observe: panel content (camera) for each part.
- Pass (read from source, plan §1: verdicts PASS, FAIL or INCONCLUSIVE): 12a shows the drawn content; 12b is informative: it only decides what the region's attributes are. A result that depends on the unknown attributes is INCONCLUSIVE, not PASS.
- Status: not measured.

**HW-16. Cache and DMA visibility of the framebuffer, i.MX95 M7.** SoW 7.7, 7.1. Milestone M2.
- Run: draw into the zero-copy buffer with and without a clean of the data cache, then present (`docs/imx95-m7-fb-memory.md` gives the rules: the stock driver does no cache maintenance, so the producer or backend must clean).
- Observe: panel content, and whether the driver's `memcpy` path or the zero-copy path was taken.
- Pass (inferred): content with a clean equals the content drawn; whether content without a clean differs is recorded either way (a difference is evidence, no difference is not evidence of safety).
- Status: not measured.

**HW-17. Producer trust boundary: a producer writes a buffer after submit.** SoW 7.7, 7.2. Milestones M2 and M3.
- Run: a second core or the Linux side writes into a buffer in the shared region after it was submitted (`docs/mcu-memory-trust.md` §A.4 and §B.4 describe the boundary and what is not enforced).
- Observe: whether the write reaches the screen and whether any memory-protection fault is raised.
- Pass (inferred from the SoW 7.7 requirement to document the boundary): the result is recorded and matches the statement in `docs/mcu-memory-trust.md`; if the boundary does not hold, the document is corrected, not the result.
- Status: not measured.

### E. Layout, pitch, alignment, scaling, rotation (6.3, 7.6)

**HW-18. Pitch and base-address rules the controller enforces.** SoW 7.6, 6.3. Milestones M1, M2 and M3 (per platform).
- Run: commit linear buffers with pitch and base address just inside and just outside the rule, per platform, using the boundary values in the cited docs:
  - i.MX95 Linux: pitch at most `0x10000` (read from source, `docs/imx95-dpu-source-6.6.md`); Linux alignment rules 4/8 per bpp are noted in `docs/imx95-m7-dpu-formats.md`, not read from the driver there.
  - i.MX95 M7: 32-byte pitch and address alignment for the zero-copy path (read from source, `docs/imx95-m7-fb-memory.md`).
  - AM62P: pitch and base-address limits were not read (gap in `docs/am62p-dss-limits-source.md`), so the first step is to read the TRM, then run.
  - i.MX8MP LCDIF: 16-bit pitch field, no rounding in the driver; alignment beyond the register widths is open (read from source, `docs/imx8mp-lcdif-source.md`).
- Observe: the kernel or driver verdict (`TEST_ONLY`) and the panel output.
- Pass (inferred): the engine's validation refuses every case the hardware refuses, or the engine documents it as a model gap. `BufferInfo` has no pitch field (read from source: `docs/sow-6-7-coverage.md`, row 7.6), so today the engine cannot refuse on pitch at all; this case therefore also depends on that API gap.
- Status: not measured.

**HW-19. Scaling limits, planner profile versus real driver.** SoW 6.3. Milestones M1 and M3.
- Run: layers with scale ratios and sizes at and past the limits: i.MX95 upscale 2048x, no downscale, 2048 per axis when scaled, one-axis scale judged unscaled; a lite plane scaled on AM62P; two layers sharing one scaler on i.MX95.
- Observe: planner verdict and driver verdict for each; on i.MX95, the SoC revision of the board (rev 1.x loses vertical scaling).
- Pass: the planner never accepts what the driver refuses without `check` catching it; the SoC revision is recorded with the result (read from source: the revision is not known from source).
- Status: not measured.

**HW-20. Rotation limits.** SoW 6.3. Milestone M1 and M3.
- Run: request each rotation value on each platform through `TEST_ONLY`.
- Observe: whether the property exists and which values pass.
- Pass: read from source, neither i.MX95 (Linux 6.6) nor AM62P (tidss files read) creates a rotation property, so the expected result is a refusal of every non-identity rotation by the planner; a plane that does accept rotation would be a surprise to record (inferred).
- Status: not measured.

**HW-21. Alpha and premultiplication on the real blender.** SoW 6.3, 7.6. Milestone M1 (acceptance 3: "verified z-order and applicable alpha behavior"), M3.
- Run: two layers with straight alpha and with premultiplied alpha through the real planes; observe by camera or a CRC of the output where a CRC exists.
- Observe: whether the blended pixels match the blend mode the engine requested.
- Pass (inferred): for each blend mode the hardware supports, output matches the reference; for a mode it does not support the planner refuses it. On i.MX8MP LCDIF mainline no alpha-capable format and no blender exist (read from source), so every alpha request must be refused there.
- Status: not measured.

**HW-22. Direct scanout and a fully hardware-composed frame.** SoW 6.2, 6.4. Milestone M1 (acceptance 3: a flattened single framebuffer does not count).
- Run: two distinct buffers on two planes, with z-order, as in `docs/m1-imx95-test-plan.md`.
- Observe: the plane assignment returned, the planes enabled in the kernel's state, camera or CRC evidence of both layers.
- Pass (read from source, SoW §9): at least two planes display concurrently. Energy and bandwidth are not claimed (SoW 6.4: "do not promise globally optimal energy or bandwidth use without measurements"); any such number is a separate measurement and is not measured here.
- Status: not measured.

**HW-23. Bandwidth and resource conflicts.** SoW 6.3. Milestones M1 and M3.
- Run: raise layer count, size and refresh to the limit of the display pipeline and check whether the real controller underruns.
- Observe: underrun interrupts, tearing, kernel messages.
- Pass (inferred): the planner either refuses the combination or the combination displays without underrun; the model has no bandwidth term (read from source: `docs/sow-6-7-coverage.md`, row 6.3), so a failure here is a model gap to record.
- Status: not measured.

### F. Platforms that stand in or contrast

**HW-24. i.MX8MP LCDIF: one plane per CRTC, composition before scanout.** SoW 6.2, 6.3. Milestone: none in §9 (§5.3 contrasting design; inferred to ride with M1).
- Run: submit a two-layer frame to the LCDIF backend.
- Observe: the engine's decision (compose or refuse), the plane count used.
- Pass: read from source, mainline gives no overlay, scaling, alpha or zpos, so the engine never reports a two-plane assignment on this controller (`docs/imx8mp-lcdif-source.md`, section 6).
- Status: not measured.

**HW-25. vkms as a stand-in.** SoW 7.5 (lease revocation), 6.5. Milestone: none; never meets one.
- Run: `crates/composition-drm/tests/vkms.rs` where vkms is available.
- Observe: lease-loss logic, `TEST_ONLY` path.
- Pass: logic only. vkms has no real latch timing, no cache and no scanout hardware (inferred), so it cannot stand in for HW-01, HW-04, HW-06 (the race), HW-15, HW-16 or HW-18 to HW-23.
- Status: not measured; the result of a vkms run is not a hardware result.

## Index

| Case | SoW | Platform | Milestone |
| --- | --- | --- | --- |
| HW-01 | 7.3, 7.5 | i.MX95 Linux | M1 |
| HW-02 | 7.3, 7.5 | AM62P R5F | M3 |
| HW-03 | 7.3, 7.5 | i.MX95 M7 | M2 |
| HW-04 | 7.5 | any real controller | M2, M3 |
| HW-05 | 6.3, 6.5 | i.MX95 Linux | M1 |
| HW-06 | 7.5 | i.MX95 Linux, lease | M1 |
| HW-07 | 6.5, 7.5 | i.MX95, AM62P | M1, M3 |
| HW-08 | 7.5 | i.MX95 Linux | M1 |
| HW-09 | 7.5 | i.MX95 Linux, AM62P | M1, M3 |
| HW-10 | 7.1, 7.2 | i.MX95 Linux | M1 |
| HW-11 | 7.5, 7.8 | i.MX95 Linux | M1 |
| HW-12 | 7.5, 7.8, 7.S | AM62P R5F | M3 |
| HW-13 | 7.8, 7.S | AM62P | M3 |
| HW-14 | 7.5 | i.MX95, AM62P | M1, M3 |
| HW-15 | 7.1, 7.7 | AM62P R5F | M3 |
| HW-16 | 7.1, 7.7 | i.MX95 M7 | M2 |
| HW-17 | 7.2, 7.7 | AM62P, i.MX95 M7 | M2, M3 |
| HW-18 | 6.3, 7.6 | all four | M1, M2, M3 |
| HW-19 | 6.3 | i.MX95, AM62P | M1, M3 |
| HW-20 | 6.3 | i.MX95, AM62P | M1, M3 |
| HW-21 | 6.3, 7.6 | i.MX95, AM62P, i.MX8MP | M1, M3 |
| HW-22 | 6.2, 6.4 | i.MX95 Linux | M1 |
| HW-23 | 6.3 | i.MX95, AM62P | M1, M3 |
| HW-24 | 6.2, 6.3 | i.MX8MP LCDIF | none (inferred M1) |
| HW-25 | 6.5, 7.5 | vkms | none |

## Rows not in this list

- 6.1 (frame input), 6.2 to 6.4 planner logic, 6.6 (unmet-constraint report), 6.7 (priority kept or frame rejected) and 7.3, 7.4 as engine logic need no hardware: they are host-testable and belong to `docs/sow-6-7-coverage.md` and its tests (inferred).
- The one hardware-side part of 6.7 and 7.S is whether a requested priority is enforced on the SoC. That is HW-12 and HW-13, and the claim stays "evidence of one configuration" (read from source: SoW §7).

## Limits of this note

- It reads `SoW.md` and existing docs only. It did not read drivers, run tests or touch a board.
- Pass criteria marked *inferred* are proposals for the board plans to confirm, not requirements from the SoW.
- It names no board address, host, serial number or credential.
