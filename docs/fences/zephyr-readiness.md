# Zephyr display API and the readiness token

Scope: how the core readiness token of `docs/sync-fences.md` §3.1 and §3.3
maps onto Zephyr's display driver API. Host reading only. Nothing here was
built, run or measured, on a board or anywhere else, so it makes no M1, M2 or <!-- claims-ok -->
M3 claim. Tags: **read from source** (file and function given) or
**inferred**.

## Sources read

Read from source, 2026-11-29, upstream Zephyr tag **v4.1.0**, raw files only
(no west, no SDK, no build):

- `include/zephyr/drivers/display.h`
- `drivers/display/display_stm32_ltdc.c`
- `drivers/display/display_mcux_elcdif.c`

URL form: `https://raw.githubusercontent.com/zephyrproject-rtos/zephyr/v4.1.0/<path>`.
Line numbers were not available in the fetched text, so this note cites
functions, not lines. The text of the three files was fetched and read through
a page-reading helper, not from a local checkout (a local clone was refused on
this node); quotes of code below are from that text. Repository side, read
from source: `crates/composition-core/src/readiness.rs`,
`crates/composition-core/src/engine.rs`, `backends/twoplane/ce_twoplane.c`
(`twoplane_commit`, `twoplane_poll_event`), `docs/twoplane-backend.md`.

## What the Zephyr API offers

- **API members.** Read from source (`display.h`, `struct display_driver_api`):
  ten members: `blanking_on`, `blanking_off`, `write`, `read`,
  `get_framebuffer`, `set_brightness`, `set_contrast`, `get_capabilities`,
  `set_pixel_format`, `set_orientation`. None is a vsync, frame-done, event or
  callback hook. The header declares no completion or notification type.
- **`display_write`.** Read from source (`display.h`, `display_write`): the
  signature is `(dev, x, y, const struct display_buffer_descriptor *desc,
  const void *buf)` and it returns `0` or a negative errno. Its doc comment
  says nothing about blocking, completion or when `buf` may be reused.
- **Descriptor.** Read from source (`display.h`, `struct
  display_buffer_descriptor`): `buf_size`, `width`, `height`, `pitch`,
  `frame_incomplete` ("not the last write buffer of the frame").
- **Capabilities.** Read from source (`display.h`, `struct
  display_capabilities`): `x_resolution`, `y_resolution`,
  `supported_pixel_formats` (bit mask), `screen_info`, `current_pixel_format`,
  `current_orientation`. `screen_info` has `SCREEN_INFO_DOUBLE_BUFFER` ("two
  alternating ram buffers"). No field reports planes, fences or async writes.
- **Blanking.** Read from source (`display.h`, `display_blanking_on`,
  `display_blanking_off`): blanking keeps the frame buffer content and
  readable/writable; blanking off restores it to the display. Both return
  `-ENOSYS` if not implemented.

## Is `display_write` synchronous?

- **The contract does not say.** Read from source (`display.h`): see above, no
  sync/async statement. That the call is synchronous because it returns only
  an errno is **inferred** from the signature.
- **STM32 LTDC blocks.** Read from source (`display_stm32_ltdc.c`,
  `stm32_ltdc_write`): a whole-panel write (x = 0, y = 0, full width and
  height, pitch = width) uses the caller's `buf` directly (`pend_buf = buf`, no
  copy); any other write copies rows with `memcpy` plus
  `sys_cache_data_flush_range` into a driver frame buffer, or returns
  `-ENOTSUP` if `CONFIG_STM32_LTDC_FB_NUM` is 0. If the buffer differs from
  `front_buf` it does `k_sem_reset`, sets `pend_buf`, then
  `k_sem_take(&sem, K_FOREVER)`. `stm32_ltdc_global_isr` on the line event
  (LI) writes `CFBAR`, calls `__HAL_LTDC_RELOAD_CONFIG`, and gives the
  semaphore. So the call returns after the driver has swapped its buffer at a
  line event. It does not return early when `pend_buf == front_buf`.
- **i.MX RT eLCDIF blocks.** Read from source (`display_mcux_elcdif.c`,
  `mcux_elcdif_write`): the same split (whole panel: `active_fb = buf`, no
  copy; otherwise `memcpy` into `fb[next_idx]`, `-ENOTSUP` if
  `CONFIG_MCUX_ELCDIF_FB_NUM` is 0). It cleans the data cache, calls
  `ELCDIF_SetNextBufferAddr`, enables the CurFrameDone interrupt and
  `k_sem_take(&sem, K_FOREVER)`; `mcux_elcdif_isr` gives the semaphore when
  `CUR_BUF` equals `active_fb`. With `CONFIG_MCUX_ELCDIF_PXP` the function
  also waits on `pxp_done`, given by `mcux_elcdif_pxp_callback`.
- **Both drivers wait for the controller.** Read from source, as above.
  Whether every Zephyr display driver does is **inferred** to be false: only two
  were read.
- **Buffer lifetime.** Read from source: on a whole-panel write both drivers
  keep scanning the caller's `buf` after `display_write` returns. The header
  does not warn of it. Reusing `buf` right after return would therefore change
  what is on the panel (**inferred** from the two drivers, not tested).

## Where a readiness token would be signalled on the MCU

Repository side, read from source: a token is "a thing a backend knows how to
wait for" and may be an index into a flag table on an MCU
(`readiness.rs`, module comment); `Engine::finish_write_pending` stores it,
the core refuses a frame with `PresentError::BufferNotReady` while it is
pending unless the backend `waits_for_readiness`; `readiness_signalled`,
`readiness_failed` and `set_readiness_timeout` end it (`readiness.rs`,
`engine.rs`). `docs/sync-fences.md` §3.3 proposes a flag table, set by the
producer or its DMA completion ISR, and a backend that commits only when the
flag is set or polls it in `poll_event`.

- **The signal source is outside the display API.** Inferred: Zephyr's display
  API has no producer-side completion call, so the flag is set by the code that
  draws: the ISR or callback of a 2D engine, a DMA copy, or the thread that
  ended a CPU draw. The PXP completion above (`mcux_elcdif_pxp_callback`) is
  an example of such a source, but it is internal to that driver and not
  exported (read from source; the conclusion that it is not usable as a token
  signal is inferred).
- **CPU draw.** Inferred: when the producer draws with the CPU, "complete"
  is the point after the last store and the cache clean. The drivers read here
  do the clean themselves only for their own copies (`sys_cache_data_flush_range`,
  `DCACHE_CleanByRange`), not for a caller's `buf` on the zero-copy path, so a
  producer clean is still needed. The core says nothing on cache maintenance
  (`docs/sync-fences.md` §3.3).
- **Calling `engine.readiness_signalled(token)`.** Inferred: from the
  thread that polls the engine, after it sees the flag, not from the ISR; the
  engine API is not documented as ISR-safe in the files read here.
- **Backend side.** Host (`backends/twoplane/tests/twoplane_readiness.rs`,
  C scenarios in `backends/twoplane/tests/c/twoplane_readiness_test.c`, fake
  driver; read from source in `backends/twoplane/ce_twoplane.c`): the backend
  registers `ce_twoplane_readiness_ops` (`set_readiness`, `clear_readiness`,
  `readiness_failed`; installed with `CE_SET_READINESS_OPS` after
  `ce_engine_init`). A token is an index (1 to `CE_TWOPLANE_READY_SLOTS - 1`)
  into the flag table `b->ready`. `ce_twoplane_token_ready` sets the flag and
  calls `port->wake`, nothing else, so a producer or its DMA-done interrupt
  can call it. `twoplane_commit` validates a frame whose buffers wait on an
  unset flag and holds it without any driver call; `twoplane_poll_event`, on
  the engine's thread, writes the held frame once every flag it waits on is
  set. So only `twoplane_commit` and `twoplane_poll_event` write the planes
  (one GO/commit owner), and the integrator must call `ce_poll_event` after
  the wake-up. Host tests: `ready`, `never_ready`, `failed`,
  `token_reused_after_release`, `failed_after_flag_set`. FFI layout of
  `ce_readiness_ops`: `crates/composition-ffi/tests/abi_readiness.rs` (host).
- **QEMU.** QEMU result, 2026-12-12, not hardware
  ([`qemu-twoplane-readiness-2026-12-12.md`](qemu-twoplane-readiness-2026-12-12.md)):
  `tests/zephyr/qemu_engine` on `mps2/an386` (Cortex-M4) ran the ready,
  failed and timeout cases with a timer standing in for the DMA-done
  interrupt; `PASS`, no plane written from the interrupt. The cases
  `token_reused_after_release` and `failed_after_flag_set` were not run in
  QEMU.
- **Not measured.** Any hardware, the Cortex-M7 and R5F targets, interrupt
  latency, real DMA-done interrupts, any timing (QEMU `-icount` time is not
  a measurement), cache maintenance for a producer's buffer.
- **Where the wait is.** Read from source: in `twoplane_commit` (hold) and
  `twoplane_poll_event` (the held write), as above. The Zephyr drivers above
  do not change: `display_write` is called only after readiness holds
  (inferred).
- **Timeout and failure.** Inferred: a flag that never sets maps to
  `set_readiness_timeout` ticks of the engine's own clock; a failed 2D job maps
  to `readiness_failed(token)`. Zephyr has no error channel for it in the
  display API.

## What has no counterpart in the Zephyr API

All read from source in `display.h` at v4.1.0 unless marked inferred.

- **A frame-done or vsync notification.** The API has none. The drivers use
  an internal `k_sem` given in the ISR. The twoplane backend gets "latched" from
  its own port table (`commit_count`, `latched_count`, `set_vsync_callback`,
  `docs/twoplane-backend.md`), not from Zephyr's display API. Inferred: the
  `display_write` return is the only "submitted and latched" signal in this API,
  and only for the drivers that block.
- **Submit versus latch.** `display_write` joins them in the two drivers read.
  The separate submitted and latched events of SoW §7 are not
  expressed by the API (inferred).
- **Release of a buffer.** No call says the controller stopped reading `buf`.
- **Per-write acquire fence or readiness argument.** `display_write` takes no
  such argument, and neither does the descriptor.
- **Planes, zpos, alpha, blending.** The capabilities struct has no plane
  concept. A second plane is out of the API's reach (inferred, consistent with
  why the two-plane backend uses its own port table).
- **A readiness error.** Only `-errno` from `display_write` (read from source).

## Not claimed

- Nothing was measured or run. No board was used. <!-- claims-ok -->
- Only two drivers of one tag were read; other drivers, other tags and the
  AM62P DSS path were not read. No M1, M2 or M3 claim is made.
- The Zephyr source was read through a page-reading helper, with approximate
  line numbers dropped; a reader who wants lines should open the tag.
