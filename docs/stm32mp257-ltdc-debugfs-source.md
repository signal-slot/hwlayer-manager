# STM32MP257 LTDC: debugfs entries the driver provides, read from one pinned source

Date of writing: 2026-11-29. **Nothing here is a board result and no board was touched.** Every row carries a tag: **read from source** (stated by the code text read) or **inferred** (a conclusion from it or from DRM core knowledge not read here). No row is an observation.

## Pin and method

- Driver: `drivers/gpu/drm/stm/ltdc.c` and `drivers/gpu/drm/stm/drv.c` of `STMicroelectronics/linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca`, the pin of the other STM32MP257 notes
  (<https://raw.githubusercontent.com/STMicroelectronics/linux/548f960c059bc4b9165cb69895fd67551f6061ca/drivers/gpu/drm/stm/ltdc.c>,
  <https://raw.githubusercontent.com/STMicroelectronics/linux/548f960c059bc4b9165cb69895fd67551f6061ca/drivers/gpu/drm/stm/drv.c>).
- DRM core CRC files: `drivers/gpu/drm/drm_debugfs_crc.c` of mainline Linux v6.6
  (<https://raw.githubusercontent.com/torvalds/linux/v6.6/drivers/gpu/drm/drm_debugfs_crc.c>). The ST tree's copy was not read.
- Method: both ST files and the core file were downloaded in full (`curl`) and searched with `grep -n`; the line numbers below are those of the downloaded files. An earlier pass through a web-fetch helper, without line numbers, gave the same result. No git clone was made.
- Related notes: [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) (CRC path, with line numbers) and [`stm32mp257-ltdc-crc-runbook.md`](stm32mp257-ltdc-crc-runbook.md) (the commands for a session).

## 1. The driver registers no debugfs file of its own

| Claim | Where | Tag |
| --- | --- | --- |
| `drv.c` has no `.debugfs_init` hook, no `drm_debugfs_*` call, no `debugfs_create_*` call and no `drm_info_list`. `drv_driver` sets only `driver_features`, name, desc, date, version, `fops` and `DRM_GEM_DMA_DRIVER_OPS_WITH_DUMB_CREATE` | `drv.c`, whole-file `grep -n -i debugfs` gives no hit | read from source |
| `ltdc.c` has no debugfs, seq_file or `drm_info_list` code | whole-file `grep -n -i -E "debugfs|seq_file|drm_info"` gives no hit | read from source |
| So the only STM32-specific entries under `/sys/kernel/debug/dri/<n>/` are the ones the DRM core creates for every driver. No LTDC register dump, no fps file, no underrun file exists as a debugfs file of this driver | the rows above (and no `get_crc_sources` in `ltdc.c`) | read from source for the absence; the conclusion is inferred |

## 2. CRC entries (DRM core, driven by two LTDC hooks)

Created by `drm_debugfs_crtc_crc_add` in the core, under `/sys/kernel/debug/dri/<n>/crtc-<m>/crc/`. They exist because `ltdc.c` sets both hooks in `ltdc_crtc_with_crc_support_funcs`, used by `ltdc_crtc_init` when `ldev->caps.crc` is true (`ltdc.c:2280-2282`; hooks table at 1548-1559). `caps.crc` is true only for `HWVER_40100`/`HWVER_40101` (set at `ltdc.c:2566`; false at 2500, 2526, 2546). **Even then it is cleared at `ltdc.c:2586-2591` for `st,stm32mp21-ltdc` and `st,stm32mp25-ltdc` when the third layer is secured** (comment: "Do not expose the crc to the user if the third layer is secure"), so the CRC files are absent on an MP25 whose layer 3 belongs to a secure domain (read from source; see the RIF note). Whether this board's layer 3 is secured was **not** read here; [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) and the session A record cover that.

| Entry | Mode | Reads | Writes | Side-effect free to read? | Tag |
| --- | --- | --- | --- | --- | --- |
| `crc/control` | `S_IRUGO \| S_IWUSR` (0644) | `crc_control_show` lists the sources `get_crc_sources` offers that pass `verify_crc_source`, one per line, the current one suffixed `*`. With no `get_crc_sources` (the case for LTDC, which sets none) it prints only the stored source and `*` | write stores a source string after `verify_crc_source`; hardware is not touched. A trailing newline is stripped. `-EBUSY` while `crc/data` is open | Yes. `crc_control_open` is a plain `single_open` | read from source (mainline v6.6); LTDC setting no `get_crc_sources` is read from source (no match in `ltdc.c`). Core lines in `drm_debugfs_crc.c`: `crc_control_show` 83, `crc_control_write` 120, `crtc_crc_open` 195, `crtc_crc_release` 258, `crtc_crc_read` 284, `drm_debugfs_crtc_crc_add` 368-379. ST line numbers: print hooks `ltdc.c:1523` (CRTC) and `2110-2126` (plane), `ltdc_plane_update` counter at 2017 |
| `crc/data` | `S_IRUGO` (0444) | one line per frame: `0x%08x` frame counter, then ` 0x%08x` per value (one value for LTDC), newline. The value is `LTDC_CCRCR`, read in `ltdc_irq` | none | **No.** Opening calls `set_crc_source(crtc, crc->source)`, which for `auto` sets `ldev->crc_active`, `IER_LIE` and `GCR_CRCEN`. Closing calls `set_crc_source(crtc, NULL)`, which clears them. Open fails with `-EIO` if the CRTC is inactive, with `-EBUSY` if already open. Each `read` consumes one entry | read from source |

Sources accepted:

| Hook | Accepts | Tag |
| --- | --- | --- |
| `ltdc_crtc_verify_crc_source` | `NULL` and the string `"auto"` pass and set `*values_cnt = 1`. Any other non-NULL string returns `-EINVAL`. A NULL `crtc` returns `-ENODEV` | read from source |
| `ltdc_crtc_set_crc_source` | `"auto"`: sets `crc_active`, sets `IER_LIE`, sets `GCR_CRCEN`. `NULL`: clears `crc_active`, clears `IER_LIE` only if `vblank_active` is also false, clears `GCR_CRCEN`. Anything else: `-EINVAL`. `crc_skip_count` is reset to 0 on every path | read from source |
| Producer | `ltdc_irq` reads `LTDC_CCRCR` into `ldev->crc` while `crc_active`; `ltdc_irq_thread`, on `ISR_LIF` only, skips the first `CRC_SKIP_FRAMES` (2) entries then calls `drm_crtc_add_crc_entry` | read from source |
| Only one source exists | there is no per-plane, per-region or per-channel source; `"auto"` is the whole output | read from source (follows from the two hooks) |

## 3. Statistics: fps and underrun counters exist, but not as debugfs files

The driver keeps counters and exposes them through the DRM `atomic_print_state` hooks, not through its own debugfs files.

| Item | What it prints or does | Side-effect free? | Tag |
| --- | --- | --- | --- |
| `ltdc_crtc_atomic_print_state` | `transfer_error`, `fifo_underrun_error`, `fifo_underrun_warning`, `fifo_underrun_rotation`, `fifo_underrun_threshold` from `ldev->transfer_err`, `fifo_err`, `fifo_warn`, `fifo_rot`, `fifo_threshold`. Software counters only; no register read | Yes | read from source |
| `ltdc_plane_atomic_print_state` | per plane `user_updates=<n>fps`, from `ldev->plane_fpsi[plane->index].counter` over the time since the last print. The counter is incremented per `ltdc_plane_update`, so it counts user-space plane updates, not scanout frames | **No.** Each call sets `last_timestamp = now` and `counter = 0`, so every dump restarts the measurement window | read from source |
| Counters increase in `ltdc_irq_thread` under `err_lock` on `ISR_TERRIF`, `ISR_FUEIF`, `ISR_FUWIF`, `ISR_FURIF`. `ltdc_irq` reads `LTDC_ISR` and writes it back to `LTDC_ICR` to clear it | the clearing is in the interrupt handler, not on any debug read path | n/a (interrupt path) | read from source |
| Counters reset: `ltdc_plane_update` logs with `DRM_WARN` and zeroes `transfer_err`, `fifo_rot`, `fifo_err` (and `fifo_warn` under a threshold condition); `ltdc_crtc_atomic_disable` zeroes all four | a plane update or a modeset therefore erases the counts before a later dump | n/a | read from source |
| The print hooks are reached through the DRM core's atomic state dump, which is the `state` file under `/sys/kernel/debug/dri/<n>/` | the core code that wires `atomic_print_state` to a debugfs file was **not** read here | n/a | inferred |

## 4. What this means for the CRC session

- **Inferred:** the only debugfs entries needed and available for a picture-free pixel check are `crtc-<m>/crc/control` and `crtc-<m>/crc/data`; the driver adds nothing else to read.
- **Read from source:** reading `crc/data` is not passive: it turns the CRC on at open and off at close, and it needs an active CRTC. The session must keep the file open for the whole run and discard the first entries (the driver skips 2).
- **Inferred:** the `state` dump (if the core file is as assumed) can give underrun counters, but its `user_updates` figure resets on each read, so one dump per run, taken last, avoids disturbing a measurement. Verify on the board that the file exists before relying on it.
- Not covered: any DRM core debugfs file beyond `crc/*` (for example `state`, `framebuffer`, `clients`), any DSI or ADV7535 debugfs entry, and the regmap debugfs of the LTDC. Those were not read.
