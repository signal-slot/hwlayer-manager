# Porting checklist: bringing the DRM backend up on a new non-NXP SoC

Written 2026-11-29, host only. **Nothing here is a new measurement and no board was touched.** The checklist is
distilled from the merged STM32MP257F-DK (ST LTDC, `stm` DRM driver) documents. Every STM32MP257 answer below is
copied from the document it links, with that document's tag and date. Where a document does not say, this file says
"not recorded" and does not fill the gap.

This is **portability evidence only**. It counts toward neither M1, M2 nor M3.

## Why this list exists

- [`SoW.md`](../SoW.md) §5.4: "Implement a backend only after documenting the SoC's actual display topology,
  plane/formats/scaling/alpha restrictions, framebuffer memory accessibility, synchronization semantics, and testable
  board configuration."
- [`SoW.md`](../SoW.md) §10: hardware integration tests at startup, steady state, app stop/restart, lease loss,
  modeset and display recovery; structured traces for `validate`, `commit`, `latched`, `released`, dropped frames and
  resource assignments; optional image or camera verification of physical output.
- [`open-issues.md`](open-issues.md): X-02 (no repeatable hardware scenario script), X-03 (trace events on hardware),
  X-05 (camera or KVM picture check not generic across boards), X-07 (capability data for boards other than the
  i.MX95 is portability evidence only).

## Evidence tags

Use the tags of [`platform-capabilities.md`](platform-capabilities.md) and keep them honest.

- **observed** with the UTC date of the host, for example 2026-11-28 (never the board clock): seen on the board.
- **read from source**: stated by a named file of a named tree at a pinned commit.
- **inferred**: a conclusion drawn from the other two. Say it is inferred.

`scripts/check-doc-tags.sh` checks that each tag line carries a date (2026-11-29 here) and that GitHub source URLs are pinned.

## How to read each step

Each step gives: what to find out; how this repository finds it out; the STM32MP257 answer with its tag; the
document that holds it.

## Step 0: ground rules for the board

| Item | Content |
| --- | --- |
| Find out | How to run a session without damaging the board's normal state |
| How | ssh only; stop the compositor and its seat daemon only for the run, restore them, and check `systemctl is-active` prints `active` twice; binaries to `/tmp` on the board and removed afterwards; record host UTC times because the board clock is not NTP-synchronised |
| STM32MP257 answer | Done this way on every session. Weston (`weston-graphical-session`, `seatd-weston`) was stopped for the run and started again; `is-active` printed `active` twice, again 11 s later in the second scenario run. No reboot, flashing, boot-media, U-Boot, DRM, udev or seat change, no module load. The board clock was about 10 h behind the host |
| Tag | observed 2026-11-28 (scenario run); observed 2026-11-27 (sessions A, B) |
| Source | [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md), [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) ("How it was run"), [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) ("Tags, clock and conditions") |

## Step 1: build and run on the board

| Item | Content |
| --- | --- |
| Find out | Whether the repository's examples and the harness run unchanged on the new board's userland |
| How | Cross-build static musl binaries on the host: `scripts/cross-aarch64.sh` (see [`../scripts/cross-aarch64.sh`](../scripts/cross-aarch64.sh)), or `cargo build --release --target aarch64-unknown-linux-musl -p composition-drm --example ... --config 'target.aarch64-unknown-linux-musl.linker="rust-lld"'` with Rust's own linker and no C toolchain |
| STM32MP257 answer | The `rust-lld` command line built `probe` and `twoplane`, which ran unchanged. The scenario run built the harness with `scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness` and ran it unchanged |
| Tag | observed 2026-11-27 (examples); observed 2026-11-28 (harness) |
| Source | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) ("How it was run"), [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md) |

## Step 2: driver, kernel and mode

| Item | Content |
| --- | --- |
| Find out | Which DRM driver and kernel the board runs, and the live mode |
| How | The `probe` example (`crates/composition-drm/examples/probe.rs`) and `modetest -M <driver> -p`, both read-only, so they run with the compositor up |
| STM32MP257 answer | `/dev/dri/card0`, driver `stm` (`STMicroelectronics SoC DRM`), kernel 6.6.129, ST OpenSTLinux Weston image; connector `HDMI-A-1`, 1920x1080@60.000 Hz at 148.5 MHz (observed 2026-11-27) |
| Tag | observed 2026-11-27 |
| Source | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) ("Kernel, driver, mode") |

## Step 3: display topology (connectors, encoders, bridges, outputs)

| Item | Content |
| --- | --- |
| Find out | Which connectors, encoders, CRTCs and bridges exist, which route is live, and which other routes exist but are off |
| How | The topology dump of [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc): `/sys/class/drm`, the debugfs `state` and `bridge_chains`, and `/proc/device-tree`; read-only, Weston left running (read 2026-11-28) |
| STM32MP257 answer | One connector `HDMI-A-1`, one encoder, one CRTC. The encoder's bridge chain is the DSI host and an ADV7535 on I2C. The LVDS node, its panel and backlight are `disabled` in the device tree, and no LVDS, DSI or DPI connector exists. The LTDC node's port has two endpoints (DSI input and LVDS input) |
| Tag | observed 2026-11-28 (the encoder's `possible_crtcs` is inferred from the single CRTC and `encoder_mask=1`) |
| Source | [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) (Q8), [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) |

## Step 4: can a second output run at once (WP5-07)

| Item | Content |
| --- | --- |
| Find out | Whether the driver can drive two outputs at once, as two CRTCs or as a clone of one |
| How | Read the driver at a pinned commit. Do not decide it from the device tree alone |
| STM32MP257 answer | The driver creates one CRTC, so independent outputs are impossible; both the LTDC-side drivers set `possible_clones = 0`, so a clone is not supported; at most one of the DSI-to-HDMI route and the LVDS route is active at a time. Whether the silicon could do it is open (reference manual not read). Only `lvds.c` up to about line 1000 of 1308 was read |
| Tag | read from source (ST `v6.18-stm32mp`); the silicon question is open |
| Source | [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md) |

## Step 5: pin the source and compare it with the board kernel

| Item | Content |
| --- | --- |
| Find out | Which source tree and commit the claims come from, and how far it is from the kernel on the board |
| How | Record branch and commit for every source note; state line numbers only when the file was really read. Compare the plane path of the nearest branches. A web-fetch agent returns text without line numbers or a commit SHA, so a note read that way says so and tags the commit match as inferred |
| STM32MP257 answer | ST's `v6.6-stm32mp` is pinned at `548f960c059bc4b9165cb69895fd67551f6061ca` and `v6.18-stm32mp` at `3056405e0479330b0889c2a971452bfd10014b70`. The 6.6 plane path matches the 6.18 rows except compatible strings and minor items. The board kernel (6.6.129) is probably older than the 6.6 tip that was read, and its primary plane offers 90/270 although the source says it should not |
| Tag | read from source (diff); observed 2026-11-27 (board); inferred (kernel revision) |
| Source | [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md), [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md), [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) (Q10) |

## Step 6: planes, formats, modifiers, zpos, alpha, blend, rotation, writeback

| Item | Content |
| --- | --- |
| Find out | The per-plane capabilities the planner will rely on |
| How | `probe` and `modetest -p` as in step 2; the example `props` and `kms_sweep` are further read-only dumps |
| STM32MP257 answer | Three planes: 34 Primary, 42 and 49 Overlay, no cursor plane, all with `possible_crtcs` 0x1. Modifiers: `LINEAR` only. Formats: 21 on plane 34, 25 on plane 42 (adds NV12, NV21, YU12, YV12), 17 on plane 49 (RGB only). `COLOR_ENCODING` and `COLOR_RANGE` on planes 34 and 42 only. zpos mutable 0..=2 with defaults 0, 1, 2. `alpha` 0..65535 on all three. **No `pixel blend mode` property**, so composition-drm reports premultiplied only. Rotation: plane 34 rotate-0/90/180/270 and both reflections; planes 42 and 49 rotate-0 and both reflections. No writeback connector. No scaling property |
| Tag | observed 2026-11-27 |
| Source | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) ("Topology"), [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) |

## Step 7: scaling

| Item | Content |
| --- | --- |
| Find out | Which planes scale, in which direction, how far, and whether scaling shows underrun warnings |
| How | The `scale_probe` example runs `ATOMIC_TEST_ONLY` searches with no commit. KMS has no scaling property, so the planner only knows what a profile claims. Which layers have a scaler is a register fact: look for a per-variant table, and say so if none exists |
| STM32MP257 answer | Plane 42 upscales to the mode size; plane 49 accepts only 1.0; nothing downscales; the scaler filters. `fifo_underrun_warning` grows only while a scaled layer is shown, with no errors. Plane 34 was not probed in sessions A and B. The source has no per-variant table; the driver reads `LXCR_C1R_SCA` per layer at probe. That layers 0 and 1 scale rests on one board |
| Tag | observed 2026-11-27 (bounds, filter, warnings); read from source (no table, per-layer register bit); inferred (identical silicon on other variants) |
| Source | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) (Q3), [`stm32mp257-ltdc-board.md`](stm32mp257-ltdc-board.md) ("Scaling bounds"), [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) (Q4) |

## Step 8: alpha semantics

| Item | Content |
| --- | --- |
| Find out | Whether the plane blends premultiplied or straight alpha when KMS shows no blend property |
| How | Where no picture is available, the LTDC's output CRC through DRM debugfs. One CRC value fixes only R xor G xor B of the pixels, so use references that avoid collisions (a 256-entry table of `(v,0,0)` had no collisions) |
| STM32MP257 answer | **Straight alpha** on plane 42: the result is pixel alpha times plane alpha. This contradicts the property-less default of premultiplied that composition-drm reports. Planes 34 and 49 were not measured |
| Tag | observed 2026-11-27 (CRC); inferred (the formula) |
| Source | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) (Q2), [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md) (zpos, plane alpha and blend modes, read from source) |

## Step 9: zpos and the plan the engine really makes

| Item | Content |
| --- | --- |
| Find out | Whether writing zpos works, and whether a test exercises the property or only moves layers between planes |
| How | Compare the `PLAN` lines of `twoplane --swap-z` with the kernel's `normalized-zpos` in the debugfs `state`; run crossed zpos values with a probe such as `zpos_probe` |
| STM32MP257 answer | Crossed zpos passes `TEST_ONLY` and commits, and the hardware follows it. The `--swap-z` run moved the layers between planes rather than writing crossed zpos, so it did not exercise the property |
| Tag | observed 2026-11-27 (Q5 and the run); inferred (the swap method, from plan lines and `normalized-zpos`) |
| Source | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) (Q5), [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (`--swap-z`) |

## Step 10: transforms

| Item | Content |
| --- | --- |
| Find out | Which rotations and reflections commit, which only pass `TEST_ONLY`, and what each does on screen |
| How | The `rotation_probe` example, CRC readout for stability, then a picture. The planned way to predict the picture is the source note on transforms |
| STM32MP257 answer | Overlay: reflect-x and reflect-y accepted, `rotate-180/90/270` EINVAL. Primary: 180 and reflections commit; 90/270 pass `TEST_ONLY` (not committed). Primary reflect-x/180 and overlay reflect-x+reflect-y give a frame-to-frame changing CRC. Plane 49 untested. Whether a failure after a passing `TEST_ONLY` stops the display is open. The picture is **not run**: no capture existed |
| Tag | observed 2026-11-27 (Q6 runs); read from source (how the transforms are programmed, [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md)); the picture is open |
| Source | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) (Q6), [`design/stm32mp257-backend.md`](design/stm32mp257-backend.md) §7 item 6 |

## Step 11: YUV and palette formats

| Item | Content |
| --- | --- |
| Find out | Which planes take YUV, in which layouts, and whether scaling and YUV combine |
| How | Format lists from `probe`, then `TEST_ONLY` and a commit with a YUV buffer; colour correctness needs a picture and the `COLOR_ENCODING` and `COLOR_RANGE` values recorded |
| STM32MP257 answer | NV12 commits on plane 42 at 1:1 and is scanned out; it is refused on plane 49 and when scaled. C8 is offered on all three planes and was not tried. The NV12 colours were not judged |
| Tag | observed 2026-11-27; the colours are open. Conversion coefficients: read from source in [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md) |
| Source | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) (Q9) |

## Step 12: underrun under load, and the driver's recovery paths

| Item | Content |
| --- | --- |
| Find out | Whether the display controller underruns with several planes and a scaled layer under CPU and memory load, and which error sources the driver can report at all |
| How | Read the debugfs CRTC counters (`transfer_error`, `fifo_underrun_error`, `fifo_underrun_warning`) before and after a loaded run; read the driver's interrupt enables so that a zero counter is understood |
| STM32MP257 answer | No `fifo_underrun_error` or `transfer_error` with three planes and a scaled layer under load; warnings only with scaling; buffers limited by the 128 MiB CMA. From source: the driver enables three error sources (`IER_FUWIE | IER_FUEIE | IER_TERRIE`) when the CRTC is enabled; the reload-error and CRC-error interrupts are never set, so a reload error produces no interrupt or counter |
| Tag | observed 2026-11-27 (load run); read from source (`v6.6-stm32mp` `548f960c`, `ltdc.c`) |
| Source | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) (Q7), [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md) |

## Step 13: the profile for the new driver

| Item | Content |
| --- | --- |
| Find out | What `DriverProfile` must claim where KMS does not say (blend, scaling, transforms, formats per plane) |
| How | Write one evidence row per claim, with tag, the test that pins it, and whether a picture could decide it. Change a claim only where a picture or CRC supports it, and add a host test |
| STM32MP257 answer | The ledger lists each `Stm32Ltdc` claim, for example plane matching by kind and overlay order (inferred), plane 34 and 42 scale (observed 2026-11-27), plane 49 does not (observed 2026-11-27), upscale only (read from source and observed 2026-11-27) |
| Tag | as in each row of the ledger |
| Source | [`stm32mp257-profile-evidence.md`](stm32mp257-profile-evidence.md), [`design/stm32mp257-backend.md`](design/stm32mp257-backend.md) §4 |

## Step 14: pixel check without a camera (X-05)

| Item | Content |
| --- | --- |
| Find out | Whether the physical output can be photographed or captured and judged against the harness's `EXPECT` lines |
| How | `scripts/camera-check.py` on a saved frame: `--panel full --rotation 0` for a KVM frame, as in [`../scripts/camera-check-README.md`](../scripts/camera-check-README.md); `scripts/ltdc-picture-expect.py` ([`../scripts/ltdc-picture-expect-README.md`](../scripts/ltdc-picture-expect-README.md)) for the LTDC expectations; the session runbook [`stm32mp257-session-c-runbook.md`](stm32mp257-session-c-runbook.md). Run the rehearsal first, read-only, and record a dated verdict. The fallback that needs no picture is the CRC readout |
| STM32MP257 answer | **Capture fails.** Four rehearsals on 2026-11-28 (host UTC 01:03, 09:30, 09:55, 10:00) all gave the same verdict. No frame was ever judged by `camera-check.py`; only its self-test ran (31 checks, PASS). The picture items Q1, Q6, NV12 and plane-34 scaling are therefore "not run, no picture". The CRC readout was read from source and is not yet run on the board |
| Tag | observed 2026-11-28 (rehearsals); read from source (CRC readout, [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md)) |
| Source | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc), [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md) |

## Step 15: scenarios A1-A6 with `--trace` (X-02, X-03)

| Item | Content |
| --- | --- |
| Find out | Whether the SoW §10 hardware scenarios pass on the new driver, and whether every trace event parses and agrees with the harness's own records |
| How | `scripts/board-scenarios.sh --trace --hook CMD HARNESS` over the harness (`tools/drm-harness`); rows A1-A6 are described in [`board-scenarios.md`](board-scenarios.md) and [`../scripts/board-scenarios-README.md`](../scripts/board-scenarios-README.md). With `--trace` the script runs the harness's `trace-check` on each trace file (strict parse) and compares its counts with the harness's records. `--hook` is called as `CMD ROW PHASE [LABEL]` for a picture. The format of trace files is [`trace-format.md`](trace-format.md); header rules of a saved trace log are checked by `scripts/check-trace-log.sh` ([`../scripts/check-trace-log-README.md`](../scripts/check-trace-log-README.md)) |
| STM32MP257 answer | Third run, main `eee299cb`: A1 startup, A2 steady state, A3 stop/restart, A5 modeset and A6 display recovery PASS; A4 lease loss FAILs (exit status 1; `VERDICT revoke FAIL buffer 2 released after the revocation but was not on screen`, the same in three A4-only reruns). Every trace file parsed (`failed=0`) and the cross-check raised no mismatch. For example A2: 1800 commits, 1800 latched, 3598 released, 0 dropped; A4: 60 commits, 120 released, `device_lost` 1; A5: 111 commits, 111 latched, 218 released; A6: 358 commits (357 ok, 1 error), 357 latched, 710 released. The A3 KILL trace holds the header only, because a SIGKILLed process did not flush. Pictures: not observed (KVM capture failed). History: the second run (2026-11-28) had A1-A5 PASS and A6 FAIL, with A4 PASS and the same A2, A4 and A5 counts |
| 2026-12-19 rerun | A6 and A4 rerun with `--trace` on the STM32MP257F-DK at `48b25535`: A6 PASS (`Platform(13)` at validate, `Rejected` at commit, no `DeviceLost`, last frame 5,6 kept `Scanning`), A4 PASS (`released=3,6`; the 2026-12-08 FAIL did not recur, cause still unexplained). Picture leg NOT-RUN (KVM away). Pages: [STM32MP257F-DK](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19.md), [reTerminal](board-scenarios-a4-a6-reterminal-2026-12-19.md) (A6 and A4 PASS at `9db962f`) |
| Tag | observed 2026-12-08 (third run); observed 2026-11-28 (second run); observed 2026-12-19 (A6/A4 rerun) |
| Source | [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md), [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md), [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) |

## Pitfalls seen on the STM32MP257

1. **Connector name `HDMIA-1` instead of `HDMI-A-1` blocked A5.** The first run (A1-A5, 2026-11-28) found the
   harness printing `connector=HDMIA-1` while the kernel's sysfs entry is `card0-HDMI-A-1`, so the modes file was
   never found and A5 was BLOCKED, although the sink offered four sizes. The harness formatted the name from the
   connector's interface and id. The second run printed `connector=HDMI-A-1` and A5 ran and PASSed (observed
   2026-11-28). Check on a new SoC that the harness connector name matches the kernel's, before reading a BLOCKED row
   as a hardware limit. See [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) (bug 1) and
   [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md).
2. **KVM capture failed in every session.** The NanoKVM's MCP server failed to connect with an HTTP 404 from its
   relay at the start of each session; no screenshot tool was registered. An unauthenticated read of the KVM's front
   page answered HTTP 200 and its MJPEG stream endpoint HTTP 401, so the unit is up and a frame needs a credential
   that the worker did not have (observed 2026-11-28, third and fourth rehearsals). The newest attempt, the seventh rehearsal (2026-12-08), failed the same way: the MCP server did not connect (HTTP 404), no KVM tool was registered, no frame was taken, and its verdict is "capture fails" (observed 2026-12-08, [`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md)). Do the read-only rehearsal first
   and have a picture-free fallback (CRC) ready. See [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc).
3. **A6 display recovery FAILed in both loss modes on 2026-11-28 and PASSed on 2026-12-08.** With `--loss master` and with `--loss disable`: the loss was made
   and reported (`reported=true`), a new run relatched 177 of 177 commits with the CRTC active at the end, but buffers
   5 and 6 stayed `Scanning` after the loss, so the check that the engine holds no buffer failed. With `--loss master`
   the first attempt failed at `validate` (errno 13) and the second at `commit` (errno 22). Whether the engine or the
   check is wrong is **not decided** in that document, and whether it is specific to LTDC is not known (observed
   2026-11-28). The 2026-12-08 rerun (main `eee299cb`) PASSed A6 after the scenario check change (`still_busy` no longer fails the row); the engine side is as before, with buffers 7 and 8 staying `Scanning`, and whether the engine should release them was decided 2026-12-19: **keep them `Scanning` after a refused commit, release them at the next successful latch** ([decision](stm32mp257-q07-refused-commit-decision.md), read from source; pinned by host tests [`q07_refused_commit_after_loss.rs`](../crates/composition-core/tests/q07_refused_commit_after_loss.rs), [`q07_refused_commit_edges.rs`](../crates/composition-core/tests/q07_refused_commit_edges.rs) (composition-core stub backend), [`q07_master_back_release.rs`](../crates/composition-fake/tests/q07_master_back_release.rs), [`q07_master_back_release_bcm2711.rs`](../crates/composition-fake/tests/q07_master_back_release_bcm2711.rs) (composition-fake, MODELLED)). The 2026-12-19 reruns on the STM32MP257F-DK ([page](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19.md)) and the reTerminal ([page](board-scenarios-a4-a6-reterminal-2026-12-19.md)) again PASS A6 and keep the last frame; the release at the next latch is not shown on any board (the harness restarts with a new engine), host-tested only (observed 2026-12-19). The same rerun FAILs A4 (lease loss), which PASSed on 2026-11-28 and 2026-11-29; the harness/scenario work owns that defect and it is not fixed here (observed 2026-12-08, [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)). Run A6 early on a new SoC; do not read a PASS of A1-A5 as proof of recovery. See
   [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md) ("A6 recovery").
4. **A3 SIGTERM exit code changed between runs.** 143 in the first run (no handler); 0 in the second, where the
   harness handles SIGTERM (both observed 2026-11-28, [first](stm32mp257-board-scenarios.md), [second](stm32mp257-board-scenarios-2026-11-28-trace.md)).
   The 2026-12-08 rerun again recorded TERM exit 0 and KILL exit 137 (observed 2026-12-08, [record](stm32mp257-board-scenarios-2026-12-08.md); the
   file's `host_start=` lines show 2026-12-05 because the board clock is not NTP-synchronised). The 2026-11-29 A6 record
   ([`stm32mp257-board-scenarios-2026-11-29-a6.md`](stm32mp257-board-scenarios-2026-11-29-a6.md)) shows A3 PASS but gives no exit code.
   Judge the row by the script's definition, not by the exit code alone.
5. **A PASS can hide a number the script does not judge.** A2 passed with one missed vblank, which the script does not
   check (observed 2026-11-28).
6. **Synthetic-looking facts must say what they are.** The `--swap-z` run did not write crossed zpos, and the default
   plane blend of premultiplied was wrong for plane 42 (steps 8 and 9). Tag a conclusion `inferred`.
7. **The board clock is behind the host** and not NTP-synchronised, so a `DATE` line printed on the board does not say
   when a run happened. Record host UTC (observed 2026-11-27 and 2026-11-28).

## Done list for a new SoC

Tick each against a dated document, not against memory.

- [ ] Steps 2, 3 and 6 recorded with `probe` and the topology dump (each row with its date).
- [ ] Output routes and the second-output question read from a pinned source tree (step 4).
- [ ] Scaling, alpha, zpos, transforms and YUV each have an answer or an explicit "open" (steps 7-11).
- [ ] Profile claims have one evidence row each (step 13).
- [ ] A KVM or camera rehearsal done and its verdict recorded, with a CRC fallback if it failed (step 14).
- [ ] Rows A1-A6 run with `--trace`; counts, FAILs and BLOCKED rows recorded (step 15).
- [ ] Restore of the board's normal state confirmed (step 0).

## What this checklist does not claim

- Nothing here was re-run. The STM32MP257 answers are those of the linked documents on their dates; later documents
  may supersede them.
- The picture items (Q1, Q6, NV12 colours, plane-34 scaling) are open in the documents this file reads.
- The A6 failure is not analysed here.
