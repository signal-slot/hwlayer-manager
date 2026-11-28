# Board metrics: method

SoW §10 asks for performance metrics (open-issues row X-04). Today only the
host plan-assignment figures exist ([`docs/host-metrics.md`](host-metrics.md)).
This page is the **method** for the first board-side figures. It holds no
measured figure.

**These figures sit outside the milestones. They say nothing about M1, M2 or
M3.** They are taken on idle non-NXP Linux DRM boards with the generic
profile. The M1 (i.MX95), M2 (same-scene Linux and Zephyr comparison) and M3
(AM62P) results are separate. Nothing here replaces, supports or predicts
them. Every observed page for these figures must repeat this statement near
its top.

Evidence tags are those of
[`docs/platform-capabilities.md`](platform-capabilities.md): a measurement
carries the tag *observed* and its date (YYYY-MM-DD, here 2026-11-29 for this
page's own rules); **read from source**; **inferred** (a conclusion drawn from
the source, not stated by it).

## Boards

Raspberry Pi 5 (BCM2712, vc4), reTerminal (CM4, BCM2711, vc4), Raspberry Pi 4
(BCM2711, vc4) and STM32MP257F-DK (LTDC). Each is idle: no other graphical
session is started for the run. Board addresses, host names, serials and UART
paths never appear in a page, a log or a commit.

## The tool: m2scene

`crates/composition-drm/examples/m2scene.rs` runs a fixed two-layer scene
(`base` and `top`; `top` has plane alpha 0x8000 unless `--plane-alpha` says
otherwise) on one output of one DRM device. Options: `--device`, `--frames`
(default 300), `--output`, `--profile generic|imx95`, `--plane-alpha` and
`--dry-run` (read from source). Per frame it validates, commits with
`NONBLOCK | PAGE_FLIP_EVENT` and waits for the flip event, for at most one
second (`LATCH_WAIT`) (read from source). It prints a `RUN` line, a `MODE`
line (size and refresh of the output), `CETRACE v=1` lines
([`docs/trace-format.md`](trace-format.md)) and a `RESULT` line
`frames=N committed=C latched=L dropped=D timeouts=T` (read from source).
These runs use `--profile generic` on every board.

## Metrics and where each comes from

All times come from `CLOCK_MONOTONIC` (trace header `clock=monotonic_ns`,
`freq_hz=1000000000`) (read from source: trace-format.md). `t` is the time the
sink wrote the line and `at` the time of the engine call. For `latched`, `tev`
is the page-flip event's own timestamp, and a tool must prefer `tev` over `t`
there (read from source: trace-format.md).

| Metric | Definition | Source |
|---|---|---|
| Commit to latched | per `sub`, the time `t` of the `commit result=ok` line (the commit call has returned) to the `latched` time (`tev`, else `t`). Median, p95 and max. | `scripts/trace-to-metrics.py`, id `M-2a` |
| Latch interval | difference of consecutive `latched` times on the output. Median and max. | `trace-to-metrics.py`, id `M-1` |
| Latched to released | per buffer, from the `latched` time of the submission that replaced it to its `released` time. The first latch releases nothing. | CETRACE `released` lines; derived by a script another item is adding (planned `scripts/trace-extra-metrics.py`) |
| Late frames | latch intervals above 1.5 refresh periods, the threshold `trace-to-metrics.py --refresh-us N` uses for `M-3.late` (`interval > 1.5 * N`). `N` is the refresh period in microseconds, taken from the `MODE` line of the same run (60.000 Hz is 16667) and supplied by the caller. | trace-to-metrics README; `docs/m2-comparison-plan.md` M-3 |
| Dropped frames, timeouts | the `dropped` and `timeouts` fields of the `RESULT` line, not recomputed. `timeouts` counts frames whose flip event did not arrive within one second. | `RESULT` line |
| CPU time | user plus system CPU time of the `m2scene` PID from `/proc/PID/stat` (`utime`, `stime`, in clock ticks), sampled during the run. Reported as CPU seconds and as a share of wall time. | `scripts/proc-sample.sh` (planned, another item; its flags are those of that item's README) |
| Memory | resident set size (RSS) of the same PID from `/proc/PID/status` (`VmRSS`); the peak of the samples. | `scripts/proc-sample.sh` (planned) |
| Bandwidth | not available | no instrument |
| Power | not available | no instrument |

Notes on what the definitions mean (inferred unless tagged):

- "Late" is read against 1.5 periods, not against one period. An interval of
  1.2 periods is not counted as late. The count of intervals that deviate by
  more than half a period from `N` is the separate `M-1.outliers` line. A
  page states the threshold it used.
- Commit to latched is a submit-to-latch time. "Buffer ready" is not an event
  in the trace, and latch-to-light (a camera or photodiode) is not measured
  (read from source: trace-format.md). The m2scene loop waits for the flip
  event before the next commit, so the interval is bounded by about one
  refresh period and is not a pipelined latency.
- CPU and RSS samples have the resolution of `/proc` (clock ticks, normally
  10 ms). A run of 300 frames at 60 Hz lasts about 5 s, so CPU time is a
  coarse figure. The sampler also sees the start-up of the process.
- How the flip-event timestamp relates to the real vblank depends on the
  driver. An observed page says what it relied on and tags it.

**Bandwidth and power are not available.** The farm has no instrument that
measures memory or display bandwidth, or board power. No page may give a
figure for either, estimate one from a datasheet, or fill the column with a
number. They stay "not available" until an instrument exists.

## Run protocol

1. Cross-build `m2scene` for aarch64 with `scripts/cross-aarch64.sh` (see its
   README). Record the commit built.
2. Record the board: kernel version, DRM driver name, connector, mode and
   refresh (what `MODE` and the driver report). Record how the display stack
   was found (which compositor or console owned the display, if any).
3. Run `m2scene --profile generic --frames 300` or more, so **at least 300
   frames**, **three repeats**, with the sampler on the `m2scene` PID. Each
   run writes its own log with a `# date: YYYY-MM-DD` line added by the run
   script, because the trace carries no calendar date and
   `trace-to-metrics.py` exits 2 without one.
4. Convert each log with `trace-to-metrics.py --refresh-us N` and take the
   per-run figures above. Report the **median and the spread** (min and max)
   over the three repeats for each figure. With three runs the spread is the
   whole range; no percentile of the repeats is claimed.
5. Take **one KVM picture** while the scene is shown and judge it with
   `scripts/camera-check.py --panel full --rotation 0` against the scene's
   expectation. The picture confirms the scene is on the panel; it is not a
   timing figure.
6. Restore the board's display stack to how it was found, and confirm.

Refusals and variants:

- **Exit 2** from `m2scene` means it could not become DRM master (another
  process holds the device) or another input error. It is reported as not
  run, with the message. The session never stops, kills or restarts other
  processes to take DRM master, never loads vkms, and never touches udev or
  seat configuration.
- A board that refuses the scene (for example `plan.no_plane ... reasons=0x10`
  because it has no plane alpha) is reported as refusing it, with the log.
  It is then re-run with the documented `--plane-alpha` value, and every
  figure from that run is marked **variant**. `m2scene` adds `alpha=A` to the
  `RUN` line for such runs, and `trace-to-metrics.py` prints no metrics for
  them by design (see its README), so variant figures come from another
  derivation and are never mixed with scene figures.

## What an observed page must hold

`docs/observed/<soc>-metrics-<date>.md`, with raw logs under a matching
directory `docs/observed/<soc>-metrics-<date>/`:

- the statement that the figures sit outside the milestones and say nothing
  about M1, M2 or M3;
- the date of the session and the commit of the repository built;
- kernel version, DRM driver, connector, mode and refresh, and how each was
  read; no address, host name, serial or UART path;
- the exact run commands (m2scene, sampler, conversion);
- per-run figures for each of the three or more runs: commit to latched
  (median, p95, max), latch interval, latched to released, late frames with
  the threshold and `N`, dropped and timeouts from `RESULT`, CPU time, peak
  RSS;
- the median and spread over the repeats;
- the KVM picture result of `camera-check.py`;
- any refusal, exit status 2 or variant run, marked as such;
- the state of the display stack before and after;
- what was not measured: at least bandwidth and power ("not available"),
  latch-to-light, and anything else the session could not take;
- every measured statement tagged observed with its date, every other
  statement read from source or inferred;
- links to the raw logs.

The section "Board figures (non-milestone)" that compares the boards is added
to this page by a later item, after the observed pages exist. This page holds
no figure until then.
