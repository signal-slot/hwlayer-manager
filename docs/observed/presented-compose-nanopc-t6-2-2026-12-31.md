# Presented composed frames on the second NanoPC-T6 (RK3588, VOP2), 2026-12-31

Second-unit check of [the first NanoPC-T6 page](presented-compose-nanopc-t6-2026-12-31.md) (plan #505, item
`present-t6-2`). Same harness binary, commands, lease, cores and governor. **This unit has no connected display output,
so no frame was presented**: every harness run was refused before its first commit. The bench reference needs no sink
and was run.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2026-12-31** (printed on the board in this session), **inferred** (a subtraction, ratio or statistic
over observed values), **read from source**, **not measured**. Host names, addresses and serial numbers are left out.

Outcome: not composed

## Result

- `HDMI-A-1` and `HDMI-A-2` are both `disconnected`, with an empty EDID and no modes, before and after the runs
  (observed 2026-12-31). The [2026-12-26 session on this unit](nanopc-t6-2-precompose-fill-multi-2026-12-26.md) found
  the same.
- All 10 composed runs, both control runs and the primary-only lease check exit 1 with 0 frames (observed 2026-12-31).
  The message is `no connected connector` from the lease route and `no connected output` from `--source master`.
- No lease was created and the planner was not reached. This says nothing about whether this unit composes, or about
  its flip timestamps: both are **not measured**.
- The bench blend, which presents nothing, takes 1.04 times (A76) and 1.03 times (A55) the first unit's time for the
  960x540 opaque `blend` path (inferred). See [Bench on both units](#bench-on-both-units).

## The two units

First unit: its page's steady-state medians of 5 run medians (inferred there from records observed 2026-12-31).

| metric | core | first unit | second unit | second / first |
| --- | --- | --- | --- | --- |
| Blend in a presented frame | A76 | 138.4 ms | not measured | not measured |
| | A55 | 112.6 ms | not measured | not measured |
| Commit call without the blend | A76 | 0.094 ms | not measured | not measured |
| | A55 | 0.156 ms | not measured | not measured |
| | control | 0.031 ms (whole commit call) | not measured | not measured |
| Commit start to flip | A76 | 147.4 ms | not measured | not measured |
| | A55 | 126.8 ms | not measured | not measured |
| | control | 15.7 ms | not measured | not measured |
| `flip_seq_diff` | A76 | 9 (6 to 11) | not measured | not measured |
| | A55 | 8 (every frame) | not measured | not measured |
| | control | 1 (every frame) | not measured | not measured |
| Late composed frames (more than 1 period) | both | every steady frame | not measured | not measured |
| Dropped frames | all | 0 | not measured (no frame) | not measured |

The first frame (modeset) of either kind of run is not measured here: no run reached a modeset.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Source | `82791bdd0369`, no code changed; `crates/`, `tools/` and `Cargo.lock` do not differ from the first page's `2a5b52387041` | read from source |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl; sha256 `712503b5b832f4a3d46f0ae00872bb39e187bd32d07a6f2b64273e98334318e1`, the same as the first page's binary | observed 2026-12-31 |
| Scripts on the board | `display-guard.sh`, `precompose-board-conditions.sh`, `precompose-bench-board-run.sh`; sha256 on the board (in `conditions.txt`) equal to the host's. They, the harness and a driver script were in one `mktemp -d` directory on the board's disk | observed 2026-12-31 |
| Board, kernel | NanoPC-T6 LTS (second unit), Armbian trixie, `6.18.65-current-rockchip64`. The first unit ran `6.18.55-current-rockchip64` | observed 2026-12-31 |
| Output | `/dev/dri/card0`; `HDMI-A-1` and `HDMI-A-2` disconnected. No mode, so no refresh period R for this unit | observed 2026-12-31 |
| Display clients | none: `display-guard.sh detect` printed nothing, `display-manager` inactive, no process held `card0`, `card1` or `renderD128`. Nothing was stopped, so nothing was restored. No plane was on a CRTC | observed 2026-12-31 |
| Governor | found `ondemand` on all three policies. `performance` was set on the policy of the core in use for each set, and `ondemand` restored after it | observed 2026-12-31 |
| Clock | snapshot before: cpu0 1800000 kHz, cpu4 600000 kHz; after: cpu0 1800000 kHz, cpu4 408000 kHz. During the bench, sampled once a second: cpu4 2400000 kHz in all 229 samples, cpu0 1800000 kHz in all 245. During the refused harness runs: not measured | observed 2026-12-31 |
| Temperature (7 SoC zones) | before 44.4 to 45.3 °C; A76 bench 43.5 to 45.3 °C; A55 bench 44.4 to 46.2 °C; after 45.3 to 46.2 °C | observed 2026-12-31 |
| Order (UTC) | A76 harness runs 19:33:59 (primary-only check, 5 composed, 2 control); A76 bench 19:34:00 to 19:37:55; A55 composed 19:37:55; A55 bench 19:37:56 to 19:42:02. Nothing overlapped | observed 2026-12-31 |

Commands, each under `taskset -c 4` (A76) or `taskset -c 0` (A55):

```sh
# composed, 5 runs per core
drm-harness --device /dev/dri/card0 --source kernel-lease --planes=57 --precompose --frame-records --frames 300 rotate
# primary-only check, once on the A76 core
drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
# control, 2 runs on the A76 core
drm-harness --device /dev/dri/card0 --source master --frame-records --frames 300 rotate
# bench reference, 3 runs per core, through precompose-bench-board-run.sh --cpu N --pin-governor --runs 3
drm-harness precompose-bench --device /dev/dri/card0 --output 1920x1080 --soc friendlyarm,nanopc-t6 --sizes 960x540 --paths blend,blend+sync,shadow-frame
```

The one change from the first page's commands is `--output 1920x1080` on the bench, which gives it the first unit's
output size where there is no connector to take it from (read from source: `output_size` in
`tools/drm-harness/src/precompose.rs`).

Raw files: [`presented-compose-nanopc-t6-2-2026-12-31/`](presented-compose-nanopc-t6-2-2026-12-31/).
`<set>-run<N>.log`, `control-run<N>.log` and `lease-primary-only.log` are the harness's complete output.
`bench-ref-run<N>.log` is the bench: runs 1 to 3 on the A76 core, 4 to 6 on the A55 core. `conditions.txt` has run
times, exit codes, connector states, snapshots, governor lines, sampler counts and the end state.

## Refusal output

The 10 composed logs are byte-identical; this is `a76-run1.log` (observed 2026-12-31):

```
harness version=0.1.0 scenario=rotate args="--device /dev/dri/card0 --source kernel-lease --planes=57 --precompose --frame-records --frames 300 rotate"
error scenario=rotate message="open /dev/dri/card0: no connected connector"
VERDICT rotate FAIL open /dev/dri/card0: no connected connector; precompose: no composition, the frames fit the planes
```

The other verdict lines (observed 2026-12-31):

```
control-run1: VERDICT rotate FAIL no connected output
control-run2: VERDICT rotate FAIL no connected output
lease-primary-only: VERDICT rotate FAIL open /dev/dri/card0: no connected connector; precompose: no composition, the frames fit the planes
```

The clause `the frames fit the planes` is the harness's text for a run without a composition; no frame reached the
planner here (inferred).

There is no `STAT` line to report. On each composed log `compose-latch-metrics.py --refresh-us 16666` exits 1 with
`no frame in the log`, and `presented-compose-summary.py` refuses the composed and the control logs with
`` 0 `output ... selected=yes` records `` (observed on the host, 2026-12-31). No metrics or summary file is committed.
16666 us is the first unit's R; it enters no figure here.

## Bench on both units

960x540 overlay on 1920x1080, opaque, 518400 covered pixels, 100 iterations per run, 3 runs per core on each unit,
`performance` governor. Per-run medians are observed 2026-12-31; medians over runs and ratios are inferred.

| core | bench path | second unit run medians ms | second unit ms | first unit ms | second / first |
| --- | --- | --- | --- | --- | --- |
| a76 | blend | 134.471, 135.674, 135.096 | 135.096 | 129.880 | 1.040 |
| a76 | blend+sync | 133.678, 131.068, 132.158 | 132.158 | 134.054 | 0.986 |
| a76 | shadow-frame-refresh | 2.297, 2.285, 2.270 | 2.285 | 2.256 | 1.013 |
| a76 | shadow-frame-blend | 40.702, 40.771, 40.846 | 40.771 | 39.739 | 1.026 |
| a76 | shadow-frame-copy | 0.571, 0.572, 0.577 | 0.572 | 0.599 | 0.955 |
| a76 | shadow-frame | 43.500, 43.545, 43.606 | 43.545 | 42.582 | 1.023 |
| a55 | blend | 112.063, 111.950, 111.651 | 111.950 | 108.942 | 1.028 |
| a55 | blend+sync | 112.532, 111.931, 111.676 | 111.931 | 108.970 | 1.027 |
| a55 | shadow-frame-refresh | 11.899, 11.908, 11.901 | 11.901 | 11.620 | 1.024 |
| a55 | shadow-frame-blend | 59.554, 59.542, 59.545 | 59.545 | 58.195 | 1.023 |
| a55 | shadow-frame-copy | 0.608, 0.613, 0.595 | 0.608 | 0.587 | 1.036 |
| a55 | shadow-frame | 72.117, 72.068, 72.087 | 72.087 | 70.403 | 1.024 |

- Over all 18 lines of the log (three source cases, six paths) the ratios run from 0.955 to 1.040 on the A76 core and
  from 0.982 to 1.071 on the A55 core (inferred).
- The A76 `blend` spread is on this unit too: run 1's iterations go from 101.2 to 168.0 ms (observed 2026-12-31).
- The difference cannot be put down to the unit alone: the kernel differs, the temperature was lower here, and no sink
  was scanning out during this unit's bench. None of the three effects is measured.
- `shadow-frame` is a bench figure only. A presented frame through a shadow is not measured: `DrmBlender` has none.

## End state

Read back after the runs (observed 2026-12-31, the `after` blocks of `conditions.txt`):

- Display clients as before: none. No plane on a CRTC and both HDMI connectors disconnected, as before.
- Governor `ondemand` on all three policies.
- The temporary directory was removed, and a later check found neither it nor a harness process (not in
  `conditions.txt`).
- Nothing installed, no module loaded (same module list before and after), no reboot, no connector forced, and no boot,
  udev or seat setting changed. The kernel log had 500 lines before and after.

## Not measured

- Every presented figure of this unit: blend, commit, commit to flip, `flip_seq_diff`, late and dropped frames, the
  modeset frame, the lease and the planner's answer.
- The picture: no sink and no KVM.
- What this check needs is a monitor, capture device or KVM on `HDMI-A-1` or `HDMI-A-2` of this unit.
