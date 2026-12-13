# Fence latency measurement plan for later board runs

Status: **plan only.** No measurement was taken, no board was touched and no
code was changed for this document. Every number in it is **not measured**. <!-- claims-ok -->
Tags: **read from source** (a repository file named on the line) and
**inferred** (a conclusion the source does not state). Event names come from
`docs/sync-fences.md` and may differ from what the landed fence code uses; the
landed code wins, update this file then.

## 1. Purpose

- It lists the inputs that plan #453 (M1 on the Verdin iMX95) and later board
  plans need to time fences: which quantities, from which events, with which
  method. Tag: inferred.
- It claims no measurement and no M1, M2 or M3 result. Host and vkms runs of
  the same method are a different evidence class and are never cited as board
  evidence (`docs/sync-fences.md` §6, read from source).
- Scenario setup, fence sources and camera rules are not repeated here; they
  are in `docs/fences/imx95-board-check-design.md` (read from source).

## 2. Quantities to measure

Event names: `submit` is the engine accepting a frame; `latched` is
`BackendEvent::Latched`, which on DRM is the page-flip event; `Presented`,
`Dropped` and `Released` are `DisplayEvent` (read from source,
`docs/sync-fences.md` §1). `t_signal` is a host timestamp taken just before
the fence is signalled. Tag for the whole table: inferred.

| # | Quantity | Definition | Taken from | Value |
|---|---|---|---|---|
| Q1 | In-fence signal to latch | time of `latched` for the frame minus `t_signal` of its in-fence | `t_signal` (harness); `latched` event time (DRM page-flip event timestamp) | not measured | <!-- claims-ok -->
| Q2 | Submit to latch, without an in-fence | time of `latched` minus time of `submit`, frame with no fence | `submit` (engine); `latched` | not measured | <!-- claims-ok -->
| Q3 | Submit to latch, with an in-fence already signalled | same as Q2, frame carries an in-fence that is signalled before submit | `submit`; `latched` | not measured | <!-- claims-ok -->
| Q4 | Out-fence signal relative to the latch event | time the `OUT_FENCE_PTR` fence signals minus time of `latched` of the same commit; sign matters | out-fence signal time (harness poll on the descriptor); `latched` | not measured | <!-- claims-ok -->
| Q5 | Cost of a refused not-ready frame | time spent in the submit call that returns the not-ready refusal (`PresentError::BufferNotReady` today) | `submit` call entry and return (harness) | not measured | <!-- claims-ok -->
| Q6 | Overhead of a readiness check per frame | submit-call duration with the readiness check minus the same call for a caller that does not use fences | `submit` call entry and return, both variants | not measured | <!-- claims-ok -->

Q2 and Q3 together show what an in-fence costs when it has already signalled;
Q1 shows the wait when it has not. Tag: inferred.

## 3. Method per quantity

Common to all: one clock, `CLOCK_MONOTONIC`, for every host timestamp and for
the DRM events. Request the page-flip event clock as monotonic (the DRM
`CLOCK_MONOTONIC` capability); a wall-clock event time is not comparable and
the run is invalid. Tag: inferred. Warm up with the first frames of every
series and discard them; keep the discarded count in the report.

- **Q1.** `t_signal` from `clock_gettime` immediately before the signal; the
  `latched` time is the kernel timestamp carried by the page-flip event. 20
  frames at the very least, spaced so that each starts from a fresh idle
  state. Report median, p99 and max, plus the refresh period in the same unit.
  With 20 frames p99 equals max; say so. Tag: inferred.
- **Q2 and Q3.** `submit` time from `clock_gettime` at call entry; `latched`
  time from the event. 200 frames per variant (not measured), interleaved A/B so drift hits
  both. Report median, p99 and max of each, and the difference of the medians.
  Tag: inferred.
- **Q4.** Poll the out-fence descriptor for readability and take
  `clock_gettime` on wake-up; the `latched` time is the kernel event stamp,
  so the host wake-up delay is part of the result and is reported as such.
  200 frames (not measured). Report median, p99 and max of the signed difference. Run only
  where the plane or CRTC lists `OUT_FENCE_PTR` in the run's own probe. Tag:
  inferred.
- **Q5.** Time the submit call that returns the refusal with `clock_gettime`
  before and after, 1000 calls on a not-ready buffer, no commit issued. Report
  median, p99 and max. Tag: inferred.
- **Q6.** Time the submit call for 1000 frames per variant (not measured), interleaved,
  fences absent in both (one variant keeps the readiness check, the other is a
  caller that does not use fences). Report median, p99 and max of each.
  A difference below the clock resolution is reported as "below resolution",
  not as zero. Tag: inferred.

The frame counts are starting values chosen here, not derived. The plan that
runs them may raise them. Tag: inferred.

## 4. Pass and fail thresholds

None are set (not measured). They are to be decided from the SoW §7 frame budget, by the
plan that runs the measurement, before the first run and written down with the
refresh period of the panel. A first run reports values only; it does not
pass or fail on them (as the F2 latency in the board check design,
read from source, `docs/fences/imx95-board-check-design.md` §4). Tag: inferred.

## 5. Which board plan runs it

- Plan #453 (M1 on the Verdin iMX95) runs Q1 to Q6 on the Linux DRM path,
  after the in-fence board check, using the fence source its decision rule
  selects. Q4 only if `OUT_FENCE_PTR` is listed (it was in the recorded
  probe; the run re-reads it). Tag: inferred, with the design as read from
  source (`docs/fences/imx95-board-check-design.md` §2 and §3).
- Plan #465 (AM62P) runs the same quantities on its display path, after it has
  re-read property presence in its own probe. Tag: inferred.
- Results from the two boards are reported separately and not pooled. Tag:
  inferred.
- M2 and M3 are not claimed by these quantities; they need their own plans'
  criteria. Tag: inferred.
