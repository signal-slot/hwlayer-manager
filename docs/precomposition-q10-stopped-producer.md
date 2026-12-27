# Pre-composition §10 (b): the overlay changes while the producer of D has stopped

Decision note. Status: proposal, no code changed. Claims are tagged
*(inferred)* where they follow from reading the code, and *(not measured)*
where a number would be needed. Nothing here is claimed as a milestone.
`docs/precomposition-design.md` is not edited by this note.

## 1. The question

§10 (b) of `docs/precomposition-design.md` (line 420 on): when the overlay
*U* changes and the producer of the destination layer *D* has stopped, §5
refuses the blend, and the client may present a *D* of its own filled with a
background. Should the engine offer that fill?

## 2. What the code does today

- A blend marks the destination *blended* with a key: a hash of the plan
  fingerprint and of each source's id and write stamp
  (`crates/composition-core/src/presentation.rs:446-458`, `blend_key`).
  Only `begin_write` clears the mark (`presentation.rs:358-371`, line 370).
- `check_compose` (`presentation.rs:478-512`) returns `Ok(false)` only when
  the destination's mark equals the key of this plan and these sources
  (line 498: the retry of a commit that failed after its blend). Any other
  non-clear mark returns `AlreadyBlended(destination)` (line 499).
- A redrawn *U* gets a new write stamp, so its key differs even for an
  unchanged fingerprint. A stopped *D* producer therefore means: first
  frame blends, any later frame with a changed overlay is refused. The
  mark is also `BLENDED_SPOILED` after a failed blend
  (`record_blend`, `presentation.rs:521-545`), which no key equals.
- The engine does it in `commit_untraced`
  (`crates/composition-core/src/engine.rs:655-790`): `check_submit_with`,
  then the `ENGINE_WRITABLE` check of *D* (line 708), `check_compose`
  (~line 605), then the blend (~line 612-645), `record_blend`, then the
  backend commit. The failed checks write nothing. A failed blend fails the
  commit with `Error::Blend` after `record_blend(.., ok=false)`.
- The planner only picks a *D* with `ENGINE_WRITABLE`, linear
  XRGB8888/ARGB8888, not aliased by another shown layer
  (`crates/composition-core/src/planner.rs:960-1021`, `composition_refusal`:
  `COMPOSE_WRITABLE`, `COMPOSE_ALIAS`, `COMPOSE_FORMAT`). A spare buffer
  that meets those conditions is an ordinary *D* to the planner.
  `Plan::fingerprint` hashes buffer ids, rectangles, z, alpha, blend and
  transform (`planner.rs:464-488`), so a frame naming the spare is a
  different plan from one naming the original *D*.
- The blender contract is one method,
  `Blender::blend(&mut self, dst, ops: &[BlendOp]) -> Result<u32, BlendError>`
  (`crates/composition-core/src/blender.rs:56-59`), synchronous;
  `BlendOp` has `src`, `src_rect`, `dst_rect` (same size), `alpha`, `mode`
  (`blender.rs:20-32`). A `BlendMode::Opaque` op at full alpha is a
  copy of the source rectangle (`crates/composition-blend/src/lib.rs:99`,
  `:433`: the "no blend needed" predicate) *(inferred: I read the doc and the
  predicate, not a pixel test of an Opaque copy over an ARGB destination)*.
- C side: `ce_blender` is `{ user, blend }`
  (`crates/composition-ffi/src/lib.rs:~607-612`), `CBlender::blend`
  marshals at most `MAX_BLEND_SOURCES` ops on the stack
  (`lib.rs:~642-668`, `MaybeUninit` array), `ce_set_blender` checks the
  size (`lib.rs:2210-2222`), and `ce_abi_check_precompose` compares
  `size_of::<ce_blender>()` (`lib.rs:1224-1234`).
- `DrmBlender` implements `Blender::blend` only
  (`crates/composition-drm/src/blend.rs:539`); reference only here.
- `Frame` is `{ output, layers }` (`crates/composition-core/src/types.rs:253`)
  and is mirrored by `ce_frame`; it has no room for an extra buffer without
  an ABI change.

The existing pattern already works *(inferred from the code above, and from
the adversarial test at `crates/composition-fake/tests/precompose_adversarial.rs:253`
that pins `AlreadyBlended`)*: the client registers a spare `ENGINE_WRITABLE`
buffer, `begin_write`, draws the background, `finish_write`, and presents a
frame naming the spare as *D*. The refusal only concerns the *same* *D*.

Two facts shape every option:

1. The engine does not know what *D* looked like before the blend. After the
   first blend, *D*'s buffer holds background + overlay. Any "refill" needs
   the background from somewhere else.
2. *D* in the previous frame is submitted or scanned out, so a spare cannot
   be written while it is the one on screen (`check_compose` returns
   `BufferInUse`, `presentation.rs:503-505`). A live overlay needs at least
   two spares that alternate *(inferred)*.

## 3. Options

### Option 1: keep the refusal, document the client pattern

The client keeps two engine-writable spares, fills one with the background
(its own drawing, or a copy of its last *D*), presents it as *D*.

- C ABI: none. `ce_blender`, `ce_abi_check*` unchanged.
- no_std / thumbv7em: none; no new code in the core. The client pays one
  full-buffer fill per overlay change, on its side, with its own cache
  handling *(not measured)*.
- Blended rule, traces: unchanged. The spare is drawn through
  `begin_write`/`finish_write`, which clears *blended* (line 366).
- `composition-blend`, `composition-drm`: unchanged.
- Weakness: every client reimplements the fill, the map/cache handling, and
  the two-spare rotation, and a client in C has no helper. Nothing is wrong
  in the engine.

### Option 2: an engine-run fill into a client-registered spare

The client registers spare buffers (`ENGINE_WRITABLE`) and a background
buffer *G* (any registered buffer, e.g. a snapshot of D taken before the
first blend, or a solid-colour buffer it owns). Before presenting, it asks
the engine to fill the spare from *G*. The engine runs it through the
blender, and the spare is then a fresh, not-blended, ready buffer.

Two ways to express the fill:

- **2a, a `BlendOp`-only copy.** The fill is `BlendOp { src: G, src_rect,
  dst_rect, alpha: ALPHA_OPAQUE, mode: Opaque }` for the whole spare, passed
  to the existing `Blender::blend`. No trait change.
  - C ABI: no change to `ce_blender`, `ce_blend_op` or the callback. One new
    entry point is needed for the engine call (`ce_prepare_background`, see
    §5) and a new `ce_abi_check` is not needed for it if it takes only
    scalars (`engine`, `spare`, `background`, rect); adding it changes no
    existing struct size.
  - no_std / thumbv7em: one `BlendOp` on the stack (about 40 bytes
    *(inferred from field sizes)*), no allocation, no dependency.
  - A solid colour needs *G* to be a real buffer. That is the cost.
- **2b, a defaulted `Blender::fill(dst, rect, argb)`.** Solid colour without
  a *G*. The default body returns `Err(BlendError::Unsupported)`, so
  `composition-blend` and `composition-drm` compile unchanged.
  - C ABI: `ce_blender` would need a second function pointer. That changes
    `size_of::<ce_blender>()`, so `ce_abi_check_precompose` and the header
    change, and an old caller built with the old header is refused by
    `ce_set_blender` (size check, `lib.rs:2220`) *(inferred)*. A way
    around it is a second table `ce_filler` and `ce_set_filler`, leaving
    `ce_blender` as it is.
  - no_std: a defaulted method has no cost; the C side adds one more
    `Option<fn>` (8 bytes on thumbv7em is 4).
  - `DrmBlender` returns `Unsupported` for fill until someone implements it;
    the client would then see `BlendError::Unsupported`.

Both: the engine-side bookkeeping is the same.

- Blended rule: the fill is a fresh frame. The spare must be registered,
  `ENGINE_WRITABLE`, not in use on any output, not `writable` by a producer,
  and (for 2a) *G* ready with no readiness token pending. After a successful
  fill the spare is `Ready`, mark cleared; after a failed fill it is marked
  `BLENDED_SPOILED`-like (call it *dirty*: refused as a *D* until filled
  again or redrawn). This is the same discipline as `record_blend`'s failure
  branch (`presentation.rs:528-531`), so no new state is needed: reuse
  `BLENDED_SPOILED` *(inferred)*.
- Traces: a new `TraceEvent::Fill { buffer, pixels }` (the trace enum is
  `crates/composition-core/src/trace.rs`; `Compose` is at line 68), recorded
  only when tracing is enabled.
- Effect on commit order: none. The fill is a separate call before
  `commit`, so `commit_untraced` keeps its order (check, blend, record,
  backend) and the "a failed check writes nothing" property.

### Option 3: the engine keeps an unblended copy of D

Rule out. `composition-core` has no allocator and no dependencies. A copy
means one buffer-sized region per destination (a 1280x720 XRGB frame is
3.5 MiB; 800x480 is 1.5 MiB *(inferred arithmetic)*), which the core cannot
own: it sees only opaque `BufferId`s (`blender.rs:6-9`). Making it work
means the client registers a "shadow" buffer per *D*, which is Option 2 with
the shadow as *G* plus an automatic copy-before-first-blend inside `commit`.
That puts a full-buffer copy on the commit path of every first blend, in a
core that today only calls the blender once per frame. On an MCU with a few
MiB of RAM, the extra copy per destination is the dominant cost *(not
measured)*. ABI effect: a new registration call and flag; thumbv7em effect:
none in the core itself, large in client RAM. Not recommended.

### Option 4: planner fallback onto a plane

When the overlay changes and *D* is blended, plan again without the
composition and put the overlay on a plane if one is free.

- Planner effect: `plan_with_mask` already tries planes first, so this only
  helps when a plane is free; the composition exists *because* there was
  none (`planner.rs:635`, composition is the fallback). With no free plane
  the fallback has nothing to offer, so it does not answer the question; it
  is an optimisation for frames that did not need a composition at all.
- C ABI, no_std, traces, blend, drm: none, it is the existing planner.
- It cannot be made a guarantee, so the refusal remains for the case that
  matters. Not a replacement; nothing to implement.

## 4. Comparison

| | Option 1 | 2a (copy op) | 2b (fill method) | 3 (shadow copy) | 4 (plane) |
| --- | --- | --- | --- | --- | --- |
| core code | none | one engine method | + trait method | engine copy in commit | none |
| `ce_blender` size | same | same | changes, or second table | same | same |
| new C entry point | no | yes | yes | yes | no |
| `Blender` trait | same | same | defaulted method | same | same |
| composition-blend / -drm | same | same | compile unchanged, fill unsupported | same | same |
| client pixel work | all | none (needs *G*) | none | none | none |
| RAM on MCU | 2 spares | 2 spares + *G* | 2 spares | + shadow per D | none |
| solves the case | yes | yes | yes | yes | no |

## 5. Recommendation

**Adopt Option 2a.** Keep the §5 refusal (Option 1 stays valid), and add an
engine-run fill from a client-registered background buffer into a
client-registered spare, expressed as an `Opaque` `BlendOp` through the
existing `Blender::blend`. Reasons *(inferred)*:

- It changes no existing struct, no `ce_blender` layout and no trait, so
  `composition-blend` and `composition-drm` compile unchanged and
  `ce_abi_check*` need no new field *(inferred: the new C function takes
  scalars only)*.
- The blended rule is unchanged for the commit path; the fill is a fresh
  frame in the same sense as `begin_write`, and a failed fill spoils the
  spare exactly as a failed blend does.
- A solid colour is covered by a *G* the client owns; 2b can be added later
  as a defaulted method if a platform wants a hardware fill.
- Option 3 costs RAM and commit time; Option 4 does not answer the case.

The write-up of the client pattern (Option 1) stays the fallback and should
be in the header documentation.

### Implementation sketch (for item q10b-code; not done here)

In `crates/composition-core`:

- `Presentation::check_fill(&self, spare, background) -> Result<(), PresentError>`
  : both registered; `spare` not `writable`, not in use on any output
  (`BufferInUse`), no pending readiness token (`BufferNotReady`);
  `background` ready, no token, `background != spare`
  (`PresentError::BufferAliased` is new, or reuse `UnknownBuffer`: choose in
  the code item; leaning to a new variant). Event queue needs no room (a
  fill releases nothing).
- `Presentation::record_fill(&mut self, spare, ok: bool)`: `ok` clears
  `blended` to `BLENDED_NO`, otherwise sets `BLENDED_SPOILED`; the spare is
  `Ready` afterwards (as after `finish_write`; `writable` false). Also bumps
  the write stamp, so that a blend key taken before the fill is not equal to
  one after *(inferred need: `blend_key` uses `entry.write`, line ~390)*.
- `Engine::fill_buffer(&mut self, spare, background, blender: Option<&mut dyn Blender>) -> Result<u32, Error>`:
  1. `check_fill`; both buffers must have the same size info available
     (`BufferInfo`); the spare must have `ENGINE_WRITABLE`
     (`Error::PlanMismatch` is wrong here: add `PresentError::NotEngineWritable(BufferId)`);
  2. `blender` is `None` -> `Error::Blend(BlendError::NoBlender)`, nothing
     written;
  3. one `BlendOp { src: background, src_rect = dst_rect = full spare rect, alpha: ALPHA_OPAQUE, mode: Opaque }`
     to `blender.blend(spare, &[op])`;
  4. `record_fill`, trace `TraceEvent::Fill { buffer, pixels }`
     (new variant, `#[non_exhaustive]` check needed before adding *(not
     verified)*), return pixels.
  Stack use: one `BlendOp` and one small array; no allocation.
- Errors: `PresentError::NotEngineWritable(BufferId)`, and optionally
  `PresentError::BufferAliased(BufferId)`. Both are new enum variants;
  the exhaustive matches over `PresentError` in `composition-ffi`'s
  `describe` (and anywhere else) must be extended in the same item *(not
  checked: grep for exhaustive matches in the code item)*.
- C API (only if the item exposes it): `ce_fill_buffer(engine, spare,
  background)` in `crates/composition-ffi/src/lib.rs` and
  `include/composition_engine.h`, using the blender registered by
  `ce_set_blender`. Scalars only: no `ce_abi_check*` change; if a struct
  is added after all, `ce_abi_check_precompose` is extended in the same
  commit. The `CBlender` path is reused (`lib.rs:~642`).
- Out of scope for that item: `composition-blend`, `composition-drm`,
  `docs/precomposition-design.md`.

Tests, `crates/composition-fake/tests/precompose_stopped_producer.rs`
(fake backend and a recording fake blender):

1. `stopped_producer_changed_overlay_is_refused_without_fill`: baseline,
   first frame blends into *D*, the overlay is redrawn, the same frame is
   refused `AlreadyBlended`, nothing is written (blender call count
   unchanged, no events).
2. `fill_then_blend_into_spare_keeps_overlay_live`: producer of *D* stops;
   `fill_buffer(spareA, G)`, present frame with *D = spareA*; overlay
   redrawn; `fill_buffer(spareB, G)`, present with `spareB`; run 50
   iterations alternating, all committed, blender saw one fill and one
   blend per frame.
3. `fill_into_buffer_on_screen_is_refused`: spare submitted or scanned out
   -> `BufferInUse`, no blender call.
4. `fill_into_writable_or_unflagged_buffer_is_refused`: spare in
   `begin_write` state -> `BufferNotReady`; spare without
   `ENGINE_WRITABLE` -> `NotEngineWritable`.
5. `fill_without_blender_is_refused_before_anything_changes`: `NoBlender`,
   the spare keeps its state and mark.
6. `failed_fill_spoils_the_spare`: blender fails the fill; the spare is
   refused as a *D* (`AlreadyBlended`) until filled again or redrawn; a
   second successful fill recovers it.
7. `commit_failure_after_blend_into_the_spare`: fill ok, blend ok, backend
   commit fails (fake backend failure injection); retry of the same plan
   commits without a second blend (`Ok(false)` path); then the overlay
   changes, the same spare is refused `AlreadyBlended`, and a new fill
   makes it usable again.
8. `commit_failure_then_producer_comes_back`: after test 7's failure the
   original producer of *D* does `begin_write`/`finish_write` and the
   original *D* is presented with the new overlay; blends once, spare is
   released at the latch; the spare can be filled again afterwards.
9. `producer_comes_back_between_fill_and_commit`: fill the spare, then the
   client presents the original *D* instead; the spare stays ready and
   unblended, no event is lost.
10. `fill_does_not_accept_the_spare_as_its_own_background`: `background ==
    spare` refused.
11. `trace_records_fill_before_compose` (with tracing on): order `Fill`,
    `Compose`, `Commit`; with tracing off, no trace entries and the same
    results.
12. `plan_with_two_compositions_in_one_frame` is **not** part of this file:
    that belongs to §10 (c).

Build checks for the code item: the five project checks of
`scripts/check-all.sh`, including both thumbv7em builds
(`scripts/check-all-README.md:39-40`). The note itself ran none of them; it
changes no code.

## 6. What this note did not do

- No measurement of the cost of a full-buffer fill on any board
  *(not measured)*; §9 of the design note and plan #492 own that.
- `composition-drm` and `composition-blend` were read for reference only.

## 7. Status after the follow-up items (plan #497)

Added later; the sections above are the original proposal.

- `Engine::fill_buffer` records `TraceEvent::Fill` (line `ev=fill`), in
  order Fill, Compose, Commit, and nothing when tracing is off; every
  `fill_buffer` error code is covered by trace tests (test 11 above is
  implemented). The earlier statement "No C entry point and no trace event
  yet" no longer holds.
- `ce_fill_buffer` exists in `crates/composition-ffi/src/lib.rs` and
  `crates/composition-ffi/include/composition_engine.h`, taking the
  `ce_blender` table. Caveat: `CE_ERR_BLEND_UNSUPPORTED` can mean a size
  mismatch (the spare is unchanged) or the blender refusing (the spare is
  spoiled).
- `drm-harness` has `--max-compositions 2` and `--precompose-fill` (row
  `precompose-fill`, a stopped producer presenting a filled spare).
- Stack frame of `ce_fill_buffer`: 656 bytes on armv7r, host build,
  2026-12-26; thumbv7em not measured
  (`docs/precomposition-ffi-fill-stack.md`).
- Board runs, all **non-milestone CPU blends, not hardware composition**,
  no M1-M3 claim: `docs/observed/ok3572-c-precompose-fill-multi-2026-12-26.md`
  (not composed over `--source master`),
  `docs/observed/ok3572-c-lease-precompose-fill-multi-2026-12-27.md`
  (composed through a one-plane lease),
  `docs/observed/rpi4-precompose-fill-multi-2026-12-26.md` (not composed
  over master, A5 BLOCKED),
  `docs/observed/rpi4-lease-precompose-fill-multi-2026-12-27.md`,
  `docs/observed/armadillo-x2-precompose-fill-multi-2026-12-26.md`,
  `docs/observed/nanopc-t6-2-precompose-fill-multi-2026-12-26.md` (not
  observed: no connected output). The RK3588 runs are still owed.
  `scripts/vkms-vm-test.sh` could not run on the task machines.
- Still open: fill cost of the C blender on boards (plan #492); the
  separate-buffer form only if §2 of the design note is challenged.
