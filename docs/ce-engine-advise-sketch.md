# Sketch: a stateful C form of `advise` (`ce_engine_advise`)

**Status (2026-12-01): unimplemented and undecided.** This is a design sketch, doc only. No code, no header line and no test was added for it. `Engine::advise`, `ce_engine_advise` and every other name below do not exist in the tree. The owner has not chosen between the forms in §2, nor accepted any of the open points in §8. Nothing here is a promise to build it, and no upstream consumer is implied to want it (WP5-03, [`open-issues.md`](open-issues.md)).

Companion notes: [`engine-advise-stateful-design.md`](engine-advise-stateful-design.md) (the Rust-side design and its §5 first C proposal), [`ce-advise-guide.md`](ce-advise-guide.md) (the stateless C call as it is), [`advisory-planner-design.md`](advisory-planner-design.md) (§6 owner decisions).

Tags: **read from source (2026-12-01)** is what the tree at commit `d0bbcde` contains; every `file:line` below carries it. **Inferred** is my proposal or reasoning. **Not measured**: sizes on the target, timings and any benefit to a compositor. Nothing was compiled or run for this note.

## 1. What exists today (read from source, 2026-12-01)

* The stateless C call is `ce_advise(caps, buffers, buffer_count, frame, options, check, ctx, advice, info)`: header `crates/composition-ffi/include/composition_engine.h:668-672`, implementation `crates/composition-ffi/src/lib.rs:1411`. It has no engine argument, takes its own capability and buffer tables and a `check` callback, writes `*advice` in full only on `CE_OK` (header `:562-575`, `lib.rs:346`), and says "Thread-safety: not specified" (header contract before `:668`; `lib.rs` doc just above `:1411`).
* `ce_error_info` (header `:317-323`, `lib.rs:304-311`): `status`, `layer`, `reasons`, `buffer`, `platform`; `info` may be NULL and equals the return value when given.
* Versioning is by size check, with no version macro: `ce_abi_check` (header `:332-337`, `lib.rs:785`) and the additive `ce_abi_check_advise(compose_target, advise_options, layer_advice, advice, buffer_entry)` with the macro `CE_ABI_CHECK_ADVISE()` (header `:590-596`, `lib.rs:803-818`), "a second function, so that `ce_abi_check` keeps its signature". `crates/composition-ffi/tests/abi_advise.rs` pins it.
* The engine lives in caller storage: `CE_ENGINE_SIZE` 28672, `CE_ENGINE_ALIGN` 8 (header `:34-35`); `ce_engine_init` returns NULL for NULL arguments, a short size or misalignment, checked before the storage is touched (header `:338-348` region, `lib.rs:833-846`). `ce_engine` is `Engine<CBackend>` plus a `ce_capabilities` block (`lib.rs:387`).
* Error codes: `CE_OK` 0, `CE_ERR_INVALID_ARGUMENT` -1, planner codes -10 to -19 (`CE_ERR_NO_COMPOSE_PLANE` -19 is the `ce_advise` one), buffer/engine codes -30 to -39, backend codes -50 to -53 (header `:50-79`, `lib.rs:36-86`).
* The Rust core of the stateful form exists, caller-owned and host-tested (read from source, 2026-12-01), in `crates/composition-core/src/advise_stateful.rs`: `AdviseMemory` (`:151`, `const fn new` `:183`, accessors `:210-226`), `StatefulOptions` (`:523`: `advise`, `layer_keys: &[u64]`, `hold_frames: u16`, `refusal_ttl_frames: u16`), `Outcome { Committed, CommitFailed }` (`:539`), `StatefulError { Advise, KeyCount, NoPriorAdvice, WrongOutput }` (`:553`), `StatefulAdvice` (`:583`; `from_memory_skips`, `identity_used`, `held`), `report_outcome(memory, output, outcome, refusal_ttl_frames)` (`:648`), `reset(memory)` (`:671`), `advise_with_memory(memory, frame, caps, buffers, options, epoch, accept)` (`:817`). `size_of::<AdviseMemory>()` was 432 bytes on the host build (observed 2026-11-29, per `engine-advise-stateful-design.md` §4.1); on thumbv7em it is **not measured**.
* `composition-ffi` is `#![cfg_attr(not(feature = "std"), no_std)]` (`lib.rs:12`) and the header includes only `<stdbool.h>`, `<stddef.h>`, `<stdint.h>` (`:18-20`).

## 2. Two memory placements (inferred; owner decides)

The Rust core takes `&mut AdviseMemory`; a C form must say where that memory lives. Both are sketched because the choice is the owner's (Q1 of the design note).

* **Form A, caller-owned block** (mirrors `AdviseMemory` and `ce_engine_init`'s storage style). The caller gives storage; the library never allocates. `CE_ENGINE_SIZE` does not change. It also works for a `ce_advise`-style caller with no engine, which is the form libliftoff/Weston-side users would see.
* **Form B, engine-owned.** The memory sits inside `ce_engine`, one slot per output (`CE_MAX_OUTPUTS` 4). Capabilities, buffers and `check` come from the engine. It grows `ce_engine`; if `CE_ENGINE_SIZE` has to grow, an old program passing 28672 bytes gets NULL from `ce_engine_init` (`lib.rs:833-846`), a safe but breaking failure. 4 x 432 = 1728 bytes is the host figure for the memory alone; the headroom inside 28672 is **not measured**.

## 3. Prototypes, Form A (inferred, not in the header)

```c
/* Storage for one advise memory (one output): CE_ADVISE_MEMORY_SIZE bytes
 * aligned to CE_ADVISE_MEMORY_ALIGN. Values to be fixed by a size_of test. */
#define CE_ADVISE_MEMORY_SIZE  /* >= size_of AdviseMemory, rounded up */ 
#define CE_ADVISE_MEMORY_ALIGN 8
typedef struct ce_advise_memory ce_advise_memory;   /* opaque */

typedef struct ce_stateful_options {
	ce_advise_options advise;      /* as ce_advise */
	const uint64_t *layer_keys;    /* NULL (match by index) or layer_count keys */
	uint32_t layer_key_count;      /* 0, or layer_count; else CE_ERR_INVALID_ARGUMENT */
	uint16_t hold_frames;          /* 0: hysteresis off */
	uint16_t refusal_ttl_frames;   /* 0: remember nothing */
} ce_stateful_options;

#define CE_OUTCOME_COMMITTED     0
#define CE_OUTCOME_COMMIT_FAILED 1

/* Extra result of a stateful call; separate from ce_advice so that
 * sizeof(ce_advice) and CE_ABI_CHECK_ADVISE() stay as they are. */
typedef struct ce_stateful_result {
	uint32_t from_memory_skips;
	uint8_t identity_used;
	uint8_t held;
} ce_stateful_result;

/* Returns NULL, writing nothing, for NULL storage or a short size or bad
 * alignment (as ce_engine_init). Binds to no output until first used. */
ce_advise_memory *ce_advise_memory_init(void *storage, size_t size);

ce_status ce_advise_stateful(ce_advise_memory *memory, uint32_t epoch,
			     const ce_capabilities *caps, const ce_buffer_entry *buffers,
			     size_t buffer_count, const ce_frame *frame,
			     const ce_stateful_options *options,
			     ce_status (*check)(void *ctx, const ce_frame *frame,
						const ce_assignment *assignments, size_t count),
			     void *ctx, ce_advice *advice, ce_stateful_result *result,
			     ce_error_info *info);

ce_status ce_advise_report_outcome(ce_advise_memory *memory, uint32_t output,
				   uint32_t outcome, uint16_t refusal_ttl_frames,
				   ce_error_info *info);

void ce_advise_memory_reset(ce_advise_memory *memory);   /* forgets the output binding too */

bool ce_abi_check_advise_state(size_t stateful_options, size_t stateful_result,
			       size_t advise_memory);
#define CE_ABI_CHECK_ADVISE_STATE() \
	ce_abi_check_advise_state(sizeof(ce_stateful_options), sizeof(ce_stateful_result), \
				  CE_ADVISE_MEMORY_SIZE)
```

Mapping to the Rust core: `ce_advise_stateful` -> `advise_with_memory` (`advise_stateful.rs:817`), `ce_advise_report_outcome` -> `report_outcome` (`:648`; the TTL is passed again because the Rust function takes it, `:648-653`), `ce_advise_memory_reset` -> `reset` (`:671`).

## 4. Prototypes, Form B (inferred)

```c
ce_status ce_engine_advise(ce_engine *engine, const ce_frame *frame,
			   const ce_stateful_options *options,
			   ce_advice *advice, ce_stateful_result *result,
			   ce_error_info *info);
ce_status ce_engine_report_outcome(ce_engine *engine, uint32_t output, uint32_t outcome);
void      ce_engine_reset_advise_memory(ce_engine *engine, int32_t output /* -1: all */);
bool      ce_abi_check_advise_state(size_t stateful_options, size_t stateful_result);
```

No `check` argument: the engine's own `ce_backend_ops.check` is used, no caps/buffer tables: the engine's. The `epoch` is the engine's own generation/capability version, so a `probe` or a capability change clears the memory without the caller doing anything (the Rust `epoch` is caller-supplied today, `advise_stateful.rs:817`; engine `generation` is `engine.rs:55` per the design note). `ce_engine_report_outcome` takes the TTL from the last `ce_engine_advise` options, so the caller cannot pass a different one (a point the C ABI of the design note §5 left open).

## 5. Report-outcome and reset semantics (inferred from the Rust core)

* `CE_OUTCOME_COMMITTED` changes nothing; `CE_OUTCOME_COMMIT_FAILED` marks the last advice refused, resets the streak and makes the next call drop the previous run (`advise_stateful.rs:648-669`).
* No advice in memory, or memory bound to another output: Rust gives `NoPriorAdvice` / `WrongOutput` and changes nothing (`:648-669`). In C: see §6.
* Reset forgets everything including the output binding (`:671`). A memory used for another output is `WrongOutput` and is not cleared automatically (design note §4.1), so C callers must call reset when they rebind it.
* An outcome value other than 0 or 1: `CE_ERR_INVALID_ARGUMENT`, memory unchanged.

## 6. Error codes: reuse only (inferred)

No new `CE_ERR_*` value is proposed. Proposed mapping, to be confirmed:

| Rust | C status |
| --- | --- |
| `StatefulError::Advise(e)` | the code `ce_advise` gives for `e` today (`CE_ERR_UNKNOWN_OUTPUT`, `CE_ERR_TOO_MANY_LAYERS`, `CE_ERR_SEARCH_LIMIT`, `CE_ERR_NO_COMPOSE_PLANE`, ... `lib.rs:702-727`) |
| `KeyCount` | `CE_ERR_INVALID_ARGUMENT` |
| `NoPriorAdvice` | `CE_ERR_INVALID_ARGUMENT` |
| `WrongOutput` | `CE_ERR_INVALID_ARGUMENT` |
| NULL pointer, bad outcome value | `CE_ERR_INVALID_ARGUMENT` (as `ce_advise`, `lib.rs:1411` onward) |

Cost of reuse: `KeyCount`, `NoPriorAdvice` and `WrongOutput` collapse into one code and cannot be told apart from the return value alone. `ce_error_info` has no field for them (`:317-323`); adding one would change `sizeof(ce_error_info)` and break `ce_abi_check`-style callers. Distinct codes are an option the owner could take, at the price of new numbers in the header's list. Undecided.

Like `ce_advise`, `*advice` is untouched on any non-`CE_OK` status. What happens to the memory on an error follows the Rust rules (errors before the search change nothing; a search error keeps the counted call and the refusals recorded, `advise_stateful.rs`, doc on `advise_with_memory`).

## 7. ABI versioning (inferred)

Same style as `ce_abi_check_advise`: an additive function with `sizeof` arguments for the new structs and a macro, no change to `ce_abi_check`, `ce_abi_check_advise` or any existing struct (`lib.rs:785-818`). Form A adds `CE_ADVISE_MEMORY_SIZE` to the check, the way `ce_abi_check` includes `CE_ENGINE_SIZE`. Form B changes `CE_ENGINE_SIZE` only if the memory does not fit; then `ce_abi_check` fails for an old header against a new library, which is the existing signal. Whether to add a numeric `CE_ABI_VERSION` is Q6 of the design note and stays open. A `from_memory` flag per layer would change `sizeof(ce_advice)`; this sketch avoids that by a separate `ce_stateful_result`.

## 8. no_std and thumbv7em friendliness (inferred)

* No allocation: memory is caller storage (A) or inside the engine (B); the structs are fixed-size, as `AdviseMemory` is (arrays of `MAX_LAYERS` and `MAX_REFUSALS`, `advise_stateful.rs:151`).
* The header would add only `uint64_t`, `uint32_t`, `uint16_t`, `uint8_t`, `size_t`, `bool`: already included (`:18-20`). No libc call, no `<string.h>`, no clock: the "tick" is a call counter (`tick()` `:215`), not time.
* The Rust side stays in `composition-ffi`, which is `no_std` unless `std` is on (`lib.rs:12`), and calls `composition-core`, which has no dependencies and builds for `thumbv7em-none-eabihf` (design note §2). The two thumbv7em builds from `docs/ci.md` (core, and the staticlib with `panic-handler`) would have to pass; **not run for this sketch**.
* Alignment of the opaque block is 8, as the engine's.

## 9. Open questions (undecided; owner)

1. **Form A or B** (design note Q1). A keeps `CE_ENGINE_SIZE`, works without an engine, and moves lifetime to the caller. B is "Engine-held", needs headroom or a size bump.
2. **Thread-safety.** Open question. `ce_advise` says "not specified". A stateful call mutates memory, so concurrent calls on one memory would race; whether the contract is "one thread per memory", "externally serialised" or something else is **not decided**. Per-output memories used by different threads is a possible reading, not a decision. `tests/advise_threads.rs` covers only concurrent *stateless* calls.
3. Where `epoch` comes from for Form A (caller-supplied, as in Rust) and whether Form B exposes the generation.
4. One code for three Rust errors (§6), or new codes.
5. Whether `report_outcome` takes the TTL from the caller (A) or from the last call (B).
6. `CE_ABI_VERSION` (design note Q6).
7. Whether `ce_stateful_result` may be NULL.
8. Whether to wait for the sync-fence work on `engine.rs`, `lib.rs` and the header (open-issues WP5-03) before any of this; I assume yes, as the item says.

## 10. Tests that would pin it (inferred; none exists)

Modelled on `crates/composition-ffi/tests/` (host only). Rust-core equivalents already exist in `crates/composition-core` and `crates/composition-fake/tests/advise_stateful_*.rs` (design note §6).

* `abi_advise_state.rs`, like `abi_advise.rs`: good sizes accepted, every wrong value per slot refused, swapped arguments, the header macro order agrees with the Rust parameter order (the file reads the header with `include_str!`).
* `advise_state_edge_cases.rs`, like `advise_edge_cases.rs`: each NULL pointer, NULL `info` allowed, zero layers, too many layers, unknown output, key count mismatch, bad outcome value, unaligned or short storage returns NULL (Form A) and writes nothing; `*advice` untouched on every error (sentinel as in `advise_edge_cases.rs:317-324`).
* `advise_state_parity.rs`, like `advise_parity.rs` and `advise_parity_blockers.rs`: with `hold_frames = 0`, `refusal_ttl_frames = 0` the C result equals `composition_core::advise` and `ce_advise`; with non-zero values it equals `advise_with_memory` over the same call sequence.
* `advise_state_repeat.rs`, like `advise_repeat.rs`: the same call sequence from fresh memory gives the same advice sequence; after `reset` it does so again.
* `advise_state_random.rs`, like `advise_random.rs`: seeded random sequences with random outcome reports; every advice is legal; memory size constant; no panic.
* `advise_state_threads.rs`, like `advise_threads.rs`: only what the chosen thread-safety rule promises (e.g. separate memories on separate threads); no test before the rule is decided.
* `abi_layout`-style check (like `abi_layout.rs`) of `ce_stateful_options`, `ce_stateful_result`, and `CE_ADVISE_MEMORY_SIZE >= size_of::<AdviseMemory>()` (Form A) or the "at most and more than half of `CE_ENGINE_SIZE`" test (Form B).
* A C file compiled against the header (the staticlib test and `examples/c`), and the existing header-sync and header-compile checks.
* Project checks: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`, both thumbv7em builds.

## 11. What this note does not claim

No code exists for any prototype above. No decision is taken. No size on the target, timing or compositor benefit is measured. No consumer (libliftoff, Weston, AGL) was asked, and no acceptance is implied.
