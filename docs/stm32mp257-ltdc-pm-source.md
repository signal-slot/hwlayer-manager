# STM32MP257 LTDC: runtime PM, suspend/resume and plane state across them, read from source

Date of writing: 2026-11-28 (second version, same day: the ST driver was read after the first version could not fetch it). **Nothing here is a board result and no board was touched.** Every statement carries a tag: **read from source** (stated by kernel code, with file and function) or **inferred** (a conclusion drawn from it). No statement is tagged as a measurement.

## Sources

| Tree | Ref | What was read |
| --- | --- | --- |
| STMicroelectronics/linux, branch `v6.18-stm32mp` | commit `3056405e0479330b0889c2a971452bfd10014b70` (the branch head that `git ls-remote` returned when the clone was made; `git rev-parse HEAD` of the clone was not run) | `drivers/gpu/drm/stm/drv.c` and `drivers/gpu/drm/stm/ltdc.c` read in full by `grep` and `sed` on a blobless clone checked out for that directory. Line numbers below are of those files |
| Raspberry Pi kernel 6.12.119 (`Makefile` version; HEAD not recorded) | local checkout | generic DRM core only: `drm_modeset_helper.c`, `drm_atomic_helper.c`, `drm_mode_config.c` |
| mainline `torvalds/linux`, tag `v6.12` | first ~40 kB of `ltdc.c` through a fetch helper | only the `pm_runtime_*` calls in section 6 |

Not read in this session: mainline `v6.18` `drv.c`/`ltdc.c` (only the earlier notes' rows, carried over, in section 6), ST's own copy of the DRM core (the Raspberry Pi tree stands in; the helpers are generic but a difference between that tree and ST's is not excluded), and the `pinctrl`, bridge and clock-framework code that `ltdc.c` calls.

## 1. Where the PM code lives (ST tree)

| Statement | Where | Tag |
| --- | --- | --- |
| `drv.c` has a `dev_pm_ops` table `drv_pm_ops` with both system-sleep ops (`drv_suspend`, `drv_resume`) and runtime ops (`drv_runtime_suspend`, `drv_runtime_resume`) | `drv.c:121-171`, `drv_pm_ops` | read from source |
| `drv_runtime_suspend` calls `ltdc_suspend(ldev)`; `drv_runtime_resume` returns `ltdc_resume(ldev)`. So the LTDC clocks follow the runtime-PM state of the device | `drv.c:148-166` | read from source |
| `ltdc_suspend` does `clk_disable_unprepare` on `pixel_clk`, and on `bus_clk` if there is one. `ltdc_resume` does `clk_prepare_enable` on `pixel_clk`, then on `bus_clk` if there is one; it returns an error if either fails (`-ENODEV` for the bus clock) | `ltdc.c:2611-2635`, `ltdc_suspend`, `ltdc_resume` | read from source |
| Only the pixel clock and the bus clock are touched there. The parent of the pixel clock (`ltdc_clk` or `lvds_clk`) is chosen in `atomic_enable` and restored in `atomic_disable`, not in the suspend functions | `ltdc.c:1108-1126`, `1320-1326`; `2611-2635` | read from source |
| The commit tail is `drm_atomic_helper_commit_tail_rpm`, set in `drv_mode_config_helpers` | `drv.c`, table `drv_mode_config_helpers` | read from source |
| `drv_load` calls `ltdc_load`, then `drm_mode_config_reset` and `drm_kms_helper_poll_init`; `normalize_zpos` is set | `drv.c:78-109`, `drv_load` | read from source |
| The probe resumes the device by hand (`ltdc_resume`) to get the clocks on, before `drm_dev_alloc`; on a later failure it calls `ltdc_suspend` | `drv.c:174-250`, `stm_drm_platform_probe` | read from source |
| `ltdc_load` ends in one of two ways. If `LTDC_GCR` already has `GCR_LTDCEN` (the bootloader left the display running) it calls `pm_runtime_set_active` and `pm_runtime_enable` and then `pm_runtime_resume_and_get`, so the device stays runtime-active after probe. Otherwise it calls `ltdc_suspend` (clocks off), selects the pinctrl sleep state, on `st,stm32mp255-ltdc` sets the pixel-clock parent to `ltdc_clk`, and calls `pm_runtime_enable` | `ltdc.c:2635-2830`, `ltdc_load` (the two cases at 2793-2821) | read from source |
| `ltdc_unload` does `pm_runtime_put_sync_suspend` if the device is runtime-active, releases the firewall, then `pm_runtime_disable` | `ltdc.c:2840-2853`, `ltdc_unload` | read from source |
| `grep` of `drv.c` and `ltdc.c` for `lease` finds nothing | whole of both files | read from source (absence) |

## 2. Runtime PM inside the display commit

| Statement | Where | Tag |
| --- | --- | --- |
| `ltdc_crtc_atomic_enable` (the ST tree has no separate `mode_set_nofb`) has two cases at its start. If the device is runtime-active it first **disables all layers** (`LXCR_MASK` cleared), forces an immediate reload (older IP: global `SRCR_IMR`; per-layer IP, which is the MP25 case: per-layer `LTDC_L1RCR` with `LXRCR_IMR`) and clears `GCR_LTDCEN`. If it is not active it calls `pm_runtime_resume_and_get` and on failure logs "Failed to enable crtc, cannot resume pm" and returns. Pinctrl: the default state for a DPI encoder, the sleep state for others | `ltdc.c:1135-1170`, inside `ltdc_crtc_atomic_enable` | read from source |
| Before that case `ltdc_crtc_atomic_enable` sets the pixel-clock parent (by encoder type) and rate; after it, it writes the timings, sets the background colour (`LTDC_BCCR` black), enables the error interrupts (`IER_FUWIE`, `IER_FUEIE`, `IER_TERRIE`), sets the global reload on the older IP, calls `drm_crtc_vblank_on`, writes the FIFO threshold (if the capability is set) and finally sets `GCR_LTDCEN`. Its only runtime-PM call is the get in the not-active case above | `ltdc.c:1062-1279`, `ltdc_crtc_atomic_enable` | read from source |
| `ltdc_crtc_atomic_disable`: `drm_crtc_vblank_off`; clear `LXCR` of **all layers**; clear the error interrupts; **immediate reload** (older IP global `SRCR_IMR`; per-layer IP `LXRCR_IMR` for every layer); clear `GCR_LTDCEN`; clear `GCR_ROTEN` if CRTC rotation exists; pinctrl sleep state; `pm_runtime_put_sync_suspend`; restore the pixel-clock parent; zero the error counters (`transfer_err`, `fifo_err`, `fifo_warn`, `fifo_rot`); send a pending vblank event at once if `crtc->state->event` is set and the CRTC is inactive | `ltdc.c:1281-1344`, `ltdc_crtc_atomic_disable` (pm put at 1318) | read from source |
| So the MP25 path **does** force an immediate reload on CRTC disable; my first version of this note said the immediate reload was for the older IP only, which was wrong for this driver | same | read from source (correction) |
| `ltdc_crtc_atomic_flush`: on the older IP it sets `SRCR_VBR`; then, if an event is pending, it arms it with `drm_crtc_arm_vblank_event`, or sends it at once if `drm_crtc_vblank_get` fails | `ltdc.c:1347-1365`, `ltdc_crtc_atomic_flush` | read from source |
| `ltdc_plane_atomic_update` returns without doing anything when the device is not runtime-active (it is called for already-enabled planes) | `ltdc.c:2050-2063` | read from source |
| `ltdc_plane_atomic_enable` sets `plane_enabled[i] = true`, resumes the device if needed (`pm_runtime_resume_and_get`; "Failed to enable plane, cannot resume pm" on failure) and updates the plane | `ltdc.c:2094-2112` | read from source |
| `ltdc_plane_atomic_disable` sets `plane_enabled[i] = false`; returns if not runtime-active; else clears `LXCR`, clears the constant alpha (`LXCACR_CONSTA`), and on the per-layer IP writes `LTDC_L1RCR` with `LXRCR_VBR` (reload at the **next vblank**, not immediate) | `ltdc.c:2065-2092` | read from source |
| `ltdc_plane_update` (called by the plane enable path; the update path above skips it when inactive) also resumes the device if it is not active ("Failed to set plane, cannot resume pm") | `ltdc.c:1650`, `1732-1736` | read from source |
| `ltdc_plane_update` writes `LXCR` with `LXCR_LEN` only if `plane_enabled[i]` is set, then the per-layer `LXRCR_VBR` reload | `ltdc.c:2013-2022` | read from source |
| `get_scanout_position` reads the position registers only when runtime-active | `ltdc.c:1412` | read from source |
| `enable_vblank` returns `-EPERM` when `state->enable` is false, so a vblank wait on a disabled CRTC fails | `ltdc.c:1446-1462`, `ltdc_crtc_enable_vblank` | read from source |
| Each enabled CRTC takes a runtime-PM reference in `atomic_enable` (when not already active) and drops it in `atomic_disable`; the plane paths only resume it if it is not active and never put it | the rows above | inferred |

## 3. System suspend and resume

| Statement | Where | Tag |
| --- | --- | --- |
| `drv_suspend` calls `drm_mode_config_helper_suspend(ddev)`, returns its error if any, then calls `pm_runtime_force_suspend(dev)` and ignores that call's return value | `drv.c:121-135` | read from source |
| `drv_resume` calls `pm_runtime_force_resume(dev)` first (ignoring the return value), then returns `drm_mode_config_helper_resume(ddev)` | `drv.c:137-146` | read from source |
| So at resume the **clocks are switched on before the saved atomic state is committed** (the force-resume goes first). At suspend the display is disabled first, clocks last | the two rows above | read from source |
| `drm_mode_config_helper_suspend`: disables polling if initialised, suspends fbdev, calls `drm_atomic_helper_suspend`; on error re-enables fbdev and polling; on success stores the state in `mode_config.suspend_state` | `drm_modeset_helper.c:190-218` (Raspberry Pi 6.12.119) | read from source |
| `drm_atomic_helper_suspend` takes all modeset locks, calls `drm_atomic_helper_duplicate_state` and then `drm_atomic_helper_disable_all` | `drm_atomic_helper.c:3529-3557` | read from source |
| `drm_atomic_helper_duplicate_state` copies the state of every CRTC, plane and connector of the device with no lessee test in the loops | `drm_atomic_helper.c:3441-3497` | read from source |
| `drm_atomic_helper_disable_all` sets every CRTC inactive with no mode, detaches every plane (CRTC and framebuffer NULL) and every connector, and runs `drm_atomic_commit` | `drm_atomic_helper.c:3324-3382` | read from source |
| That commit goes through `drm_atomic_helper_commit_tail_rpm`, which runs modeset disables, then enables, then plane commits (active only), `commit_hw_done`, `wait_for_vblanks` | `drm_atomic_helper.c:1800-1818` | read from source |
| `drm_mode_config_helper_resume`: `-EINVAL` if there is no saved state; calls `drm_atomic_helper_resume`; sets `suspend_state` to NULL even on error; resumes fbdev; re-enables polling | `drm_modeset_helper.c:235-258` | read from source |
| `drm_atomic_helper_resume` calls `drm_mode_config_reset`, takes all locks and commits the saved state with `drm_atomic_helper_commit_duplicated_state`, then drops it | `drm_atomic_helper.c:3575-3637` | read from source |
| `drm_mode_config_reset` calls every plane, CRTC, encoder and connector `reset` hook. The LTDC plane and CRTC hooks are the generic `drm_atomic_helper_plane_reset` and `drm_atomic_helper_crtc_reset` (two CRTC funcs tables, one plane funcs table) | `drm_mode_config.c:182-207`; `ltdc.c:1538`, `1550`, `2138` | read from source |
| So on resume the kernel's state of each plane and CRTC is first reset to the generic default (no framebuffer, no CRTC, inactive) and then replaced by the saved copy | rows above | inferred |
| The saved copy is a full duplicate of the plane and CRTC state. So the framebuffer, source and destination rectangles, zpos, alpha, blend mode, rotation, colour encoding and range, the mode and the active flag come back with it | `duplicate_state` rows; the property list is the generic plane state | inferred |
| Because suspend disabled the CRTC, `pm_runtime_force_suspend` finds the device already runtime-suspended (the CRTC disable did `pm_runtime_put_sync_suspend`) and is then expected to do nothing; whether it does nothing is in the runtime-PM core, which was not read | `ltdc.c:1318`; core not read | inferred |

## 4. Registers, clocks and the shadow state across a suspend

| Statement | Where | Tag |
| --- | --- | --- |
| The regmap has `cache_type = REGCACHE_NONE`. The driver keeps **no register cache** and has no restore code | `ltdc.c:769-777`, `stm32_ltdc_regmap_cfg` | read from source |
| `grep` of both files finds no register save and restore in `ltdc_suspend`, `ltdc_resume` or the runtime ops. The only way registers are rewritten is a new atomic commit | `ltdc.c:2611-2635`; `drv.c:148-166` | read from source (absence in those functions) |
| So whether layer and global registers survive the clock stop (and the power domain `d1_pd`, if it is switched off) is a hardware fact the driver does not rely on: the CRTC is disabled before the clocks stop, and the whole set-up is rewritten by `atomic_enable` and the plane updates after resume | `ltdc_crtc_atomic_enable` rows, `drm_atomic_helper_resume` | inferred |
| The layers are switched off and the reload forced **immediately** at CRTC disable (per-layer `LXRCR_IMR` for all layers on the MP25 path). The shadow state is therefore not left pending when the clocks stop | `ltdc.c:1281-1344` | read from source; consequence inferred |
| A layer-register change made in the same commit as a CRTC disable has no effect on the screen: the layers are cleared directly at disable | same | inferred |
| After resume, the first commit enables the CRTC (`GCR_LTDCEN` set last), then the plane enable path writes each saved plane with `LXRCR_VBR`; a plane takes effect at the first vblank after `GCR_LTDCEN` | `ltdc.c:1062-1279`, `2013-2022` | read from source; timing inferred |
| `plane_enabled[]` and `crc_active`, `vblank_active`, `crc_skip_count` are fields of `struct ltdc_device`, outside DRM state. `plane_enabled[i]` goes false for every plane in the suspend's disable commit and true again in the resume commit, so it matches the DRM state. `crc_active` is cleared only through `set_crc_source(NULL)`; the DRM atomic state does not carry it | `ltdc.h:76`; `ltdc.c:1446-1500`, `2013`, `2074`, `2103` | read from source (fields and writers); consequence inferred |
| The error counters (`transfer_err`, `fifo_err`, `fifo_warn`, `fifo_rot`) are zeroed at each CRTC disable, so they restart at every suspend and every modeset | `ltdc.c:1328-1336` | read from source |
| The vblank interrupt `IER_LIE` is enabled by `enable_vblank` or by the CRC source and cleared by `disable_vblank` only if neither is active. The error interrupts are cleared at disable and set again at enable | `ltdc.c:1265`, `1298`, `1446-1500` | read from source |
| If `drv_resume` cannot enable a clock, `pm_runtime_force_resume` fails but `drv_resume` ignores that and the saved state is committed anyway, with clocks possibly off. What the register writes then do was not read (regmap over MMIO with the bus clock off) | `drv.c:137-146`; `ltdc_resume` returns an error | inferred |

## 5. What this means for the engine (SoW §10 lifecycle)

The scenarios are mapped in [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) (A5 modeset, A6 recovery). All of this section is **inferred** from the rows above.

| Point | Conclusion | Tag |
| --- | --- | --- |
| System suspend is not an app stop | A suspend disables the CRTC under the application, with every plane unbound in the live state; the saved copy is committed on resume. A client holding a lease sees its planes and CRTC change without having asked | inferred |
| The kernel does not distinguish a lessee | The suspend helpers copy and disable every CRTC and plane, and neither `drv.c` nor `ltdc.c` contains the word `lease`. Lessee objects are disabled and restored with the master's | inferred (from read absence) |
| After a failed resume the CRTC stays off | `drm_mode_config_helper_resume` drops the saved state even on error. The engine must treat "CRTC off, planes unbound" as a state it can meet and answer with a full modeset commit. A legacy page flip on an inactive CRTC is rejected with `-EINVAL` (`drm_atomic_helper.c:3669-3674`, read from source); how the engine classes that (`Refused` or `NotMaster`) decides whether it retries with a modeset | inferred (the engine consequence); the `-EINVAL` rule is read from source |
| An app stop that leaves the CRTC enabled keeps the LTDC powered | The runtime-PM reference is held while the CRTC is enabled and dropped only by `atomic_disable`. A stop that disables the CRTC powers the display down and stops the clocks. Engine start must work from both: CRTC on with old planes, or CRTC off | inferred |
| A restart that enables the CRTC always re-runs the set-up | `atomic_enable` disables all layers and the output when the device is active, then rewrites the timings. So a modeset commit on a running CRTC **blanks the output** for the length of the reprogram; a plain plane commit does not | read from source (the sequence); the visible blanking is inferred |
| Planes latch at the next vblank, the disable path latches immediately | A plane commit takes effect one frame later; a CRTC disable clears the layers at once. The restart's first commit takes effect at the first vblank after `GCR_LTDCEN` is set. The engine should wait for the flip event, not for the ioctl return | inferred |
| A flip event pending at a disable is delivered with the disable | `atomic_disable` sends the event at once. A client waiting for a page-flip event gets it with no new picture on the screen, so an event is not proof that a buffer was displayed across a disable | inferred |
| Hold-last-frame is not available across a disable | While the CRTC is off, nothing is scanned out. After resume the display shows the **saved** framebuffer, which can be an older buffer than the one the engine believes it latched if a commit was in flight at suspend (the disable clears the pending reload) | inferred |
| Buffers in the saved state | The saved state holds a reference to each framebuffer. The engine must not recycle a buffer that was on screen at suspend until a new commit has replaced it | inferred |
| Error counters and CRC reset with a disable | After any CRTC disable the underrun counters are zero and CRC is not re-armed by the saved state. A check that depends on a counter (the `--trace` underrun counts) restarts at every modeset | inferred |
| Lease loss | No LTDC code reacts to a lease revoke. The CRTC and plane state stay as the last lessee left them until the master or a new lessee commits | inferred (absence of `lease` in both files) |

## 6. Mainline against the ST tree

| Topic | ST v6.18-stm32mp (read above) | Mainline | Tag |
| --- | --- | --- | --- |
| System suspend | `drm_mode_config_helper_suspend` then `pm_runtime_force_suspend` | `drm_atomic_helper_suspend` with a saved state, per the earlier sync note (`drv.c` of mainline v6.18) | read from source (ST); carried over (mainline) |
| Commit tail | `drm_atomic_helper_commit_tail_rpm` | not set, DRM default tail (v6.18 `drv.c`) | carried over from [`stm32mp257-ltdc-sync-source.md`](stm32mp257-ltdc-sync-source.md) section 6 |
| Where `pm_runtime_get`/`put` are | `atomic_enable` (resume-and-get, if not active; layers disabled first if active) and `atomic_disable` (`put_sync_suspend`) | a text fetch of mainline v6.12 `ltdc.c` showed `pm_runtime_get_sync` at the start of `atomic_enable`, `pm_runtime_put_sync` at the end of `atomic_disable`, and a get in `ltdc_crtc_mode_set_nofb` (a function the ST tree does not have) | read from source (partial fetch of v6.12; a different version from the ST tree, so the difference may be version, not fork) |
| Immediate layer reload at CRTC disable | all layers, both IP generations | the same v6.12 fetch showed only the older-IP `SRCR_IMR` line | read from source (partial) |

Mainline `v6.18` itself was not re-read for any PM row in this session; the ST rows should not be taken to hold for it without that read.

## 7. Still to read

1. Mainline `v6.18` `drv.c` and `ltdc.c`: the same functions as sections 1 to 4, and the diff against the ST tree.
2. The runtime-PM core (`pm_runtime_force_suspend`, `pm_runtime_force_resume`) for the no-op and error behaviour at rows 3 and 4 of section 3 and section 4.
3. ST's own `drm_atomic_helper.c` and `drm_modeset_helper.c`, to confirm the Raspberry Pi rows.
4. Whether the bridge and DSI host/LVDS code (outside `drivers/gpu/drm/stm/` partly) resumes in a compatible order: it is not in `ltdc.c`, and a resume that commits before the DSI host has its clocks is not excluded.
5. What the register hardware retains over a clock stop or `d1_pd` power-off: a reference-manual fact, not a driver fact.

No statement in this document is an observed behaviour of the board.
