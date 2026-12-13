# Host overhead of assembling fence properties (composition-drm)

Tag: **host measurement**. Date: 2026-11-29.

**This says nothing about hardware, about the kernel, or about kernel wait
time.** No DRM device was opened, no `sync_file` exists, no commit was sent,
and nothing waited on a fence. It is the CPU cost of building the fence part
of an atomic request in user space on a development host, and nothing else.
It is not evidence for M1, M2 or M3.

## What is measured <!-- claims-ok -->

`crates/composition-drm/examples/fence_overhead.rs` (run offline, in
release):

- For each recorded topology under `crates/composition-drm/tests/data`
  (BCM2711, BCM2712, RK3588), it builds the `FenceTable` from the recorded
  `props` dump and the capabilities from the recorded `probe --raw` dump,
  then plans a fixed two-layer frame (full-output background, 128x128
  premultiplied overlay) with the core planner.
- Per frame it times `FenceTable::in_fences` followed by
  `InFences::apply` onto a fresh `AtomicModeReq` (so the request allocation
  is inside the timing; it is the 0-fence floor).
- Fences are `/dev/null` descriptors set before timing starts; setting them
  is not timed.
- Cases: 0 fences; 1 fence (the overlay); every plane (both layers, with
  `Purpose::Commit`, which uses the backend's own descriptors); and, as an
  extra column, every plane with `Purpose::Check`, which duplicates each
  descriptor with `dup` (a syscall) for the `TEST_ONLY` probe.
- 200,000 iterations per round, 7 rounds after a warm-up, median of the
  per-round mean.

Run: `cargo run -p composition-drm --release --example fence_overhead`.

## Result (host measurement, 2026-11-29)

CPU: Intel(R) Core(TM) Ultra 7 155H. One run, other plans' builds may have
been running on the same node, so treat the numbers as an order of
magnitude, not as a stable benchmark.

Median ns per frame:

| topology | planes used | 0 fences | 1 fence | every plane | every plane (check, dup) |
|---|---|---|---|---|---|
| BCM2711 | 2 | 51.3 | 346.2 | 376.3 | 2009.8 |
| BCM2712 | 2 | 51.8 | 328.1 | 371.5 | 1775.9 |
| RK3588 | 2 | 58.1 | 412.4 | 419.1 | 2051.5 |

## Reading it

- Without fences the fence step is a table lookup and an empty request,
  about 50 to 60 ns (observed 2026-11-29).
- The first fence adds roughly 280 to 350 ns (observed 2026-11-29); the second adds only a few
  tens. Most of the first-fence cost is therefore a fixed cost on the first
  `add_raw_property` into the request (inferred from the shape of the
  numbers, not profiled), not a per-plane cost.
- The check path costs about 1.4 to 1.7 us (observed 2026-11-29) more because of two `dup`
  syscalls on the host.
- All of this is under a few microseconds per frame on a host CPU. The
  numbers do not transfer to the board CPUs and say nothing about the
  `drmModeAtomicCommit` ioctl or the time a commit waits on a fence.
