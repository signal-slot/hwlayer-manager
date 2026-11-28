# STM32MP257 LTDC: runtime PM, suspend/resume and plane state across them, read from source

Date of writing: 2026-11-28. **Nothing here is a board result and no board was touched.** Every statement carries a tag: **read from source** (stated by kernel code, with file and function) or **inferred** (a conclusion drawn from it). No statement is tagged as a measurement.

## Limit of this reading (read first)

The question is about `drivers/gpu/drm/stm/` (`ltdc.c`, `drv.c`). In the session that wrote this note **the sandbox refused every network command that fetches file content** (`curl`, `git clone`, `gh api`; only `git ls-remote` ran) and the fetch helper returned HTTP 429 (`raw.githubusercontent.com`) and HTTP 403 (`git.kernel.org`). The local dependency checkouts of the ST and mainline STM trees were empty directories. So:

- The **generic DRM core** below was **read in this session** from a local Raspberry Pi kernel checkout (`rpi-linux-6.12`, `Makefile` says 6.12.119; its HEAD commit was not recorded because `git` inside that directory was refused). The files are `drivers/gpu/drm/drm_modeset_helper.c`, `drm_atomic_helper.c` and `drm_mode_config.c`. These helpers are not driver code; the STM driver calls them, but the call itself is not re-read here.
- The **STM driver rows** are **not re-read**. Where a row says "carried over" it was read from source by an earlier note of this repository, which pinned the trees named in the next section; the line numbers are theirs. Where it says "to re-read" nothing in this repository or in this session shows it, and the statement is **inferred** or open.
- One fetch of mainline `v6.12` `ltdc.c` returned its first ~40 kB of text. It showed the `pm_runtime_*` calls listed in section 3. The rest of the file came back only as a model summary (`ltdc_suspend`, `ltdc_resume`, `pm_runtime_enable` in `ltdc_load`). Those summary rows are marked **inferred (unverified summary)**, not read from source.

A later session with a working clone should work through the "to re-read" list in section 7.

## Pinned trees (from earlier notes; not re-fetched here)

| Tree | Ref | Source of the pin |
| --- | --- | --- |
| STMicroelectronics/linux, branch `v6.18-stm32mp` | commit `3056405e0479330b0889c2a971452bfd10014b70` (`git ls-remote` of 2026-11-28 still lists this commit as the branch head) | [`stm32mp257-ltdc-sync-source.md`](stm32mp257-ltdc-sync-source.md) |
| mainline `torvalds/linux`, tag `v6.18` | commit `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` | same note |
| STMicroelectronics/linux, branch `v6.6-stm32mp` | commit `548f960c059bc4b9165cb69895fd67551f6061ca` | [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) |
| mainline `torvalds/linux`, tag `v6.12` | first part of `ltdc.c` only, via the fetch helper | this session |
| Raspberry Pi kernel 6.12.119 (generic DRM core only) | local checkout, HEAD not recorded | this session |

## 1. The suspend path

| Statement | Where | Tag |
| --- | --- | --- |
| In the ST tree `drv_suspend` calls `drm_mode_config_helper_suspend` (v6.18-stm32mp `drv.c:128` in the diff note, `drv.c:129` mainline-tag column of that table). The ST tree sets `drm_atomic_helper_commit_tail_rpm` as the commit tail (`drv.c:44-46`) | `drv.c`, function `drv_suspend` and the `mode_config` helper table; via [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md) row 18 and [`stm32mp257-ltdc-sync-source.md`](stm32mp257-ltdc-sync-source.md) section 6 | read from source (carried over) |
| Mainline's suspend is `drm_atomic_helper_suspend` with a saved state, and mainline does not set the rpm commit tail | `drv.c` of mainline v6.18, via the sync note section 6 | read from source (carried over) |
| `drm_mode_config_helper_suspend`: disables output polling if it was initialised, suspends fbdev, calls `drm_atomic_helper_suspend`; on error it re-enables fbdev and polling and returns the error; on success it stores the returned state in `dev->mode_config.suspend_state` | `drivers/gpu/drm/drm_modeset_helper.c:190-218`, `drm_mode_config_helper_suspend` | read from source |
| `drm_atomic_helper_suspend` takes all modeset locks, calls `drm_atomic_helper_duplicate_state`, then `drm_atomic_helper_disable_all`; on a disable error it drops the copy and returns the error | `drm_atomic_helper.c:3529-3557`, `drm_atomic_helper_suspend` | read from source |
| `drm_atomic_helper_duplicate_state` copies the state of **every** CRTC, **every** plane and **every** connector of the device (it loops `drm_for_each_crtc`, `drm_for_each_plane` and the connector list), marks the state `duplicated`, and takes no notice of leases | `drm_atomic_helper.c:3441-3497`, `drm_atomic_helper_duplicate_state` | read from source (loops); "no notice of leases" is read as the absence of any lessee test in these loops |
| `drm_atomic_helper_disable_all` builds one atomic state that, for every CRTC, sets `active = false`, clears the mode, adds all affected planes and connectors, sets every plane's CRTC and framebuffer to NULL and every connector's CRTC to NULL, then runs `drm_atomic_commit` | `drm_atomic_helper.c:3324-3382`, `drm_atomic_helper_disable_all` | read from source |
| So a suspend ends with an ordinary atomic commit that turns the LTDC CRTC off: it goes through the driver's CRTC `atomic_disable` and the plane `atomic_disable`, like any other disable | follows from the two rows above and the commit-tail row in section 3 | inferred |
| Within that commit, ST's rpm tail runs `commit_modeset_disables`, then `commit_modeset_enables`, then `commit_planes` with `DRM_PLANE_COMMIT_ACTIVE_ONLY`, `fake_vblank`, `commit_hw_done`, `wait_for_vblanks` and `cleanup_planes` | `drm_atomic_helper.c:1800-1818`, `drm_atomic_helper_commit_tail_rpm` | read from source |
| An event left in `crtc->state->event` when the CRTC is disabled is sent at once (so a flip event pending at suspend is delivered, with the disable) | `ltdc.c:1337-1343` (v6.18-stm32mp), `ltdc_crtc_atomic_disable`, via the diff note row 14 | read from source (carried over) |
| `ltdc_crtc_atomic_disable` calls `drm_crtc_vblank_off` and `atomic_enable` calls `drm_crtc_vblank_on` | `ltdc.c:1271`, `1291`, via diff note row 13 | read from source (carried over) |

## 2. The resume path

| Statement | Where | Tag |
| --- | --- | --- |
| `drm_mode_config_helper_resume`: warns and returns `-EINVAL` if no saved state exists; calls `drm_atomic_helper_resume`; logs "Failed to resume" on error; sets `suspend_state` to NULL **even on error**; resumes fbdev; re-enables polling | `drm_modeset_helper.c:235-258`, `drm_mode_config_helper_resume` | read from source |
| `drm_atomic_helper_resume` first calls `drm_mode_config_reset`, then takes all modeset locks and commits the saved state through `drm_atomic_helper_commit_duplicated_state`, then drops the saved state | `drm_atomic_helper.c:3621-3637`, `drm_atomic_helper_resume` | read from source |
| `drm_mode_config_reset` calls the `reset` hook of every plane, CRTC, encoder and connector that has one. These hooks replace the software state with a fresh default state (the driver's own `reset` hooks are not re-read here) | `drm_mode_config.c:182-207`, `drm_mode_config_reset`; hook bodies to re-read | read from source (the loop); hook effect inferred |
| `drm_atomic_helper_commit_duplicated_state` sets each new state's `old_state` to the current (just reset) object state and runs `drm_atomic_commit`. The saved state is "partially invalid" by the helper's own comment and is fixed up there | `drm_atomic_helper.c:3575-3602` | read from source |
| So after resume the kernel re-applies **all** saved plane, CRTC and connector state, including properties held in the saved plane state (zpos, alpha, blend mode, rotation, colour encoding and range, framebuffer, source and destination rectangles) because the saved state is a full duplicate | duplicate and commit rows above; the property list is the generic plane state, not an LTDC list | inferred |
| The saved framebuffer in each plane state keeps its reference while the state is held, so a buffer an application had on screen at suspend is not freed by the suspend itself. Whether the application is still running is not the kernel's concern here | `drm_atomic_state` holds references via the duplicated state; not re-read | inferred |
| ST's `drv_resume`: calls `drm_mode_config_helper_resume` (and `ltdc_resume` for the clock, see section 3). Order and error handling of the two calls in `drv.c` | `drv.c`, function `drv_resume` | to re-read (inferred from the suspend row) |

## 3. Runtime PM and clocks in the LTDC driver

| Statement | Where | Tag |
| --- | --- | --- |
| `ltdc_crtc_atomic_enable` calls `pm_runtime_get_sync(ddev->dev)` before it writes the background colour and the rest of the CRTC set-up | mainline v6.12 `ltdc.c`, `ltdc_crtc_atomic_enable`, first part of the file as returned by the fetch helper | read from source (partial fetch; quoted text, no line numbers) |
| `ltdc_crtc_atomic_disable` ends with `pm_runtime_put_sync(ddev->dev)`, after the comment "immediately commit disable of layers before switching off LTDC" and, **only when `plane_reg_shadow` is false**, `regmap_set_bits(LTDC_SRCR, SRCR_IMR)` | mainline v6.12 `ltdc.c`, `ltdc_crtc_atomic_disable`; the IMR use lines are in the sync note (IMR uses at `ltdc.c:1154`, `1302`, `1159`, `1306` of v6.18-stm32mp) | read from source (partial fetch, plus carried over) |
| `ltdc_crtc_mode_set_nofb`: if the device is not runtime-active it calls `pm_runtime_get_sync`, and on a non-zero return prints "Failed to set mode, cannot get sync" and returns without setting the mode | mainline v6.12 `ltdc.c`, `ltdc_crtc_mode_set_nofb` | read from source (partial fetch) |
| `ltdc_crtc_get_scanout_position` reads `LTDC_CPSR`, `BPCR`, `AWCR` and `TWCR` only when `pm_runtime_active` is true; otherwise `*vpos = 0` | mainline v6.12 `ltdc.c`; ST v6.18-stm32mp `ltdc.c:1385-1436` (diff note row 12) | read from source (partial fetch, plus carried over) |
| `enable_vblank` returns `-EPERM` when the CRTC is off | `ltdc.c:1446-1473`, `ltdc_crtc_enable_vblank` / `disable_vblank`, diff note row 11 | read from source (carried over) |
| In ST's tree the runtime-PM commit tail is set (`drm_atomic_helper_commit_tail_rpm`); mainline leaves the DRM default tail | `drv.c:44-46` against `drv.c:37-41` (v6.18 trees) | read from source (carried over) |
| The CRTC enable/disable pair, not the suspend hook, is what takes and drops the runtime-PM reference of the LTDC device; each enabled CRTC holds one reference | the two `pm_runtime_*` rows above | inferred |
| `ltdc_suspend` is a plain `clk_disable_unprepare` of the pixel clock; `ltdc_resume` is `clk_prepare_enable` of the pixel clock, with an error message when it fails | mainline v6.12 `ltdc.c`, only a model summary of the unread tail of the file | inferred (unverified summary) |
| `ltdc_load` calls `pm_runtime_enable` and `ltdc_unload` calls `pm_runtime_disable`; no `ltdc_runtime_suspend` / `ltdc_runtime_resume` / `dev_pm_ops` was reported in the part the summary covered | same | inferred (unverified summary); absence is open |
| The device tree node lists the clocks `lcd` (`CK_KER_LTDC`) and `bus` (`CK_BUS_LTDC`), the reset `LTDC_R` and the power domain `d1_pd` | `arch/arm64/boot/dts/st/stm32mp251.dtsi`, node `ltdc`, via [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md) line 59 | read from source (carried over) |
| The MP25 driver also takes more clocks (`ref`, `lvds`) depending on the variant; how the driver enables them and whether `ltdc_suspend` touches them is not in what was read | binding in the source-full note, line 65; clock handling in `ltdc.c` | to re-read |
| The hardware version register is read at probe (`LTDC_IDR`), and the 4.x case (MP25) sets `plane_reg_shadow`, `dynamic_zorder`, `plane_rotation` and `fifo_threshold` true | `ltdc.c:2484`, `2561-2600` (v6.18-stm32mp), `ltdc_get_caps`, via the diff note rows 20 and 22 | read from source (carried over) |

## 4. Plane and CRTC state, and the shadow registers, across them

| Statement | Where | Tag |
| --- | --- | --- |
| On the MP25 layer path every plane update writes the per-layer reload register `LTDC_L1RCR + lofs` with `LXRCR_VBR`: layer registers latch at the **next vblank**; disable uses `LXRCR_IMR` or VBR as quoted in the sync note (`2085-2088`). The global `SRCR_VBR` in `atomic_flush` is the older-IP path | `ltdc.c:2018-2021`, `2085-2088`, `1355-1357`, `ltdc_plane_atomic_update`, `ltdc_plane_atomic_disable`, `ltdc_crtc_atomic_flush`, via the sync note section 5 | read from source (carried over) |
| Both paths latch at vblank, not at once, except the disable case. So a plane commit that is the last one before the CRTC is switched off may never reach the display; only the CRTC-off path forces an immediate reload, and only on the older IP | the two rows above and the `atomic_disable` row in section 3 | inferred |
| The shadow registers are the layer registers inside the LTDC block, written by the CPU and copied to the active set at the reload. The driver reads the layer hardware only at probe (`LTDC_LCR`, `LTDC_IDR`). There is no read-back of plane state from the registers in the rows read | `ltdc.c:2423`, `2484` carried over; absence of read-back is by what was not seen | inferred |
| Whether the layer and CRTC registers keep their values across the clock stop and (if the power domain `d1_pd` is switched off) across the domain power-off is not read anywhere. If they are lost, the driver can only get them back by re-running `atomic_enable` and the plane updates, which is what the `drm_atomic_helper_resume` commit does | `drm_atomic_helper_resume` commit (section 2), register retention not read | inferred (retention open) |
| `reset` of the plane, CRTC and connector is called on resume (section 2). The kernel's software state therefore starts from defaults and is then overwritten by the saved state. A property the **driver** keeps outside the DRM state (a field of `struct ltdc_device`) is not touched by this and keeps its pre-suspend value; the CRC enable and `plane_fpsi` fields are of that kind | `ltdc.c` struct fields; not re-read | inferred; field list to re-read |
| CRC, if it was on, is not part of the DRM atomic state. The saved state does not carry it, so after resume the CRC is off unless user space reopens `crc/data` (the CRC is switched on at file open, see [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) section 2) | CRC note; generic DRM debugfs, not re-read | inferred |
| The dumb/gem framebuffers' contents are in system memory (CMA) and are not lost by LTDC suspend. Scan-out restarts from the saved framebuffer address once the commit lands | generic; plane state keeps `fb` | inferred |
| Between the suspend disable and the resume commit the CRTC is off and `enable_vblank` returns `-EPERM`. A vblank wait during that window therefore fails rather than blocks | `ltdc.c:1446-1473` carried over | inferred |

## 5. What this means for the engine (SoW §10 lifecycle)

The engine's application stop/restart and lease-loss scenarios are described in the SoW and mapped to evidence in [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) (A5 modeset, A6 recovery). This section only draws conclusions; all of it is **inferred**.

| Point | Conclusion | Tag |
| --- | --- | --- |
| System suspend is not an app stop | A suspend disables the CRTC under the application, with its planes' CRTC and framebuffer set to NULL in the live state. The saved copy is restored on resume. A process that holds a lease or an open device sees plane and CRTC state change without having asked | inferred |
| The DRM helpers do not look at leases | `duplicate_state` and `disable_all` loop over all CRTCs and planes of the device (section 1). A lessee's objects are disabled and restored with the master's. If the kernel gives the lessee back its objects state after resume, the lessee's own view (what it committed last) and the kernel's state agree; if resume fails (`drm_mode_config_helper_resume` returns an error and drops the saved state), the CRTC stays off with no way back to the old state | inferred |
| The engine must treat "CRTC off, all planes unbound" as a legal state | After a failed resume, or when a commit finds the CRTC disabled (`drm_atomic_helper_page_flip` rejects a legacy flip on an inactive CRTC with `-EINVAL`, `drm_atomic_helper.c:3669-3674`), the engine's first commit has to be a full modeset, not a flip. The engine's classification of such failures (`Refused` or `NotMaster` in `crates/composition-drm/src/lib.rs`) decides whether it retries with a modeset | read from source (the `-EINVAL` flip rule); the engine consequence is inferred |
| Hold-last-frame cannot be assumed across suspend | During the window the CRTC is off, nothing is scanned out. After resume the display shows the **saved** framebuffer, which may be an older buffer than the last one the engine believes it has latched, if a commit was in flight at suspend (the in-flight event is sent with the disable, but the content of the pending reload is dropped by the disable) | inferred |
| Buffers referenced by the saved state | Releasing a buffer the engine has already submitted (for example after a stop) does not remove the kernel's reference in the saved state. The saved state can scan out a buffer the engine considers free if the client unmaps or reuses it. The engine should not recycle buffers that were on screen at suspend until a new commit has replaced them | inferred |
| Runtime PM reference | Each enabled CRTC holds one runtime-PM reference (section 3). A stopped application that leaves the CRTC enabled keeps the LTDC powered; a stop that disables the CRTC lets runtime PM power down. The engine's start must therefore be tolerant of both starting states, CRTC on with old planes and CRTC off | inferred |
| Shadow registers | Because layer registers latch at the next vblank (section 4), the restart's first atomic commit takes effect one frame later, and an immediate-reload disable is only issued on the older IP path. The engine's restart should wait for the flip event, not infer completion from the ioctl return | inferred |
| Lease loss | A lease revoke is a DRM-core object-ownership change; it does not appear anywhere in the `ltdc.c` or `drv.c` PM paths read here, so the LTDC driver does nothing on lease loss. The CRTC and plane state stay as the lessee left them until the master or a new lessee commits | inferred (absence in what was read; `ltdc.c` was not searched for `lease`, to re-read) |

## 6. Mainline against the ST tree

| Topic | ST v6.18-stm32mp | Mainline | Tag |
| --- | --- | --- | --- |
| Suspend helper | `drm_mode_config_helper_suspend` | `drm_atomic_helper_suspend`, state kept by the driver | read from source (carried over) |
| Commit tail | `drm_atomic_helper_commit_tail_rpm` | DRM default | read from source (carried over) |
| `pm_runtime_get_sync` in `atomic_enable`, `pm_runtime_put_sync` in `atomic_disable` | not re-read in the ST tree | present in v6.12 | read from source (mainline only); ST inferred to match |
| Clock handling in `ltdc_suspend` / `ltdc_resume` | not read | pixel clock only (summary) | inferred (unverified summary) |

The two suspend helpers give the same visible behaviour (all CRTCs off, state saved, state re-applied after a reset). **inferred** from the helper text read in sections 1 and 2; the mainline driver's own saved-state code was not re-read.

## 7. Still to re-read when the sources are reachable

1. ST `drv.c`: `drv_suspend`, `drv_resume`, the dev-PM table, and whether `ltdc_suspend`/`ltdc_resume` are called from there (order against the helpers).
2. ST `ltdc.c`: `ltdc_suspend`, `ltdc_resume`, any `ltdc_runtime_suspend` / `ltdc_runtime_resume`, the `pm_runtime_*` calls of `ltdc_crtc_atomic_enable/disable`, and every `clk_prepare_enable` / `clk_disable_unprepare` for the `lcd`, `bus`, `ref` and `lvds` clocks.
3. `ltdc.c`: `ltdc_crtc_reset` and `ltdc_plane_reset` if any (what resume restores to defaults), and the fields of `struct ltdc_device` that live outside DRM state.
4. `ltdc.c`: whether any register is saved or restored across the clock stop (`regcache`, `regmap_*` bulk writes), and whether `atomic_enable` re-programs the whole CRTC set-up (timing, background, interrupts, error and FIFO underrun enables).
5. `ltdc.c`: a search for `lease` and for `suspend` outside the two functions above.
6. The line numbers of section 3's mainline rows, which came from a text fetch without numbers.
7. The Linux `drm_atomic_helper.c` rows of this note were read in a Raspberry Pi tree. Re-read them in mainline `v6.12` and `v6.18` and in the ST tree's own `drm_atomic_helper.c`, and note any difference.

No claim in this document should be quoted as an observed behaviour of the board.
