# A second engine check on an emulated Cortex-M7 (QEMU mps2/an500)

A Zephyr v4.5.0 app that covers what
[`mps2_an500_engine_check`](../mps2_an500_engine_check/README.md) lists as not
covered, except `replace_pending`: ARGB8888 destinations, coverage (straight
alpha) overlays, two compositions in one frame, `ce_fill_buffer`, a blend that
fails, device loss and a latch timeout. It uses the public C API
(`crates/composition-ffi/include/composition_engine.h`) on the
`thumbv7em-none-eabihf` build of the library.

**Functional evidence from an emulator only, no timing meaning. It never
counts toward M1 to M3, and it does not choose the M3-06 third target** (that
stays the owner's decision). It says nothing about the RT1170: no display,
D-cache or board memory is emulated. It is not part of CI.

## What is checked

The backend in the app has one 96x64 output and one plane, or two planes where
a frame has two compositions. The blender calls `ce_blend`. There are eight
buffers: two destinations of the output's size (`D0`, `D1`), two of half its
width (`T0`, `T1`), two overlays (`U0`, `U1`) and a background for each size of
destination (`G`, `GT`).

The app keeps a second copy of every buffer, which it changes itself from the
blend's definition, in 64-bit integers, without calling the library. A pixel
check compares **every word of all eight buffers**, padding and guard words
included. The match is exact, except under plane alpha, where the header's
1 LSB per channel is allowed.

A frame that must be shown is checked in seven steps: `present` (`CE_OK`),
`compositions` (all that is reported), `blends` (the blender's calls, in order,
with buffers, rectangles, alpha and mode), `pixels`, `commit` (one commit of
the destinations on their planes, after the blends), `overlays-released`
(before the latch) and `latch`. A refused call must also leave every pixel,
buffer state and output argument as it was, and reach neither the blender nor
the backend's commit.

| Checks | Expected behaviour |
|---|---|
| `argb-*`, `xrgb-*` | Seven scenes into ARGB8888, whose alpha is blended too, and four into XRGB8888: premultiplied, coverage and opaque overlays, plane alpha, clipping, two overlays of different modes. |
| `two-*` | Refused with `CE_ERR_NO_PLANE` until `ce_set_max_compositions(2)`; 0 and 3 are refused, and so is a result array of one. Then both compositions are blended, bottom first, the upper one into an ARGB8888 buffer in that buffer's own pixels. An overlay used by both is released once. After a refused commit the same frame is not blended again. |
| `fill-xrgb-*`, `fill-argb-*` | A fill copies the background with one opaque op, emits no event and leaves a fresh destination. A background of another size gets `CE_ERR_BLEND_UNSUPPORTED` and changes nothing: a fresh spare stays fresh, a spoiled one spoiled. A submitted or displayed spare gets `CE_ERR_BUFFER_IN_USE`. |
| the same, with a blender that fails | It writes half of the spare and returns an error (three codes). The spare is `CE_BUFFER_READY` but refused as a destination with `CE_ERR_ALREADY_BLENDED` until it is filled again or redrawn. |
| `second-blend-*` | The first destination is complete, the second half written, nothing is committed, both overlays are released. The retry is refused, naming `T0`. After a fill of `T0`, another frame is refused, naming `D0`; the same frame succeeds and blends `T0` only. |
| `first-blend-*` | The second destination is untouched and its overlay is not released. After a redraw of `D0` both are blended. |
| `loss-*` | Loss with a two-composition frame pending and another on screen: `DROPPED`, the pending destinations released, those on screen released, `DEVICE_LOST` last; every buffer `CE_BUFFER_READY`. The dropped frame's destinations still count as blended: another frame is refused, the same one is shown without a new blend. |
| `loss-at-present-*` | A present that finds the loss returns `CE_ERR_DEVICE_LOST` and blends nothing; its destinations stay fresh. |
| `timeout-*` | Nothing one tick early; at the limit `LATCH_TIMEOUT`, once. The frame stays pending: the next one gets `CE_ERR_BUSY`, its destination can be neither drawn nor filled, its overlay can be redrawn. A late latch is reported as usual. A loss after the timeout is reported as above. |

That the engine accepts frames after a device loss is taken from the host tests
(`crates/composition-ffi/tests/events_device_loss.rs`); the header does not say
it.

Not covered: `replace_pending`, `ce_validate_multi`, more than one output, and
`ce_fill_buffer`'s refusals other than those above.

## Findings

No check failed. The run of 2026-12-30 found two places where the
documentation did not fit the code. Both are settled in the header as it is
now. Each finding is kept below as the record of the run, with a note on what
the header states.

- **Device loss with a frame on screen and nothing pending.** The header says
  at `CE_EVENT_DEVICE_LOST`: "With nothing pending, only this event is
  reported." The engine first reports `CE_EVENT_RELEASED` for each buffer on
  screen. Seen in a changed copy of this app (2026-12-30): releases of `D0`
  and `T0`, then `DEVICE_LOST`. `Presentation::reset` in `composition-core`
  does it on purpose. The app has no check for this case.

  *Settled (note of 2026-12-30).* The comment at `CE_EVENT_DEVICE_LOST` now
  says that the buffers an output had on screen are released "whether or not a
  frame was pending", and that "With nothing pending and nothing on screen,
  only this event is reported."
- **A fill of an ARGB8888 spare is not an exact copy.** The header says that
  `ce_fill_buffer` fills the spare "with the whole of background" and that
  `ce_blend` copies an opaque source "exactly". With `ce_blend` as the blender
  the colours are copied, but every alpha byte becomes 0xFF. That is what the
  documentation of `composition-blend` says of its opaque mode, and it is what
  `fill-argb-*` expects. A translucent background loses its transparency.

  *Settled (note of 2026-12-30).* The behaviour is the same, and the header now
  states it. The comment of `ce_fill_buffer` says: "with `ce_blend` the colour
  channels are copied exactly and every alpha byte of spare becomes 0xFF, so a
  translucent `CE_FORMAT_ARGB8888` background comes out opaque." The comment
  of `ce_blend` says that an opaque source pixel at plane alpha
  `CE_ALPHA_OPAQUE` "has its colour channels copied exactly, and 0xFF is
  written to the destination's alpha byte in either dst_format, whatever the
  source's alpha byte holds."

## Build

Prerequisites as for [`rt1170_blend_bench`](../rt1170_blend_bench/README.md)
(Zephyr v4.5.0 workspace, Zephyr SDK with `arm-zephyr-eabi`, Rust with
`thumbv7em-none-eabihf`). From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_engine_check2 <repo>/tests/board/mps2_an500_engine_check2
```

The build runs cargo itself; `-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a`
links a library built beforehand. `Kconfig` selects `CPU_HAS_FPU` for the
reason given in
[`mps2_an500_blend_check`](../mps2_an500_blend_check/README.md).

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get update` and `sudo apt-get install qemu-system-arm`.

```sh
timeout 30 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_engine_check2/zephyr/zephyr.elf < /dev/null
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `ENGINE-CHECK2-DONE` line, not
the exit status. A failed check adds `why=<text> got=<n> want=<n>`; a wrong
pixel is also printed on a `PIXEL` line, an unexpected event on an `EVENT`
line. A failure can make later checks fail too: read the first one.

## Emulated run, 2026-12-30

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). The
build exited 0 without warnings. The whole console output is in
[`qemu-run-2026-12-30.txt`](qemu-run-2026-12-30.txt); without its `result=ok`
lines:

```
*** Booting Zephyr OS build v4.5.0 ***
ENGINE-CHECK2 v1 app=mps2_an500_engine_check2 board=mps2/an500 output=96x64 wrong_pixel=0
ENGINE-CHECK2-INFO main_stack_size=24576 main_stack_unused=8928
ENGINE-CHECK2-DONE status=ok checks=328 failed=0
```

So 15648 bytes of the main stack were used, callbacks, `main` and `printk`
included, with at most four layers and two planes. The compiler figure for the
library alone at 16 layers and 16 planes is 16392
([`precomposition-ffi-fill-stack.md`](../../../docs/precomposition-ffi-fill-stack.md)),
so do not size a stack from this run.

### Whether the check can fail, 2026-12-30

`CONFIG_ENGINE_CHECK2_WRONG_PIXEL=y` (append
`-- -DCONFIG_ENGINE_CHECK2_WRONG_PIXEL=y` to the build command) flips one bit
of one expected pixel of the first scene. The lines that are not `result=ok`:

```
*** Booting Zephyr OS build v4.5.0 ***
ENGINE-CHECK2 v1 app=mps2_an500_engine_check2 board=mps2/an500 output=96x64 wrong_pixel=1
PIXEL buffer=D0 word=1437 x=21 y=13 got=0x6f393155 want=0x6f393154 tolerance=0
CHECK name=argb-premultiplied-pixels result=fail why=first-wrong-word got=1437 want=33088
CHECK name=argb-premultiplied-commit result=fail why=wrong-word-at-the-commit got=1437 want=33088
ENGINE-CHECK2-INFO main_stack_size=24576 main_stack_unused=8920
ENGINE-CHECK2-DONE status=fail checks=328 failed=2
```

The `commit` check fails too because the pixels are also compared when the
backend is called.

The app was also linked with libraries built from a temporary copy of the
repository, each with one deliberate fault. The repository's crates were not
changed. Every run ended with `status=fail`:

| Fault in the copy | Failed checks of 328 | First failed check |
|---|---:|---|
| coverage overlays are blended as premultiplied | 117 | `argb-coverage-pixels` |
| the alpha of an ARGB8888 destination is set to 0xFF | 96 | `argb-premultiplied-pixels` |
| an overlay of two compositions is released twice | 1 | `two-shared-overlay-overlays-released` |
| the sizes of a fill are not compared | 58 | `fill-xrgb-size-refused` |
| a failed fill does not spoil the spare | 52 | `fill-xrgb-spoiled-refused` |
| a failed blend does not spoil its destination | 17 | `second-blend-fails-retry-refused` |
| the blends go on after a failed one | 4 | `first-blend-fails-stops` |
| a device loss does not release the buffers on screen | 1 | `loss-events-and-states` |
| a device loss makes blended buffers fresh | 7 | `loss-other-frame-refused` |
| a latch timeout is reported again | 2 | `timeout-reported-once` |
