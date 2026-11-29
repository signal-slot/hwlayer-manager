# WP5: what a libliftoff-side form of `advise` could look like (design sketch)

Written 2026-11-29 for the owner (SoW §8 WP5; `docs/wp5-gap-analysis.md`, `docs/open-issues.md` WP5-03). **This is a sketch.** It contains no code files, posts nothing upstream and promises no upstream acceptance. Nobody at libliftoff has been asked whether they want any of it (not measured). Every figure of a gain below is absent on purpose; see §6.

Tags used, with the date of the reading: **read from source** (a file read at a named commit), **observed** (a run or a recorded board value, host-only unless said), **inferred** (a conclusion drawn from those, by the author of this note), **not measured**.

## 1. Pin and how it was read

| Item | Value | Tag |
| --- | --- | --- |
| Repository | `https://gitlab.freedesktop.org/emersion/libliftoff.git` | named in `docs/libliftoff-crosscheck.md` |
| Commit read | `c4226a79b7a52f59bb51789b1eda112658609125` (`c4226a7`), the same commit as the cross-check; committed 2026-08-24 per `docs/libliftoff-crosscheck.md` | read from source, 2026-11-29: a fresh clone into `$TMPDIR` has `refs/heads/master` = this id (`.git/refs/heads/master`); the commit date was not re-read (`git log` on a named commit needed approval that was not given) |
| Version, licence | `meson.build`: `version: '0.6.0-dev'`, `license: 'MIT'`; `LICENSE` starts "MIT License", "Copyright (c) 2019 Simon Ser" | read from source, 2026-11-29 |
| Files read | `include/libliftoff.h`, `alloc.c` (lines 1 to 120, 400 to 600, 950 to 1177) | read from source, 2026-11-29 |

Method: the pinned tree was cloned into `$TMPDIR` on 2026-11-29 and its `master` head equals the pin. The source lines quoted in §2 were read from the project dependency-cache checkout of the same commit (read-only), read before the clone was permitted; the checkout's `.git/HEAD` also holds the pin. `plane.c` and `layer.c` were located by grep only and **not read** (plane property parsing, `plane_check_layer_fb`, `layer_is_visible`): statements about them below are *inferred* from `alloc.c` and the header.

Offered side, read from source 2026-11-29 (commit of this repository: `210ce3f`): `composition_core::advise` (`crates/composition-core/src/advise.rs`), the C entry points `ce_advise` and `ce_explain_layer` in `crates/composition-ffi/include/composition_engine.h` (lines 450 to 454 and 463), and the design decisions in `docs/advisory-planner-design.md` §6.

## 2. What libliftoff does at the point of interest (read from source, 2026-11-29, `c4226a7`)

- **Public flow.** The caller builds a device, an output per CRTC and layers (`liftoff_layer_create`, `liftoff_layer_set_property` with any plane property by name), then calls `liftoff_output_apply(output, req, flags, options)` and commits `req` itself. Results come back by `liftoff_layer_get_plane`, `liftoff_layer_needs_composition`, `liftoff_output_needs_composition`, `liftoff_layer_is_candidate_plane` (`libliftoff.h`).
- **Options struct.** `struct liftoff_output_apply_options` has one field, `timeout_ns`, and no size or version member (`libliftoff.h` lines 68 to 71). Adding a field would change what an old caller's smaller struct means (inferred); that is why §3 and §4 add a new function instead.
- **Allocation.** `liftoff_output_apply` (`alloc.c` line 1017) first tries `reuse_previous_alloc` (line 1040), then resets candidates, disables all candidate planes in `req`, initialises `alloc_result` (best score -1, composition-layer facts, timeout) and calls the recursive `output_choose_layers` once at line 1125. After it returns, the best allocation is applied and `apply_current` writes the plane properties into `req` (lines 1136 to 1163).
- **Search shape.** `output_choose_layers` walks planes in list order and, per plane, loops over layers (line 497). Per layer it calls `check_layer_plane_compatible` (line 506), the deadline check (line 510), the early exit when `best_score >= best_possible_score` (line 516), `plane_apply` (line 526), `layer->force_composition || !plane_check_layer_fb` (line 544) and then `device_test_commit` (line 549, a `TEST_ONLY` commit). A success recurses on the next plane (line 560). It also tries the branch "this plane unused" (line 584).
- **Composition.** At most one composition layer per output (`liftoff_output_set_composition_layer`). `check_alloc_valid` (line 411) rejects an allocation that composes while every layer got a plane, and one that skips composition while some layer lacks a plane. The score is the number of layers on planes (`calculate_best_possible_score`, line 441).
- **Not in the loop (inferred from the loop above):** no per-driver capability table. What it knows about a plane comes from the kernel's plane properties and from the `TEST_ONLY` answer.

## 3. Form (a): libliftoff calls the existing C API `ce_advise` as an optional hint source

### 3.1 Shape

libliftoff gains an optional, build-time-selected hint source. Without it nothing changes. Function signatures as text (proposal; none exists in either tree):

```
/* libliftoff, new, public, optional (meson option, default off) */
struct liftoff_hint_ops {
    /* Fill 'out' for the layers currently on 'output'. Return 0 on success;
     * any other value means "no hint", and the search runs as today. */
    int (*advise)(void *user, struct liftoff_output *output, struct liftoff_hint *out);
    void *user;
};
void liftoff_output_set_hint_source(struct liftoff_output *output,
                                    const struct liftoff_hint_ops *ops);

/* libliftoff, internal, in a new file, built only with the meson option */
int liftoff_hint_from_ce_advise(struct liftoff_output *output, struct liftoff_hint *out);
```

`liftoff_hint_from_ce_advise` would do the following (inferred design):

1. Translate the output's planes and the layers' properties into `ce_capabilities`, `ce_frame` and a `ce_buffer_entry` table, then call the existing

   ```
   ce_status ce_advise(const ce_capabilities *caps, const ce_buffer_entry *buffers,
                       size_t buffer_count, const ce_frame *frame,
                       const ce_advise_options *options,
                       ce_status (*check)(void *ctx, const ce_frame *frame,
                                          const ce_assignment *assignments, size_t count),
                       void *ctx, ce_advice *advice, ce_error_info *info);
   ```

2. Copy `ce_layer_advice.placement` (`CE_PLACE_PLANE`, `CE_PLACE_COMPOSE`, `CE_PLACE_HIDDEN`), the plane of each assignment and `blocker` / `reasons` into `struct liftoff_hint`.

The translation is the weak point (inferred). libliftoff layers carry arbitrary property values by name; `ce_layer` has a fixed set of fields (source and destination rectangles, buffer, blend, z order, transform). A layer with a property outside that set, or a plane property the capability table does not model, has no faithful `ce_layer` form. The hint source would have to return "no hint" for such outputs. `ce_capabilities` has to be built from KMS properties by the caller: `docs/advisory-planner-design.md` §5 describes that step for a compositor, and the same step moves into libliftoff here. Scaling and source-size limits are not KMS properties; they come from `DriverProfile` in this repository (`crates/composition-drm`). Without that data the capability table claims no scaler, which is the `structural` setting of the cross-check, where 72, 40 and 58 frames were libliftoff-only because core had no scaler (observed on host, 2026-11-28, `docs/liftoff-crosscheck-report.md`, Summary table).

### 3.2 Where it hooks into libliftoff (hook points by function, read from source 2026-11-29)

Three places, from least to most invasive:

- **H1, before the search (`alloc.c` line 1125, just before `output_choose_layers`).** Call the hint source once per `liftoff_output_apply`, and keep the result in `alloc_result`. Free of search changes. Lets libliftoff log the blockers (`reasons`) next to its own debug output (inferred).
- **H2, pruning inside the layer loop (between line 506 and line 526).** Skip a (layer, plane) pair when the hint says a static reason excludes every plane for that layer (`CE_BLOCKER_STATIC`). That saves `plane_apply` and the `TEST_ONLY` commit at line 549 for such pairs. Whether it saves anything measurable is **not measured**. The risk (inferred): if the hint is wrong about a layer, libliftoff would skip an allocation it finds today; the cross-check shows the planners disagree on some inputs (§5), so a wrong hint is possible.
- **H3, seeding the best allocation.** Run `ce_advise` with `check` set to a callback that does libliftoff's own `plane_apply` plus `device_test_commit` for the assignment, and, if the advice is direct or composes one run, store it in `result.best` and `result.best_score` before line 1125. The early exit at line 516 then cuts any branch that cannot beat it. The callback would run on a copy of `req` and use `check_alloc_valid`'s rules for composition (inferred), because `ce_advise` and libliftoff differ on what counts as a valid composition (§5). This duplicates the search, since `ce_advise` runs its own and calls `check` for each candidate. Whether the sum costs more or less than today's search alone is **not measured**.

`reuse_previous_alloc` (line 840) is stateful across calls; `ce_advise` is stateless and deterministic (`docs/advisory-planner-design.md` §6 item 8). The design note `docs/engine-advise-stateful-design.md` covers a stateful form; this sketch does not depend on it.

### 3.3 What the owner and libliftoff would have to accept (inferred)

- libliftoff is a small C library built with meson. Form (a) makes it link a Rust static library (`crates/composition-ffi-staticlib`) when the option is on. Whether the maintainers want a Rust dependency, even optional, is **not known** and not measured. A second packaging route (the hint source lives outside libliftoff and the compositor passes a hint in) removes the dependency from libliftoff but needs the same `liftoff_output_set_hint_source` hook.
- Output of the optional path would be tested against libliftoff's own tests (`test/`, not read), which this sketch has not looked at.

### 3.4 Licence implications of form (a)

The files that would stay in this repository stay Apache-2.0. The new libliftoff-side glue (`liftoff_hint_from_ce_advise`, the meson option) is libliftoff code and would be MIT (read from source 2026-11-29: `LICENSE`). The linked Rust library is Apache-2.0 today. A MIT library that links an optional Apache-2.0 library is a combination the maintainers would have to judge; this note does not do so (inferred, not legal advice). If the owner picked Option B of `docs/wp5-licence-options.md` §4 (`Apache-2.0 OR MIT`) for the offered crates, the linked code would be available under MIT too; Option A would make the offered files MIT only. Options and open questions (copyright holder, patent grant, `NOTICE`) are in `docs/wp5-licence-options.md` §4 to §6 and are not repeated here. DCO and the limits on AI-authored contributions apply to whoever submits the libliftoff patch: `docs/wp5-licence-options.md` §2.2 and `docs/upstream-contribution-policy-read.md`.

## 4. Form (b): a C reimplementation inside libliftoff

### 4.1 Shape

The advisory algorithm is written again in C inside libliftoff, from the design (`docs/advisory-planner-design.md`) and not from the Rust text (that is Option C of `docs/wp5-licence-options.md`). No Rust at build or run time. Function signatures as text (proposal):

```
/* libliftoff, new, public */
enum liftoff_strategy { LIFTOFF_STRATEGY_SEARCH = 0,   /* today's default */
                        LIFTOFF_STRATEGY_ADVISE = 1 }; /* new */
void liftoff_output_set_strategy(struct liftoff_output *output, enum liftoff_strategy s);

/* libliftoff, new, internal, new file advise.c */
int liftoff_advise_output(struct liftoff_output *output, drmModeAtomicReq *req,
                          uint32_t flags, struct alloc_result *result);
```

With `LIFTOFF_STRATEGY_ADVISE`, `liftoff_output_apply` would call `liftoff_advise_output` where it now calls `output_choose_layers` (line 1125) and fill `result.best`; the code after it (apply, `apply_current`, marking layers clean) stays. The planner's decision list (`docs/advisory-planner-design.md` §6: one contiguous composition run, minimal composed-layer count, ties to the lowest run, blockers) would be re-specified for libliftoff's model of layers.

### 4.2 Where it hooks in (read from source 2026-11-29)

One place: the call at `alloc.c` line 1125, with the result expressed through `result.best` (an array with one layer pointer per plane in plane-list order, line 1089) so that the application step at lines 1136 to 1155 works unchanged. The composition-layer rules of `check_alloc_valid` (lines 418 to 434) either stay as a final check or are replaced by the contiguity rule; the owner would have to choose, because they differ (§5). Reading blockers out would need new accessors next to `liftoff_layer_is_candidate_plane`, for example `liftoff_layer_get_blocker(struct liftoff_layer *layer)`. Both are proposals.

Differences from form (a) (inferred):

- No translation to `ce_layer`: the C code works on `struct liftoff_layer` and `struct liftoff_plane` directly, so layers with properties outside the fixed set can still be handled by libliftoff's property path.
- The capability source is whatever libliftoff reads from the kernel, plus whatever data the owner decides to offer. `DriverProfile` data has no counterpart in generic KMS (`docs/wp5-09-profile-options.md`; the data-format question is open: `docs/driver-profile-data-format.md` if merged, not read here).
- Two implementations to keep in agreement. This repository pins the Rust behaviour with tests (`crates/composition-core/tests/advise.rs` and others); a C version needs its own tests or a cross-check run, the cross-check harness being `tools/liftoff-crosscheck/`.

### 4.3 Licence implications of form (b)

New C code under libliftoff's MIT licence, written by the submitting human: the cleanest match to the target (`docs/wp5-licence-options.md` §4, Option C and §5 table). The owner's open questions there remain: whether a "from the design" process is documented enough to avoid a "derived from the Rust source" argument, who holds copyright in the design text if it is used as a specification, and what the AI-authored-contribution rules of the target allow. No patent grant accompanies MIT code. This repository's licence is unchanged.

## 5. What the cross-check says about the gap between the two planners

Host runs of 2026-11-28 against this same libliftoff commit, with a fake kernel that answers `TEST_ONLY` from a Rust model; no board was involved (`docs/liftoff-crosscheck-report.md`, observed on host, 2026-11-28):

- Under `structural` the planners differ on scaling inputs only because core has no scaler there (S7-10); under `full` there is no libliftoff-only frame.
- core-only frames occur where core restacks planes with a programmable zpos range and libliftoff only reads current zpos values (S7-3): rk3588, stm32mp257 and the observed i.MX95 plane set (156 structural / 177 full core-only frames of 450). Whether the i.MX95 driver lets a client change zpos in one commit is **not measured**.
- Clipping (S7-12) and one blend-property case (lead L-1) differ by design choices of the planner.

For both forms this means (inferred): an advised assignment is a legal assignment in the model, not necessarily one libliftoff's own rules (zpos preservation, composition-layer validity) would produce. Form (a) H2 and H3 would need those rules reconciled; form (b) would write them into one place.

## 6. Not measured

- Plane-count gains: no run shows that either form places more layers on planes than libliftoff does today on any board. The cross-check compares acceptance on host, not plane counts on hardware (not measured).
- Performance: the only timing is the host figure of `composition_core::advise` alone with an accept-all check, medians from about 1.5 µs to about 0.2 ms depending on planes and layers, on one Intel host (observed on host, 2026-11-28, `docs/advise-host-metrics.md`). No libliftoff run was timed, no `TEST_ONLY` commit was timed, and the cost of the glue of form (a) or of form (b) in C is not measured. There is no comparison.
- Test-commit count: whether a hint reduces the number of `TEST_ONLY` commits libliftoff issues is not measured.
- Effort and size of the C code of form (b), and its code size in libliftoff: not measured.
- Behaviour on a board, with libliftoff built with either form: not measured; nothing was built or run.
- Maintainer interest, acceptance of a Rust dependency, and review outcome: not measured, and not promised.
- `plane.c`, `layer.c` and libliftoff's own tests: not read.

## 7. Decisions this sketch leaves to the owner

1. Whether to ask libliftoff at all, and which form to ask about; (a) needs a Rust dependency on their side, (b) needs a person to write and submit C.
2. Licence option for the offered files (`docs/wp5-licence-options.md` §6) before anything is written.
3. Who submits, given the DCO and AI-authored-contribution rules recorded in `docs/upstream-contribution-policy-read.md`.
4. Whether `DriverProfile` data is offered or stays in this repository (`docs/wp5-09-profile-options.md`), since without it a libliftoff-side `advise` has no scaling knowledge.
5. The advisory-planner decisions of `docs/advisory-planner-design.md` §6 that a port would freeze (one composition run, minimal count, stateless form).
