# Pre-composition §10 (c): several compositions per frame, and blends into a layer other than the lowest of a run (decision note)

Decision note, written 2026-12-25, against commit `79cc615d8665` (tip of
`main`). It settles the third open question of §10 of
[`precomposition-design.md`](precomposition-design.md), which it does not
edit. Tags: **read from source** is stated by this repository's code at that
commit, with `file:line`; **inferred** is concluded from that code or from
arithmetic; **measured on host 2026-12-25** is a figure the compiler printed
on this machine (rustc 1.100.1) from a scratch crate that is not committed;
**not measured** is everything else. Nothing here is a board result, and
nothing counts toward M1, M2 or M3: a pre-composed frame is a CPU-written
framebuffer (design note §1).

The question has two parts:

1. **Several compositions per frame.** Today a plan holds at most one; a
   frame that needs two separated runs is refused with `NoPlane`.
2. **Blending into a layer other than the lowest of a run.** Today the
   destination *D* is always the lowest layer of its run.

## 0. What the code does today

**Planner (read from source).**

- The module documentation states the rule: one composition per frame, two
  separated runs refused with `NoPlane`, one `SearchLimits` budget shared by
  every plane search of a call (`crates/composition-core/src/planner.rs:47`).
- `SearchLimits` has two public fields, `steps` (default 20 000) and
  `backend_checks` (default 32) (`crates/composition-core/src/planner.rs:289`).
  Many callers build it as a struct literal without `..Default::default()`,
  for example `crates/composition-fake/tests/sow6_unmet_report.rs:501` and
  `tools/liftoff-crosscheck/src/real.rs:1148`. A new field would break them.
- `MAX_BLEND_SOURCES = MAX_LAYERS - 1` (`crates/composition-core/src/planner.rs:334`),
  with `MAX_LAYERS = 16` (`crates/composition-core/src/limits.rs:13`).
- `Composition` holds a destination index and a
  `FixedVec<BlendSource, MAX_BLEND_SOURCES>` (`crates/composition-core/src/planner.rs:347`).
  It derives `Clone, Copy, Debug, PartialEq, Eq` but not `Default`, and
  `FixedVec<T, N>` requires `T: Default` (`crates/composition-core/src/fixed.rs:12`).
- `Plan` stores `composition: Option<Composition>` (`crates/composition-core/src/planner.rs:391`).
  `Plan::composition()` returns `Option<&Composition>` (`crates/composition-core/src/planner.rs:435`).
  Callers rely on that exact type: `tools/drm-harness/src/precompose.rs:258`
  calls `plan.composition().copied()`, and `composition_to` in the FFI takes
  `Option<&Composition>` (`crates/composition-ffi/src/lib.rs:1799`).
- `plan_with_mask_into` first runs the plane search with no composition. It
  calls `compose_search` only for a non-empty mask and a `NoPlane` or
  `BackendRejected` error (`crates/composition-core/src/planner.rs:262`).
- `compose_search` is `#[inline(never)]` so that its tables use stack only
  for a frame that needs a composition (`crates/composition-core/src/planner.rs:548`).
  It keeps `visible`, `infos` and `order` tables of `MAX_LAYERS` entries
  (`crates/composition-core/src/planner.rs:635`). It tries run lengths
  `1..count` (`crates/composition-core/src/planner.rs:687`) and, for each
  length, every bottom position from the lowest up
  (`crates/composition-core/src/planner.rs:688`). Each candidate is built as a
  local `Composition` (`crates/composition-core/src/planner.rs:706`), moved
  into the plan (`crates/composition-core/src/planner.rs:728`), and then a
  plane search runs on what is left of the budget.
- `composition_refusal` checks the §4.2 conditions of one run
  (`crates/composition-core/src/planner.rs:960`). The last condition is
  `COMPOSE_ALIAS`: *D*'s buffer may not be shown by any other visible layer
  of the frame (`crates/composition-core/src/planner.rs:1017`). It checks
  nothing about *D*'s own plane alpha or blend mode (see §2.4).
- The test `two_separated_runs_are_refused`
  (`crates/composition-core/tests/precompose_plan.rs:351`) pins the
  one-composition rule. `plane_alpha_is_allowed`
  (`crates/composition-core/tests/precompose_plan.rs:587`) accepts a
  composition whose *destination* has plane alpha `0xC000`.

**Engine and buffer states (read from source).**

- `commit_untraced` refuses a plan with a composition and no blender before
  anything changes (`crates/composition-core/src/engine.rs:655`). It checks
  the one destination with `check_compose` (`crates/composition-core/src/engine.rs:721`),
  blends (`crates/composition-core/src/engine.rs:776`), records the blend and
  so releases the sources (`crates/composition-core/src/engine.rs:781`), then
  calls the backend (`crates/composition-core/src/engine.rs:826`). It emits one
  `TraceEvent::Compose` after the submission is recorded
  (`crates/composition-core/src/engine.rs:879`).
- *Blended* is one `u64` per buffer (`crates/composition-core/src/presentation.rs:161`):
  `BLENDED_NO`, `BLENDED_SPOILED` (a failed blend), or a key.
  `blend_key` hashes the **frame-wide** plan fingerprint together with each
  source's id and write stamp (`crates/composition-core/src/presentation.rs:446`).
- `check_compose` returns `Ok(false)` when *D* already holds this key (a
  retry), and `AlreadyBlended` for any other blended value
  (`crates/composition-core/src/presentation.rs:478`). It reserves event
  room for `submit_reserve()` plus the distinct sources of **its own** call
  (`crates/composition-core/src/presentation.rs:507`).
- `record_blend` sets *blended* and emits `Released` at once for every
  source that is not in use (`crates/composition-core/src/presentation.rs:536`,
  emit at `:540`).
- The `Blender` trait has one method, `blend(dst, ops)`, which is
  source-over only (`crates/composition-core/src/blender.rs:56`).
- `TraceEvent::Compose` carries one `destination` and one `blended` mask
  (`crates/composition-core/src/trace.rs:68`).

**C API (read from source).**

- `CE_MAX_BLEND_SOURCES` is 15 (`crates/composition-ffi/src/lib.rs:218`,
  `crates/composition-ffi/include/composition_engine.h:808`).
- `ce_composition` is one composition: sources, destination, count,
  `blended` mask and `has_composition` (`crates/composition-ffi/src/lib.rs:582`,
  `crates/composition-ffi/include/composition_engine.h:821`).
- `ce_validate_mask` (`crates/composition-ffi/src/lib.rs:1888`) and
  `ce_present_mask` (`crates/composition-ffi/src/lib.rs:1942`) each write one
  `ce_composition` through `composition_to` (`:1917`, `:1989`).
- The size of `ce_composition` is checked by `ce_abi_check_precompose`
  (`crates/composition-ffi/src/lib.rs:1213`; header
  `crates/composition-ffi/include/composition_engine.h:864`). The main
  `ce_abi_check` (`crates/composition-ffi/src/lib.rs:1173`) checks the
  core structures and `CE_ENGINE_SIZE` = 28672 (`crates/composition-ffi/src/lib.rs:107`),
  which is a compile-time upper bound on `Engine<CBackend>` (`:319`).
- The header says the C blender's `blend` is "called from within
  ce_present_mask only, with 1 to CE_MAX_BLEND_SOURCES ops"
  (`crates/composition-ffi/include/composition_engine.h:852`). It does not
  say how many times per call.

**Sizes, measured on host 2026-12-25.** A scratch crate outside the tree,
depending on `composition-core` at `79cc615d8665`, printed these values of
`size_of` through a const array-length mismatch. It was not committed.

| Type | x86_64 | thumbv7em-none-eabihf |
| --- | ---: | ---: |
| `Plan` | 1544 | 1344 |
| `Composition` | 616 | 548 |
| `Option<Composition>` | 624 | 552 |
| `BlendSource` | 40 | 36 |
| `Assignment` | 56 | 48 |
| `FixedVec<C, 2>`, C a copy of `Composition`'s layout with `Default` | 1240 | 1100 |
| `FixedVec<C, 4>` | 2472 | 2196 |
| `FixedVec<C, 8>` (= `MAX_LAYERS / 2`) | 4936 | 4388 |
| Shared pool: `FixedVec<(u8, u8, u8), 8>` + `FixedVec<BlendSource, 15>` | 640 | 572 |

So **inferred** from the table, replacing `Option<Composition>` in `Plan`
gives these thumbv7em sizes: 1892 bytes with two compositions (+548, +41 %),
2988 with four, 5180 with eight, and about 1364 with the shared pool. The
x86_64 sizes are 2160, 3392, 5856 and about 1560.

**Update (plan #497, 2026-12-26):** host-build stack frames on armv7r are
6488 bytes for `ce_present_multi` and 656 bytes for `ce_fill_buffer`;
thumbv7em is not measured. Compiler figures, not board figures; see
[`precomposition-ffi-fill-stack.md`](precomposition-ffi-fill-stack.md).
`drm-harness` has `--max-compositions 2`. Board runs (non-milestone CPU
blends, not hardware composition, no M1-M3 claim) are linked from §10 of
[`precomposition-design.md`](precomposition-design.md):
`docs/observed/ok3572-c-precompose-fill-multi-2026-12-26.md` (not composed
over master),
`docs/observed/ok3572-c-lease-precompose-fill-multi-2026-12-27.md`,
`docs/observed/rpi4-precompose-fill-multi-2026-12-26.md`,
`docs/observed/rpi4-lease-precompose-fill-multi-2026-12-27.md`,
`docs/observed/armadillo-x2-precompose-fill-multi-2026-12-26.md` and
`docs/observed/nanopc-t6-2-precompose-fill-multi-2026-12-26.md` (not
observed: no connected output). RK3588 runs are still owed;
`scripts/vkms-vm-test.sh` could not run on the task machines.

The stack frames of `compose_search` and `ce_present_mask` are **not
measured**. This machine has neither a nightly toolchain nor `llvm-readobj`,
which `scripts/measure-ffi-stack-armv7r.sh` needs. The last figures of that
script (`scripts/measure-ffi-stack-armv7r-README.md`, 2026-11-29: a
`ce_present` frame of 4024 bytes on armv7r) predate pre-composition, and
therefore predate the `Option<Composition>` in `Plan`.

## 1. Part 1: several compositions per frame

### 1.1 When it helps at all

Each composition's *D* takes a plane, and every layer that is not blended
takes one too. A frame with *k* compositions therefore needs at least *k*
planes on its output (**inferred**). An output with one plane, such as
LCDIFv3 or the Armadillo-X2's one plane per CRTC, never gains from *k* > 1.
The gain is on controllers with two or more planes whose layer stack has
writable destinations in two places, separated by a layer that may be
neither blended nor blended into. The fixture of
`two_separated_runs_are_refused` is that shape: two writable backgrounds,
each with a small overlay, two planes, and layer 2 kept out of the mask.

### 1.2 Options for the plan

**Option A: keep one composition (today).**
- Behaviour: unchanged. §10 (c) is closed with "refused, by design".
- C ABI: none.
- no_std/thumbv7em: none. `Plan` stays 1344 bytes on thumbv7em (measured on
  host 2026-12-25).

**Option B: up to `MAX_COMPOSITIONS` disjoint compositions in a
`FixedVec<Composition, MAX_COMPOSITIONS>` inside `Plan`.**
- `Composition` gains `Default` (an empty composition with destination 0),
  which `FixedVec` requires. That is additive.
- `Plan::composition()` keeps its signature and returns
  `self.compositions.first()`. `Plan::compositions() -> &[Composition]` is
  new. No caller changes, `drm-harness` included (`precompose.rs:258`).
- C ABI: `ce_composition` and `ce_abi_check_precompose` are unchanged, and
  so are `ce_validate_mask` and `ce_present_mask`. New entry points return
  an array of the existing struct (§1.8). `CE_ENGINE_SIZE` does not change:
  the engine holds no `Plan`, and the opt-in adds one small field, which
  the compile-time bound at `lib.rs:319` guards (inferred).
- no_std/thumbv7em: every `Plan` grows whether or not the opt-in is used,
  because the capacity is a constant. The cost is about 548 bytes per
  composition slot beyond the first on thumbv7em (from the measured table).
  With `MAX_COMPOSITIONS = MAX_LAYERS / 2 = 8`, `Plan` is about 5180 bytes.
  That is more than the whole 4024-byte `ce_present` frame of 2026-11-29,
  and each `Plan` on the stack (`validate_with` returns one by value,
  `ce_present_mask` keeps one) pays it. With `MAX_COMPOSITIONS = 2`, `Plan`
  is about 1892 bytes. No dependency or `unsafe` is added.

**Option C: a shared source pool.** `Plan` holds one
`FixedVec<BlendSource, MAX_LAYERS - 1>` for the sources of every
composition, plus a small header per composition (destination, start,
length). The total fits in one pool because disjoint compositions blend at
most `MAX_LAYERS - 1` layers between them.
- no_std/thumbv7em: the cheapest. `Plan` is about 1364 bytes on thumbv7em
  even for eight compositions (inferred from the measured pool size).
- API: `Plan::composition()` can no longer return `&Composition`, because
  a composition's sources are no longer stored in a `Composition`. It would
  become a borrowed view type, which breaks `precompose.rs:258` (a file
  left alone because of #492) and `composition_to`'s signature. A hybrid
  (the first composition stored whole, the others in a pool) keeps
  `composition()`. It then has two types for one concept, and
  `compositions()` has to yield views. Its cost is about the same as
  option B with two compositions (inferred: 552 + about 500 bytes).
- C ABI: the same as option B. The C side never sees the Rust layout.

### 1.3 How many, and how the opt-in is given

- **Capacity.** `pub const MAX_COMPOSITIONS: usize = 2` in `limits.rs`,
  with `const _: () = assert!(MAX_COMPOSITIONS >= 1 && MAX_COMPOSITIONS <= MAX_LAYERS / 2)`.
  Two covers the case §4.1 refuses ("two separated runs"). Raising it is a
  one-constant change at about 548 bytes per slot on thumbv7em, or a move to
  option C. Neither is justified before a frame needs three (inferred).
- **Opt-in.** Not a field of `SearchLimits`, because struct literals of it
  exist (§0). The engine gets
  `Engine::set_max_compositions(n: usize)`, clamped to
  `1..=MAX_COMPOSITIONS`, with a default of 1, and a getter. The planner gets
  `plan_with_compose(frame, caps, buffers, limits, compose: LayerMask,
  max_compositions: usize, accept)`. `plan_with_mask` is that function with
  `max_compositions = 1`, so its behaviour stays as it is.

### 1.4 Search order and cost

**Order.** Fewer compositions first, then fewer blended layers, then the
lowest positions:

1. Planes only (unchanged).
2. One composition, exactly today's loop (`planner.rs:687-760`): run length
   ascending, then the lowest *D* first.
3. Only if step 2 ends in `NoPlane` or `BackendRejected` and the opt-in
   allows two: pairs of disjoint runs. The total number of blended layers
   *m* ascends; for each *m*, the pair (*b1*, *len1*, *b2*) ascends
   lexicographically. Runs are disjoint when the second *D* lies above the
   top of the first run. The two runs may be adjacent.

Putting "fewer compositions" before "fewer layers" breaks with the letter of
§4.3 ("as few layers as the model allows"), for three reasons (inferred):

- With the opt-in on, a frame that one composition places is planned
  exactly as it is without the opt-in. The opt-in only rescues frames that
  are refused today, which a property test can check (§3.1, test 11).
- Fewer destinations are written. That means fewer producers bound by the
  redraw contract of §3.1, and fewer `AlreadyBlended` hazards.
- `compose_search` stays as it is, and the new code runs only after it.

Blend cost follows the covered pixels, not the number of layers, and no cost
model exists (CLAUDE.md, design note §4.3). Neither order is a cost
optimum.

**Combinatorics.** For *n* visible layers there are C(*n*, 2) single runs
and C(*n*, 4) disjoint pairs: a pair is fixed by choosing its four boundary
positions. For *n* = 16 that is 120 runs and 1820 pairs. Three runs would
be C(16, 6) = 8008 (computed, not measured). The work splits as follows:

- **Qualification table.** `composition_refusal` depends on one run only
  (its conditions, `COMPOSE_ALIAS` included, look only at that run and the
  frame). It is evaluated once per run into a table of `MAX_LAYERS` `u16`
  masks (bit *len* of entry *b* means that run qualifies), 32 bytes. Pairs
  then cost two table lookups each, not two refusals.
- **Plane-count prefilter.** A pair whose remaining layers outnumber the
  output's planes is skipped without a plane search. This applies only to
  step 3, so that step 2 keeps its exact step consumption, and with it its
  `LimitExceeded` behaviour.
- **Budget.** Each plane search draws on the same `SearchLimits` as today
  (`planner.rs:635-652`). The worst-case number of plane-search steps is
  therefore still `limits.steps`, and backend checks are still at most
  `limits.backend_checks`. The pair enumeration outside the plane search is
  at most 1820 table lookups for *n* = 16 and uses no steps (inferred).

**Stack.** Step 3 goes into its own `#[inline(never)]` function, called
only from `compose_search` after step 2 has failed. A frame that does not
need two compositions does not pay for its frame. Its locals are the
qualification table (32 bytes), the two chosen runs, and the `visible`,
`infos` and `order` tables, which are passed by reference from
`compose_search` and not copied. The compositions are built in place in
`plan.compositions`, not as a local `Composition` (548 bytes on thumbv7em)
moved in as `planner.rs:706/728` does. **Not measured**; the measurement is
`scripts/measure-ffi-stack-armv7r.sh` on a node with nightly and
`llvm-readobj`.

### 1.5 The blended rule with several destinations

Destinations are distinct buffers, and no destination is the source of
another composition. `COMPOSE_ALIAS` (`planner.rs:1017`) already forbids
*D*'s buffer to any other visible layer, the other compositions' layers
included (inferred). A source buffer may appear in two compositions, for
example one overlay buffer shown twice.

Commit order, extending design note §5:

1. `check_submit_with`, as today.
2. For **every** composition, before anything is written: the writable flag
   (else `PlanMismatch`) and `check_compose(D_i, sources_i, fp)`, which
   gives `needed_i`. One more check covers all compositions together: event
   room for `submit_reserve()` plus the distinct sources of every
   composition that is needed. Today's per-call reserve
   (`presentation.rs:507`) counts one composition only. Any failure
   returns with nothing written and nothing released.
3. Blend the needed compositions bottom first, and record each with
   *blended* set or spoiled, **without** releasing. On the first failed
   blend, stop. `D_1 … D_{i-1}` hold their keys, `D_i` is spoiled, and
   `D_{i+1} …` were not touched and stay not blended. Return
   `Error::Blend`.
4. Release, once each, the sources of the compositions whose blend ran,
   the failed one included, as today. The order is composition bottom first,
   then source order, then buffer. Sources of compositions not reached are
   not released: they were not read, as in a refused commit. A source shared
   with a later composition is therefore never released before the last
   blend that reads it.
5. Backend `commit`. If it fails, every blended `D_i` keeps its key.

**Retries (inferred from `check_compose`'s rule, unchanged):**

- *Commit failure after both blends, retried with the same plan:* every
  `D_i` holds its key, so `check_compose` returns `Ok(false)` for each, and
  no blender call is made before the commit.
- *Blend 2 fails after blend 1 succeeded:* the same plan is refused with
  `AlreadyBlended(D_2)`. Once the producer redraws `D_2` (`begin_write`,
  `finish_write`), the same frame is planned with the same fingerprint, so
  `D_1` gives `Ok(false)` and only `D_2` is blended.
- *A producer that redraws only one destination:* if the frame is otherwise
  identical, the key of the destination that was not redrawn still matches,
  and only the redrawn one is blended. **If anything in the frame changes**
  (a layer moves, another overlay is redrawn), the frame-wide fingerprint in
  `blend_key` (`presentation.rs:446`) changes. Every *D* that was not
  redrawn is then refused with `AlreadyBlended`, even one whose own
  composition did not change. That is correct, because it never blends
  twice, but it is strict: with two destinations, one stopped producer
  blocks every changed frame.

A key per composition would remove that strictness: a hash of *D*'s buffer
and source rectangle, and for each source its layer's buffer, rectangles,
alpha, mode and write stamp. *D*'s pixels depend on nothing else (inferred).
It would also loosen the rule for the single composition, which design note
§5 states ("a different plan into it is refused"). That is the stopped
producer's question, §10 (b). This note therefore keeps the frame-wide key,
pins its behaviour in a test, and leaves the per-composition key to the
§10 (b) decision (q10b-note, q10b-code).

### 1.6 Trace

One `TraceEvent::Compose` per composition, unchanged in form, bottom first,
emitted after the submission is recorded, as at `engine.rs:879`. `pixels`
and `blend_time` are per composition; a composition with `needed = false`
(a retry) has no time, as today. The CETRACE `compose` line
(`crates/composition-trace/src/format.rs:102`) is unchanged. A reader that
assumed one `compose` line per submission sees two (inferred). That is
`m2scene` and the `stm32mp257_*` tests, which return or panic on `Compose`
and never compose. The struct gains no field, so trace consumers and the
parser need no change.

### 1.7 Backends

`DisplayBackend::commit` gets the plan as today. A backend's check callback
sees candidates with `compositions()` set, so it can tell blended layers
from missing ones. No backend in `src/` reads `composition()` today (a
search of `crates/*/src` and `backends/`, read from source). The `Blender`
trait is unchanged: it is called once per destination that needs a blend.
`composition-blend` and `composition-drm` therefore need no change. A
`DrmBlender` handed two destinations maps and syncs each in its own call
(inferred from the trait).

### 1.8 C API options

- **C1: make `ce_composition` an array, or add a count to it.** This
  changes its size, and with it `ce_abi_check_precompose`, the signatures of
  `ce_validate_mask` and `ce_present_mask`, and every C caller. Rejected.
- **C2: new entry points with the existing struct** (recommended):
  - `ce_status ce_set_max_compositions(ce_engine *, uint32_t n)`: 1 to
    `CE_MAX_COMPOSITIONS`, otherwise `CE_ERR_INVALID_ARGUMENT` and nothing
    changes.
  - `ce_status ce_validate_multi(ce_engine *, const ce_frame *, uint32_t
    compose_mask, ce_composition *out, size_t out_count, uint32_t *written,
    ce_error_info *info)`.
  - `ce_status ce_present_multi(…, uint64_t *submission, ce_composition
    *out, size_t out_count, uint32_t *written, ce_error_info *info)`.

  `out_count` must be at least the engine's current maximum, so that a
  result never has to be cut short after a commit. Otherwise the call
  returns `CE_ERR_INVALID_ARGUMENT` before planning, and nothing is written.
  The library writes `*written` entries, bottom composition first, and
  zeroes the rest up to `out_count` (`has_composition = 0`).

  `ce_validate_mask` and `ce_present_mask` keep their layout and write the
  first composition. Their documentation gains one sentence: with
  `ce_set_max_compositions` above 1 they may blend more than they report,
  and `_multi` reports all of them.

  `#define CE_MAX_COMPOSITIONS 2` goes in the header, with
  `const CE_MAX_COMPOSITIONS: usize = 2` and
  `assert!(CE_MAX_COMPOSITIONS == MAX_COMPOSITIONS)` beside the other limit
  asserts (`lib.rs:288-327`). The header's `ce_blender.blend` comment says
  it is called once per composition.
  - ABI check: no new structure, so `ce_abi_check`, `ce_abi_check_precompose`
    and their macros are unchanged. `CE_ENGINE_SIZE` stays 28672 as long as
    `size_of::<Engine<CBackend>>()` stays within it, which the compile-time
    assert at `lib.rs:319` proves on each build (inferred: one `u8` field).
    Because the plan's brief asks for it, the ffi item also adds a host
    test that `ce_abi_check_precompose` still accepts the header sizes and
    that `CE_MAX_COMPOSITIONS` agrees on both sides.
  - no_std/thumbv7em: `ce_present_multi` keeps one `Plan` on its stack
    (about 1892 bytes on thumbv7em, inferred) and writes the output array in
    place. It needs no local `ce_composition` array, which is about 556
    bytes each (inferred: 15 × 36 for the sources, three `uint32_t`, one
    `uint8_t`, padded to 4). The
    `composition-ffi-staticlib` thumbv7em build covers both.
- **C3: a new `ce_compositions { ce_composition items[CE_MAX_COMPOSITIONS];
  uint32_t count; }` struct.** It works too, but it adds a struct to the ABI
  check (`ce_abi_check_multi`) and fixes the capacity in the caller's ABI.
  C2 does neither. Not chosen.

## 2. Part 2: blending into a layer other than the lowest of the run

### 2.1 The case

Let a run, in stacking order, be `L0 … Ln`, shown over the layers on planes
beneath it, `P`. Let *D* = `Lj` with 0 < *j* ≤ *n*, let *B* = `L0 … L(j-1)`
(below *D* inside the run) and *A* = `L(j+1) … Ln` (above). Write `over`
for premultiplied source-over (`x over y = x + (1 − αx)·y`), which is
associative. The output must be `A over D over B over P`.

*D*'s buffer is scanned on one plane over `P`. *B* is not on a plane;
otherwise *B* would not be part of the run, and the run starting at `Lj`
with *D* lowest, which the search already tries, would be the plan. So
*D*'s buffer has to end up holding `A over D over B`, and that requires
writing *B* **under** *D*'s pixels.

### 2.2 When it is correct

The blend of *A* is today's source-over into *D*. The new step is
`D ← D over B` in place, a destination-over: per pixel,
`d' = d + (1 − αd)·b`, `αd' = αd + (1 − αd)·αb`. Applied once per layer of
*B* from top to bottom, it gives `D over (B(j-1) over … over B0)` by
associativity. Then *A* is blended over the result. The scanned plane
shows `(A over D over B)` over `P`, which is the required output, but only
under all of these conditions (inferred from the algebra):

1. **The plane must not change the stored pixels.** *D*'s plane alpha is
   `ALPHA_OPAQUE`. With plane alpha *p* < 1 the screen shows
   `p·(A over D over B)`, which dims *A* and *B* by *p*, instead of
   `A over p·D over B`.
2. **The buffer's alpha has to mean what the plane does with it.** *D* is
   `ARGB8888` shown with `Premultiplied`. With `Coverage` (straight alpha)
   the colour has to be renormalised, `c' = (cd·αd + cb·αb·(1 − αd)) / αd'`.
   The arithmetic of `composition-blend` does not do that: its colour is
   `s·a + d·(1 − a)` and its alpha `a + da·(1 − a)`
   (`crates/composition-blend/src/lib.rs:27-38`). With `XRGB8888` or
   `Opaque` the alpha byte is ignored on scan-out, which is case 3.
3. **If *D* is opaque** (`XRGB8888`, `Opaque`, or every pixel at α = 1):
   `D over B = D`. *B* is invisible wherever *D* covers it, so nothing
   needs to be blended under it.
4. **Every layer of *B* lies inside *D*'s clipped destination**, as the
   sources must today (`COMPOSE_BOUNDS`). The part of *B* outside *D* would
   need a plane or a buffer that *D*'s buffer is not.
5. *B* is in the mask, untransformed and unscaled, and in a blender format,
   as for *A* today.
6. The blender implements destination-over, which no blender does today.
   `Blender::blend` is source-over only (`blender.rs:56`), and so are
   `composition-blend` and `DrmBlender`.

### 2.3 The options

- **Refuse** (today's model): *D* is always the lowest layer of its run.
  - C ABI: none. no_std/thumbv7em: none.
- **Destination-over into a premultiplied *D*** (conditions 1, 2, 4, 5, 6).
  - It needs a new operation in the blender contract, for example a
    defaulted `Blender::blend_under` returning `Unsupported`, or a mode in
    `BlendOp`.
  - C ABI: a new `ce_blend_op.blend` value or a new member at the end of
    `ce_blender`, which changes its size and with it
    `ce_abi_check_precompose`.
  - It needs implementations in `composition-blend` and `DrmBlender`, both
    out of scope while #492 is open. Until they exist the planner would plan
    blends that every real blender refuses.
  - no_std/thumbv7em: no size change, but a second blend kernel in the MCU
    image.
  - Use: it only helps when `L0` is not writable or not blendable and planes
    are short. Then *B* lies inside *D* and *D* is typically large, so the
    blend copies most of *D*'s area each frame. The in-place form chose
    small overlays to avoid exactly that cost (design note §2; inferred).
- **Opaque *D* over *B*** (conditions 3, 4). This is not a blend into *D*:
  *B* is **occluded** and needs neither a plane nor a blend. It is an
  occlusion cull, a planner feature of its own, which would also help frames
  with no composition at all. It needs a third kind of layer in the plan
  (neither assigned nor blended), its own `Released` rule and trace field,
  and a new `ce_composition`-like report or an extra mask in the C API
  (an ABI change).
  - no_std/thumbv7em: one more `LayerMask` in `Plan` (4 bytes, inferred).

### 2.4 A pre-existing gap the analysis shows (inferred, not tested)

Conditions 1 and 2 apply to *D* as the **lowest** layer of a run too, which
is what the code does today. The screen shows `p·(A over D)` for a *D* with
plane alpha *p*, while the required output is `A over p·D`. And a *D* that
is `ARGB8888` with `Coverage` and pixels at α < 1 gets the
non-renormalised straight-alpha colour of §2.2. `composition_refusal`
checks neither *D*'s alpha nor its blend mode (`planner.rs:960-1022`), and
`plane_alpha_is_allowed` (`precompose_plan.rs:587`) accepts a *D* with
alpha `0xC000`. No test compares such a frame with a flat rendering; the
vkms CRC test's scenes are not checked here. This note only reports it; see
the handoff.

### 2.5 Verdict on part 2

**Refuse blending into a layer other than the lowest of its run.** *D*
stays the lowest layer of its run, in both the one-composition and the
several-composition modes. Reasons:

- It is correct only for an `ARGB8888` *D* shown premultiplied at opaque
  plane alpha, with *B* inside *D* (§2.2).
- It needs a destination-over operation that no blender has, which means a
  change to `Blender`, to the C blender table and to `ce_abi_check_precompose`,
  plus implementations in crates left alone now.
- Where it applies, it copies most of a large buffer each frame, against
  the reason for the in-place design.
- Its only cheap special case, an opaque *D*, is occlusion culling. That is
  a planner feature beyond §10, and the planner can take it as its own item
  if a frame needs it.

## Recommendation

**Part 1: option B with `MAX_COMPOSITIONS = 2`, opt-in, default 1; C API
by option C2. Part 2: refuse (D is always the lowest of its run).** Option C
(the shared pool) is the path if more than two compositions are ever
needed, at the cost of a view type for `compositions()`.

### (i) composition-core, with composition-fake tests (item q10c-core)

1. `limits.rs`: `pub const MAX_COMPOSITIONS: usize = 2;` with
   `const _: () = assert!(MAX_COMPOSITIONS >= 1 && MAX_COMPOSITIONS <= MAX_LAYERS / 2);`.
2. `planner.rs`:
   - Derive or implement `Default` for `Composition` (destination 0, no
     sources).
   - Replace `Plan.composition: Option<Composition>` with
     `compositions: FixedVec<Composition, MAX_COMPOSITIONS>`. In
     `Plan::EMPTY`, use `FixedVec::empty_filled` with a const empty
     `Composition`; that needs a `const fn` empty `FixedVec` for
     `BlendSource` (`FixedVec::empty_filled(BlendSource{..})`, which is
     already `const`).
   - Keep `composition()` with the same signature, returning
     `compositions.first()`. Add
     `pub fn compositions(&self) -> &[Composition]` (bottom first, disjoint)
     and `pub fn blends(&self, layer) -> bool` across all compositions.
   - Every `plan.composition = None` (`planner.rs:591, 726, 758, 1033`)
     becomes `plan.compositions.clear()`, and the `Some(composition)` at
     `planner.rs:728` becomes a clear and a push.
   - Add `pub fn plan_with_compose(…, compose, max_compositions, accept)`.
     `plan_with_mask` calls it with 1, and `plan_with_mask_into` takes
     `max_compositions`.
   - `compose_search` is unchanged in its loop. When it would return the
     final `NoPlane` or `BackendRejected` and `max_compositions >= 2`, it
     calls a new `#[inline(never)] fn compose_pairs(…)`. That function gets
     `&visible`, `&infos`, `&order[..count]` and the remaining budget,
     builds the 32-byte qualification table, applies the plane-count
     prefilter, enumerates pairs (total *m* ascending, then (*b1*, *len1*,
     *b2*) ascending), builds both compositions in `plan.compositions`, and
     runs `plan_planes` with the union of both blended masks. The refusal
     reasons gathered by step 2 are kept for the final error.
   - Update the module documentation (`planner.rs:47-49`): one composition
     by default, two with the opt-in, separated runs otherwise refused.
3. `engine.rs`:
   - Add a field `max_compositions: u8` (default 1), with
     `set_max_compositions(n)` clamped to `1..=MAX_COMPOSITIONS` and
     `max_compositions()`. `plan_frame` passes it through.
   - `commit_untraced`:
     - the `NoBlender` check uses `!plan.compositions().is_empty()`;
     - check every composition before any blend (§1.5, step 2);
     - blend bottom first, stopping at the first failure;
     - record each blend without releasing, then release the union (§1.5,
       step 4);
     - emit one `Compose` per composition after `submit_with`.
4. `presentation.rs`:
   - Split `record_blend` into `record_blended(destination, sources, plan,
     ok)` (state only) and a release of a deduplicated source list. Keep
     `record_blend` as the composition of the two, so that its existing
     callers and tests are unchanged.
   - Add `check_compose_room(distinct_sources: usize)`, or an
     `extra_reserve` argument to an internal variant of `check_compose`, so
     that the event room covers all compositions.
   - `blend_key` stays frame-wide (§1.5).
5. Nothing in `blender.rs`, `composition-blend` or `composition-drm`
   changes.
6. Tests, `crates/composition-fake/tests/precompose_multi.rs`, with a host
   blender that records `(dst, ops)` and can be told to fail on a given
   destination, and the fake backend's commit failure injection:
   1. `default_still_refuses_two_separated_runs`: the fixture of
      `two_separated_runs_are_refused`, through the engine, gives
      `NoPlane` with the default and with `set_max_compositions(1)`.
   2. `two_compositions_in_one_frame`: with the opt-in at 2 the plan has two
      compositions, and `composition()` equals `compositions()[0]` (the
      lower). The blender is called twice, bottom destination first. Both
      destinations are blended. The sources' `Released` events come in
      composition-then-source order before any latch. There are two
      `Compose` trace events with the right `destination` and `blended`.
      `assignments()` holds the two destinations only.
   3. `opt_in_keeps_a_one_composition_plan`: a frame that one composition
      places gives an identical `Plan` with the opt-in at 1 and at 2.
   4. `second_blend_fails_after_the_first_succeeded`: the blender fails on
      `D2`, and the result is `Error::Blend`. `D1` is blended, `D2` is
      blended (spoiled), and nothing is submitted. The same plan is then
      refused with `AlreadyBlended(D2)` and no blender call. After `D2` is
      redrawn, the same frame commits, and the blender is called for `D2`
      only.
   5. `commit_failure_after_both_blends_then_retry`: the backend fails the
      first commit after both blends. Both destinations stay blended. The
      retry of the same plan makes no blender call and succeeds. The latch
      releases as usual.
   6. `producer_redraws_only_one_destination`: after a latch, `D1` is
      redrawn and `D2` is not. The identical frame blends `D1` only and
      commits. The same frame with one layer moved is refused with
      `AlreadyBlended(D2)`, which pins the frame-wide key.
   7. `a_failed_check_writes_nothing`: `D2` not ready (between `begin_write`
      and `finish_write`) gives `BufferNotReady(D2)`. The blender is never
      called, and `D1` is not blended.
   8. `a_shared_source_is_released_once_after_both_blends`: one overlay
      buffer shown over both destinations gives one `Released`, after both
      blend calls.
   9. `event_room_counts_every_composition`: the queue is filled until
      there is room for one composition's sources but not both, which gives
      `EventQueueFull` with nothing written.
   10. `three_runs_with_two_allowed_is_no_plane` and
       `a_tight_budget_ends_in_limit_exceeded`: the budget and capacity
       bounds hold, without panics.
   11. `opt_in_only_rescues_refused_frames`: a seeded random property test.
       With the opt-in, every frame the default plans gives the same plan,
       and every new plan has disjoint compositions whose destinations are
       the lowest of their runs and engine-writable.
   12. `non_lowest_destination_is_never_planned`: a frame that only a blend
       under an opaque or premultiplied middle *D* could place is refused
       with `NoPlane`, which pins the part 2 verdict.

### (ii) C API (item q10c-ffi; `lib.rs` and the header in one commit)

1. The header and `lib.rs` define `CE_MAX_COMPOSITIONS 2`, with the Rust
   assert against `MAX_COMPOSITIONS`.
2. `ce_set_max_compositions(engine, n)`, `ce_validate_multi` and
   `ce_present_multi` as in §1.8 C2. They reuse `masked_frame`,
   `composition_to` (once per composition, written into the caller's array
   in place) and the existing `StalePlan` retry loop of `ce_present_mask`.
3. `ce_validate_mask` and `ce_present_mask` keep their layout and their
   behaviour at the default, and write the first composition. Their
   documentation states the behaviour above 1. The `ce_blender.blend`
   comment says it is called once per composition.
4. `ce_composition`, `ce_blend_op` and `ce_blender` are unchanged, so
   `ce_abi_check`, `ce_abi_check_precompose` and `CE_ENGINE_SIZE` keep
   their values. The ffi item adds a test in
   `crates/composition-ffi/tests/` that the C side (through the compiled C
   test) and Rust agree on `CE_MAX_COMPOSITIONS`, and that the ABI checks
   still pass.
5. C tests: two compositions through `ce_present_multi`; `out_count` too
   small gives `CE_ERR_INVALID_ARGUMENT` with nothing presented; and
   `ce_present_mask` at the default is unchanged.
6. Checks: the five project checks, including the `composition-ffi-staticlib`
   thumbv7em build. If a node has nightly and `llvm-readobj`,
   `scripts/measure-ffi-stack-armv7r.sh` gives the new `ce_present*` frames.
   That would be a host build figure, not a board stack measurement.
