# A route to `dropped reason=replaced` on a DRM board without `sw_sync`

Question (plan #463, item replaced-route): which `drm-harness` invocation
makes the composition engine emit `CETRACE v=1 ev=dropped ... reason=replaced`
on a DRM board? The board must be one that refuses a second nonblocking
commit (`EBUSY`) and has no fence that the caller can hold: no `sw_sync`,
no vgem. The target boards are the rpi5 (vc4, BCM2712), stm32mp257f-dk
(LTDC), reTerminal (CM4, vc4) and rpi4 (vc4). The gap it closes is SoW
§10-4e and open-issues X-03: no committed board run shows a `dropped` line
([sow-linux-quality-audit.md](sow-linux-quality-audit.md) row 10-4e).

Answer: no existing invocation does it. The new opt-in scenario
`replaced-gate` does, and so does the run script
`scripts/replaced-drop-run.sh` that wraps it. The host test
`tools/drm-harness/tests/replaced_gate.rs` shows the trace on the fake
backend. This page is host work only: no board was run.

Tags: **read from source** means read in this tree, at pin
`998cf00722d997026fffb553ed54331c2b32266d` (the tip of `main` when this page
was written), unless the line says otherwise. **host test** means it was
shown by a test on the host with `composition-fake`. **inferred** means a
conclusion that was not seen to happen. **not run** means it still needs a
board.

## What was read

Engine (read from source, pin `998cf007`):

- `crates/composition-core/src/engine.rs:532`: `commit_untraced` traces
  the events of `presentation.submit_with(.., replace, ..)` as
  `DropReason::Replaced`. This is route (a): a commit replaces a pending
  submission. `replace` is `self.caps.replace_pending` (`engine.rs:459`).
- `crates/composition-core/src/presentation.rs:495-498`:
  `check_submit_with` refuses a second submission on an output with one
  pending, unless `replace_pending` is set (`PresentError::Busy`).
- `crates/composition-core/src/presentation.rs:486-493`: a buffer whose
  readiness is pending passes only if `await_readiness` is set, that is,
  only if the backend waits for readiness (`engine.rs:474-476`). Otherwise
  it is `BufferNotReady` and no submission is made.
- `crates/composition-core/src/engine.rs:300-333`:
  `readiness_failed` / `fail_readiness`. A submission still waiting for
  its latch on the failed token is withdrawn and reported `Dropped`. Its
  buffers are reported `Released`, and the events are traced with
  `DropReason::Replaced` (`engine.rs:329-331`, "A withdrawn submission is
  reported as replaced"). This is route (b).
- `crates/composition-core/src/engine.rs:182-199` and `:207`:
  `advance_time` with `set_readiness_timeout(Some(t))` turns each expired
  token into a timed-out one through the same `fail_readiness(.., true)`.
  The engine decides this drop from the time the client tells it.
- `crates/composition-core/src/engine.rs:683-718`: `trace_events`
  attributes each `released` after a `dropped` with reason `Replaced` to
  the dropped submission (`sub=` of the dropped one).
- `crates/composition-core/src/readiness.rs:30-52`, "Failure, timeout and
  latch": once a submission is withdrawn, the backend "must never latch
  it". A latch it still reports is `PresentError::UnexpectedLatch`.

DRM backend (read from source, pin `998cf007`):

- `crates/composition-drm/src/lib.rs:1472-1492` and
  `crates/composition-drm/src/fence.rs:332`: the DRM backend waits for
  readiness only through the kernel. A token is a sync_file imported with
  `import_fence` and passed as `IN_FENCE_FD`. `set_readiness` refuses a
  token it did not import (`fence.rs:359`).
- `crates/composition-drm/src/lib.rs:1465`: a committed frame is the
  output's `pending` until its page-flip event. A frame committed to the
  kernel latches when its fence signals, whatever the engine decided in
  the meantime.
- Profiles: `replace_pending` stays false for vc4 HVS5/HVS6 and the
  others. See `crates/composition-drm/tests/pending_basic_bcm2712.rs:120-128`,
  `pending_cm4_bcm2711.rs:164-172` and `sweep_replace_vc4.rs:96-116`. The
  recordings there show the replacing commit refused with `EBUSY`.

Harness (read from source, pin `998cf007`):

- `tools/drm-harness/src/scenarios.rs:227` (`provoke_replaced`) and
  `tools/drm-harness/src/provoked_backend.rs:109, 169`
  (`commit_back_to_back`): `--provoke replaced two-planes` sets the
  harness's `replace_pending` claim and commits two frames back to back.
- `tools/drm-harness/src/session.rs:115`: the session's backend type
  (`Provoked<DrmBackend>` at the pin).

Board facts, from earlier pages (not re-checked):

- `sw_sync` and vgem are absent on all four boards. See
  [fences/vgem-board-survey-2026-12-14.md](fences/vgem-board-survey-2026-12-14.md),
  [fences/fence-source-rpi-2026-12-14.md](fences/fence-source-rpi-2026-12-14.md)
  and the `in-fence-*-2026-12-12` pages.
- `--provoke replaced` gave `outcome=commit_err_busy` on the RPi5,
  reTerminal and NanoPC-T6. See
  [linux-board-scenarios-2026-11-28.md](linux-board-scenarios-2026-11-28.md),
  observed 2026-12-08/09.

## The candidates, checked

| Candidate | Result | Why |
| --- | --- | --- |
| Two submissions inside one frame, default run | no drop | The engine refuses the second one itself (`presentation.rs:495-498`, `PresentError::Busy`). Every DRM profile reports `replace_pending = false`. |
| `--provoke replaced two-planes` (replace claim) | no drop on vc4 / rockchip | The second commit reaches the driver, and the driver refuses it with `EBUSY` (`commit result=backend.busy`, `outcome=commit_err_busy`). The engine records nothing for a refused commit (`engine.rs:483`). Observed on the RPi5, reTerminal and NanoPC-T6; LTDC was not run. |
| Second frame queued behind a held `sw_sync` in-fence (the `fences` `timeout`/`error` scenarios) | not available | It needs a fence the caller holds unsignalled. There is no `sw_sync` or vgem on the four boards. |
| Readiness timeout or failure with the DRM backend as is, on a fence the board does have (a commit's out-fence, `DMA_BUF_IOCTL_EXPORT_SYNC_FILE`) | no clean drop | Those fences signal by themselves within frames. The engine would withdraw a frame that the kernel already holds behind `IN_FENCE_FD`. The kernel then latches it, which breaks the readiness contract (`readiness.rs:44-49`) and ends in `UnexpectedLatch`. (inferred) |
| `--provoke latch-timeout` / `--provoke pending-loss` | not this reason | They give `latch_timeout`, and `dropped reason=device_lost`. |
| Readiness token on a buffer, with a backend that does not wait | no drop | `check_submit_with` refuses the frame (`BufferNotReady`), so no submission exists to drop. |

So no existing invocation gives `dropped reason=replaced` on these boards
without code changes.

## The route that works: `replaced-gate`

New file `tools/drm-harness/src/replaced_gate.rs`. `Gated<B>` is a
backend wrapper inside the harness's provoking wrapper:
`HarnessBackend = Provoked<Gated<DrmBackend>>` in `session.rs`. It waits
for readiness in software, and only for its own tokens
(`Gated::new_token`). The token values start at `1 << 63`, so they never
meet the DRM backend's imported-fence tokens. While a gate token is
pending, a frame that shows its buffer is held in the wrapper and not
committed to DRM. The engine treats the submission as pending and waiting
for readiness, as it would with a waiting backend. When the token fails or
times out, the engine withdraws the submission (`fail_readiness`). It
reports `Dropped` (traced `reason=replaced`) and `Released` for the gated
buffer. The wrapper forgets the held frame (`Gated::withdrawn`). If the
token signals instead, the held frame is committed to DRM then.

Why the driver's `EBUSY` does not block it:

- The withdrawn frame never reaches DRM, so nothing latches it later. The
  `readiness.rs` contract holds.
- The engine never makes a second commit while one is pending:
  `replace_pending` stays false, and the gated submission is the only
  pending one. The frame before it latched before the gated commit. The
  frame after it is committed only once the gated one is dropped and
  nothing is pending in the kernel.
- No kernel fence is used, so `sw_sync` and vgem are not needed.

Without a gate token, the wrapper passes every call through to the DRM
backend unchanged. `waits_for_readiness` is then the DRM backend's own
answer. Only `replaced-gate` asks for a token. The default runs, `all` and
the other scenarios do not change. `replaced-gate` is registered in
`MODE_SCENARIOS` in `main.rs`, which `all` never runs. `--provoke ...
replaced-gate` is refused, as for every scenario other than `two-planes`.

The scenario (`scenarios.rs`, `replaced_gate`):

1. A green full-screen frame (buffer 1) is presented and latched, then
   held for `--seconds`.
2. **timeout**: `set_readiness_timeout(Some(100))` (ms of the session
   clock). Buffer 2 (grey) is rewritten as pending on a gate token and
   committed. The scenario drains events every 20 ms. Each drain tells the
   engine the time (`Session::tick`), and after 100 ms the engine withdraws
   the submission. The timeout is then set back to `None`.
3. **failed**: buffer 2 again, on a new gate token. It is committed, and
   then the harness, as the client, declares the token failed
   (`Engine::readiness_failed`). The engine withdraws the submission at
   once.
4. A blue full-screen frame (buffer 3) is presented. It must latch, and
   buffer 1 is released. Then it is held for `--seconds`.

For each step, one record:
`replaced_gate route=timeout|failed outcome=dropped_replaced token=harness
sub=N buffer=2 reached_drm=no late_error=-`.
The VERDICT is PASS when both steps give `dropped_replaced` (the
`Dropped` for the submission, then `Released` of buffer 2, and the gate
withdrew it) and the last frame latched. The screen stays green through
steps 2 and 3, because the grey frame is never shown.

## Board invocation (not run)

On the board, with the compositor stopped as for `board-scenarios.sh`
(`display-guard.sh stop`, then `restore` after the run):

    ./drm-harness --source master --device /dev/dri/cardN --connector NAME \
      --seconds 3 --trace replaced-gate.trace replaced-gate
    ./drm-harness trace-check replaced-gate.trace

Or both routes with one call, the old `--provoke replaced two-planes`
first:

    sh replaced-drop-run.sh --device /dev/dri/cardN --connector NAME \
      --seconds 3 ./drm-harness OUT

`cardN` is the display card: vc4 on the Pis (on the RPi5 and RPi4,
`card0` is v3d, per [fences/fence-source-rpi-2026-12-14.md](fences/fence-source-rpi-2026-12-14.md)),
and LTDC on the STM32MP257F-DK. `NAME` is the connector used in that
board's earlier `board-scenarios` page. Add `--profile` only if that page
used one. Neither the scenario nor the script needs any other device flag.

## What the trace should show

The host test (`replaced_gate.rs`,
`the_gated_frame_is_dropped_as_replaced_and_trace_check_parses_it`) writes
this trace. It came from the host test on the fake backend, not from a
board; `t=` and `at=` are test values:

    CETRACE v=1 ev=commit seq=3 t=0 at=0 out=0 result=ok sub=1
    CETRACE v=1 ev=latched seq=4 t=0 at=0 out=0 sub=1
    CETRACE v=1 ev=check seq=5 t=0 at=10 out=0 n=1 assign=0:31:0:0:0,0,640,480:0,0,640,480 result=ok
    CETRACE v=1 ev=validate seq=6 t=0 at=10 out=0 layers=1 n=1 assign=0:31:0:0:0,0,640,480:0,0,640,480 result=ok
    CETRACE v=1 ev=commit seq=7 t=0 at=10 out=0 result=ok sub=2
    CETRACE v=1 ev=dropped seq=8 t=0 at=110 out=0 sub=2 reason=replaced
    CETRACE v=1 ev=released seq=9 t=0 at=110 buf=2 sub=2
    ...
    CETRACE v=1 ev=commit seq=12 t=0 at=110 out=0 result=ok sub=3
    CETRACE v=1 ev=dropped seq=13 t=0 at=110 out=0 sub=3 reason=replaced
    CETRACE v=1 ev=released seq=14 t=0 at=110 buf=2 sub=3
    ...
    CETRACE v=1 ev=commit seq=17 t=0 at=110 out=0 result=ok sub=4
    CETRACE v=1 ev=latched seq=18 t=0 at=110 out=0 sub=4
    CETRACE v=1 ev=released seq=19 t=0 at=110 buf=1 sub=1

On a board, the expectations are:

- `trace-check`: `commit_ok 4`, `commit_err 0`, `latched 2`,
  `dropped 2`, `dropped_replaced 2`, `dropped_device_lost 0`. Expect at
  least 3 `released`: buffer 2 twice and buffer 1 once. The harness's own
  `trace lines=N failed=0` record ends the log. (inferred from the host
  test; the board's first commit may be a modeset, which does not change
  these counts)
- Attribution: each `dropped ... reason=replaced` is followed by
  `released buf=2 sub=` of the same submission. The final `latched` is
  followed by `released buf=1 sub=1`. Each `commit result=ok` ends in
  exactly one `latched` or `dropped` (trace-format §3.4 balance).
- The timed-out step's `dropped` has `at=` about 100 ms or more after its
  `commit` (the session clock in ms). The failed step's `dropped` follows
  its `commit` at once.
- `check` and `validate` lines carry `assign=`, as in every harness trace.
- `--provoke replaced two-planes` on the same board is expected to stay
  `commit_err_busy`: `commit_err 1`, `dropped 0` on vc4. On LTDC it is not
  known yet.

## Limits

- **The drop is engine-made, and the gate and token are
  harness-provided.** The engine decides and traces the drop: in the
  timeout step from the time it is told, in the failed step from a
  failure the client declares. The harness provides the software
  readiness gate that holds the frame and the token it waits on. They
  stand in for a producer whose fence never signals. No DRM driver or
  kernel fence is involved in the drop. A board trace shows that the
  board's engine build emits and attributes `dropped`/`released`
  correctly next to real DRM commits and latches. It shows nothing about
  a driver replacing a pending commit.
- Route (a), a commit replacing a pending one (`submit_with`), stays
  unreachable on drivers that refuse with `EBUSY`. In this tree its
  `reason=replaced` line is shown only on `composition-fake`
  (`crates/composition-fake/tests/trace.rs`, `trace_counts.rs`).
- The gate holds one frame at a time. A signalled token commits the held
  frame to DRM late. If DRM refuses that commit, it is only kept in
  `Gated::late_error`, and the engine keeps the submission pending (it
  would end in the harness's latch timeout). The scenario never signals a
  gate token; the host test
  `a_signalled_gate_token_lets_the_frame_through_to_latch` covers that
  path on the fake backend.
- Once armed, the gate reports `waits_for_readiness = true` for the rest
  of the session, even if the DRM backend would not. This affects only
  `replaced-gate`.

## Host evidence

- `cargo test -p composition-drm-harness --test replaced_gate`: the
  steps on `composition-fake`, set up with `replace_pending = false` (it
  refuses a second commit with `Busy`) and no readiness wait of its own.
  The test asserts:
  - neither gated frame reaches the fake (its `commit_count` does not
    move);
  - the timeout drop comes at exactly 100 ticks and not at 99;
  - each `dropped ... reason=replaced` line is followed by
    `released buf=2 sub=` of the same submission;
  - `drm-harness trace-check` exits 0 with `commit_ok 4`, `latched 2`,
    `released 3`, `dropped_replaced 2`;
  - the sink's `failed()` is 0;
  - without a gate token, the wrapper is the backend;
  - `--help` lists `replaced-gate`, and `--provoke replaced
    replaced-gate` is refused.
- `bash scripts/replaced-drop-run.test.sh`: the run script with a fake
  harness.
