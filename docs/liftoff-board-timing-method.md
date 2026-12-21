# libliftoff board timing: the procedure the timing pages follow

Status: procedure; tools landing in plan #467. This page holds no measurement. The dated pages `docs/liftoff-board-timing-<board>-<date>.md` cite it for the method and carry the figures. The tools named below are described by the names and options of the plan; where a tool is not yet on the integration tip, its README is the final word on its options.

## 1. What is timed and what is not

| Quantity | Source | Per run |
|---|---|---|
| libliftoff `apply` median and spread per frame | `driver_real` with the `liftoff-apply-repeat` directive (`tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`) | N applies of the same frame, N = 50 |
| Rust `advise` median per frame | `liftoff-crosscheck real --iterations 100` | 100 iterations |
| Rust `Engine::plan+validate` median per frame | same run | 100 iterations |

Reading rules:

- These are different quantities (libliftoff's own search with its `TEST_ONLY` commits against the real DRM device, and the Rust planner without the kernel). They are set side by side in one table and are never turned into a ratio.
- No cross-board speed statement and no advantage claim, in either direction, on any page that follows this method.
- Every figure on a dated page is tagged `observed (<board>, <date>)`. A figure from another page is quoted with that page cited and its own tag.
- Not measured: compositor workload, CPU load, memory, power. The governor and clock lines are run context, not metrics (`scripts/cpu-clock-context-README.md`, `scripts/cpu-governor-pin-README.md`).
- All runs are TEST_ONLY, as in the earlier liftoff board pages (`3ec4792b:docs/liftoff-board-nanopc-t6-2026-12-14.md`). No board address, host name, serial or MAC goes into any file.

## 2. Procedure

Every step is repeated per board. Each board is left as found.

1. **Context before.** Run `scripts/cpu-clock-context.sh` on the board and keep the output (governor, current/min/max frequencies, SoC temperatures: single samples). Run `scripts/cpu-governor-pin.sh record` and keep it too (available governors, writability shows later at `pin`). Record next to every run, as in `docs/liftoff-board-nanopc-t6-2026-12-15-leads.md` §5.2: board UTC time, uptime, boot id, and the build commit of the driver binary.
2. **Frame files.** Make them on the host with `scripts/liftoff-frame-variant.sh --apply-repeat N IN.xcheck OUT.xcheck`, N = 50, which inserts the `liftoff-apply-repeat` directive. On the RK3572 boards add `--modeset` (`liftoff-modeset on`), because the CRTC is inactive without a sink. Option details: `scripts/liftoff-frame-variant-README.md`. The variant is a different test input from the original; verdict equality with the plain file is checked, not assumed.
3. **Block A: governor as found.** At least 5 runs with `scripts/liftoff-board-run.sh --bin-dir DIR --frames FILE.xcheck --device /dev/dri/cardN --out DIR/run-NN --iterations 100` (add `--display-unit NAME` where the compositor must be stopped; Weston is stopped and started again by the runner, `scripts/liftoff-board-run-README.md`). `--iterations 100` gives the Rust medians; the repeat directive gives the libliftoff medians. Do not change the governor in this block.
4. **Pin.** `scripts/cpu-governor-pin.sh pin --governor performance --state FILE`, or `run ... -- CMD...` which also restores on exit. If `performance` is not offered or the file is not writable, the script prints `PIN not-allowed ...` and changes nothing; the page then says block B was not possible and why, and does not substitute another governor silently. Keep the `PIN ok` lines.
5. **Block B: pinned.** At least 5 runs, same command line, same frame files, same binaries as block A. Record the clock context again.
6. **Restore.** `scripts/cpu-governor-pin.sh restore --state FILE` (a `run` restores itself from a trap). Check that the output holds `RESTORE ok`, that the governor read back equals the one recorded in step 1, and that the display unit is active again (the runner's `restore: ok` line and `systemctl is-active`). A board that fails any of these is reported as not restored, with the output.
7. **Frames 14-16 (RK3588).** Where the slow level of frames 14-16 is examined, the method of `docs/liftoff-board-nanopc-t6-2026-12-15-leads.md` §5 applies: uptime, boot id and build commit beside each run, plain and modeset runs kept apart, runs of both builds interleaved, and the group tables made by build and time window.
8. **Tables.** On the host, `scripts/liftoff-apply-timing.py` reads the run directories and writes the per-frame table: libliftoff `apply` median and spread over the N repeats, per run, then the median across runs for block A and block B separately, with the Rust `advise` and `Engine::plan+validate` medians in adjacent columns. Repeated-run medians are formed as in `3ec4792b:docs/liftoff-board-nanopc-t6-2026-12-14.md` §4 (median of an even count is the mean of the two middle values; a percentile is not given for fewer than 100 samples). Statistics are computed on the host only.
9. **Redaction and check.** Raw files go through `scripts/redact-board-log.sh` (the runner already does this for what it fetches; files made by hand are redacted by hand). Then run `scripts/check-no-board-secrets.sh -- PAGE RAW_DIR` on the page and the raw directory before committing. Where a timing-page lint exists on the tip, run it on the page too.

## 3. What a dated page contains

- Board, SoC, date, kernel, display-unit state before and after, driver build commit, frame file and variant, N, iterations, number of runs per block.
- The governor and clock lines of steps 1, 4, 5 and 6, quoted from the raw files, and the `RESTORE ok` line.
- The per-frame table of step 8 for block A and block B, every figure tagged `observed (<board>, <date>)`.
- A limits section naming what was not measured (§1) and, if it applies, that a block could not be run.
- A method section with the commands as run, citing this page.

## 4. Sources

- `scripts/liftoff-board-run-README.md`: runner, `--iterations`, verdict lines.
- `scripts/cpu-clock-context-README.md`, `scripts/cpu-governor-pin-README.md`: context and pin/restore lines.
- `docs/liftoff-board-nanopc-t6-2026-12-15-leads.md` §5: frames 14-16 method.
- `3ec4792b:docs/liftoff-board-nanopc-t6-2026-12-14.md` §4: repeated-run medians.
- `scripts/liftoff-frame-variant-README.md`, `scripts/redact-board-log.sh`, `scripts/check-no-board-secrets-README.md`.
