# Design note: converting `Advice` into a binding `Plan` (WP5-03 open item)

Date: 2026-12-01. Status: **proposal for the owner. Nothing is decided and no code is written or changed by this note.** Options are listed without ranking. Every claim about current code is tagged **read from source (2026-12-01)** with `file:line` at the integration tip `d0bbcde`; anything about performance or footprint is **not measured**.

Context: [`open-issues.md`](open-issues.md) WP5-03 lists "conversion of `Advice` to `Plan`" as left open. [`advisory-planner-design.md`](advisory-planner-design.md) §6 item 9 records the current behaviour ("no conversion"), and [`wp5-03-decisions.md`](wp5-03-decisions.md) §9 lists the options (a) none, (b) a helper, (c) `commit` accepts an `Advice`, all `Decision: open (owner)`. This note adds the detail those two lack: what a `Plan` needs, and what each shape costs.

## 1. What exists today

* **`Advice` is not a `Plan`** (read from source (2026-12-01)): `Advice` holds per-layer `LayerAdvice { placement, blocker, reasons }`, an optional composition-target `Assignment`, the composed run and two counters (`crates/composition-core/src/advise.rs:99-107`). `Placement::Plane` carries an `Assignment` as in a `Plan` (`advise.rs:51-57`); the composition target's assignment has `layer == COMPOSE_LAYER` (`advise.rs:46`, `:122`). The doc comment calls it "Not a `Plan` and not accepted for a commit" (`advise.rs:98`).
* **`Plan` is only made by the planner** (read from source (2026-12-01)): its fields are private (`crates/composition-core/src/planner.rs:234-240`), its only constructor is `pub(crate) const EMPTY` (`planner.rs:244-257`), and it is filled by `plan_into` (`planner.rs:313` ff.) behind `plan`/`plan_with` (`planner.rs:302`, `:318`). A plan carries a `fingerprint` of the frame and a `generation` (`planner.rs:236-239`); `generation` is `pub(crate)` and is set by the engine in `plan_frame` (`engine.rs:412`).
* **Commit checks three things** (read from source (2026-12-01)): `plan.generation == engine.generation` else `Error::StalePlan` (`engine.rs:440-442`, again after backend events at `:463`), `plan.matches(frame)` else `Error::PlanMismatch` (`engine.rs:443-445`; `matches` compares output and fingerprint, `planner.rs:270-272`), and the presentation bookkeeping, including buffer readiness (`engine.rs` `check_submit_with`, after `:466`; `PresentError::BufferNotReady`, `presentation.rs:487-492`).
* **How advice is produced** (read from source (2026-12-01)): `advise` calls `Prepared::evaluate` (`advise.rs:591-646`). For a composed candidate it builds a *reduced frame*: the composed run's layers are hidden, one layer is replaced by a synthetic layer whose buffer is the composition target (`self.target_id`), source and destination are the whole output (`advise.rs:600-621`), and `plan_into` is run on that reduced frame against a `BufferLookup` that knows the target (`advise.rs:623-633`). The plan found is **discarded** after `build` extracts the assignments (`advise.rs:344-353`, `:750` ff.). So a binding plan for the reduced frame exists transiently inside `advise` and is not returned.
* **Engine commit paths** (read from source (2026-12-01)): `Engine::validate` returns a `Plan` (`engine.rs:346`), `Engine::commit(frame, plan)` takes it (`engine.rs:425`), and `Engine::present` does both on one stack plan (`engine.rs:544-552`). The C API exposes only `ce_present` for this (`crates/composition-ffi/src/lib.rs:966`; header `crates/composition-ffi/include/composition_engine.h:362`); there is no C `Plan` type (read from source (2026-12-01): `grep` of `Plan` in the header finds only the `ce_advise` doc at `:599`). `ce_advise` is at `lib.rs:1411`; its caller check wraps `&Plan` and is the only place C code sees a plan, as a callback argument (`lib.rs:1511`).
* **Crate constraints** (read from source (2026-12-01)): `composition-core` is `#![no_std]`, allocation-free, no `unsafe` (`crates/composition-core/src/lib.rs:3`, `:21`); `Plan` is `Copy` with a `FixedVec<Assignment, MAX_LAYERS>` (`planner.rs:233-240`). Thumbv7em builds are `cargo build --locked -p composition-core --target thumbv7em-none-eabihf` and the staticlib equivalent (`.github/workflows/ci.yml:58` ff.).

## 2. What a `Plan` needs that `Advice` lacks

1. **A frame it matches.** `Plan::matches` compares a fingerprint of `(output, layers: buffer, source, destination, z_order, alpha, blend, transform)` (`planner.rs:275-297`). The advice's plans are for the *reduced* frame (hidden run + synthetic layer), whose fingerprint differs from the caller's frame. A converted plan therefore has to be committed with the reduced frame, not the original. The caller must be able to obtain that frame; today nothing returns it (read from source (2026-12-01), `advise.rs:600-633`: it lives on `evaluate`'s stack).
2. **The composition buffer as a real, registered buffer.** The planner needs `BufferInfo` for every layer buffer via `BufferLookup` (`planner.rs:27-31`, `PlanError::UnknownBuffer`, `:138`). In `advise` the target's metadata is synthesised from `ComposeTarget` and an internal id (`advise.rs:40-48`, `target_id`); an engine has no such buffer. The caller must render the composed layers into a buffer, register it, and make it `Ready`. Advice does not require that (decision 10: "buffers need not be `Ready`", `advisory-planner-design.md` §6.10).
3. **Buffer readiness.** Commit refuses buffers that are not `Ready` unless the backend waits (`presentation.rs:487-492`; `engine.rs` `plan_frame` hands readiness tokens only to a waiting backend, `engine.rs:369-376`). A converted plan is valid for commit only once the composed and promoted buffers are ready. `advise` neither reads nor needs this.
4. **Binding plane ids and positions.** `Assignment { layer, plane, plane_index, zpos, source, destination }` (`planner.rs:212-231`) is already inside `Placement::Plane`, but the layer index refers to the *original* frame, while a plan for the reduced frame indexes the reduced frame (same length, same indices, hidden layers have no assignment). The synthetic layer takes the index of the lowest layer of the run (`advise.rs:603`, `target_layer = self.order[r_low]`). So indices line up, but the rule is implicit and must become a documented contract if conversion is offered.
5. **Backend validation.** A `Plan` is "validated" in that the planner ran the caller's `accept` on it (`planner.rs:318-326`; engine: `backend.check`, `engine.rs:382-400`). `advise`'s `accept` is the same kind of callback, with an extra `Option<usize>` target index (`advise.rs:344-350`), so a plan that advise's check accepted has passed the backend's check *at that time*. Between advice and commit, capabilities or the device can change (`Error::StalePlan`, `engine.rs:440`, `:463`; `DeviceLost`). A converted plan must carry the engine's `generation` at conversion time, or it will be refused or, worse, be stale-but-accepted.
6. **Output and capability identity.** Advice takes the caller's `&Capabilities` (decision 11). A plan committed through an engine is checked against the engine's own capabilities via `generation`. Advice computed against a different `Capabilities` value (a C caller can pass any) must not become a plan for an engine.

## 3. Options

Each option keeps the stateless `advise` unchanged unless stated. All API shapes are **inferred** sketches, not code.

### Option A: leave them separate (current; wp5-03-decisions §9 (a))

* **API:** none. The caller builds its own frame from the advice (hide the composed run, add the composition layer), registers the buffer and calls `Engine::validate` / `present` as it does for any frame.
* **What it relies on:** `Engine::validate` re-plans from scratch (`engine.rs:346`), so the result is binding by construction. The advice is a hint about *which* frame to build, not an assignment to apply.
* **no_std / footprint / thumbv7em:** no change. Footprint: nothing added. Not measured.
* **`ce_advise` and header:** unchanged. The C caller already has `ce_present` for the binding step.
* **Costs:** the caller does a second plan (cost not measured); the second plan may differ from the advised assignment (different plane choice) or fail, since it is an independent search. The reduced-frame rule (item 1 above) is only documented by `advise`'s tests, not an API.
* **Tests needed:** none new for the mechanism. One host test that documents the recipe would help: from an `Advice`, build the reduced frame by hand, `plan` it, and assert success and `promoted()` agreement. Read from source (2026-12-01): `crates/composition-core/tests/advise.rs` already checks that the reduced frame plans (`wp5-03-decisions.md` §9, evidence); the recipe test would use only public API.

### Option B: a fallible conversion, `Plan::try_from_advice`-style (wp5-03-decisions §9 (b))

* **API shape (inferred):**
  ```rust
  // in composition-core, next to advise.rs
  pub struct ReducedFrame { /* copy of layers, MAX_LAYERS; Copy */ }
  impl ReducedFrame { pub fn frame(&self) -> Frame<'_>; }
  pub enum ConvertError { Mismatch, NoCompose, UnknownBuffer(BufferId), Backend(..), .. }
  pub fn plan_from_advice<L: BufferLookup>(
      advice: &Advice, frame: &Frame<'_>, caps: &Capabilities, buffers: &L,
      compose_buffer: Option<BufferId>,
      accept: impl FnMut(&Plan) -> Verdict,
  ) -> Result<(ReducedFrame, Plan), ConvertError>;
  ```
  The function rebuilds the reduced frame (as in `advise.rs:600-621`, with the caller's real composition buffer id in place of the internal one), then **re-runs the check** on the advised assignments rather than trusting them. `Plan`'s private fields mean the code must live in `composition-core` (inside `planner.rs` or with `pub(crate)` access).
* **Engine side:** a plan needs `generation`, which is `pub(crate)` and engine-owned. Either the function is an `Engine` method (`Engine::plan_from_advice`, would change `engine.rs`) or the plan has generation 0 and `commit` rejects it with `StalePlan` unless generations coincide. So B is realistically `Engine::validate_advised(frame, advice)`; the free-function form is only usable for non-engine callers (a compositor with its own commit).
* **no_std / footprint / thumbv7em:** all in `composition-core`, fixed-size, no allocation: a `ReducedFrame` is `MAX_LAYERS` layers by value (stack use grows by about one frame copy; not measured). Fits the `no_std` constraint (`lib.rs:21`). Code size: not measured. Both thumbv7em builds must keep passing; a new public type adds to the `composition-core` API surface only.
* **`ce_advise` and header:** `ce_advise` is unchanged. A C caller can only use B through a new engine call, e.g. `ce_present_advised(engine, frame, advice, compose_buffer, ..)`, which needs a C `ce_advice` input type (today `ce_advice` is output only) and `ce_abi_check_advise` growth or a new check. That is the ABI-versioning question of §6.7 again (`advisory-planner-design.md`). It would touch `lib.rs` and the header, which the plan says wait for the sync-fence work.
* **Costs:** fallible by design: advice may be stale, the check may refuse, the caller's buffer may be unknown. Success is *not* guaranteed even for fresh advice, because the plane choice has to be re-derived or verified.
* **Tests needed:** advised plan equals `plan` of the reduced frame on the existing scenes (`advise_scenes.rs`, fuzz); advice from a different frame or different capabilities returns `Mismatch`; unknown or missing composition buffer; backend refusing on conversion where `advise`'s check accepted (simulate a latch change); `StalePlan` after a capability change between advice and conversion; `commit` of the converted plan succeeds in `composition-fake`; round trip under the seeded random scenes; thumbv7em builds; if C: FFI layout and edge-case tests mirroring `crates/composition-ffi/tests/advise.rs`.

### Option C: re-plan with the advised assignment as a hint

* **API shape (inferred):** no `Advice` to `Plan` function. Instead `plan_with` (or `Engine::validate`) gets an optional preference, e.g. `SearchLimits` plus `hint: Option<&[PlaneId]>`, and the planner tries the hinted plane per layer first, falling back to its normal search.
  ```rust
  pub struct PlanHint<'a> { pub planes: &'a [Option<PlaneId>] } // by frame layer index
  pub fn plan_hinted<L: BufferLookup>(frame, caps, buffers, limits, hint, accept) -> Result<Plan, PlanError>;
  ```
  This also answers the "plane stickiness" item (Q4 in `engine-advise-stateful-design.md`).
* **Why it is attractive:** the result is always a normal planner `Plan`: validated, with the engine's generation, with no second notion of "advised plan". It cannot disagree with `validate`.
* **Costs:** it changes the planner's search order (`planner.rs`, the hot path of `present`); it must not change results when no hint is given (a regression risk on every existing test); and the caller still has to build the reduced frame (item 1), so on its own it does not remove the caller's work. Whether the hint makes planning cheaper is **not measured**.
* **no_std / footprint / thumbv7em:** in `composition-core`, no allocation; the hint is a slice borrowed from the caller. Code size and stack: not measured. Both thumbv7em builds must pass.
* **`ce_advise` and header:** `ce_advise` unchanged. A C hint would be a new field in `ce_frame` or a new function; changing an existing `repr(C)` struct breaks `CE_ENGINE_SIZE`-style ABI checks (`ce_abi_check`, `lib.rs:785`), so a new function and check is the conservative form.
* **Tests needed:** with an empty hint the result equals today's for the whole existing planner suite (property test on seeded scenes); a legal hint is honoured; an illegal or stale hint is ignored, not an error; a hint never makes an otherwise plannable frame fail; determinism; the stateful tests in `advise_stateful.rs` could feed their remembered assignment as the hint.

### Option D (variant of B): conversion only for non-composed advice

* **API shape (inferred):** a conversion that succeeds only when `Advice::is_direct()` (`advise.rs:144`), i.e. no composition target, so the plan is for the caller's own frame and has no synthetic layer. For composed advice it returns `Err(NeedsComposition)`.
* **Effect:** removes items 1 and 2 of §2 (no reduced frame, no composition buffer); only readiness, generation and re-check remain. It covers only the case where advice says "everything fits", which is the case where re-running `validate` is least needed (the planner already succeeds), so the benefit is **not measured** and may be small.
* **no_std / ce_advise / tests:** as B, with fewer tests; the C surface would be `ce_present` unchanged.

## 4. Summary of effects

| | A separate | B conversion | C hint | D direct-only |
|---|---|---|---|---|
| Changes `planner.rs` / `engine.rs` | no | yes (engine for generation) | yes (planner order) | yes (engine) |
| `no_std`, no allocation (`lib.rs:21`) | unchanged | kept (fixed arrays) | kept | kept |
| thumbv7em builds | unchanged | must be re-run | must be re-run | must be re-run |
| `ce_advise` signature | unchanged | unchanged | unchanged | unchanged |
| New C function | none | yes if C wants it | optional | none |
| Binding result | `validate` re-plans | re-checked advised plan | planner result | re-checked, direct only |
| Footprint / speed | not measured | not measured | not measured | not measured |

## 5. Questions for the owner (nothing decided)

1. Is a binding conversion wanted at all, or is "advice picks the frame, `validate` picks the planes" (A) enough? An upstream compositor (Weston) commits through its own path and needs none of B to D (`wp5-03-decisions.md` §9, Upstreaming).
2. If wanted: B (reuse the advised plane choice) or C (re-plan with a hint)? B couples `Advice` to `Plan` internals; C leaves `Advice` as it is.
3. Who owns the reduced frame (item 1): returned by the conversion, or rebuilt by the caller?
4. Timing: any C-visible form edits `lib.rs`, the header and likely `engine.rs`, which the plan holds back until the sync-fence work is done.

## 6. What this note does not claim

* It does not decide, rank or implement anything; the sketches in §3 are inferred and have not been compiled.
* No timing, stack, power or code-size figure exists for any option: all **not measured**. The thumbv7em statements are about what must be re-run, not results.
* The claims about a compositor's use are inferred; no real compositor or board committed a plan from advice.
* Line numbers are at `d0bbcde` (2026-12-01) and will drift; `engine.rs` and `lib.rs` are under change by the sync-fence work.
