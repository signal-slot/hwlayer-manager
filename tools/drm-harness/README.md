# drm-harness

A minimal producer harness for `composition-drm` (SoW WP2, M1). It drives
the engine on one output of a real DRM device, on a descriptor that is DRM
master, a kernel DRM lease or a lease from AGL drm-lease-manager, with
buffers it allocates itself (dumb buffers; NV12 through a DMA-BUF export and
import) or that separate producer processes supply as DMA-BUFs, and prints
what happened as one-line records.

It is a board tool: `cargo test` only runs its unit tests (statistics,
record formatting, command line, and the two socket protocols over socket
pairs) and never opens a device. `scripts/vkms-harness-test.sh` runs it on
vkms in a throwaway QEMU VM (see [On vkms](#on-vkms)); that says nothing
about any hardware.

## Build

On the board's architecture, statically linked, with no cross C toolchain, use
the repository's script (it prints the executable paths on stdout):

```sh
scripts/cross-aarch64.sh        # probe example + drm-harness, no arguments
# or only the harness, as CI does:
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
# target/aarch64-unknown-linux-musl/release/drm-harness
```

If the active Rust cannot provide the musl target or a linker, the script
falls back to a private rustup in a cache directory,
`${HWLAYER_XBUILD_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/hwlayer-manager/xbuild}`
(a few hundred MB, first run needs network). Remove that directory to clear
it. Details: `scripts/cross-aarch64-README.md`. A bare `cargo build` is not
the recipe.

Copy the binary to the board (for example to `/tmp`) and run it as root.
Nothing else may be DRM master of the device: stop the compositor that owns
it first, or the harness stops with `not DRM master`.

## Usage

```
drm-harness [OPTIONS] <SCENARIO>
```

| Scenario       | What it does |
|----------------|--------------|
| `combos`       | Builds layer combinations (1 to N layers, one more than the output has planes, plane alpha, blend modes, up/downscaling, rotation, off-screen, NV12, an unsupported format) and reports for each whether the planner refuses it (with its reason) or whether atomic `TEST_ONLY` accepts or refuses it. Nothing is committed. |
| `two-planes`   | A full-screen buffer and a half-size buffer, allocated separately, overlapping, on two planes through `Engine::validate` and `Engine::commit`. Prints the layer → plane assignment and holds the picture. |
| `zorder-alpha` | Two overlapping rectangles (red, green): red over green, green over red, red at 50 % plane alpha, then a red buffer whose right half has 50 % premultiplied pixel alpha. Each step is labelled, says what should be seen, and is held. |
| `move`         | Moves the top plane across the screen for `--frames` frames over a checkerboard bottom buffer that is never redrawn: per-frame plane ids, the bottom buffer's checksum before and after, and that it is never released. |
| `rotate`       | `--buffers` buffers per plane on two planes for `--frames` frames. A buffer is redrawn only once the engine reported it `Released`; the harness checks Submitted → Latched → Released for every buffer and counts dropped frames, missed vblanks and violations. Measures submit → latch latency, frame interval, validate and commit time, CPU and memory. |
| `revoke`       | `--source kernel-lease` only. Rotates `--buffers` buffers per plane on two planes for `--frames` frames (default 60), then the in-process lessor revokes the lease between two frames. Checks that the next frame fails with `DeviceLost`, that a second one fails with `UnknownOutput` for the lost output (the backend reports no outputs once the loss is applied), that `DeviceLost` is reported exactly once, that the two buffers on screen are released exactly once and nothing else, that no buffer stays submitted or scanning, and that no output or plane is reported afterwards (as `leased_output_exposes_only_leased_planes_and_reports_revocation` in `crates/composition-drm/tests/vkms.rs`). |
| `modeset`      | Commits the `two-planes` picture on the connector's current mode for 1 s, then switches to the first other mode of the connector's list (differing in size or refresh, progressive, each size and refresh once) that atomic `TEST_ONLY` accepts. The switch is the harness's own blocking `ALLOW_MODESET` commit on the same descriptor: the new mode, a black buffer of the new size on the primary plane, the CRTC's other planes off. A new engine on that descriptor then finds the new size, plans for it and commits for `--seconds`. Then the same kind of commit puts the original mode back, and the CRTC's mode is read to check it. BLOCKED when the connector offers only one mode (no other progressive one). Not run by `all`. |
| `recovery`     | Display recovery without a lease (row A6). Commits the `two-planes` picture for `--seconds`, then loses the display while the engine commits (`--loss`). `master` (default): the engine's descriptor drops DRM master, and a second descriptor on the same node takes master and turns the CRTC off (`ACTIVE=0`), as a compositor taking the display would. `disable`: the CRTC is turned off with a commit on the engine's own descriptor, which stays master. Then one frame is offered; the engine must report the loss within 2 s: an error from `validate` or `commit`, or a `DeviceLost`, `LatchTimeout` (the engine's latch timeout is set to 500 ms and the harness passes the time with `advance_time`) or `Dropped` event. A latch, or nothing, fails. With `master`, the second descriptor is closed, master is taken back and a second frame is offered on the same engine (the CRTC is still off); only a silent stall fails there. No buffer of the old engine may then be `Submitted` or `Scanning`, except, when the loss was reported as an error or a `LatchTimeout` (by the engine's contract a failed `validate` or `commit` changes no buffer state), the buffers of the last frame that latched, which stay on the planes while the CRTC is off and go with the engine; after `DeviceLost` none may stay busy. The old engine and its descriptor are dropped, a new engine run opens the device again (its first commit is a modeset, which turns the CRTC on) and commits a different picture (green, yellow rectangle) for `--seconds`; at least one commit must latch, and the CRTC must be on at the end (if it is not, the harness turns it back on with the original mode). `--loss master` needs `--source master`. Not run by `all`. |
| `all`          | All of the above but `modeset` and `recovery`, in that order; `revoke` only with `--source kernel-lease`. |
| `fence-hold`   | F1 of `docs/fences/imx95-board-check-design.md` §4. Frame A (red rectangle over green, unfenced) is presented, then frame B (blue over yellow) is handed with an unsignalled fence through the readiness API (`Engine::finish_write_pending` with the token of `DrmBackend::import_fence`) and committed. The fence stays unsignalled for `--hold-ms`; `step` records with `t_ns` mark the start and end of the hold for the camera. B must not latch and A's buffers must not be released meanwhile. Then the fence is signalled. Not run by `all`. See [In-fence scenarios](#in-fence-scenarios). |
| `fence-signal` | F2. `--repeats` times: frame A, fenced frame B, 100 ms pending, signal. Each B must latch after its signal, then A's buffers be released; `latched + dropped = submitted`. Prints the signal-to-presented latency per repetition and its minimum, median and maximum (reported, not judged). Not run by `all`. |
| `fence-error`  | F3a, a fence that signals with an error. Only `--fence-source panthor` (the GPU group is destroyed while the fence's wait job waits, which ends the fence with an error) and `--fence-source v3d` (the job's control list is made to spin, the kernel's hang check resets the GPU and ends the fence with `ECANCELED`) can make one; then frame A is shown, frame B is committed with that fence, and B must not be shown and A's buffers must not be released. Neither `sw_sync`, `vgem`, `kbase-kcpu`, `pvr-sw` nor `galcore` can signal an error, so with any of them it is BLOCKED `no fence source that can signal an error`, and `no fence source` without a source. It is never faked by closing a descriptor. Not run by `all`. |
| `fence-badfd`  | F3b, needs no fence source. With frame A shown: frame B's buffers with a token whose descriptor is a memfd (not a `sync_file`) through the engine (`validate` must refuse it), then `IN_FENCE_FD` = -2 and = a closed descriptor number through an atomic `TEST_ONLY` request that sets only that property on a plane A uses. All three must be refused, frame A must stay, and B's buffers must then show unfenced. Not run by `all`. |
| `fence-timeout`| F4. Twice, with the engine's latch timeout (`Engine::set_latch_timeout`) below and then above `--hold-ms`: frame A, fenced frame B held `--hold-ms`, signal. Records whether `latch_timeout` was reported during the hold (a result, not a failure), and fails if B was dropped, did not latch after the signal, or a second `latch_timeout` came after it. Not run by `all`. |
| `precompose-fill` | The stopped-producer row of CPU pre-composition; implies `--precompose`. See [Stopped producer and two compositions](#stopped-producer-and-two-compositions-cpu-pre-composition). Not run by `all`. |
| `fences`       | The five fence scenarios in the order above on one engine session, then `SUMMARY`. Not run by `all`. |
| `readiness-latch` | F5 of `docs/fences/readiness-latch-design.md`: the engine's readiness timeout R (`Engine::set_readiness_timeout`) against its latch timeout L on a commit the display holds on a fence. Three cases, each with fresh frames A and B, B fenced and held `--hold-ms` H, then signalled: `below-latch` (R < L < H), `above-latch` (L < R < H), `above-hold` (R > H). L is the first `--latch-timeout-ms` value (default H/2), R comes from `--readiness-timeout-ms`. Prints the `FENCE-SOURCE` line as F1-F4, one `readiness_latch` record per case (the note's §9 fields: ticks and times of `finish_write_pending`, the submission, `LatchTimeout`, the drop, the signal, `Presented` or `UnexpectedLatch`, the kernel flip; `latch_timeout_reported`, `dropped`, `latched_after_signal`, `kernel_flip`) and one `VERDICT readiness-latch-<case> PASS\|FAIL\|BLOCKED <reason>` per case, judged by the note's §8 (PASS means the board did what the note reads from source, not that it is right). BLOCKED without a source, over the source's hold limit, when (H, L, R) breaks a §7 margin (nothing committed), when the fence had ended before the signal, and when the previous case's commit is still held. Runs by name only: not in `fences`, not run by `all`. |

| Option | Default | |
|--------|---------|---|
| `--device <PATH>` | `/dev/dri/card0` | device node to open |
| `--connector <NAME>` | first connected | connector name or prefix, e.g. `LVDS` |
| `--profile generic\|imx95` | `generic` | `DriverProfile` handed to the backend |
| `--seconds <N>` | 5 | how long each picture is held for a camera (in `revoke`: the screen after the revocation; in `modeset`: the commits after the switch; in `recovery`: the commits before the loss, and again those of the new run); at most 86400 |
| `--loss master\|disable` | `master` | how `recovery` loses the display, see the table above |
| `--frames <N>` | 240 (`move`), 600 (`rotate`) | frame count |
| `--buffers <K>` | 3 | buffers per plane in `rotate` and `revoke` (3 to 16) |
| `--source master\|kernel-lease\|dlm` | `master` | where the descriptor comes from, see [Sources](#sources) |
| `--planes <IDS>` | every overlay of the CRTC | `kernel-lease`: overlay plane ids to lease, comma-separated |
| `--lease <NAME>` | | `dlm`: lease name; the socket is `<dir>/<NAME>` |
| `--dlm-dir <DIR>` | `$DLM_RUNTIME_PATH`, else `/var/run/drm-lease-manager` | `dlm`: socket directory |
| `--producers local\|external` | `local` | who allocates and draws the buffers, see [Producers](#producers) |
| `--max-compositions 1\|2` | 1 | with `--precompose` or `precompose-fill` only: how many compositions the engine may plan for one frame (`Engine::set_max_compositions`); with 2 the `VERDICT` reason adds the per-frame counts. See [Stopped producer and two compositions](#stopped-producer-and-two-compositions-cpu-pre-composition) |
| `--blend-mode in-place\|direct\|shadow-s1\|shadow-s3` | in place, nothing added | with `--precompose` only (not `precompose-fill`), for measurements: how the blender writes a composed frame, see [Blend mode](#blend-mode) |
| `--trace <FILE>` | off | write the engine's structured trace to FILE, see [Trace](#trace) |
| `--frame-records` | off | `rotate` only: print one `frame_times` record per committed frame, see [Frame records](#frame-records) |
| `--overlay opaque\|premultiplied` | `opaque` | `rotate` only, with or without `--precompose`; refused with any other scenario (also `all`) and with `--producers external`: what the top layer is, see [Rotate overlay](#rotate-overlay) |
| `--fence-source auto\|sw_sync\|vgem\|panthor\|v3d\|kbase-kcpu\|pvr-sw\|galcore\|none` | `auto` | fence scenarios: where fences come from, see [In-fence scenarios](#in-fence-scenarios) |
| `--hold-ms <N>` | 5000 | `fence-hold`, `fence-timeout`: how long the fence stays unsignalled (1 to 86400000) |
| `--repeats <N>` | 20 | `fence-signal`: repetitions (1 to 1000) |
| `--hold-after-signal-ms <N>` | 0 (off) | `fence-hold`: after the signal and the flip, keep frame B on screen N ms, then tear down. Adds `step` records `label=fence-hold-frame-b-shown` (B latched) and `label=fence-hold-frame-b-hold-end`; `scripts/fence-step-snap.sh -l 'fence-hold-frame-b-shown=1.5'` can trigger a KVM still on the first. Without it neither record is printed |
| `--latch-timeout-ms <BELOW>[,<ABOVE>]` | hold/2, hold*2 | `fence-timeout`: the engine's latch timeout of its first run (below `--hold-ms`) and second run (above it); `,<ABOVE>` alone sets only the second. `readiness-latch`: its L is the first value |
| `--frame-layers 1\|2` | 2 | `fence-hold`, `fence-signal`, `fence-timeout` (also in `fences`): layers per frame. 2 is the `two-planes` geometry. 1 draws the same picture into one full-screen buffer on the primary plane, which carries the `IN_FENCE_FD`, for outputs with one plane per CRTC; see [One-layer frames](#one-layer-frames). Refused with any other scenario |
| `--readiness-timeout-ms <A>[,<B>[,<C>]]` | (L+500)/2, hold-1000, hold+2000 | `readiness-latch`: the engine's readiness timeout of `below-latch`, `above-latch`, `above-hold`; an empty part keeps its default. R < L, L < R < hold and R > hold, else exit 2. The default `above-hold` value is lowered to the note's bound for the source (4500 for `panthor`, the hold limit for `v3d` and `kbase-kcpu`), never below hold+1000. The used values are printed in a `readiness_latch_params` record |

Example for a camera run on the LVDS panel:

```sh
/tmp/drm-harness --connector LVDS --profile imx95 --seconds 10 all | tee /tmp/harness.log
```

## Trace

`--trace FILE` (any scenario) attaches the `composition-trace` sink to every
engine of the run: FILE gets the `hdr` line (`src=linux`,
`clock=monotonic_ns`, `at_unit=ms`) and one `CETRACE` line per engine event,
in the format of `docs/trace-format.md`. One sink serves all sessions of the
run (`all`, the engine reopened by `modeset`), so `seq` counts across them.
Lines are written when 64 KiB are buffered, before each scenario, and at exit,
also after SIGTERM or SIGINT (a stop ends the scenarios normally); SIGKILL
loses what was not yet written. The output gains one last record,
`trace lines=<N> failed=<M>` (lines handed to the sink; formatting or write
failures); without `--trace` the output is unchanged and the engine prepares
no trace entry. The file is created at start; if it cannot be, the harness
exits 2.

`drm-harness trace-check FILE` parses FILE strictly (a harness log holding
trace lines works too: lines not starting with `CETRACE` are ignored) and
prints `TRACE <type> <count>` lines in a fixed order, zeros included: `lines`
(trace lines), `hdr`, `check`, `validate`, `commit` (all), `commit_ok`,
`commit_err`, `latched`, `released`, `dropped`, `dropped_replaced`,
`dropped_device_lost`, `latch_timeout`, `device_lost`, `caps_changed`. Exit 1
with the line number and reason (nothing is counted around a bad line) for a
malformed line or a file without trace lines, 2 if it cannot be read.
`scripts/board-scenarios.sh --trace` uses both.

## Rotate overlay

`rotate` draws a full-screen layer 0 (XRGB8888) and a half-size layer 1 on
top of it. `--overlay` selects what layer 1 is:

| `--overlay` | Format | Fill | Bar | Layer blend mode |
|-------------|--------|------|-----|------------------|
| `opaque` | XRGB8888 | the palette's red | white | `Opaque` |
| `premultiplied` | ARGB8888 | the palette's `red_half_premultiplied` (50 % premultiplied red) | opaque white | `Premultiplied` |

With `premultiplied` every pixel of layer 1 is covered, so a composed frame
blends it over the whole rectangle; this corresponds to the `premul100` kind
of `precompose-bench`. Layer 0 and the redraw rules are the same for both.

When the option is given, with either value, the `step` record of `rotate` has
one more, last field, `overlay=opaque` or `overlay=premultiplied`. Without the
option the layers, pixels and output lines are those of `opaque` and there is
no such field.

## Blend mode

`--blend-mode` is for measurements. It selects the strategy of the
`--precompose` blender (`DrmBlender::set_strategy`). A CPU blend is not
hardware composition, and no figure from these runs counts toward M1, M2 or M3.
It needs `--precompose`; `precompose-fill` implies that option but refuses
this one.

| `--blend-mode` | Blender strategy | Heap (`W`x`H` output) |
|----------------|------------------|-----------------------|
| `in-place` | blend in the destination's mapping (the default) | 0 |
| `direct` | write opaque operations without reading the destination; the others in place | 0 |
| `shadow-s1` | blend in a heap shadow, sources read from their mappings | `4*W*H` |
| `shadow-s3` | the same, each blended source copied to heap first | `8*W*H` |

The shadow holds the whole output, and is allocated again at the new size
after a mode change. With the option:

- one record per run, when the first blender is made:
  `blend_mode mode=<mode> shadow_pixels=<W*H or 0> heap_bytes=<bytes>`;
- every `compose` record ends with `mode=<mode> path=<path>`. `path` is what
  the blender did: `in-place`, `direct`, `shadow-s1` or `shadow-s3`, several
  joined with `+`, or `-` if the engine did not blend or the blend reported no
  path;
- the `VERDICT` note of a run with composed frames is `composed N (...); blend
  mode <mode> (<path> <frames>[, <path> <frames>])`, counting committed frames.

`path` can differ from the mode. An opaque layer needs no shadow, so a shadow
mode shows `direct` for it; `rotate` exercises the shadow only with
`--overlay premultiplied`. `direct` shows `in-place` for a layer that reads
the destination. `blend_us` is the whole blend call in every mode.

## Frame records

`--frame-records` (`rotate` only, with or without `--precompose`; refused with
any other scenario) prints one record per committed frame, after the wait for
its latch:

```text
frame_times step=rotate submission=<n> commit_start_ns=<ns> commit_us=<us>
  flip_clock=monotonic|other|unknown flip_ns=<ns>|- flip_sequence=<n>|- latency_us=<us>|-
```

(one line). Without the flag no `frame_times` record is printed and the output
is unchanged.

| Field | Contents | Clock |
|-------|----------|-------|
| `step` | always `rotate` | none |
| `submission` | the submission id of the commit | none |
| `commit_start_ns` | read just before the commit call, ns | `CLOCK_MONOTONIC` |
| `commit_us` | duration of the commit call; with `--precompose` it includes the CPU blend (and printing the `compose` record) | Rust `Instant`, a duration (`CLOCK_MONOTONIC` on Linux) |
| `flip_clock` | the clock of the kernel's flip timestamps, from `DRM_CAP_TIMESTAMP_MONOTONIC`, asked once per run: `monotonic`, `other` (the capability is 0) or `unknown` (the query failed) | none |
| `flip_ns` | the timestamp of this submission's page-flip event, ns (µs resolution); `-` without that event or unless `flip_clock=monotonic` | `CLOCK_MONOTONIC` |
| `flip_sequence` | the vertical blank counter in that event, 32 bits; `-` without the event | none, a count |
| `latency_us` | from just before the commit call to the harness seeing the latch, as in `commit` records; `-` if not latched | Rust `Instant`, a duration |

A frame that is dropped, lost with the device or not latched within 1 s ends
`rotate`, and still gets its record, with `-` for what is missing. A failed
commit gets no record, and neither does the last frame of a run that a stop
signal, an `--early-release` error or a failed event read ends before its latch
is seen.

For the blend and commit-to-flip times of composed frames:

```sh
drm-harness ... --precompose --frame-records --frames N rotate > run.log
python3 -I scripts/compose-latch-metrics.py [--refresh-us N] run.log
```

`--refresh-us N` is the refresh period, `1000000000 / refresh_mhz` of the
`output` record. The script computes `commit_to_flip_us` (`flip_ns` minus
`commit_start_ns`) and `flip_seq_diff` (`flip_sequence` minus that of the
previous submission); see
[`scripts/compose-latch-metrics-README.md`](../../scripts/compose-latch-metrics-README.md).
A CPU blend is not hardware composition, and none of these figures counts
toward M1, M2 or M3.

Limits (read from source):

- The output must be one where the planner has to compose. On an output with
  enough planes the `frame_times` records are still printed, but the script has
  no composed frame to report.
- The first frame includes the modeset. Neither the records nor the script
  remove it (the `rotate_result` latency and interval statistics still leave it
  out).
- `commit_to_flip_us` includes the blend. A driver with precise vertical blank
  timestamps reports the end of the vertical blank, so it can be larger than
  the script's `latched_us` (from `latency_us`).
- A driver without a vertical blank counter reports sequence 0 for every flip;
  `flip_seq_diff` is then `n/a`, with an `NA` line.
- Board runs with the flag were made on 2026-12-31 on the Raspberry Pi 5,
  NanoPC-T6, OK3572-C, SL1680, STM32MP257F-DK and reTerminal CM4; see
  [`docs/precomposition-presented-frames.md`](../../docs/precomposition-presented-frames.md).

## Rows, exit codes and a board run

Everything in this section was read from source (`src/main.rs`,
`scenarios.rs`, `session.rs`, `recovery.rs`, `scripts/board-scenarios.sh`,
`scripts/display-guard.sh`, the `--help` text) unless it says otherwise. It
makes no claim about any hardware; results of board runs are in dated files
under `docs/`, not here.

Which scenario each row of `docs/board-scenarios.md` runs (read from source,
`scripts/board-scenarios.sh`):

| Row | Scenario and options |
|-----|----------------------|
| A1 startup | `two-planes --source master`, then `--source kernel-lease` |
| A2 steady state | `rotate` |
| A3 stop/restart | `two-planes` held long, stopped with SIGTERM, separately SIGKILL; then A1's master check again |
| A4 lease loss | `revoke --source kernel-lease` |
| A5 modeset | `modeset --source master` |
| A6 display recovery | `recovery --source master`, `--loss master` or `disable` |

`combos`, `move` and `zorder-alpha` have no row; `all` runs `combos`,
`two-planes`, `zorder-alpha`, `move`, `rotate` and (with `--source
kernel-lease`) `revoke`, not `modeset` or `recovery`.

Exit codes (read from source, `src/main.rs`):

| Code | Meaning |
|------|---------|
| 0 | every scenario that ran passed (also `--help`, `trace-check` with a good file, `lessor` and `producer` ending normally) |
| 1 | a scenario failed (a `FAIL` verdict, also after SIGTERM or SIGINT before the checks were made); also `trace-check` on a malformed line or a file without trace lines, and an error in `lessor` or `producer` |
| 2 | command line error (usage on stderr), a `--trace` file that cannot be created, or a `trace-check` file that cannot be read |
| 3 | no scenario failed but one was `BLOCKED` |

SIGKILL cannot be handled: no `resources`, `VERDICT` or trace flush follows
it. With SIGTERM or SIGINT the harness ends the run as described under
[Output](#output).

Trace format and parser: the line format is `docs/trace-format.md`; the
formatter and strict parser are the crate `crates/composition-trace`, which
`--trace` and `trace-check` use (read from source). The events themselves are
`TraceEvent` and `DropReason` in `crates/composition-core/src/trace.rs`.

Running on a board (the documented recipe, read from source, not a result):

1. Build for aarch64 as in [Build](#build) with `scripts/cross-aarch64.sh`.
2. Copy the binary to the board's `/tmp` and keep everything the run writes
   there too: the trace file (`--trace /tmp/trace.log`), the output
   (`| tee /tmp/harness.log`) and the display-guard state file.
3. If a display manager or compositor is active, stop it only for the run
   with `scripts/display-guard.sh` (copy it to `/tmp`; it is POSIX `sh`):
   `sh /tmp/display-guard.sh stop /tmp/dg.state`, run the harness as root,
   then `sh /tmp/display-guard.sh restore /tmp/dg.state`, which starts the
   recorded units again and exits 0 only if each is active. `detect` lists
   the active units without stopping any. The helper never touches DRM, udev
   or seat configuration.
4. Run a scenario, for example
   `/tmp/drm-harness --trace /tmp/trace.log --seconds 10 two-planes`, check
   the `VERDICT` line and the exit code, then run
   `/tmp/drm-harness trace-check /tmp/trace.log`.
   `scripts/board-scenarios.sh` does this for rows A1 to A6.

## Output

Every line is `kind key=value ...`; values with spaces are double-quoted.
The main kinds:

- `session`, `output`, `plane`, `resource_group`: device, driver, master
  state, connectors with mode, resolution and refresh, and the planes as the
  engine sees them (after the profile).
- `step`: a labelled picture and what should be visible; `hold`: it stays
  for `seconds`.
- `assign`, `plan`: the plane assignment of a commit (layer, buffer, plane
  id and kind, zpos, alpha, blend, source and destination).
- `commit`: validate time, commit time and latency of one commit.
- `frame` (`move`), `combo` (`combos`), `progress`, `violation`,
  `move_result`, `combos_result`, `rotate_result`.
- `modeset`: `connector_modes` (the connector's list, `WxH@Hz`),
  `mode_candidate` (a mode tried with `TEST_ONLY`), `modeset step=switch` and
  `step=restore` (the harness's commit, its time, result and the CRTC's mode
  afterwards), `replan` (the size the new engine reports), `commit` records
  with `step=modeset-before` and `step=modeset-after`, and `modeset_result`
  (`from`, `to`, commits and latches before and after, `restored`).
- `recovery`: `hold` and `commit` records with `step=recovery-before` and
  `step=recovery-after`, `before_loss` (the buffers on screen), `loss`
  (`method`, `result`, whether the CRTC is still active), `loss_attempt`
  per frame offered after the loss (`report` is `error:<text>`,
  `event:<name>`, `latched` or `silent`; `after_ms`; the backend's failure
  log, `device_lost`, `pending_latch`, the events), `master_back`,
  `buffers_after_loss` (each buffer's state, `busy`), and `recovery_result`
  (`first`, `first_ms`, `reported`, `second`, `still_busy`, `last_shown`,
  `not_released`, `master_back`, `relatched`, `crtc_active_end`).
- `resources`: wall time, user and system CPU time, CPU %, RSS and peak RSS
  (`VmHWM`) for the scenario.
- `VERDICT <scenario> PASS|FAIL|BLOCKED <reason>` ends every scenario; `all`
  adds `SUMMARY passed=.. failed=.. blocked=..`. BLOCKED means the scenario
  could not run here (`modeset` on a connector with one mode); it is never a
  pass. The exit status is 0 only if all passed, 1 if one failed, 3 if none
  failed but one was BLOCKED.
- SIGTERM and SIGINT stop the run instead of killing it, so that it still
  prints `resources` and `VERDICT` (the session ends, so the buffers are
  released). A stop never turns a failure into a pass:
  - `modeset` puts the original mode back before it ends, also on a stop.
  - `recovery` stopped before the loss is a cut-off. Once the display is
    lost, the CRTC is on again before the run ends: turned on by the new
    run, or, if a stop came before its first commit (also a cut-off), by
    the harness.
  - A stop during a hold (`two-planes`, `zorder-alpha`, `revoke`, after their
    checks; `modeset` once a commit latched on the second mode) ends the hold; the verdict is what the checks found, with
    `stopped by SIGTERM or SIGINT during the hold, buffers released` added
    to the reason. A PASS exits 0, a FAIL exits 1.
  - A stop before the checks were made is `FAIL ... stopped by SIGTERM or
    SIGINT before the checks were made`, exit 1.
  - Either way no further scenario runs; `all` prints `SUMMARY` for those
    that did, and exits non-zero if any of them failed.

Measurement notes:

- Latency runs from just before `Engine::commit` to the moment the harness
  sees the `Presented` event; the kernel's vblank timestamp is not available
  through `composition-drm`, so wake-up time is included.
- The harness waits for each frame's latch before drawing the next one, so a
  missed vblank in `rotate` or `move` may be the harness's own drawing and
  validation time, not the display's.
- The first frame of `rotate` includes the modeset and is left out of the
  latency and interval statistics (`warmup_frames=1`).

Pictures that are opaque are drawn in `XRGB8888` with the default
`BlendMode::Opaque`, so they need no blending and fit planes without a
`pixel blend mode` property (KMS blends those as premultiplied). Only the
layers that test pixel alpha or a blend mode (`pixel-alpha-premultiplied`,
the `argb-opaque` and `blend-*` combos) use `ARGB8888`.

## Sources

The descriptor comes from `src/source.rs` (`Source::open`); everything after
that works on the descriptor alone.

- `--source master` (default): the device node, made DRM master. Nothing
  else may be master: stop the compositor first.
- `--source kernel-lease`: an in-process lessor (`src/lease.rs`) opens the
  device node, becomes DRM master and leases, with
  `DRM_IOCTL_MODE_CREATE_LEASE` (the `drm` crate's `create_lease`), the
  chosen connector, the CRTC `DrmBackend` would pair with it, that CRTC's
  primary plane and the overlay planes (`--planes`, default every overlay
  whose `possible_crtcs` includes the CRTC; cursor planes are not leased).
  The engine gets only the lease descriptor (`DrmBackend::from_fd`). The
  `lease` record lists the lessee id and the leased object ids; the `plane`
  records are the planes the engine sees; `lease_check` compares the two and
  the session fails if the engine sees a plane outside the lease.
- `--source dlm --lease <NAME> [--dlm-dir <DIR>]`: a minimal client of AGL
  drm-lease-manager's `libdlmclient` protocol (`src/wire.rs`, read from
  drm-lease-manager at commit `68c48758c46d`, described in
  `docs/dlm-aarch64.md`): `SOCK_SEQPACKET` socket `<dir>/<NAME>`, a 4-byte
  `DLM_GET_LEASE` request, a 1-byte reply carrying the lease descriptor as
  `SCM_RIGHTS`; a closed connection is a refusal. The lease is released
  (`DLM_RELEASE_LEASE`) when the session ends. The `revoke` scenario does
  not apply: the lease manager, not the harness, is the lessor.

### `drm-harness lessor`

A small leaser in a separate process, speaking the same protocol, so that
`--source dlm` can be used without drm-lease-manager and the lease
descriptor crosses a process boundary:

```sh
mkdir -p /tmp/dlm
/tmp/drm-harness lessor --lease lvds --dlm-dir /tmp/dlm --connector LVDS &
/tmp/drm-harness --source dlm --lease lvds --dlm-dir /tmp/dlm --profile imx95 all
```

Each client that asks gets a fresh kernel lease, revoked when the client
releases it or disconnects; one lease at a time. `--once` exits after the
first client. A client that closes its lease descriptor before it
disconnects (as the harness does) has already ended the lease: the kernel
destroys it with the lessee's last descriptor, and the lessor records
`lease_ended` instead of `lease_revoked`.

## Producers

With `--producers external` (`src/producer.rs`) the buffers come from
separate processes: one `drm-harness producer` per layer, spawned by the
harness, its `SOCK_SEQPACKET` socket on standard input. A producer opens
`--device` and gives up DRM master if it got it, allocates its own dumb
buffers, draws them (the scenarios describe pictures as drawing steps that
travel over the socket), exports them as PRIME DMA-BUF descriptors and sends
them with size, format, modifier, offset and pitch. The harness imports
them with `DrmBackend::import_dmabuf`.

A buffer the producer sent is lent to the harness. When the engine reports
it `Released`, the harness passes that on (`Released` message) and only
then asks the producer to redraw it; a producer refuses to draw into a lent
buffer, and a scenario fails if any producer refused a request or did not
exit cleanly (`producer_exit`, `producers` records). A buffer that was drawn
but never shown is handed back before it is redrawn (`returned_unshown`).

`Released` carries the buffer's release fence (`SCM_RIGHTS`) when the
backend has one: `DrmBackend::take_release_fence`, the `OUT_FENCE_PTR`
`sync_file` of the commit that took the buffer off screen
(`docs/fences/out-fence-request.md` §7). The producer prints a
`release_fence buffer=<id> signalled_on_receipt=yes|no` line, keeps the
fence and, before it next draws into the buffer, waits until it is readable
(at most 1 s, `release_fence_wait buffer=<id> signalled=yes|no wait_us=<N>`);
a fence still unsignalled then is a refusal and fails the scenario. Taken at
`Released` the fence has signalled already, so this checks the handoff and
costs no time. The `producers` record counts them as
`release_fences_passed_on`. Without `OUT_FENCE_PTR` on the CRTC no fence is
sent and nothing changes. Host-tested (`producer.rs` tests); not run on a
device.
The bottom buffer of `move` is checksummed by its producer. NV12 and
non-32-bit buffers of `combos` stay with the harness. The wire format is in
the module documentation of `src/producer.rs`.

Every scenario runs with every source and both producer modes, except
`revoke`, which needs `--source kernel-lease`, and `recovery --loss master`,
which needs `--source master`.

## Stopped producer and two compositions (CPU pre-composition)

Two follow-ups of `docs/precomposition-design.md` §10, in
`src/precompose_rows.rs`. Both are **CPU pre-composition, not hardware
composition**: a filled or composed frame is a framebuffer the CPU wrote,
and no run of them counts toward M1, M2 or M3.

- `--max-compositions 2` (with `--precompose`, or with `precompose-fill`):
  the session calls `Engine::set_max_compositions(2)`
  (`docs/precomposition-q10-multi.md`), on its first engine and on one it
  reopens. The `VERDICT` reason then ends with `max-compositions 2: 1
  composition in A frames, 2 in B frames` (or `no frame composed`), counted
  over the committed composed frames of the scenario. Rows A1-A6 and
  `precompose-fill` have a single engine-writable layer (layer 0), so B is
  0 there: a second composition needs a second destination, which none of
  these frames has. The `compose` record still names the first composition
  of a plan only. `--max-compositions 1` is the default and adds no note.
- `precompose-fill` (`docs/precomposition-q10-stopped-producer.md` §5):
  the producer of the bottom layer *D* presents one frame (blue, white
  edge) with an overlay (red, yellow edge), then stops. For `--frames`
  frames (default 120) the engine fills one of two alternating
  engine-writable spares from a registered background (green, white edge;
  never blended into) with `Engine::fill_buffer`, the overlay is redrawn
  with a white band that moves 8 pixels a frame, and the frame is presented
  with the spare as *D*. Records: `fill spare= background= pixels= fill_us=
  result=` per fill, `commit step=precompose-fill-live` for the producer's
  frame and `commit step=precompose-fill ... compositions=N` per frame, a
  `producer_stopped` record, and a closing `precompose-fill frames= fills=
  fill_pixels= composed= compositions= planes_last=` record before the hold.
  It fails if a fill fails or writes other than the spare's pixel count, if
  a filled spare is still marked blended, if a frame does not present, or if
  a composed frame is not layer 1 into layer 0 with layer 0 alone on a
  plane. The `VERDICT` reason: `stopped producer: F frames from filled
  spares S1,S2 (background G); fills F (P pixels); composed C frames (K
  compositions)`, then the `--precompose` note (`composed N (...)` counts
  the producer's frame too). On an output with enough planes nothing is
  composed and the spare is shown on its own plane; to force one plane use
  `--source kernel-lease --planes=` (the lease then holds the primary
  plane only). External producers and `--provoke` are refused.

`scripts/board-scenarios.sh` passes both through (`--max-compositions N`,
`--precompose-fill`, `--fill-frames N`); see
`scripts/board-scenarios-README.md`.

## precompose-bench: mapping cost and direct copy

`drm-harness precompose-bench` times the CPU pre-composition blend
(`docs/precomposition-design.md` §9). It commits nothing and needs no DRM
master; its timings are never a display result and count toward no milestone.
`--help` describes every path, `scripts/precompose-bench-summary-README.md` the
output format. The default run is `blend,blend+sync,heap,shadow`; every other
path is opt-in with `--paths`. Three of those are for the figures `M` and `K` of
`docs/drm-blender-shadow-options.md` §11:

```
drm-harness precompose-bench --paths map,direct,direct-heapsrc
```

| `--paths` | Lines, in order | Contents |
|-----------|-----------------|----------|
| `map` | `map-unmap`, `map-touch`, `map` | Per iteration: map the base, map the overlay, touch both, unmap the overlay, unmap the base, with the `drm` crate call and in the order of `DrmBlender`. `map-unmap` is the two maps plus the two unmaps (`M`). `map-touch` is one word read in each page of the overlay's pixels and one word written in each page of its rectangle in the base, so the page faults plus these accesses. `map` is all of it. All three kinds; `covered=` is the pixels of the rectangle, nothing is blended. |
| `direct` | `direct` | `source \| 0xFF000000` written row by row from the mapped overlay over its rectangle in the mapped base, the destination never loaded (`K`). Mapped once outside the timing, no sync brackets. |
| `direct-heapsrc` | `direct-heapsrc` | The same with the overlay in a heap copy. |

`direct` and `direct-heapsrc` print a line for the `opaque` overlays only: the
premultiplied kinds need the destination, so they have none, and this is not an
error. After the timing the rectangle must equal the normal opaque blend,
computed apart in heap memory, or the run fails. With the default sizes the
command above prints 44 `BENCH` lines (between the header and `BENCH-END`): 5
per opaque case, 3 per premultiplied one.

## precompose-bench: one frame with the overlay copied to heap first

The one-frame paths time refresh, blend and copy back in one iteration:
`shadow-frame` blends from the mapped overlay, `shadow-frame-heapsrc` from a heap
copy made before the timing. `shadow-frame-copysrc` makes that heap copy inside
the timing, in every iteration. It is source option S3 of
`docs/drm-blender-shadow-options.md` §7, where the client supplies nothing new:

```
drm-harness precompose-bench --paths shadow-frame,shadow-frame-heapsrc,shadow-frame-copysrc
```

| Line, in order | Time of |
|----------------|---------|
| `shadow-frame-copysrc-refresh` | the overlay's rectangle read from the mapped, unblended base into the heap shadow |
| `shadow-frame-copysrc-source` | the overlay copied row by row from its mapping into a heap buffer |
| `shadow-frame-copysrc-blend` | the blend from that heap buffer into the shadow |
| `shadow-frame-copysrc-copy` | the rectangle copied from the shadow into the mapped target |
| `shadow-frame-copysrc` | all of it, from the first clock read of the iteration to the last, not a sum |

All three kinds have the five lines; `covered=` is the pixels the blend wrote.
The heap buffer is allocated once per case, outside the timing, and filled with
a value that no overlay holds. After the timing the run fails unless the target
holds exactly one blend over the base colour, the refresh source is unchanged (as
for `shadow-frame`) and the heap buffer equals the mapped overlay.
`scripts/precompose-frame-fit.py` compares the three totals with the frame period.

## precompose-bench: an idle gap before each iteration

By default the timed iterations of a case run back to back, so the core stays
busy. A compositor blends once per frame and its core may have been idle before.
`--gap-us N` sleeps N microseconds before every timed iteration of every
selected path, the first one included:

```
drm-harness precompose-bench --gap-us 16667 --paths shadow-frame,shadow-frame-heapsrc
```

- N is a whole number from 0 to 1000000 (one second); anything else is a usage
  error (exit 2). 0 is the same as leaving the option out.
- What a path times does not change. The sleep is outside the timed interval and
  ends right before the iteration's first clock read: the bench does no work
  between the two that could warm the caches or the core.
- Untimed work before the first sleep of a case: allocating, filling and mapping
  the buffers, the unblended base of the one-frame paths included. Between two
  iterations, before the next sleep: storing the samples. After the last
  iteration: the pixel check. The refresh from the unblended base in the
  one-frame paths is not untimed work: it is the first timed part (the
  `-refresh` line), so it is what runs first after the sleep.
- The sleep is `std::thread::sleep`, so N is the least gap; the kernel's timer
  slack and wake-up add to it. The bench only sleeps: whether the core really
  goes idle, or lowers its clock, depends on the rest of the system, the
  governor and N. The bench sets none of them and does not record them.
- A run takes N times the iterations longer per measurement: at 16667 us and 100
  iterations about 1.7 s for each group of lines that come from the same
  iterations.

The header of such a log ends with ` gap_us=N`. A log without that field is a
back-to-back run; its header and lines are the same as before the option existed.
The scripts name the gap in their table captions and refuse to combine logs with
different gaps (`scripts/precompose-bench-summary-README.md`).

## On vkms

`scripts/vkms-harness-test.sh` builds the harness statically for
`x86_64-unknown-linux-musl` and runs it as root in the same throwaway VM as
`scripts/vkms-vm-test.sh` (the host's kernel, an initramfs with
`tools/vm-init`, vkms loaded with overlay and cursor planes). Nothing is
loaded on the host. By default it runs every master-descriptor scenario,
`kernel-lease` with `revoke` and `all`, `--producers external`, and
`--source dlm` against `drm-harness lessor`, each with `--seconds 1`; a
file of other command lines can be given instead (the format is in
`tools/vm-init/src/main.rs`). It prints the records and exits with 0 only
if every command did.

vkms has no `zpos`, `alpha` or `pixel blend mode` properties (premultiplied
only) and no scaling or rotation, so the planner refuses `plane-alpha-50`
of `zorder-alpha`, and the alpha, coverage, scaling and rotation combos:
`zorder-alpha` fails there, which is a property of vkms, not of the
harness. A vkms run says nothing about any hardware.

## out-fence-timing

`drm-harness out-fence-timing [--device <PATH>] [--frames <N>]` (default 120
frames, at most 100000) measures, per commit, when the page-flip event and
the commit's `OUT_FENCE_PTR` `sync_file` become readable. It needs DRM
master, takes the first output and presents full-output dumb buffers in a
rotation of three, one frame at a time. After each commit it duplicates the
commit's out-fence, takes the release fence of the buffer the commit
replaced (at the commit, before `Released`), and polls the device and both
fences until the flip was presented and both fences were readable, or 2 s
passed. Every poll wakeup is stamped with `CLOCK_MONOTONIC`.

One record per frame:

```text
out_fence_timing frame=<n> submission=<id> t_commit_ns=<ns> t_flip_readable_ns=<ns>
  t_flip_kernel_ns=<ns> sequence=<n> out_fence=yes|no t_fence_readable_ns=<ns>
  fence_at_commit=yes|no fence_minus_flip_ns=<signed ns> same_wakeup=yes|no
  release_fence=yes|no|none t_release_readable_ns=<ns>
```

(one line). `t_flip_kernel_ns` is the event's own timestamp (the kernel's
vertical blank time); the `*_readable_ns` times are when this process saw
the descriptor readable. `same_wakeup=yes` means one poll return saw both,
which is the resolution limit of the method: the order inside the kernel is
not visible from user space. `fence_at_commit=yes` means the fence had
signalled when the commit returned (a blocking modeset commit, frame 0).
`release_fence=none` on frame 0, which replaced nothing. Then
`out_fence_timing_summary` (counts, `fence_after_flip`, `fence_before_flip`,
`same_wakeup`, and the minimum, median and maximum of
`fence_minus_flip_ns`) and `VERDICT out-fence-timing PASS|FAIL|BLOCKED
<reason>`. PASS: every frame was presented and its out-fence and the
replaced buffer's release fence became readable within 2 s; times are
reported, not judged. BLOCKED (exit 3): the CRTC lists no `OUT_FENCE_PTR`.
Exit 1 on an incomplete frame or an error. The records and the summary are
host-tested; the command was not run on a device when it was added.

## fence-caps

`drm-harness fence-caps [--device <PATH>]` prints `plane <id>: IN_FENCE_FD
yes|no` and `crtc <id>: OUT_FENCE_PTR yes|no` for every plane and CRTC. It
reads only and needs no DRM master. Host-tested on the recorded probes of
`crates/composition-drm/tests/data`; not measured on hardware. Presence of
a property does not say the driver honours a fence.

## In-fence scenarios

`fence-hold`, `fence-signal`, `fence-error`, `fence-badfd`,
`fence-timeout` and the group `fences` implement F1 to F4 of
`docs/fences/imx95-board-check-design.md` §4 on the `two-planes` geometry.
`all` does not run them. The fence options are refused with any other
scenario, and the fence scenarios refuse `--provoke` and
`--producers external`.

### One-layer frames

By default every frame of the fence scenarios has two layers on one CRTC:
frame A is a red rectangle over a green full screen, frame B a blue
rectangle over a yellow full screen, each on two planes. An output with one
plane per CRTC finds no plan for that (`imx-drm` on the Armadillo-X2 gave
`validate: Plan(NoPlane { layer: 1, ... })` before any fence was attached,
`docs/fences/in-fence-armadillo-x2-2026-12-22.md`, observed 2026-12-22).
`--frame-layers 1` gives F1 (`fence-hold`), F2 (`fence-signal`) and F4
(`fence-timeout`) one layer per frame: the same picture drawn into one
full-screen buffer, so the `step` records' `expect` texts stay true. Frame
B's one buffer is pending on the fence, so it is the buffer whose plane
gets the `IN_FENCE_FD`. The scenarios measure what they do with two layers:
F1 that B does not latch while its fence is pending (and A's buffer is not
released) and latches after the signal, F2 the order and the
signal-to-presented latency of each repetition, F4 the wait on the fence
with the engine's latch timeout below and above `--hold-ms`. Frame A must
be planned as one layer on the primary plane; otherwise the scenario is
`BLOCKED one-layer frame not on the primary plane (plane <ID> is <KIND>)`
or `BLOCKED one-layer frame planned on <N> planes, not the primary plane
alone`, after frame A was shown and before a fence is made. F3a
(`fence-error`) and F3b (`fence-badfd`) keep two layers, exactly as
without the option. With `--frame-layers 1` each scenario of the run prints
`fence_frame_layers scenario=<S> layers=<1|2>` before its verdict; the
default (and `--frame-layers 2`) prints no such line and is unchanged.
`readiness-latch`, `implicit-hold` and `implicit-override` refuse the
option (exit 2).

**Fence source** (`--fence-source`, the design's §3 rule narrowed by plan
#413): `sw_sync` is used only if debugfs is **already** mounted at
`/sys/kernel/debug` (read from `/proc/mounts`) and
`/sys/kernel/debug/sync/sw_sync` opens. Nothing is mounted, no module is
loaded, nothing is configured. Otherwise the source is `none`, and
`fence-hold`, `fence-signal`, `fence-error` and `fence-timeout` print
`VERDICT fence-<x> BLOCKED no fence source` without opening the device.
`sw_sync` asks for the same rule by name; `none` skips the attempt. A
writeback connector is reported (`FENCE-WRITEBACK present|absent (not
used)`) and never used as a source (the design's rule step 2 is dropped).
`sw_sync` cannot signal an error, so `fence-error` is
`BLOCKED no fence source that can signal an error` with it. `fence-badfd`
needs no source. Opening the `sw_sync` node usually needs root.

`vgem` (asked for by name only; `auto` never picks it) is the source for
kernels built without `CONFIG_SW_SYNC`. The harness looks for a `vgem` card
through `/sys/class/drm` and opens its primary node `/dev/dri/cardN`; the
module is never loaded, so a board without a loaded `vgem` gives
`FENCE-SOURCE none reason=vgem-not-loaded` and the same `BLOCKED no fence
source` verdicts. Every fence is a write fence attached to a new one-pixel
`vgem` buffer (a second attach on a buffer with a pending fence is `EBUSY`),
handed out as the `sync_file` the buffer's dma-buf exports for a reader
(`DMA_BUF_IOCTL_EXPORT_SYNC_FILE`, needs Linux 6.0), and signalled through
the same open file. That `sync_file` is the `IN_FENCE_FD`, and for
`implicit-hold` and `implicit-override` the fence imported into frame B's
dma-bufs. The kernel signals a `vgem` fence by itself 10 s after the
attach, so with `vgem` a `--hold-ms` above 9000 makes `fence-hold`,
`fence-timeout`, `implicit-hold` and `implicit-override` print
`BLOCKED fence source vgem cannot hold <N> ms (...)`: a limit of the
source, never a pass. A fence the kernel signalled first makes the signal
fail with that limit named. `fence-error` stays BLOCKED (`vgem` cannot
signal an error). With `vgem` a `fence_source source=vgem
hold_limit_ms=9000` record follows the `FENCE-SOURCE` line.

`panthor` (asked for by name only; `auto` never picks it) is a real GPU
producer: the Mali GPU under the `panthor` driver
(`docs/fences/panthor-producer-nanopc-t6-2026-12-15.md` §5). The harness
looks through `/sys/class/drm` for the first render node `renderDN` whose
driver is `panthor` and opens only that node, read-write (never a card
node, never DRM master). It checks the node's DRM driver name and
`DRM_CAP_SYNCOBJ` = 1, then sets up one VM, one page buffer bound into it
and mapped, and a group with two queues (0 for wait jobs, 1 for release
jobs), and checks that the group can take jobs. Nothing is loaded or
configured. Each fence is the `sync_file` of a job on queue 0 that waits
for a 64-bit value in the buffer to reach the fence's point; a signal is a
job on queue 1 that sets the value (`SYNC_SET64`). That `sync_file` is the
`IN_FENCE_FD`, and for `implicit-hold` and `implicit-override` the fence
imported into frame B's dma-bufs. `fence-error` destroys the group while
the fence waits (the kernel ends it with an error, `ECANCELED` read from
source), reads the error and makes a new group. The kernel ends a job
still waiting after 5 s with an error, so with `panthor` a `--hold-ms`
above 4000 makes `fence-hold`, `fence-timeout`, `implicit-hold` and
`implicit-override` print `BLOCKED fence source panthor cannot hold <N> ms
(...)`; board runs pass `--hold-ms 4000` or less. A `fence_source
source=panthor hold_limit_ms=4000` record follows the `FENCE-SOURCE` line.
At the end every wait job is released, then the group and the VM are
destroyed and the node is closed.

`v3d` (asked for by name only; `auto` never picks it) is the Raspberry Pi
4 or 5 GPU under the `v3d` driver (`docs/fences/v3d-producer-design.md`
§4, §9.2). The harness looks through `/sys/class/drm` for the first render
node whose driver is `v3d` and opens only that node, read-write (never a
card node, never DRM master). It checks the driver name, `DRM_CAP_SYNCOBJ`
= 1 and the generation (`HUB_IDENT1`: 42 on the Pi 4, 71 on the Pi 5).
Nothing is loaded or configured. Each fence is the render-job fence of a
`SUBMIT_CL` whose render list walks a straight chain of sub-list calls
into one NOP block; the first word the block branches through (the GATE)
is rewritten by one CPU store to release the job. At open the harness
calibrates the chain (an empty job and a 1024-segment job, timed) so that
an unreleased job runs out by itself, with a plain signal, after about
1.25 x 12000 ms, and self-tests one job (still pending after 50 ms,
signalled with status 1 within 100 ms of its release). Only then is the
line `FENCE-SOURCE v3d reason=opened`, followed by

    V3D-SOURCE gen=<42|71> block_bytes=<B> segments=<S> segment_us=<x.x> runout_ms=<n> release_ms=<x.xxx>

and a `fence_source source=v3d hold_limit_ms=10000` record. A `--hold-ms`
above 10000 makes the holding scenarios print `BLOCKED fence source v3d
cannot hold <N> ms (the hold chain of a v3d job runs out and the job ends
by itself (a signal, not an error) after 12000 ms; holds up to 10000 ms)`.
A fence found already signalled at its release (it ran out) makes the
signal fail with that limit named. `fence-error` releases the lower points,
points the GATE of its fence at itself and waits up to 2500 ms for the
fence to end with an error: this costs one v3d GPU reset, which every v3d
client on the board sees. Render jobs of all clients take turns on the one
render engine, so a holding job also blocks any other v3d user (run with a
tty console, no desktop). At the end every pending job is released.

`kbase-kcpu` (asked for by name only; `auto` never picks it) is the Arm
vendor GPU driver `kbase` ("mali", Valhall CSF) of the OK3572-C
(`docs/fences/kbase-kcpu-fence-design.md`). **Its fence is a kernel
`dma_fence` made by a KCPU queue, not a GPU job fence**: no GPU work, no
command stream and no firmware take part in it, so a pass says how the
display driver treats a foreign driver's pending `sync_file`, nothing about
GPU job completion. The harness looks for `/sys/class/misc/mali0` and opens
only `/dev/mali0`, read-write; it checks the API version
(`KBASE_IOCTL_VERSION_CHECK` 1.38, major 1) and sets the context flags to 0.
It also needs the `sw_sync` node (as `sw_sync` above): every fence is held
behind a gate fence on its own `sw_sync` timeline. Nothing is loaded,
mounted or written; the debugfs files `fence_signal_timeout_ms` and
`fence_signal_timeout_enable` under `/sys/kernel/debug/mali0` are only read.
Each point gets a new KCPU queue with two commands, `FENCE_WAIT` on the
gate fence and `FENCE_SIGNAL`; the `sync_file` the `FENCE_SIGNAL` returns
is the `IN_FENCE_FD`, and for `implicit-hold` and `implicit-override` the
fence imported into frame B's dma-bufs. A signal advances the gate; the
kernel then signals the fence from its work queue (an extra hop that a
`sw_sync` fence does not have). At open one fence is self-tested (still
pending after 50 ms, signalled with status 1 within 1000 ms of its gate).
Only then is the line `FENCE-SOURCE kbase-kcpu reason=opened`, followed by

    KBASE-SOURCE api=1.<minor> ddk=<DDK release|unknown> signal_timeout_ms=<n|default> gate=sw_sync release_ms=<x.xxx>

and a `fence_source source=kbase-kcpu hold_limit_ms=<n>` record. The kernel
force-signals a pending KCPU fence with an error (`ETIMEDOUT`)
`fence_signal_timeout_ms` after its enqueue (10000 by default), so the hold
limit is that value less 1000 when debugfs can be read and the timer is on,
and 9000 otherwise (`signal_timeout_ms=default`). A `--hold-ms` above it
makes the holding scenarios print `BLOCKED fence source kbase-kcpu cannot
hold <N> ms (the kernel force-signals a pending KCPU fence with an error
(ETIMEDOUT), not a plain signal, after 10000 ms; holds up to 9000 ms)`. A
fence found force-signalled at its signal makes the signal fail with that
limit named. `kbase-kcpu` cannot end a fence with an error on purpose, so
`fence-error` is `BLOCKED no fence source that can signal an error`. With
`CONFIG_MALI_VALHALL_FENCE_DEBUG` the kernel logs a warning for a
`FENCE_WAIT` pending longer than 3 s; during a long hold that is expected.
At the end the gate is advanced to the last point and every queue is
deleted (a delete signals a pending fence without an error); closing
`/dev/mali0` ends any queue left.

`pvr-sw` (asked for by name only; `auto` never picks it) is the TI
`img-rogue` driver `pvrsrvkm` of the Verdin AM62P
(`docs/fences/vendor-gpu-fence-sources-design.md` §3). **Its fence is a
software counting fence on a `pvrsrvkm` software timeline, not a GPU job
fence**: no GPU job, no firmware command and no Services connection take
part in it, so a pass with it counts like a `sw_sync` pass and says nothing
about GPU job completion. The harness looks for the render node whose
`device/driver` is `pvrsrvkm` under `/sys/class/drm` and opens only that
node, read-write, on a fresh descriptor per timeline; each timeline is
switched to sync-only software mode (`DRM_IOCTL_PVR_SRVKM_INIT` with
`PVR_SRVKM_SYNC_INIT`, then `DRM_IOCTL_PVR_SYNC_FORCE_SW_ONLY_CMD`). Nothing
is loaded, mounted or written, and root is not needed when the node is
world read-write. The kernel picks each fence's point (`1, 2, ...`) at
`SW_SYNC_CREATE_FENCE`; the harness checks that it is the point it asked
for (a mismatch is an error) and hands the `sync_file` out as the
`IN_FENCE_FD` (and, for `implicit-hold` and `implicit-override`, the fence
imported into frame B's dma-bufs). A signal runs `SW_SYNC_INC` once per
point up to the asked one, never past the last point made (an INC with
nothing pending is refused by the kernel with `EPERM` and a `pr_err`
line), and the kernel signals inside the ioctl. At open a second timeline
is self-tested (its fence still pending after 50 ms, signalled with status
1 within 100 ms of one INC) and closed; only then is the line
`FENCE-SOURCE pvr-sw reason=opened` printed, followed by

    PVR-SW-SOURCE first_point=1 release_ms=<x.xxx>

where `release_ms` is the self-test's time from just before the INC to
the status read. No timer ends a `pvr-sw` fence, so `--hold-ms` is not
capped and no `hold_limit_ms` record is printed. `pvr-sw` cannot end a
fence with an error, so `fence-error` is `BLOCKED no fence source that can
signal an error`. At the end the timeline is advanced to the last point;
closing its descriptor makes the kernel signal any fence still pending, so
fences are released also when the harness is killed (read from source,
design §3.4; not measured).

`galcore` (asked for by name only; `auto` never picks it) is the Vivante
`galcore` driver of the Armadillo-X2 (NXP 6.4.11.p4, built in) and the
STM32MP257F-DK (ST gcnano 6.4.21, a module)
(`docs/fences/vendor-gpu-fence-sources-design.md` §4, §5). **Its fence is
the native fence of a galcore user signal that the harness sets from the
CPU, not a GPU job fence**: no GPU job and no command buffer take part in
it, so a pass with it counts like a `sw_sync` pass and says nothing about
GPU job completion. The harness opens `/dev/galcore` read-write (root only
on the X2, where the node is `0600`: otherwise the reason is
`galcore-permission-denied`), sends the `VERSION` probe in the NXP form and,
only if that form is refused, the ST form, and uses the device only when
the reply is the exact version of a known ABI (`nxp-6.4.11` or
`st-6.4.21`); then it finds the `hardwareType` that answers `USER_SIGNAL`
(3D, else 3D2D). Nothing is loaded or written. Each point gets a fresh user
signal (`USER_SIGNAL` `CREATE`, manual reset) and its one native fence
(`CREATE_NATIVE_FENCE`), made while the signal is still unset; the
`sync_file` is the `IN_FENCE_FD` (and, for `implicit-hold` and
`implicit-override`, the fence imported into frame B's dma-bufs). Before
the fence is used, the harness prints

    galcore_fence point=<p> signal_id=<id>

A signal of point `p` sets (`USER_SIGNAL` `SIGNAL`, which signals the fence
inside the ioctl), then destroys, every pending signal of a point `<= p`,
in order. At open the self-test makes a signal of its own and its fence,
checks that the fence is still pending after 50 ms, sets the signal, checks
status 1 within 100 ms and destroys it; only then is the line
`FENCE-SOURCE galcore reason=opened` printed, followed by

    GALCORE-SOURCE abi=<nxp-6.4.11|st-6.4.21> version=<maj.min.patch> build=<n> hw_type=<n> release_ms=<x.xxx>

where `release_ms` is the self-test's time from just before the set to the
status read. No timer ends a `galcore` fence, so `--hold-ms` is not capped
and no `hold_limit_ms` record is printed. `galcore` cannot end a fence with
an error, so `fence-error` is `BLOCKED no fence source that can signal an
error`. At the end, on an error, on SIGTERM or SIGINT and when the source
is dropped, every pending signal is set before the device closes.

**`galcore` is not crash-safe.** Closing `/dev/galcore` destroys the
process's signals but does not signal a fence whose signal is unset (read
from source, design §4.6), so a harness killed between a create and its
signal (SIGKILL, an abort, an OOM kill) leaves fences that never signal,
and a display commit waiting on one may stay stuck. Recover with the ids of
the killed run's `galcore_fence` records:

    drm-harness galcore-release [--device /dev/galcore] --signal-id <id>...

It opens the device (with the same probes; root on the X2), sets each id in
order and prints one line per id,

    galcore_release signal_id=<id> result=set
    galcore_release signal_id=<id> result=failed step=<step> status=<n>|errno=<n>

or, if the device does not open, the one line `galcore_release
result=open-failed reason=<galcore reason> step=<step> ...`. It only sets:
it never destroys an id, since it did not create it. Give it only ids from
this harness's log; another client (weston on the STM32) has its own. Exit
status 0 if every id was set, 1 if one failed or the device did not open, 2
on a usage error. That the driver lets a second process set a killed
process's id is inferred from source and not measured; if it fails, reboot
the board.

    drm-harness galcore-abi-probe [--device /dev/galcore] [--checks LIST] [--max-size N]

is a read-only probe of the galcore uAPI for the board-build facts that
design §9 leaves `not measured`: the board build's
`sizeof(gcsHAL_INTERFACE)`, the `hardwareType` that answers, and whether
the ST build refuses the NXP-form `VERSION` without side effects. It opens
the device read-write (root on the X2) without the open-time probes,
opens no DRM card, takes no DRM master and commits nothing. It sends only
`VERSION` and `USER_SIGNAL` `CREATE`/`DESTROY`: no GPU command, no native
fence, no galcore debugfs. Every line starts `galcore_abi_probe`:

    galcore_abi_probe check=version form=<abi> size=<n> ret=-1 errno=<e>
    galcore_abi_probe check=version form=<abi> size=<n> ret=0 status=<s> version=<maj.min.patch> build=<b>
    galcore_abi_probe check=version result=<nxp-6.4.11|st-6.4.21|abi-unknown>

The `VERSION` probe always runs, in the order of the fence sources (the
NXP form, 64 bytes; the ST form, 376 bytes, only if the NXP form was
refused), with one line per form sent. An unknown ABI ends the probe:
nothing more is sent. Then the checks of `--checks` (comma-separated
`refusal`, `size-scan`, `hw-type` or `all`, the default), in this order:

- `refusal`, ST build only (on the NXP build `result=not-applicable`, and
  the ST form is never sent to it): the ST form (`step=st-before`), the NXP
  form with `status` preset to a sentinel (`step=nxp-form ...
  untouched=<yes|no>`, whether the buffer came back byte for byte as sent)
  between the markers `mark=dmesg-before-nxp-form` and
  `mark=dmesg-after-nxp-form`, the ST form again (`step=st-after`), then
  `result=no-side-effect|side-effect|not-refused refused=<yes|no>
  same_reply=<yes|no> usable=<yes|no> untouched=<yes|no>`: the NXP form was
  refused and left its buffer untouched, the two ST replies are identical,
  and the fd still answers the ST form with the known version. The harness does not read the kernel log: to count dmesg
  lines around the refusal, run `--checks refusal` alone and count `dmesg`
  lines before and after the command (that run sends the NXP form twice,
  once in the `VERSION` probe and once between the markers; the size scan
  sends many refused sizes, so leave it out of that run).
- `size-scan`: `VERSION` with buffers of 64 to N bytes (`--max-size`, a
  multiple of 8 up to 4096, default 512) in 8-byte steps, plus 376 and 384
  always; one line `size=<n> ret=...` per size, the reply read at the
  found ABI's offsets, then

      galcore_abi_probe check=size-scan result=done sizes=<count> accepted=<runs> inference=<...>

  with `inference=exact sizeof=<n>` (one size accepted: the ST rule, which
  refuses every size but its own), `upper-bound sizeof=<n>` (every size up
  to `n` accepted, none above: the NXP rule, any size up to the full
  struct), `open-ended` (accepted up to the last size: raise `--max-size`),
  `irregular` or `none`. **The `sizeof` is an inference from the accepted
  sizes, not a reading of the struct.** The bytes sent are the same for
  both layouts (`command` and `hardwareType`, zeros elsewhere; the
  `VERSION` member is output only), the buffer is allocated at the size
  sent, and the kernel is told exactly its length.
- `hw-type`: a `USER_SIGNAL` `CREATE`/`DESTROY` pair with `hardwareType` 3D
  (2), then 3D2D (1), both always tried; one line per type
  (`hw_type=<n> create=ok signal_id=<id> destroy=ok|failed ...` or
  `create=failed step=create status=<s>|errno=<e>|cause=untouched
  field=status|id`), then `result=answered
  answered=<first that answered, as the fence source picks it>
  answering=<list>` or `result=none`. Every created signal is destroyed.
  Both calls preset `status` (and `CREATE` the `id`) to non-zero
  sentinels, because the driver rejects a bad type with `ret = 0` and
  writes nothing back ([galcore-size-check-source.md](../../docs/fences/galcore-size-check-source.md)
  §2.2): a call that leaves a sentinel is `cause=untouched`, not an answer.

The last line is `galcore_abi_probe result=done|failed abi=<abi|unknown>`,
or `galcore_abi_probe result=open-failed errno=<e>` alone. Exit status 0 if
the ABI is known and every check run passed (no side effect, a type
answered, every destroy succeeded), 1 if not, 2 on a usage error.

`drm-harness v3d-probe [--hold-ms N] [--checks LIST] [--render-node PATH]`
runs the board checks of design §8 on the v3d render node alone, in this
order: `ident`, `calibrate`, `hold`, `cpu-release`, `progress` (a hold of
at least 3000 ms sees no GPU reset), `runout`, `stall-status` (expected
status -125) and `after-stall`. It prints the `FENCE-SOURCE` line (here
`opened` means only that the node opened as v3d), then one line per
check, `V3D-PROBE <check> PASS|FAIL|BLOCKED <key=value ...>`; `resets` is
the change of the GPU reset counter, `na` on 6.12 (the Pi 4), where only
the kernel log shows a reset. A CPU store that is not seen gives
`cpu-release FAIL signalled=no ...`, and the run-out then ends the job.
Exit 0 all passed, 1 one failed, 3 none failed but one BLOCKED.

`drm-harness panthor-probe --uncached-sync` opens the probe's producer with `ProducerOptions { uncached_sync: true }` (sync-word buffer mapped `MAP_UNCACHED`); every `PANTHOR-PROBE` line then ends in `mapping=uncached`, otherwise `mapping=cached` (the default).

Options that separate the cpu-release hypotheses (docs/fences/panthor-cpu-release-investigation-2026-12-19.md §5); all are off by default and change no existing key:

- `--late-write-ms N` (N > 0): cpu-release makes its CPU write N ms after the submit, once the queue has blocked, instead of right away. Adds `late_write_ms=N`.
- `--settle-ms N` (N > 0): cpu-release sleeps N ms before it submits, after the previous check's cleanup release has ended that check's job. Adds `settle_ms=N`.
- Always on the cpu-release line: `value_end=<n>`, the sync word read back at the end of the wait window (`value=` stays the read right after the write), and `rpm_before=<s>` / `rpm_after=<s>`, the `power/runtime_status` of the render node's device (`/sys/class/drm/<node>/device/power/runtime_status`, read-only file read, before the write and after the window; `unreadable` when it cannot be read).

Before the scenarios a run prints, in this order:

    FENCE-SOURCE sw_sync reason=opened          (or: vgem|panthor|v3d|kbase-kcpu|pvr-sw|galcore reason=opened, none reason=<why>)
    FENCE-WRITEBACK present|absent (not used)
    plane <id>: IN_FENCE_FD yes|no              (one per plane, as fence-caps)
    crtc <id>: OUT_FENCE_PTR yes|no

`<why>` is `not-requested`, `debugfs-not-mounted`, `node-missing`,
`permission-denied` or `open-failed-<kind>`; with `vgem` it is
`vgem-not-loaded`, `vgem-lookup-failed-<kind>`, `vgem-permission-denied` or
`vgem-open-failed-<kind>`; with `panthor` it is `panthor-not-present` (no
render node whose driver is `panthor`), `panthor-lookup-failed-<kind>`,
`panthor-permission-denied`, `panthor-open-failed-<kind>` (also when the
node answers no `DRM_IOCTL_VERSION`), `panthor-no-syncobj`,
`panthor-setup-failed-<step>` (`dev-query`, `vm-create`, `bo-create`,
`vm-bind`, `mmap`, `group-create`; for example GPU firmware not loaded) or
`panthor-group-unusable`; with `v3d` it is `v3d-not-present`,
`v3d-lookup-failed-<kind>`, `v3d-permission-denied`,
`v3d-open-failed-<kind>`, `v3d-no-syncobj`, `v3d-unknown-gen-<n>`,
`v3d-setup-failed-<step>` (`get-param`, `bo-create`, `bo-offset`, `mmap`,
`syncobj`, `program`), `v3d-calibration-failed-<what>` (`submit`,
`export`, `timeout`, `status`, `too-fast`) or
`v3d-self-test-failed-<what>` (`hold`, `release`, `status`); with
`kbase-kcpu` it is `kbase-not-present` (no `mali0` misc device),
`kbase-lookup-failed-<kind>`, `kbase-permission-denied`,
`kbase-open-failed-<kind>`, `kbase-no-gate` (the `sw_sync` node did not
open), `kbase-no-sync-file` (a fence command refused with `EINVAL`),
`kbase-setup-failed-<step>` (`handshake`, `set-flags`, `queue-create`,
`enqueue`) or `kbase-self-test-failed-<what>` (`hold`, `release`,
`status`); with `pvr-sw` it is `pvr-sw-not-present` (no render node whose
driver is `pvrsrvkm`), `pvr-sw-lookup-failed-<kind>`,
`pvr-sw-permission-denied`, `pvr-sw-open-failed-<kind>`,
`pvr-sw-no-native-sync` (`ENOTTY` or `EINVAL` at `SRVKM_INIT` or
`FORCE_SW_ONLY`), `pvr-sw-setup-failed-<step>` (`sync-init`,
`force-sw-only`, `create`) or `pvr-sw-self-test-failed-<what>` (`hold`,
`release`, `status`); with `galcore` it is `galcore-not-present` (no
`/dev/galcore`), `galcore-permission-denied`, `galcore-open-failed-<kind>`,
`galcore-abi-unknown` (the `VERSION` reply is no known ABI's),
`galcore-no-native-fence` (`CREATE_NATIVE_FENCE` answered a non-OK
status), `galcore-setup-failed-<step>` (`version`, `hw-type`, `create`,
`native-fence`, `signal`, `destroy`) or `galcore-self-test-failed-<what>`
(`hold`, `release`, `status`). If the device cannot be read,
a `fence_probe error=..` record replaces the last three.

A plane that frame A or B uses without `IN_FENCE_FD` makes the scenario
`BLOCKED IN_FENCE_FD missing on plane <id>`.

Just before each timeline signal the harness prints

    FENCE-SIGNAL scenario=<name> rep=<n> submission=<id> t_ns=<CLOCK_MONOTONIC ns>

the line `scripts/check-fence-order.sh` reads (with the `--trace` file:
`clock=monotonic_ns`, the same clock). All scenarios of one run share one
engine session, so submission ids do not repeat within a log.

Other records: `step` (with `t_ns`) for frame A, the hold start and end
(`fence-hold-start`, `fence-hold-end`, `fence-timeout-<n>-start|end`) and
the signal; `commit ... fenced=yes`; `fence_hold`, `fence_signal` (per
repetition: `signal_to_presented_ms`, `early`, `flip_from=vblank|event`,
`order=ok`, or `order=<a>><b> <a>_ns=.. <b>_ns=..` for the broken pair),
`fence-signal n=.. min_ms=.. median_ms=.. max_ms=..`, `fence_timeout` (per
run), `fence_badfd` (per case: `path=engine|test-only`, `result=EINVAL|EBADF|errno N|accepted`),
`fence_badfd_result`, and `fence_cleanup signalled_to=<point> result=ok`.

Verdict lines:

    VERDICT fence-hold PASS no latch for <hold> ms, frame A kept on its planes
    VERDICT fence-hold FAIL frame B latched while the fence was unsignalled
    VERDICT fence-signal PASS presented after signal n=<n> median_ms=<x> max_ms=<y> violations=0
    VERDICT fence-signal FAIL <reason>
    VERDICT fence-error PASS errored fence (errno <e>): frame B dropped|refused|not shown within <ms> ms, frame A kept on its planes
    VERDICT fence-error FAIL frame B shown after an errored fence | frame A's buffers released after an errored fence
    VERDICT fence-error BLOCKED no fence source that can signal an error
    VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno <e>; closed=errno <e>; not-sync-file=errno <e>
    VERDICT fence-badfd FAIL accepted: <cases>
    VERDICT fence-timeout PASS below L=<ms>ms: timeout_reported=<yes|no> latched_after_signal=yes second_timeout=no; above L=<ms>ms: ...
    VERDICT fence-<x> BLOCKED no fence source | IN_FENCE_FD missing on plane <id>

The harness cannot see the screen: "frame A kept" means the engine reported
no latch of B and no release of A; the camera decides what was on the
panel (design §5). The latency uses the page-flip vblank timestamp of the
backend's last latch when it belongs to B (`flip_from=vblank`), else the
time the harness saw `Presented`. The order checked per repetition is
signal <= flip, signal <= presented <= released, where `presented` and
`released` are the host times the harness saw `Presented` for B and the
last `Released` for A. The flip timestamp is never compared with those:
a driver with precise vblank timestamps (vc4) reports the end of the
vblank, which can lie up to a vblank after the event reached the host. A
FAIL names the first broken sample and pair:
`<k> of <n> samples out of order (...), first #<i>: <a>=<ns> > <b>=<ns>`.
A software timeline (`sw_sync`, `vgem`)
is not a producer: a pass with it says how the kernel treats
`IN_FENCE_FD`, nothing about a GPU, decoder or camera. With `panthor` the
fence is a real GPU job's, but the job only waits and sets a value; it
says nothing about rendering. With `v3d` the fence is a real render job's,
but the job renders nothing; a FAIL there may be the display driver's
(vc4), not the source's. With `kbase-kcpu` the fence is a kernel
`dma_fence` of the Mali driver's KCPU queue, not a GPU job's. With
`pvr-sw` the fence is a software counting fence of a `pvrsrvkm` software
timeline, not a GPU job's: it is not a producer either. With `galcore` the
fence is the native fence of a user signal the harness sets from the CPU,
not a GPU job's: it is not a producer either.

Leaving the device as found: every fence created is signalled before the
DRM descriptor closes, on every path. After each scenario, also after an
error or SIGTERM/SIGINT, the timeline is advanced to its last point and a
commit still pending is given up to 1 s to latch; the run does it again at
the end (`fence_cleanup`), and the source signals once more when dropped.
A stop before a scenario's checks is `FAIL stopped by SIGTERM or SIGINT
before the checks were made; every fence signalled`, and no further
scenario runs. Host tests: `tests/fence_scenarios.rs` and the unit tests of
`src/fences.rs`. No board run has taken a fence yet; a vkms run is
virtual-device evidence only.
