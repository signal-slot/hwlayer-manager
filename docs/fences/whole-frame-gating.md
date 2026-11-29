# Per-buffer readiness gating versus whole-frame submit, and the safety layer

This note decides nothing. It records what the code does today and the
options, so that docs/sync-fences.md or SoW §7 work can cite it. Nothing here
ran on a board. Nothing is claimed for M1 to M3. No hardware claim, no timing.

Tags on every statement:

- **read from source**: a statement about a file of this repository at the
  commit this note was written on (f08511d), cited as `file:line`. Paths
  without a directory are in `crates/composition-core/src`.
- **host**: shown by a host test on the fake backend. The ten tests of
  `crates/composition-fake/tests/readiness_safety.rs` passed when this note
  was written (`cargo test -p composition-fake --test readiness_safety`).
  They are host simulations, not hardware results.
- **inferred**: reasoned from the above, not seen to happen.

## The gap

Readiness is a property of one buffer: one `ReadyToken` per buffer
(readiness.rs:1-9, read from source). A submission is one whole frame: the
buffers of every layer go to the backend together (engine.rs:440-465, read
from source). So one pending buffer on a non-safety layer decides the fate of
the safety layer's update in the same frame (inferred).

## What the code does today

### Backend that does not wait (the default)

- `waits_for_readiness()` defaults to `false` (backend.rs:106, read from
  source).
- `plan_frame` gives such a backend no tokens (engine.rs:354-360, read from
  source).
- `commit` runs `check_submit_with(..., waits)` over every buffer of the frame
  (engine.rs:455-457, read from source). It returns `BufferNotReady` for the
  first buffer that is pending, failed or timed out (presentation.rs:476-484,
  read from source).
- The refusal comes before `backend.commit` (engine.rs:455-464, read from
  source). Nothing is committed, the old frame stays, and no event is queued.
- The error names the pending buffer only (presentation.rs:484, read from
  source).
- Host: with the app layer pending and the safety buffer ready, the two-layer
  frame returns `BufferNotReady(APP)`, the commit count is unchanged, and the
  old safety buffer stays on screen
  (readiness_safety.rs:201-223, test
  `pending_app_buffer_in_the_frame_refuses_the_whole_frame_and_keeps_the_screen`).

### Backend that waits

- Pending buffers pass `check_submit_with` (presentation.rs:483, read from
  source). The engine gives the tokens to the backend and commits
  (engine.rs:458-464, read from source).
- The backend must not let the hardware latch before every token it was given
  has signalled (backend.rs:100-104, read from source). So the whole
  submission, safety layer included, is held until the slowest token signals
  (inferred from the two statements above).
- Host: the held two-layer frame does not reach the screen at vsync, the old
  safety frame stays, and the fake backend still lists the app token as
  waited on (readiness_safety.rs:226-238).
- A held commit blocks the next one unless the backend allows replacing a
  pending submission: with the slot pending and `replace_pending` false,
  `check_submit_with` returns `Busy` (presentation.rs:486-489, read from
  source). The host test sets `replace_pending` to true
  (readiness_safety.rs:227). The `Busy` case with a held commit was not run
  for this note (inferred).
- If the held token fails or times out, the whole submission is dropped and
  every buffer in it is released, the safety buffer included
  (presentation.rs:366-384, read from source). Host: the old frame stays, and
  the safety buffer stays `Ready`, but its update did not reach the screen
  (readiness_safety.rs:252-270).
- The timeout is the engine's own (`set_readiness_timeout`, engine.rs:184-190
  and 202-204, read from source). It is `None` by default (engine.rs:97, read
  from source), so with none set a held frame holds until the caller reports a
  signal or a failure (inferred).

### What the caller can do today

- The engine does not drop a layer for the caller: the commit count above
  stays unchanged (host, readiness_safety.rs:201-223).
- A frame without the pending layer is unaffected, on both backend kinds
  (host, `pending_app_buffer_outside_the_frame_does_not_delay_the_safety_frame`,
  readiness_safety.rs:179-197).
- On the waiting backend, a safety-only frame replaces the held commit. The
  held one is reported `Dropped` and its buffers `Released` (host,
  readiness_safety.rs:240-249).
- `Engine::readiness(buffer)` shows which buffer is pending (engine.rs:257,
  read from source), so the caller can find the layer to leave out. No engine
  call drops a layer (read from source: none in engine.rs).

## SoW and the safety cadence

- SoW §7 requires "no scanout of a partially rendered/unready buffer"
  (SoW.md:224, read from source). Both backend kinds meet it (host). The
  unready layer is never shown, so the gap is no breach of that line. It is a
  cost on the other layers (inferred).
- SoW §7 also asks that dropped pending frames be observable (SoW.md:227,
  read from source). The waiting backend meets it with `Dropped`. The
  non-waiting backend returns an error to the caller of `present` and queues
  no event (engine.rs:455-464, read from source).
- The AM62P path keeps an R5F-owned safety plane under latched-vsync rules
  (SoW.md:180, read from source). SoW.md:233 separates requested priority from
  enforced protection on the SoC (read from source). The engine's gating is a
  policy and protects nothing by itself (inferred).
- Cadence: if the safety layer's update must reach every vsync, a frame that
  carries a pending non-safety layer misses that vsync on both backend kinds
  (inferred; host evidence is one missed frame, not a cadence over time). How
  long it keeps missing depends on how long the token stays pending, which the
  engine bounds only if a timeout is set (inferred).
- Where the safety plane is owned by other hardware, the A53 engine's frame
  may not carry the safety layer at all (inferred from SoW.md:180; not
  checked in this repository's code). The gap then matters only where the
  engine submits the safety layer.

## Options

None is chosen here.

### A. The caller resubmits without the layer

- This is today's behaviour; no change. Host-shown by the tests above.
- For: no engine code, no ABI change, no new state. The safety-only frame
  behaves alike on both backend kinds (host).
- Against: every caller must implement it and know which buffer is pending
  (the `BufferNotReady` payload on a non-waiting backend; on a waiting backend
  no refusal comes, so it must look at `readiness()`) (inferred). One safety
  frame is lost before the caller reacts (inferred). The cadence then depends
  on caller discipline, which SoW §7 does not say the engine may rely on
  (inferred).

### B. The engine adds a layer-drop step

- When a layer's buffer is pending, the engine plans the frame without that
  layer (or with its last ready buffer) and reports it.
- For: the safety cadence does not depend on the caller; one place to test;
  an event or flag can keep the drop observable (inferred).
- Against: new engine behaviour that changes `Frame` semantics: the caller
  asked for N layers and gets N-1 (inferred). It needs a rule for which layers
  may be dropped, and no priority or safety marker on a layer was looked for
  beyond this note's reading, so none is claimed either way (inferred). It
  needs a new observable result, which touches the C ABI and the trace format
  (inferred). The core is `no_std` with fixed capacities, so extra state costs
  memory on MCU targets (inferred; no size was taken). It must also cope with the
  held-submission case, where the tokens already went to the backend
  (inferred). Callers that do not use readiness must see no change.

### C. docs/sync-fences.md states the limitation

- Write that gating is per buffer, a frame is submitted whole, and a pending
  non-safety layer holds back the safety update; the caller resubmits.
- For: cheapest; matches today's code and the host tests; keeps the design
  open (inferred).
- Against: a documented gap, not a fix. A reader checking SoW §7 plus the
  safety layer finds the cadence cost stated but unsolved (inferred). It needs
  an edit to a shared doc, which this item does not make.

### Combinations (inferred)

- A with C is today's code plus text. C is the cheapest first step in front
  of A or B, and stays true until B is built.
- B would remove the caller's burden in A. If B is built, the text of C must
  change to match.

## Not covered

- No hardware. The DRM backend's handling of a held commit
  (`crates/composition-drm/src/fence.rs`) was not read for this note. The
  waiting behaviour above is the core's contract and the fake backend's, not a
  statement about DRM or any kernel.
- The two-plane MCU backend and the C ABI were not read.
- No cadence was timed; the cadence statements are reasoning.

## Handoff

- This note changes no code and no other doc, and picks no option.
- docs/sync-fences.md §3.1 and §7 and the §7 row of docs/sow-traceability.md
  can cite it for the per-buffer, whole-frame limit, within host evidence.
- Line numbers refer to f08511d and move when the files change.
