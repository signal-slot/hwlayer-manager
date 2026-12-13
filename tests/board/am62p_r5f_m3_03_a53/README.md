# am62p_r5f_m3_03_a53: M3-03 with the producer on the A53, host simulation

**HOST SIMULATION ONLY.** This directory is step 1 of §10 of
[docs/m3-03-a53-producer-design.md](../../../docs/m3-03-a53-producer-design.md).
It shows the ring protocol between the R5F and an A53 producer, and the
logic of scenes 9d and 10-free. It runs on a Linux host, behind the fake
panel, with a fake clock. The shared section is an ordinary file that two
host processes map.

It claims **nothing** about caches, memory ordering or timing. The barrier
macros, the 64-byte lines and the polled rings do the right thing here
because two host processes share one coherent memory. That says nothing
about whether they are enough between the A53 and the R5F (design open
questions 2 to 4). Every count of vsyncs, microseconds or phase bins below
comes from the fake clock. None of it is a latency or a timing result
(design open question 6 stays open). Nothing here ran on an AM62P, a DSS, an
R5F or an A53. It is not an M3 result.

Status (2026-12-13): the host run passes under `cargo test`, and
`m3_shared.h` passes the freestanding Cortex-R5 syntax check below (observed,
2026-12-13, on the host only). That the layout and the barriers work between
the two cores is inferred and not measured.

This directory is not a Zephyr app (it has no `CMakeLists.txt`, `prj.conf`
or `src/`). The board image that will use `m3_shared.h` is a later item of
the plan.

## Files

| File | What it is |
|---|---|
| `m3_shared.h` | The single definition of the `.m3_shared` layout of design §2.2 and the messages of §3.2. It has a header line (magic, version, build id, size, ring offsets and sizes, application buffer offsets, width, height, stride, format, epoch), the `a53_beat` and `r5f_vsyncs` lines and the head and tail of both rings. Each sits in its own 64-byte line with one writer. Then come two single-writer rings of power-of-two 16-byte entries `{op, buf, seq, arg}`, and the command and event op codes. It needs only `<stdint.h>`, plus `<stdatomic.h>` on a hosted compiler for the default barriers |
| `m3_ring_probe.h` | The ring phase of the link probe's ring variant (`../am62p_r5f_m3_03_link`, `-DM3_A53_RINGS=ON`) and of the A53 producer: the PING/PONG argument, the sample count, the 640 x 400 probe buffers, the seeded pattern and the checksum. Added 2026-12-13 together with the ops `M3_CMD_PING` (6), `M3_CMD_PONG` (7), `M3_EVT_PONG` (0x88) and `M3_EVT_PING` (0x89) in `m3_shared.h`, which this directory's R5F side treats as unknown ops (BADCMD) |
| [`producer/`](producer/README.md) | The static aarch64 producer of the ring phase (built, not run on a board) and its host test `backends/twoplane/tests/m3_03_a53_producer.rs` |
| `m3_a53.h` | The interface of the R5F side: `struct m3a_hooks` and `m3a_run()` |
| `m3_a53_r5f.c` | The R5F side. It `#include`s `../am62p_r5f_m3_03/src/m3_03_scenes.c` unchanged, the same scenes that ran on the board on 2026-12-12, and reuses its setup, engine helpers, `frame_step`, `hold` and SCENE/HOLD lines. It drains and checks the command ring, calls `ce_begin_write`, `ce_finish_write` and `ce_present` for ACQUIRE, DONE and SUBMIT, posts engine events as ring events, runs the staleness monitor and runs scenes a53-9d and a53-10-free |
| `host/m3_a53_host.c` | The R5F program on the host. It `#include`s `../am62p_r5f/host/fake_panel.c` (not copied), adds a fake clock and a judge of every pixel at every hold, creates and maps `WORK_DIR/m3_shared.bin`, and plays the session tool: it starts each producer with `fork`/`exec` and kills it with `SIGKILL` at its stop point |
| `host/m3_a53_producer.c` | The producer, a separate program. It maps the same file, checks the header against its own layout, draws the application pixels into APP_1/APP_2 inside the file with aligned 32-bit stores, and drives the protocol. It runs one script per process (`p0` to `p3`, `free`) and logs `PROD <us> <op> buf <b> seq <s> arg <a>` lines |
| [`backends/twoplane/tests/m3_03_a53_host.rs`](../../../backends/twoplane/tests/m3_03_a53_host.rs) | The cargo test that builds both programs and runs them |

The R5F side draws **no** application pixel. Every colour the fake panel
judges was drawn by a producer process. The R5F expects the colour that the
producer's DONE announced, and the scene checks that this colour is the one
the step expects.

## Run

```sh
cargo test -p composition-twoplane --test m3_03_a53_host -- --nocapture
```

It also runs under plain `cargo test --workspace` on Linux. The test builds
`composition-ffi-staticlib`, compiles both programs with `$CC` (default `cc`)
and `-std=c11 -Wall -Wextra -Werror -pedantic -D_POSIX_C_SOURCE=200809L`,
and runs them with the work directory
`$CARGO_TARGET_TMPDIR/m3_03_a53` (under `target/`, never `/tmp`).

By hand, from the repository root:

```sh
cargo build -p composition-ffi-staticlib
A=tests/board/am62p_r5f_m3_03_a53
F="-std=c11 -Wall -Wextra -Werror -pedantic -D_POSIX_C_SOURCE=200809L"
mkdir -p target/m3-03-a53
cc $F -Icrates/composition-ffi/include -Ibackends/twoplane \
  -Itests/board/am62p_r5f/src -Itests/board/am62p_r5f/host \
  -Itests/board/am62p_r5f_m3_03/src -I$A \
  $A/host/m3_a53_host.c $A/m3_a53_r5f.c tests/board/am62p_r5f/src/scenes.c \
  backends/twoplane/ce_twoplane.c target/debug/libcomposition_engine.a \
  -lpthread -ldl -lm -o target/m3-03-a53/m3_a53_host
cc $F -I$A $A/host/m3_a53_producer.c -o target/m3-03-a53/m3_a53_producer
target/m3-03-a53/m3_a53_host target/m3-03-a53 target/m3-03-a53/m3_a53_producer
```

Exit status 0 means RESULT PASS, every hold as expected on every pixel, every
cache clean a whole safety buffer, and no producer left running. Like the
draft's host program, the RESULT line reports the sequence. The fake panel's
verdict is in the `PANEL` lines and the exit status.

### `m3_shared.h` for the Cortex-R5, freestanding

From the Zephyr SDK at `$ZEPHYR_SDK_INSTALL_DIR` (checked with SDK 1.0.1,
`arm-zephyr-eabi-gcc` 14.3.0, on 2026-12-13):

```sh
"$ZEPHYR_SDK_INSTALL_DIR/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi-gcc" \
  -mcpu=cortex-r5 -mthumb -ffreestanding -fsyntax-only \
  -std=c11 -Wall -Wextra -Werror -pedantic \
  -x c tests/board/am62p_r5f_m3_03_a53/m3_shared.h
```

Without a hosted compiler, the default barriers are GCC's
`__atomic_thread_fence`. A target that wants others defines
`M3_SHARED_BARRIER_PUBLISH()` and `M3_SHARED_BARRIER_CONSUME()` before it
includes the header. This item made no aarch64 build. The header uses
32-bit fields only, so the layout is meant to be the same on aarch64, but
no aarch64 compiler checked it.

## The protocol, as built here

- **Rings.** The writer fills an entry, calls `M3_SHARED_BARRIER_PUBLISH()`
  and then publishes `head`. The reader reads `head`, calls
  `M3_SHARED_BARRIER_CONSUME()`, reads the entry, calls
  `M3_SHARED_BARRIER_PUBLISH()` and then publishes `tail`. `head` and `tail`
  are free-running counters.
- **Commands** (`seq` increases within one session, and HELLO starts a
  session):
  - `HELLO(arg = epoch the producer knew)`
  - `ACQUIRE(buf)`
  - `DONE(buf, arg = colour)`
  - `SUBMIT(buf, arg = the producer's own clock in ticks)`
  - `BYE`
- **Events** (`seq` is the seq of the command they answer):
  - `GRANT(buf)` and `REFUSE(buf, arg = ce_status)`
  - `PRESENTED(buf, seq)` and `DROPPED(buf, seq)`
  - `RELEASED(buf)`
  - `RESET(arg = epoch)`
  - `LATCH_TIMEOUT(seq)`

  Releases of the safety buffers are not posted: the producer never owns
  them.
- **Entry checks.** The R5F logs `BADCMD` and calls nothing in the engine
  for any of these:
  - an unknown op;
  - `buf` out of range (not APP_1 or APP_2 for ACQUIRE, DONE and SUBMIT,
    not 0 for HELLO and BYE);
  - a `seq` that does not increase;
  - a command before HELLO.
- **Staleness.** The R5F reads `a53_beat` and counts vsyncs while it waits
  for a producer with nothing else to do. At `M3A_STALE_VSYNCS` (6, the
  detection design's placeholder) it prints `STALE`. The next HELLO gets
  `RESET(epoch + 1)`. The producer bumps `a53_beat` once per command and
  once per stretch of its own time. On the host the monitor does not count
  holds or the R5F's own presents, because the fake clock has no relation
  to the producer's wall time. A board image will need a producer that
  beats on a timer, and that is not designed here.
- **A new producer** sets `evt_tail = evt_head` before HELLO, so events
  meant for a dead producer are skipped. It then waits for its own RESET.
  It continues `cmd_head` from where the dead one left it.

## Scenes

**a53-9d: the producer is killed and restarted.** The SCENE lines begin
`SCENE 9 a53-9d-`. At each stop point the producer writes `STOP <point>` to
the session pipe, and the host kills it with `SIGKILL`. Each stop point then
runs these steps:

1. `-stale`: 10 vsyncs pass. STALE must come once, on the 6th vsync, with no
   commit, no event, and the watched buffer still in its state.
2. `-safety`: the R5F flips the safety layer over the last application
   frame and holds it.
3. `-hello`: a new producer process sends HELLO and gets RESET with the next
   epoch.
4. `-restart`: the new producer's frame is presented and held.

The three stop points:

| Stop point | State left behind | What is checked |
|---|---|---|
| `grant`: after GRANT, with half of APP_2 drawn in magenta | APP_2 WRITABLE | `ce_present` of APP_2 is refused with `CE_ERR_BUFFER_NOT_READY` and no commit. After the restart, APP_1 (on the panel) is refused, APP_2 is granted again (`REGRANT`, epoch 1 to 2) and presented only whole, in green |
| `done`: after DONE (APP_1 yellow), before SUBMIT | APP_1 READY | Nothing is presented without a SUBMIT. The yellow frame never reaches the panel, and the new producer gets APP_1 and presents it in blue |
| `presented`: after PRESENTED of APP_1 | APP_1 SCANNING | The new producer's ACQUIRE of APP_1 is refused. It presents APP_2, and after `RELEASED(APP_1)` it is granted APP_1. No GRANT ever goes to a buffer that the R5F still holds |

After the third stop point, `a53-9d-badcmd` sends three bad entries and then
BYE: exactly 3 BADCMD lines and no commit.

**a53-10-free: the producer submits at its own times.** The producer draws
and submits 64 frames, alternating blue and green, without waiting for
PRESENTED. Between frames it advances its own clock by a pseudo-random
number of ticks, and that number travels as the SUBMIT's `arg`. The R5F
calls `ce_present` as soon as it drains a SUBMIT. On the host the fake clock
first follows the producer's ticks, at 37 us per tick, which is the only
place where the producer sets the pace. The R5F then puts the phase of the
present against the measured frame period into 8 bins (`FREE 10 bin` lines).
Every `M3A_FLIP_FRAMES` (2) vsyncs it also flips the safety layer over the
newest application frame, so that a flip can land on an application commit
still in flight. The scene line counts:

- presented and dropped;
- `before` (latched before a flip touched it) and `mid-write` (a flip began
  while it was committed and not latched), as scene 10 sorts them.

The line is FAIL when:

- a submission does not end exactly once;
- an event is unexpected;
- a refusal is not `CE_ERR_BACKEND_BUSY`;
- the commit and latched counts differ;
- the final frame is not on the panel.

Coverage is a result: an empty bin makes the line **INCONCLUSIVE**, not
FAIL, and the RESULT line says so.

Not here, by the plan: scenes 9a to 9c, 10-r5f-timed, 11 and 12 of the A53
variant, the board image, the aarch64 build and any device use.

## Parameters

All of these are host values and placeholders, and each can be overridden
with `-D`:

- `M3A_STALE_VSYNCS` (6) and `M3A_STALE_EXTRA` (4);
- `M3A_FREE_BINS` (8);
- `M3A_FLIP_FRAMES` (2);
- the `M3_*` constants of `m3_03_scenes.c`.

In the programs:

- the producer has `FREE_FRAMES` (64) and `FREE_TICKS_MAX` (600);
- the host has `TICK_US` (37), `FRAME_US` (16000) and `WRITE_US` (50);
- both have a 20 s wall-clock limit on any wait, after which the run fails
  instead of hanging.
