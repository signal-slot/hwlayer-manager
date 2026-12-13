# Readiness check overhead on the fake backend (host)

Purpose: give a rough host figure for what the readiness token of
[sync-fences §3.1](../sync-fences.md) adds to each frame in the portable core.

**Label: observed 2026-11-29 (host, fake backend, release).** This is not a
hardware or board figure. No display, DRM device or board was involved.
It says nothing about M1, M2 or M3, and nothing about kernel fence waits or
scanout timing.

## Command

```sh
cargo run -p composition-fake --release --example readiness_overhead
```

An optional argument sets the number of frames per case (default 100000).
The source is
[`crates/composition-fake/examples/readiness_overhead.rs`](../../crates/composition-fake/examples/readiness_overhead.rs).
It times with `std::time::Instant` only and adds no dependencies.

## What one frame is

One output and three planes. Each frame has three full-screen XRGB8888 layers,
with two sets of buffers used in turn. A frame is: `begin_write` and finish on
each layer's buffer, `Engine::present`, the fake's vertical blank(s), and
draining the engine's events. Every frame is checked to end in exactly one
`Presented`.

| case | how the layers are finished |
|---|---|
| `none` | `finish_write`, no token. The fake does not wait. |
| `signalled` | `finish_write_pending` with one token shared by the three layers. The client calls `readiness_signalled` before `present`. The fake does not wait. |
| `pending-then-signalled` | `finish_write_pending` with one shared token, still pending at `present`. The fake waits for readiness, so it gets `set_readiness` per layer. One vertical blank finds the token unsignalled and latches nothing. The fake signals the token (`signal_token`), and a second vertical blank latches. |

The `pending-then-signalled` frame therefore also has one more vertical blank
and one more event drain than the other two. Its figure is the cost of that
whole sequence, not of the check alone.

The fake keeps every token it was given or saw signalled in lists that it
searches linearly and never trims. One long run on one engine measured that <!-- claims-ok -->
list: about 60000 ns/frame for `pending-then-signalled` over 100000 frames (observed 2026-11-29).
So the example runs the frames in batches of 100, each on a fresh engine that
is built outside the timed part. The figures below are batched.

## Numbers

Observed 2026-11-29 on the integration tip `150ae77`. Host: x86_64, 16
threads, Linux 6.18, rustc 1.99.0, release profile. 100000 frames per case (observed 2026-11-29).
Three consecutive runs:

| case | run 1 | run 2 | run 3 | vs `none` |
|---|---:|---:|---:|---:|
| `none` | 562.7 | 564.2 | 565.7 | — |
| `signalled` | 600.8 | 584.0 | 588.4 | +20 to +38 |
| `pending-then-signalled` | 764.9 | 768.1 | 765.4 | +200 to +204 |

All figures are mean ns per frame. Output of run 2:

```text
readiness overhead on the fake backend (host, release build expected): 100000 frames in batches of 100, 3 layers per frame
none                          564.2 ns/frame  (+0.0 ns vs none)
signalled                     584.0 ns/frame  (+19.9 ns vs none)
pending-then-signalled        768.1 ns/frame  (+203.9 ns vs none)
```

## Reading

- On this host, with tokens that are already signalled, a frame costs a few
  percent more than with no tokens. `none` callers do not touch the
  readiness table at all.
- The waiting path costs about 200 ns more per frame (observed 2026-11-29) on the fake. That
  includes the extra vertical blank, the drain and the fake's own token
  bookkeeping, so it is an upper bound for the core's part.
- These are host figures for a fake backend. A real backend adds fd handling
  and kernel waits (composition-drm, sync-fences §3.2) that this does not
  measure. Board measurements belong to the M1 to M3 plans.
