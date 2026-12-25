# Pre-composition §10 a: does `validate` return the composition before commit?

Decision note for the first open question of §10 of
`docs/precomposition-design.md`. It reads the code as it is on `main`
(line numbers are of that tree). Everything below about speed is *not
measured* here; no board was used and no milestone is claimed.

## 1. What a client learns today

**Rust.**

- `Engine::validate_with(frame, mask)` returns a `Plan`
  (`crates/composition-core/src/engine.rs:417`); `validate` is the same with
  an empty mask (`engine.rs:496`). It runs `plan_frame` (`engine.rs:539`)
  which asks the backend `check` for each candidate and writes nothing to
  `Presentation`: no buffer state, no blended mark, no event. Only the trace
  gets a `Validate` and `Check` entries (`engine.rs:528`, `:569`).
- `Plan::composition()` (`planner.rs:435`) gives the `Composition`: the
  destination layer (`planner.rs:346`) and the sources, each with layer index,
  source and destination rectangle (`planner.rs:322-347`). `Plan::assignments()`
  (`planner.rs:422`) holds the planes only. So the client sees, before commit,
  which layers are blended and into which layer's buffer.
- A plan is bound to its frame by fingerprint (`planner.rs:454`, `:460`) and
  to the capabilities by `generation`; `commit_untraced` refuses a stale plan
  or another frame (`engine.rs:661-665`).
- The *blended* rule is **not** applied at validate. It is applied at commit
  by `check_compose` (`presentation.rs:478`), which refuses a destination
  blended for another plan (`AlreadyBlended`), not ready, or on screen. The
  client can read `Engine::buffer_blended` (`engine.rs:424`) beforehand; there
  is no C getter for it (grep of `crates/composition-ffi/src/lib.rs` finds
  none; `ce_buffer_state` is at `lib.rs:1370`).

**C.** `ce_validate_mask` (`crates/composition-ffi/src/lib.rs:1901`) calls
`validate_with` and writes a `ce_composition` (`lib.rs:593`, filled by
`composition_to`, `lib.rs:1799`; header `composition_engine.h:818-827`) on
`CE_OK`, before any commit. `ce_present_mask` (`lib.rs:1957`) validates and
commits in one call and writes the same structure afterwards.
`ce_abi_check_precompose` (`lib.rs:1224`) pins the sizes.

**`advise()`** (`crates/composition-core/src/advise.rs:344`;
`advise_with_memory`, `advise_stateful.rs:817`) is the other direction: it
returns no `Plan`, is "not accepted for a commit" (`advise.rs:97`), assumes the
*client* draws one contiguous run into a `ComposeTarget` buffer
(`advise.rs:9-17`, `:40`) and reports per layer a `Placement` and `Blocker`
(`advise.rs:51-91`). It models client-side composition; it does not know
about engine-writable buffers, the compose mask or the blender.

## 2. What the client cannot yet do

1. Nothing needs to be given back: the composition is already returned. A
   client that dislikes it simply does not commit the plan. We pin that in
   `crates/composition-fake/tests/precompose_validate_return.rs`: validate
   changes no buffer, queues no event, writes no pixel; a different frame
   committed afterwards blends nothing and the trace has no `Compose`.
2. It cannot learn from `validate` that the commit will be refused with
   `AlreadyBlended`, `BufferInUse` or `BufferNotReady`: those are
   bookkeeping, checked at commit. In Rust `buffer_blended` and
   `buffer_state` answer it; in C only `ce_buffer_state` exists.
   (Pinned by `validate_does_not_see_the_blended_rule`.)
3. It cannot ask "the composition with this mask, and without that
   layer" except by validating again with another mask; each call is a full
   search (cost *not measured*; `compose_search` is bounded by
   `SearchLimits`).
4. It cannot see the cost of the blend before drawing (pixels per source are
   derivable from the rectangles; time is the blender's).

None of (2)-(4) is the §10 question. The question is whether the composition
should come back so the client can draw something else; for that, it already
does.

## 3. Options

### A. Keep as is (validate returns the plan with its composition)

- Behaviour: as §1. The "veto" is a decision of the client: skip the commit.
  Declining leaves no state to undo (tests above).
- C ABI: no change. `ce_composition`, `ce_abi_check_precompose` stay.
- no_std / thumbv7em: no change. `Plan` is `Copy` with `FixedVec`s, no
  allocation (`planner.rs:387`); `Composition` holds
  `FixedVec<BlendSource, 15>` on the stack (`planner.rs:345-348`).

### B. A veto / redraw path: the client re-validates with a smaller mask

- Behaviour: today's engine already supports it: `validate_with(frame,
  LayerMask::EMPTY.with(k))` for each subset; an empty mask refuses a
  frame that does not fit. The test `declining_by_revalidating_with_an_empty_mask_changes_nothing`
  pins that the refusal leaves no mark. A dedicated veto call would add
  nothing the mask does not already express.
- C ABI: none needed (`ce_validate_mask` takes `compose_mask`). A new
  `ce_veto` would be a new function, and no structure.
- no_std: none for the current form. A search-all-masks helper would run
  `plan_frame` up to 2^n times (n <= 15): bounded only by `SearchLimits`,
  cost not measured; reject unless bounded explicitly.

### C. An engine API that returns the composition without a plan

- Behaviour: e.g. `Engine::explain_composition(frame, mask) -> Composition`,
  skipping `backend.check`. The result would be unverified by the backend, so
  a client could draw for a composition that `validate_with` then refuses
  (the backend check runs per candidate inside the search,
  `engine.rs:565-585`). It would be a second, weaker answer to a question
  `validate_with` answers fully.
- C ABI: a new function and, to be useful, a new or reused `ce_composition`;
  every new function is a new symbol to keep. `ce_abi_check_precompose`
  unchanged if `ce_composition` is reused.
- no_std: no allocation if it returns the `Composition` by value (about
  15 x `BlendSource` plus counters, a few hundred bytes of stack; inferred
  from the field layout, not measured).

### D. Fold it into `advise()`

- Behaviour: `advise` would report "composed by the engine, into layer k" in
  place of `Compose`. But `advise` is stateless and deliberately returns no
  `Plan` (`advise.rs:4-7`); it takes `BufferLookup`, not engine state, so it
  cannot know the `ENGINE_WRITABLE` flag unless `BufferInfo` or the lookup
  trait grows it, and it would have to run the backend's `check`, which
  `advise` takes as a caller closure. It would duplicate `compose_search`
  (`planner.rs` ~540-680) in a second search with a second set of rules
  that tests (`advise_vs_plan.rs`) would have to keep equal. The two answer
  different client models: client draws (advise) versus engine draws
  (plan).
- C ABI: `ce_layer_advice`, `ce_advice` and `ce_compose_target` change
  (`composition_engine.h:608-660`), so `ce_abi_check_advise` changes and
  every existing C client rebuilds.
- no_std: `Advice` is `Copy` with `FixedVec`s; extra fields add stack; no
  allocation. Cost of the doubled search: not measured.

## 4. Recommendation

**Option A: keep as is.** §10 a is answered by the code: `validate_with` and
`ce_validate_mask` return the composition before any commit, validation is
free of side effects, and a client that declines just commits another frame
or validates again with a smaller mask. `advise()` stays the answer for the
client-draws model; do not fold the two (D), and do not add a plan-less
engine query (C): it would be unverified by the backend.

No engine or C ABI change is recommended. No item for core or ffi follows
from this note. Two small optional additions a later plan may take, none
required to close §10 a:

1. A C getter for the blended mark (`ce_buffer_blended(engine, buffer) ->
   int32`, new symbol, no structure and no `ce_abi_check` change), so a C
   client can see before commit what Rust sees with `buffer_blended`
   (`engine.rs:424`). Wording of §10 can then say: "the composition is
   returned by `validate_with`; whether the blend will be accepted is
   `buffer_blended`/`buffer_state`".
2. Docs: say in §3.3/§10 that validate does not apply the blended rule.

The tests in `precompose_validate_return.rs` pin the behaviour: validate
changes nothing; declining by another frame or an empty mask blends
nothing and adds no `Released` or `Compose`; validating twice and committing
the older plan is accepted (equal plans); an older plan for another
composition into the same destination is `AlreadyBlended`; a commit failure
after the blend leaves the destination blended until `begin_write`.
