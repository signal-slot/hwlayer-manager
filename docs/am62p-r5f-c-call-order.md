# AM62P R5F board test: C API call order and return codes

Desk note, 2026-11-29. M3-05 input. It describes the order of C API calls in
`tests/board/am62p_r5f/src/`, not the behaviour of any board. Every claim is
tagged "read from source (file:line)".

Files read: `crates/composition-ffi/include/composition_engine.h` (H),
`crates/composition-ffi/src/lib.rs` (L), `backends/twoplane/ce_twoplane.c`
(T.c), `backends/twoplane/ce_twoplane.h` (T.h), and
`tests/board/am62p_r5f/src/scenes.c` (S), `main.c` (M), `hw_am62p.c` (HW).
There is no top-level `include/composition_engine.h` at this commit; H is the
header the board test includes.

## 0. A premise that does not hold

The brief expected `check` before `check_submit`. The C API has no such
functions: the exported list is H:297-343 plus the advise calls, and `lib.rs`
exports no `ce_check` (read from source (H:297-343, L:711-1298)). `check` is a
member of the backend table (`ce_backend_ops.check`, H:235) that the engine
calls itself. Section 2 describes the order that results.

## 1. Setup order

All in `setup()` (S:208-275), called first by `scenes_run` (S:314).

| # | Call | Where | On failure the code |
|---|------|-------|---------------------|
| 1 | `CE_ABI_CHECK()` | S:213 | `false`: logs "header and library disagree", returns false. Read from source (S:213-216). First call of setup, before any engine or backend call. |
| 2 | `ce_twoplane_init(&backend, hw, &port, dev)` | S:226 | Nonzero: logs the value, returns false (S:228-231). It returns `-CE_TWOPLANE_ENODEV` if `port->device_ready(dev)` says no, else 0 (T.c:260-281, T.h:133-136). Read from source. |
| 3 | `hw->safety_front`, `hw->safety_buffer` | S:232-233 | NULL, equal, or zero size: logs, returns false (S:235-238). Driver calls, not C API. |
| 4 | app buffer size against the panel | S:239 | Logs, returns false (S:239-243). |
| 5 | fill the five records of `table[]` | S:244-253 | No call, no failure path. |
| 6 | `ce_engine_init(storage, sizeof, &ce_twoplane_ops, &backend)` | S:255 | NULL: logs, returns false (S:256-259). H:305-307 gives NULL for storage too small or misaligned, or a NULL argument; `lib.rs` also tests `size < size_of::<ce_engine>()` (L:761-766). Read from source. |
| 7 | `ce_register_buffer` for each of five records, `CE_MODIFIER_LINEAR` | S:260-270 | `rc != CE_OK`: logs id and value, returns false at the first (S:265-269). |

Notes, all read from source:
- Backend binding is step 2 plus step 6: the backend struct is the `ctx`, the
  table is `ce_twoplane_ops` (S:255, T.c:253-258). H:224-225 and H:308 need
  `ctx` to outlive the engine; `backend` is a file-scope static (S:44).
- Storage is a file-scope `_Alignas(CE_ENGINE_ALIGN)` array of
  `CE_ENGINE_SIZE` bytes (S:45), as H:33-35 asks.
- `ce_twoplane_init` registers the vsync callback with the driver (T.c:279,
  HW:99-102). From then on the callback can run in interrupt context, before
  the engine exists (step 6). It reads only the backend struct (T.c:50-58).
- `main()` enables the display output and the panel backlight before
  `scenes_run`; these are driver calls, not C API (M:102-108).
- A setup failure prints "RESULT FAIL (setup)" and no scene runs (S:314-317).

## 2. Per-scene order

`scene()` (S:166-206) calls `ce_present` once per scene (S:176) and never
calls `check` itself. The order inside the engine:

1. `ce_present` rejects NULL engine or frame, `layer_count > MAX_LAYERS` and
   null layers, copies the layers, then calls `engine.0.present` (L:23-51 of
   the function body at L:884-941).
2. `Engine::present` collects backend events, then `validate_into` (planning;
   it calls the backend's `check` per candidate), then `commit`
   (`crates/composition-core/src/engine.rs:374, 464, 530-538`; seen only
   through those lines, outside this note's reading list).
3. The backend's `commit` repeats the check before any write:
   `twoplane_commit` starts with `twoplane_check` and returns its code
   (T.c:154-162). Read from source.

What the order guarantees for the refused scenes (read from source,
S:344-353, T.c:114-152, 154-231):
- Scenes 6 (no safety layer), 7 (no layer) and 8 (a safety buffer that is not
  one of the driver's two) expect `CE_ERR_BACKEND_REJECTED`, zero commits and
  zero releases (S:347-353).
- `twoplane_check` returns `CE_ERR_BACKEND_REJECTED` for no safety layer
  (T.c:122-124) and for a safety buffer that is neither the one on the plane
  nor the driver's back buffer (T.c:133-139). It only queries the driver
  (`hw->safety_buffer`).
- Every hardware write in `twoplane_commit` comes after the check
  (T.c:158-219), so a refused frame has written nothing, which the scene
  tests as `written == expect_commits` and `latched == commits`
  (S:177, S:184).
- Header: "On failure nothing changed and *info (if not NULL) says why."
  (H:326-327). Backend codes: "check and commit return CE_OK, or one of
  CE_ERR_BACKEND_REJECTED (this assignment does not work, another might),
  CE_ERR_BACKEND_BUSY, CE_ERR_DEVICE_LOST, CE_ERR_BACKEND_UNKNOWN_BUFFER."
  (H:226-229). `check`: "Would the hardware take this? Must not change the
  display." (H:234).
- The board test passes `&info` but never reads it; it compares only the
  returned status (S:174, S:176, S:184).

Around `ce_present` (read from source):
- Only when `st == CE_OK` does it wait for the presented event (S:179-181); a
  refused scene polls nothing.
- It then reads `commit_count` and `latched_count` (S:182-183) and holds the
  scene (S:197).
- Drawing before a scene: `ce_begin_write` except on the first draw of a
  buffer (S:282), pixels written and the cache flushed (S:94, S:109), then
  `ce_finish_write` (S:299). A refused call logs "DRAW" (S:301-304).

## 3. The vsync and latch path

Vsync callback (interrupt context), read from source:
- `vsync_cb` increments `b->vsyncs`, calls `note_latch`, then
  `port->wake(wake_arg)` (T.c:50-58). The driver trampoline forwards to it
  (HW:94-97). `note_latch` reads `hw->latched_count` and moves the pending
  submission to the latched slot (T.c:40-48). The wake is `k_sem_give`
  (M:53-56). No C API engine function is called from the callback.

Main thread (all engine calls), read from source:
- `ce_engine_init`, `ce_register_buffer`, `ce_begin_write`,
  `ce_finish_write`, `ce_present`, `ce_poll_event` (S:255, 264, 282, 299,
  176, 144).
- Backend callbacks run inside those calls. `commit` takes `irq_lock` around
  its read and its write of the shared `latched` and `pending` fields
  (T.c:167-170, 220-229); `poll_event` does the same (T.c:237-249). H:223-224:
  backend functions are "called ... from within engine calls only".
- `wait_presented` (S:136-163) drains `ce_poll_event` until it returns not 1,
  stops if presented or in error, else calls `env->wait_wake(POLL_MS)`, a
  `k_sem_take` with timeout (M:63-66), up to `PRESENT_TIMEOUT_MS`. Header:
  "Call it regularly: the engine only learns about latches here." (H:334).
- Not called: `ce_set_latch_timeout`, `ce_advance_time` (no match in S, M).

## 4. Teardown order

Read from source: there is none. `scenes_run` prints RESULT (S:355-360); `main`
ignores its result (M:110) and sleeps forever (M:112-115). There is no
`ce_unregister_buffer` call, no removal of the vsync callback and no final
event drain. The header says "There is nothing to destroy." for the engine
(H:309) and has no destroy function (H:297-343); `ce_twoplane` has no deinit
(T.h:130-138). The callback keeps counting `backend.vsyncs` after the run.

## 5. Functions used and return codes

For functions with no code list of their own, the header gives only the
groups at H:48-79.

| Function | Codes the header gives | Board test |
|----------|------------------------|------------|
| `ce_abi_check` (H:297-302) | `true` if sizes agree | Handled: false ends setup (S:213). |
| `ce_engine_init` (H:310) | pointer, NULL for bad storage or argument | Handled: NULL ends setup (S:256). |
| `ce_register_buffer` (H:313) | `ce_status`, none named | Handled: nonzero ends setup, value logged (S:265). |
| `ce_begin_write` (H:317) "Fails while it is in use." | `ce_status` | Handled: nonzero logged, scene fails (S:282, 301); value not interpreted. |
| `ce_finish_write` (H:319) | `ce_status` | Handled the same (S:299-304). |
| `ce_present` (H:328) | `CE_OK` or a code of H:48-79; `*info` on failure | Handled: status compared with the expected one (S:184); `*submission` used when OK (S:180). Ignored: `*info`. |
| `ce_poll_event` (H:336) "1 ... 0 ... or a negative status" | 1, 0, negative | Handled: negative sets `bad_event` (S:153-155), 1 consumed (S:144-152). The negative value is not logged. |
| `ce_event.kind` (H:262-272) | PRESENTED, DROPPED, RELEASED, DEVICE_LOST, CAPABILITIES_CHANGED, LATCH_TIMEOUT | PRESENTED and RELEASED counted; any other kind sets `bad_event` without telling them apart (S:145-150). |
| `ce_twoplane_init` (T.h:137) | 0, `-CE_TWOPLANE_ENODEV` | Handled: nonzero ends setup (S:228). |
| `ce_buffer_state`, `ce_unregister_buffer`, `ce_set_latch_timeout`, `ce_advance_time`, `ce_advise`, `ce_explain_layer` | n/a | Not called (no match in S, M). |

## 6. Open questions for a real firmware integration (M3-05)

1. `twoplane_commit` returns `CE_ERR_BACKEND_BUSY` while a latch is
   unreported (T.c:167-173), and the board test counts any unexpected status
   as a failed scene (S:184). What retry rule does a firmware that presents
   at its own pace use?
2. Which context calls the engine in the firmware, given H:10 ("call it from
   one context, or lock") and a vsync callback in interrupt context?
3. What stops the vsync callback and the engine when the firmware restarts or
   shuts down a display, given that the board test has no teardown?
