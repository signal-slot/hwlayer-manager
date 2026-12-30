# The engine's composed present on an emulated Cortex-M7 (QEMU mps2/an500)

A Zephyr v4.5.0 app that drives `ce_present_multi` with a blended layer
through the public C API (`crates/composition-ffi/include/composition_engine.h`)
on the `thumbv7em-none-eabihf` build of the library, and compares every pixel
with values worked out in the app. The other two emulator apps,
[`mps2_an500_blend_check`](../mps2_an500_blend_check/README.md) and
[`mps2_an500_ranges_check`](../mps2_an500_ranges_check/README.md), call the
blend functions only, not the engine.

**Functional evidence from an emulator only, no timing meaning. It never
counts toward M1 to M3, and it does not choose the M3-06 third target** (that
stays the owner's decision). It says nothing about the RT1170: no display,
D-cache or board memory is emulated. It is not part of CI.

## What is checked

The backend in the app has one output of 96x64 and one plane, so a second
layer fits only by being blended into the buffer of the first. The blender
calls `ce_blend` with a coverage map. The two destination buffers are used in
turn; strides are larger than widths, and guard words surround each surface.

- **ABI:** `CE_ABI_CHECK`, `CE_ABI_CHECK_PRECOMPOSE`, `CE_ABI_CHECK_BLEND`. If
  one fails, the library is not called further.
- **Eight scenes:** premultiplied; opaque; a window of the overlay buffer;
  premultiplied clipped at the left and top, and at the right and bottom; an
  opaque window clipped at the left and bottom; plane alpha; two overlapping
  overlays. For each:
  - `present`: `CE_OK`.
  - `plan`: the composition reported, and the blender's one call, name the
    right buffers, clipped rectangles, alpha and blend.
  - `pixels`: every word of the destination, inside and outside the overlay,
    padding and guards included. Transparent overlay pixels leave it as it was.
  - `commit`: one commit, of the destination on the one plane, with the blend
    already complete; the buffer is then `CE_BUFFER_SUBMITTED`.
  - `overlays-released`: the overlays are released before the latch, and
    nothing is reported as presented.
  - `latch`: `CE_EVENT_PRESENTED`, and the destination shown before is released.
- **`pending`, `after-latch`:** while a frame waits for its latch, another
  frame, and one into the waiting destination, are refused with `CE_ERR_BUSY`.
  After the latch the refused frame succeeds.
- **`not-ready`, `ready`:** an overlay being drawn, an overlay with a pending
  readiness token and a destination never drawn are refused with
  `CE_ERR_BUFFER_NOT_READY`, `info->buffer` naming the buffer. Once complete,
  the frame succeeds.
- **`no-mask`:** with a compose mask of 0, `CE_ERR_NO_PLANE`.
- **`commit-failure`:** the backend refuses the commit after the blend. Another
  frame into the same buffer gets `CE_ERR_ALREADY_BLENDED`; a retry of the same
  frame succeeds and is not blended a second time.

Every refusal except the backend's own must also leave all pixels (sources
included), buffer states and output arguments as they were, and call neither
the blender nor the backend's commit.

The expected pixel is the exact blend rounded once to nearest, computed in
64-bit integers. It must match exactly, except under plane alpha, where the
header's 1 LSB per channel is allowed.

Not covered here, but in
[`mps2_an500_engine_check2`](../mps2_an500_engine_check2/README.md): ARGB8888
destinations, `CE_BLEND_COVERAGE`, two compositions per frame, `ce_fill_buffer`,
device loss and timeouts. Neither app covers `replace_pending`.

## Build

Prerequisites as for [`rt1170_blend_bench`](../rt1170_blend_bench/README.md)
(Zephyr v4.5.0 workspace, Zephyr SDK with `arm-zephyr-eabi`, Rust with
`thumbv7em-none-eabihf`). From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_engine_check <repo>/tests/board/mps2_an500_engine_check
```

The build runs cargo itself; `-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a`
links a library built beforehand. `Kconfig` selects `CPU_HAS_FPU` for the
reason given in
[`mps2_an500_blend_check`](../mps2_an500_blend_check/README.md).

## Run

`qemu-system-arm` is needed. The task image lacks it (2026-12-30); it was
installed with `sudo apt-get update` and `sudo apt-get install
qemu-system-arm` (QEMU 8.2.2, `1:8.2.2+ds-0ubuntu1.20`).
`west build -t run` does not use QEMU for this board. Start it directly:

```sh
timeout 30 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_engine_check/zephyr/zephyr.elf < /dev/null
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `ENGINE-CHECK-DONE` line, not
the exit status. A failed check adds `why=<text> got=<n> want=<n>`; a wrong
pixel is also printed on a `PIXEL` line. A failure can make later checks of
the same engine fail too: read the first one.

## Main stack

`main_stack_unused` was 10024 of 24576 bytes, so 14552 were used, callbacks,
`main` and `printk` included. That is for at most three layers and one plane.
The compiler figure for the library alone at 16 layers and 16 planes is 16392
([`precomposition-ffi-fill-stack.md`](../../../docs/precomposition-ffi-fill-stack.md)),
so do not size a stack from this run.

## Emulated run, 2026-12-30

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2. The build exited 0 without
warnings. No fault of the library showed. Console:

```
*** Booting Zephyr OS build v4.5.0 ***
ENGINE-CHECK v1 app=mps2_an500_engine_check board=mps2/an500 output=96x64 wrong_pixel=0
CHECK name=abi-engine result=ok
CHECK name=abi-precompose result=ok
CHECK name=abi-blend result=ok
CHECK name=scenes-setup result=ok
CHECK name=premultiplied-draw result=ok
CHECK name=premultiplied-present result=ok
CHECK name=premultiplied-plan result=ok
CHECK name=premultiplied-pixels result=ok
CHECK name=premultiplied-commit result=ok
CHECK name=premultiplied-overlays-released result=ok
CHECK name=premultiplied-latch result=ok
CHECK name=opaque-draw result=ok
CHECK name=opaque-present result=ok
CHECK name=opaque-plan result=ok
CHECK name=opaque-pixels result=ok
CHECK name=opaque-commit result=ok
CHECK name=opaque-overlays-released result=ok
CHECK name=opaque-latch result=ok
CHECK name=source-window-draw result=ok
CHECK name=source-window-present result=ok
CHECK name=source-window-plan result=ok
CHECK name=source-window-pixels result=ok
CHECK name=source-window-commit result=ok
CHECK name=source-window-overlays-released result=ok
CHECK name=source-window-latch result=ok
CHECK name=clip-left-top-draw result=ok
CHECK name=clip-left-top-present result=ok
CHECK name=clip-left-top-plan result=ok
CHECK name=clip-left-top-pixels result=ok
CHECK name=clip-left-top-commit result=ok
CHECK name=clip-left-top-overlays-released result=ok
CHECK name=clip-left-top-latch result=ok
CHECK name=clip-right-bottom-draw result=ok
CHECK name=clip-right-bottom-present result=ok
CHECK name=clip-right-bottom-plan result=ok
CHECK name=clip-right-bottom-pixels result=ok
CHECK name=clip-right-bottom-commit result=ok
CHECK name=clip-right-bottom-overlays-released result=ok
CHECK name=clip-right-bottom-latch result=ok
CHECK name=clip-window-opaque-draw result=ok
CHECK name=clip-window-opaque-present result=ok
CHECK name=clip-window-opaque-plan result=ok
CHECK name=clip-window-opaque-pixels result=ok
CHECK name=clip-window-opaque-commit result=ok
CHECK name=clip-window-opaque-overlays-released result=ok
CHECK name=clip-window-opaque-latch result=ok
CHECK name=plane-alpha-draw result=ok
CHECK name=plane-alpha-present result=ok
CHECK name=plane-alpha-plan result=ok
CHECK name=plane-alpha-pixels result=ok
CHECK name=plane-alpha-commit result=ok
CHECK name=plane-alpha-overlays-released result=ok
CHECK name=plane-alpha-latch result=ok
CHECK name=two-overlays-draw result=ok
CHECK name=two-overlays-present result=ok
CHECK name=two-overlays-plan result=ok
CHECK name=two-overlays-pixels result=ok
CHECK name=two-overlays-commit result=ok
CHECK name=two-overlays-overlays-released result=ok
CHECK name=two-overlays-latch result=ok
CHECK name=pending-setup result=ok
CHECK name=pending-draw-first result=ok
CHECK name=pending-first-present result=ok
CHECK name=pending-first-plan result=ok
CHECK name=pending-first-pixels result=ok
CHECK name=pending-first-commit result=ok
CHECK name=pending-first-overlays-released result=ok
CHECK name=pending-draw-second result=ok
CHECK name=pending-second-refused result=ok
CHECK name=pending-same-destination-refused result=ok
CHECK name=pending-no-event result=ok
CHECK name=pending-latch result=ok
CHECK name=after-latch-present result=ok
CHECK name=after-latch-plan result=ok
CHECK name=after-latch-pixels result=ok
CHECK name=after-latch-commit result=ok
CHECK name=after-latch-overlays-released result=ok
CHECK name=after-latch-latch result=ok
CHECK name=not-ready-setup result=ok
CHECK name=not-ready-draw result=ok
CHECK name=not-ready-overlay-reopened result=ok
CHECK name=not-ready-overlay-being-drawn result=ok
CHECK name=not-ready-overlay-given-token result=ok
CHECK name=not-ready-overlay-token-pending result=ok
CHECK name=not-ready-overlay-signalled result=ok
CHECK name=not-ready-destination-never-drawn result=ok
CHECK name=ready-present result=ok
CHECK name=ready-plan result=ok
CHECK name=ready-pixels result=ok
CHECK name=ready-commit result=ok
CHECK name=ready-overlays-released result=ok
CHECK name=ready-latch result=ok
CHECK name=no-mask-setup result=ok
CHECK name=no-mask-draw result=ok
CHECK name=no-mask-refused result=ok
CHECK name=commit-failure-setup result=ok
CHECK name=commit-failure-draw result=ok
CHECK name=commit-failure-blended-once result=ok
CHECK name=commit-failure-other-frame-refused result=ok
CHECK name=commit-failure-retry-not-blended-again result=ok
CHECK name=commit-failure-overlays-released result=ok
CHECK name=commit-failure-latch result=ok
ENGINE-CHECK-INFO main_stack_size=24576 main_stack_unused=10024
CHECK name=main-stack result=ok
ENGINE-CHECK-DONE status=ok checks=103 failed=0
```

### Whether the check can fail, 2026-12-30

`CONFIG_ENGINE_CHECK_WRONG_PIXEL=y` (append
`-- -DCONFIG_ENGINE_CHECK_WRONG_PIXEL=y` to the build command) flips one bit
of one expected pixel of the first scene. The lines that are not `result=ok`:

```
*** Booting Zephyr OS build v4.5.0 ***
ENGINE-CHECK v1 app=mps2_an500_engine_check board=mps2/an500 output=96x64 wrong_pixel=1
PIXEL word=1437 x=21 y=13 got=0xff49778f want=0xff49778e tolerance=0
CHECK name=premultiplied-pixels result=fail why=first-wrong-word got=1437 want=6784
CHECK name=premultiplied-commit result=fail why=wrong-word-at-the-commit got=1437 want=6784
ENGINE-CHECK-INFO main_stack_size=24576 main_stack_unused=10024
ENGINE-CHECK-DONE status=fail checks=103 failed=2
```

The `commit` check fails too because the pixels are also compared when the
backend is called.

The app was also linked with libraries built from temporary copies of the
repository, each with one deliberate fault. The repository's crates were not
changed. Every run ended with `status=fail`:

| Fault in the copy | Failed checks of 103 | First failed check |
|---|---:|---|
| a present while one is pending is not refused | 8 | `pending-second-refused` |
| the source rectangle is not moved when clipped at the left | 6 | `clip-left-top-plan` |
| the blend rounds down instead of to nearest | 18 | `premultiplied-pixels` |
| a composition's buffers are not checked for readiness | 5 | `not-ready-overlay-being-drawn` |
| a retry after a failed commit blends again | 2 | `commit-failure-retry-not-blended-again` |
| blended overlays are not released | 12 | `premultiplied-overlays-released` |
