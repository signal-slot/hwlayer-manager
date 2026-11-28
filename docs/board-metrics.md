# Board metrics: method

**These board figures sit outside the milestones. They say nothing about
M1, M2 or M3.** They are not pass or fail criteria of any milestone, they do
not replace or pre-fill a cell of `docs/m2-comparison-plan.md` §3, and they
are not the M3 AM62P regression. M1 figures belong in
`docs/m1-imx95-report.md`; the M2 same-scene Linux and Zephyr comparison has
its own plan (`docs/m2-comparison-plan.md`).

This page is the **method** only. It holds no board figure: nothing on it has
been run yet, so there is no observed statement here. Every claim is tagged
**read from source** (code or docs of this repository) or **inferred**. The
per-board pages under `docs/observed/` will carry the figures, each with its
date.

## Why this page exists

SoW §10 asks for performance metrics; `docs/open-issues.md` X-04 records that
only the host plane assignment time exists (`docs/host-metrics.md`) and that
time to latch, latency, dropped and late frames, CPU, memory, bandwidth and
power are not measured in any committed doc (read from source). This page
fixes how the first board-side figures are taken on idle non-NXP Linux DRM
boards, so that every board page uses the same definitions.

## The scene and the log (read from source)

`crates/composition-drm/examples/m2scene.rs` runs a fixed two-layer scene
(`docs/m2-linux-scene.md`) on any DRM device with `--profile generic`. Per
frame it does `validate`, a `NONBLOCK | PAGE_FLIP_EVENT` commit, and a wait
for that submission's page-flip event. At the end it commits an empty frame
so the last buffers come back. It prints:

- `RUN`, `DEVICE`, `KERNEL`, `DRIVER`, `MODE` and `SCENE` lines;
- `CETRACE v=1` lines (`docs/trace-format.md`): `validate`, `commit`,
  `latched`, `released`. `t` and `at` are `CLOCK_MONOTONIC` nanoseconds;
  `latched` also carries `tev`, the page-flip event's vblank time, and
  `vseq`; `validate` and `commit` carry `dur`;
- `RESULT frames=N committed=C latched=L dropped=D timeouts=T`, which counts
  every commit, the final empty one included.

`m2scene` exits 2 when it cannot become DRM master. It never stops other
processes.

## Metrics

Ids are those of `docs/m2-comparison-plan.md` §3 where one exists. A metric
that cannot be derived is reported as "not measured" or "not available",
never estimated.

### (a) Commit to latched, M-2a (read from source)

`scripts/trace-to-metrics.py` takes the time `t` of a `commit result=ok`
line and the latch time of the `latched` line with the same `(out, sub)`.
The latch time is `tev` when the line has it, otherwise `t`. It prints
`M-2a.median`, `M-2a.p95` (nearest rank) and `M-2a.max`, in ms. `t` of the
commit line is taken when the sink records the entry, which is after the
commit call returned, so the figure is "commit call returned to vblank time
of the flip event". It is not the commit call's own duration (that is the
`dur` field of the line).

### (b) Latched to released (inferred)

A `released` line has `buf=` and `sub=` (`docs/trace-format.md` §3.4); `sub`
ties the buffer to the submission whose latch gave it back, and `sub=-`
means device loss. The figure is, for each `released` line with a numeric
`sub`, its `t` minus the `t` (not `tev`) of the `latched` line carrying the
same `sub`, so both ends come from the same sink clock. `trace-to-metrics.py`
does not emit it and is not changed for it: a board page computes it from the
`CETRACE` lines by hand or with a one-off `awk` that is stored next to the
raw logs, and says which. Because the scene only reuses a buffer once the
next frame has latched, this is the software delay between the event and the
release bookkeeping, not a hardware time; expect small values. Report
median/p95/max over the lines.

### (c) Late frames, M-3.late (read from source)

Intervals between consecutive `latched` times of one output (M-1) above 1.5
refresh periods. `trace-to-metrics.py --refresh-us N` prints `M-3.late`
(and `M-1.outliers`, the intervals more than half a period from `N`). `N` is
the mode's refresh period in microseconds, taken from the `MODE` line of the
log. Whether `N` is the panel's real refresh is the caller's claim; the
script does not check it. A board page states how `N` was chosen.

### (d) Dropped and timeouts, M-3 (read from source)

From the `RESULT` line and, in agreement, `M-3.dropped` and `M-3.timeouts`
of `trace-to-metrics.py`. `latched + dropped` should equal `committed`;
`m2scene` waits for each flip, so a drop is not expected in this scene. A
non-zero value is reported as it is.

### (e) CPU, M-4 (read from source, inferred)

`scripts/proc-sample.sh` (written by another item of this plan; read its
README for the exact behaviour) samples a PID's user plus system CPU time
from `/proc/PID/stat` during the run. Its interface is
`proc-sample.sh [-i MS] [-o FILE] -- CMD ARGS` or `-p PID`, and it writes
`# date:`, `RUN date=... tool=proc-sample pid= interval_ms= clk_tck=`,
`SAMPLE t_ms= cpu_ms= rss_kb=` and `METRIC id=` lines for `M-4.cpu_ms`,
`M-4.wall_ms`, `M-4.cpu_pct`, `M-7.rss_max_kb` and `M-7.rss_last_kb`. The
figure is the CPU time of the `m2scene` process only. It does not include the
display controller or other processes, and the resolution is the kernel clock
tick. `M-4.cpu_pct` is CPU time over wall time of the run, which includes
start-up, the planner and buffer fill, not only the submit path. The board's
load average, if quoted, is context only.

### (f) Memory, M-7 (read from source, inferred)

`VmRSS` and `VmHWM` of the process from `/proc/PID/status`, as
`M-7.rss_max_kb` and `M-7.rss_last_kb`. This is the resident memory of the
process. It does **not** include the scanout buffers when they live in CMA
or GEM memory outside the process's resident set; the buffers' size is
computed from the scene's geometry (`SCENE` lines) if a page wants to quote
it, and is labelled as computed.

### (g) End-to-end latency, ready buffer to light: not measured

There is no instrument for it. The KVM capture lags the HDMI output by about
10 to 25 s (`docs/linux-board-scenarios.md`, `docs/camera-check-boards.md`)
and is a picture check, not a latency instrument. M-2b is likewise not
available from software (`docs/m2-comparison-plan.md` §4.3).

### (h) Bandwidth and power: not available

No instrument for memory bandwidth or power exists on the farm. Both are
reported as "not available" on every board page, not as zero and not as an
estimate.

## Session recipe

Each board session follows the same steps, with the board idle and its
display stack left as found.

1. **Build.** On the host:
   `scripts/cross-aarch64.sh -p composition-drm --example m2scene`
   (`scripts/cross-aarch64-README.md`). Record the commit.
2. **Deploy** the binary and `proc-sample.sh` to a directory under `/tmp` on
   the board. Nothing else is installed.
3. **Note the setup:** kernel, driver, connector, mode and refresh (from the
   log's `KERNEL`, `DRIVER`, `MODE` lines), and what held the display before
   the run (a compositor, the text console).
4. **Run** at least three times, each with at least 300 frames:
   `proc-sample.sh -o cpu-N.txt -- ./m2scene --device /dev/dri/cardX --profile generic --frames 300 > run-N.log`
   Add a `# date: YYYY-MM-DD` line to every log (the trace format has no
   calendar date, and the script refuses a log without one). Copy logs and
   `cpu-N.txt` to the host; the raw files go in a directory next to the
   board's page.
5. **Convert** on the host:
   `python3 -I scripts/trace-to-metrics.py --refresh-us N run-N.log`
   with `N` from the mode's refresh. Compute (b) separately.
6. **Report** per run and then the median and the spread (min to max) over
   the runs, for every metric above; do not average away a single bad run,
   list it.
7. **Picture.** Take one KVM picture while the scene is held, and judge it
   with `python3 -I scripts/camera-check.py --panel full --rotation 0`
   (`scripts/camera-check-README.md`), with an expectation built from the
   scene geometry. The picture only says the scene is on the panel; it adds
   no timing. A board with no KVM records the picture as "not available".
8. **Restore** the display stack to how it was found and say so.
9. **Write** the page `docs/observed/<soc>-metrics-<date>.md` stating what
   was not measured: at least (g) and (h).

### The board refuses the scene

If validation fails, for example `plan.no_plane` with `reasons=0x10` (the
plane cannot do the plane alpha of the scene), the page reports that as the
result. It may then re-run with `--plane-alpha 0xffff`. That run is a
**variant**, not the scene: `m2scene` adds `alpha=A` to its `RUN` line,
`trace-to-metrics.py` prints nothing for such a log (it only notes it on
stderr), so the variant's figures are derived by hand from the `CETRACE`
lines with the definitions above, and are marked as variant wherever they
appear. They are never mixed with scene figures.

### Not DRM master (exit 2)

If `m2scene` exits 2 because another process holds the DRM master, that is
the result: it is reported with the log line and the holder if known. The
session never stops, signals or restarts another process to become master,
never loads `vkms`, and never touches udev or seat configuration.

## Not covered

Latency to light, bandwidth, power, anything on the NXP boards, any Zephyr
side, any statement about a milestone. The figures are for the idle boards
on the dates of their pages.
