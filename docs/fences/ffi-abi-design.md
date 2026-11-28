# C ABI design note: readiness tokens

Status: **design note, nothing implemented.** It is input for the `ffi-fence`
item (sync-fences §3.4) and is written while `core-token` is still changing
`crates/composition-core`. No `.rs` or `.h` file is changed by this note; every
code block is a proposal. Claims are host-level or design-level only: nothing
here is a board result, and M1 to M3 are not claimed.

Evidence tags: **read from source** (a file in this repository at snapshot
f16fb63), **design** (a proposal of this note or of `docs/sync-fences.md`),
**inferred** (drawn from source, not checked by running anything). Points that
depend on the final core API are marked **to confirm against core-token**.

## 1. What the source says today

- **read from source** `docs/sync-fences.md` §3.1: the core gets an opaque
  `ReadyToken(u64)` (0 / none = complete). The preference is *per buffer*,
  attached at `finish_write` time, so `Layer` and `ce_layer` stay unchanged.
  The core never holds a file descriptor and never interprets the token. A
  backend that cannot wait for a token must refuse a frame carrying one.
- **read from source** `docs/sync-fences.md` §3.4: do not grow `ce_layer` or
  `ce_event`; add `ce_finish_write_fence(engine, buffer, int64_t token)`;
  append a capability flag; bump the ABI version; a negative or invalid
  descriptor gets a defined status. §7 leaves "token or per-layer fence" open.
- **read from source** `composition_engine.h` and `composition-ffi/src/lib.rs`:
  `ce_status` is `int32_t`, 0 is success, negative otherwise. Groups are `-1`,
  `-10..-19` (planning), `-30..-39` (lifecycle), `-50..-53` (backend);
  `-40..-49` and `-54..` are unused. Structs are `#[repr(C)]` and mirrored by
  hand. `ce_abi_check` compares seven `sizeof` values plus `CE_ENGINE_SIZE`
  for equality; `ce_abi_check_advise` was added as a *second* function so
  `ce_abi_check` kept its signature. `scripts/check-ffi-header.sh` fails a
  commit that changes the ABI surface of `lib.rs` without touching the header.
- **read from source** There is no ABI version number, only the size checks.
  `ce_engine_init` returns NULL if the storage is too small, and `lib.rs` has a
  compile-time assert that `Engine<CBackend>` fits `CE_ENGINE_SIZE`.
- **read from source** `ce_backend_ops` is a four-function vtable
  (`capabilities`, `check`, `commit`, `poll_event`). `check` and `commit` see a
  `ce_frame` and `ce_assignment` array, which carry no readiness data.
  `ce_event` has `submission, output, buffer, kind`, no status field.
- **read from source** `composition-ffi-staticlib` is `no_std` without the
  `std` feature, has `#![forbid(unsafe_code)]`, and offers a halting
  `panic-handler` feature. The MCU gate (CONTRIBUTING.md) is
  `cargo build -p composition-ffi-staticlib --no-default-features --features
  panic-handler --target thumbv7em-none-eabihf --release`.

## 2. Principles (design)

1. **No file descriptor crosses the engine ABI.** The engine is `no_std`,
   allocation-free and single-context; a descriptor needs `dup`/`close`/`poll`,
   which belong to the backend. One header then serves Linux and the MCU.
2. **The token is a number the caller picks; the backend knows what it means.**
   This matches `BufferId`: the engine copies it and hands it back.
3. **Additive only.** New functions, constants, structs. No existing struct
   changes size and no existing function changes signature.
4. **A frame carrying a token the backend cannot honour is refused with a
   status, never ignored** (design doc §3.1).

## 3. Proposed C surface (design)

### 3.1 Token type

```c
/* Proposal only. 0 means "no token: complete". */
typedef uint64_t ce_ready_token;
#define CE_READY_NONE 0u
```

- **design** The width follows the core `ReadyToken(u64)` of §3.1.
  **To confirm against core-token**: width, whether 0 is reserved, and whether
  the core keeps a state per token (pending / signalled / failed) or only
  stores the number.
- Two ways to obtain a token, one C type:
  - *Backend-defined* (usual on Linux): the caller's backend keeps a table
    `token -> its own fd` and picks the number. The engine only stores it.
  - *Engine-tracked* (MCU, software producers): a fixed-capacity table in the
    engine with create / signal / fail / drop below. Needed only if the core
    keeps token state; otherwise the engine is a pure carrier and these
    functions are not added. **To confirm against core-token.**

### 3.2 Functions

```c
/* Bind a token to a buffer at the end of drawing. ce_finish_write is
 * unchanged and means token = none. */
ce_status ce_finish_write_ready(ce_engine *engine, uint32_t buffer, ce_ready_token token);

/* Engine-tracked tokens (only if core-token keeps state). */
ce_status ce_ready_create(ce_engine *engine, ce_ready_token *out);   /* pending  */
ce_status ce_ready_signal(ce_engine *engine, ce_ready_token token);  /* complete */
ce_status ce_ready_fail(ce_engine *engine, ce_ready_token token, int32_t code);
ce_status ce_ready_drop(ce_engine *engine, ce_ready_token token);    /* forget   */

/* CE_READY_PENDING / _SIGNALLED / _FAILED (>= 0), or a negative ce_status. */
int32_t ce_ready_state(const ce_engine *engine, ce_ready_token token, int32_t *code);
```

- **design** *Create*: allocates a slot, returns a non-zero token in `*out`
  (`CE_ERR_READY_TABLE_FULL` if none).
- **design** *Signal / error*: first writer wins; a second call returns
  `CE_ERR_READY_ALREADY_SET` and the state does not change.
- **design** *Drop*: frees the slot. Dropping a token still bound to a
  submitted buffer returns `CE_ERR_BUSY`, so the engine never loses a token a
  backend waits on. `ce_unregister_buffer` and `ce_begin_write` release the
  buffer's binding.
- **design** A failed or timed-out token is observable two ways: the submission
  is refused at `ce_present` with `CE_ERR_READY_FAILED` / `_TIMEOUT`, or, if it
  failed after submit, the existing `CE_EVENT_DROPPED` is reported and
  `ce_ready_state` returns the cause. `ce_event` is not extended.
  **To confirm against core-token**: whether the core reports this as
  `DisplayEvent::Dropped` or a new variant; if new, add
  `CE_EVENT_READY_FAILED = 6` (next free value in the header enum).
- **design** Timeout is a policy, not a C function: the caller (or backend)
  calls `ce_ready_fail(.., CE_ERR_READY_TIMEOUT)`. Whether
  `CE_EVENT_LATCH_TIMEOUT` pauses while a frame waits on a token is open in
  sync-fences §7 and is not decided here.

### 3.3 How a frame names its token per layer

- **design** *Per buffer.* `ce_layer` and `ce_frame` are unchanged. A layer
  names a buffer; the buffer carries the token bound by
  `ce_finish_write_ready`. Two layers on one buffer share one token (the §3.1
  preference). Recommended; the §7 question is decided by the core.
  **To confirm against core-token.**
- **design** *How the backend sees it.* `ce_backend_ops` cannot grow (it is
  size-checked). Add an optional second vtable carrying a parallel array:

```c
/* tokens[i] is the token of layer i of the frame, or 0. */
typedef struct ce_ready_view {
	const ce_ready_token *tokens;
	size_t count;
} ce_ready_view;

typedef struct ce_backend_ready_ops {
	ce_status (*check)(void *ctx, const ce_frame *frame, const ce_ready_view *ready,
			   const ce_assignment *assignments, size_t count);
	ce_status (*commit)(void *ctx, uint64_t submission, const ce_frame *frame,
			    const ce_ready_view *ready, const ce_assignment *assignments,
			    size_t count);
} ce_backend_ready_ops;

ce_status ce_set_backend_ready_ops(ce_engine *engine, const ce_backend_ready_ops *ops);
```

  If the ops are not set and a submitted layer's buffer has a token,
  `ce_present` returns `CE_ERR_BACKEND_NO_READY` and changes nothing
  (principle 4). If set, the engine calls them for frames with at least one
  token and the old `check`/`commit` for frames with none, so an old backend
  is never confused. **To confirm against core-token**: how the core hands
  tokens to `DisplayBackend::check` / `commit`; this vtable mirrors that.
- **inferred** The per-layer alternative would add a `ce_frame2` and
  `ce_present2`; worth it only if core-token puts the token on `Layer`.

### 3.4 Return codes (design)

New codes in the unused ranges, same style. `CE_ERR_BUFFER_NOT_READY` (-33)
keeps its meaning: the producer has not called finish at all.

```c
#define CE_ERR_READY_UNKNOWN_TOKEN (-40)  /* not created, or already dropped */
#define CE_ERR_READY_TABLE_FULL    (-41)
#define CE_ERR_READY_PENDING       (-42)  /* present: token not signalled and
                                             not waitable by the backend */
#define CE_ERR_READY_FAILED        (-43)  /* the token reported an error */
#define CE_ERR_READY_TIMEOUT       (-44)  /* failed by timeout */
#define CE_ERR_READY_ALREADY_SET   (-45)  /* signal/fail on a settled token */
#define CE_ERR_BACKEND_NO_READY    (-54)  /* backend cannot honour tokens */
#define CE_ERR_BACKEND_BAD_FD      (-55)  /* backend: invalid descriptor */
```

**To confirm against core-token**: the `PresentError` / `BackendError` names,
and whether "pending" is refused at `present` (the brief for core-token) or
accepted and waited on by the backend (design doc §3.1). In the second case
`CE_ERR_READY_PENDING` is returned only by backends without a waiter. Platform
errors from a fence wait use `CE_ERR_BACKEND_PLATFORM` with
`ce_error_info.platform`, as today.

## 4. File descriptor ownership on Linux (design)

- **Proposed decision: the engine ABI has no fd parameter.** The Linux DRM
  backend (`composition-drm`, Rust) and any C backend a program writes own
  their descriptors; only the token number crosses the ABI. This removes an
  ambiguity in sync-fences §3.4, which says both "owned by the caller until
  the call returns, then duplicated" and "owned by the engine on success, by
  the caller on failure". Those two rules differ.
- **Rule for the backend-side table (recommended): borrowed and duplicated.**
  The caller passes a descriptor to its backend's own function. The callee
  `dup`s it with close-on-exec (`F_DUPFD_CLOEXEC`) before returning, so the
  caller always closes its own copy, on success and on failure. The backend
  closes its duplicate exactly once: at token drop, at latch of the
  submission, or on device loss, whichever comes first. No ownership depends
  on success or failure.
- A negative or non-sync descriptor gives `CE_ERR_BACKEND_BAD_FD`, never a
  silent "complete". A descriptor already signalled at import is still a token
  (the backend sees it complete at its first wait).
- **Release export** (not M1 in the design doc): if added, a backend function
  with `int *fd_out`, a *new* descriptor owned by the caller, `-1` for none.
  The engine ABI does not carry it.
- **inferred** The staticlib forbids unsafe code and the engine crate has no
  libc dependency, so `dup`/`close`/`ioctl` cannot go into `composition-ffi`
  without a new dependency. Keeping them in the backend also keeps them out of
  the thumbv7em build.
- If `ffi-fence` wants one convenience call for C programs that use the Rust
  DRM backend, put it in a separate Linux-only header (e.g.
  `composition_engine_drm.h`), so `composition_engine.h` stays identical for
  the MCU.

## 5. MCU form (design)

- No descriptor type appears in `composition_engine.h`; §3 compiles without
  `<unistd.h>`. `ce_ready_token` is a `uint64_t`: an index into the engine's
  fixed table, or a value the board glue assigns.
- The engine-tracked set (`create` / `signal` / `fail` / `drop` / `state`) is
  the MCU form: the producer (2D-engine completion, DMA-done flag, SPI-done
  handler) is what signals. **To confirm against core-token** that these
  states exist in the core.
- **Context rule.** The header says the engine is "not thread safe: call it
  from one context". An interrupt handler must therefore not call
  `ce_ready_signal`. Options for `ffi-fence`: (a) the ISR sets a flag and the
  main loop calls `ce_ready_signal`; (b) a separate `ce_ready_irq_signal(token)`
  that only sets a `core::sync::atomic` word, folded in at the next
  `ce_poll_event`. (b) needs no `unsafe` and exists on thumbv7em (**inferred**).
  Recommended: (a) first; it needs no new core machinery.
- **Build constraints.** The new functions are plain `extern "C"` in
  `composition-ffi`, use only fixed-size tables, do not allocate, and avoid
  formatting paths that panic; the halting handler of
  `composition-ffi-staticlib` stays the only one. `composition-core` stays
  `no_std`, dependency-free, `#![forbid(unsafe_code)]`. Gate: both thumbv7em
  commands of CONTRIBUTING.md, plus a host C test in
  `crates/composition-ffi-staticlib/tests/c` next to `smoke.c`.
- The Zephyr side (M2) can bind a token to a `k_poll_signal` or semaphore in
  its own backend glue; see the `zephyr-readiness` item.

## 6. ABI versioning (design)

- **Today** (read from source): size checks only, no version number.
- **Proposal.** Add `#define CE_ABI_VERSION 2` to the header and
  `uint32_t ce_abi_version(void)` to the library. `ce_abi_check` and
  `ce_abi_check_advise` keep their signatures. Add
  `ce_abi_check_ready(size_t ready_view, size_t backend_ready_ops)` with a
  `CE_ABI_CHECK_READY()` macro, in the style of `ce_abi_check_advise`. A
  program compares header and library versions once at start-up.
- A support flag: sync-fences §3.4 appends `acquire_fences` at the **end** of
  `ce_capabilities`. That changes `sizeof(ce_capabilities)`, so `ce_abi_check`
  fails for a binary built with the old header. This is deliberate and loud.
  Alternative without a size change: support is shown by
  `ce_set_backend_ready_ops` succeeding. **To confirm against core-token**
  whether the core `Capabilities` gains the flag and its name.
- `scripts/check-ffi-header.sh` needs the header and `lib.rs` to move in one
  commit; the C snippets above and their Rust twins land together.

## 7. Compatibility of unchanged callers (design, inferred)

- Unchanged *source* works after recompiling with the new header: no existing
  function, status value, enum value or struct field changes; `ce_finish_write`
  means "no token" and behaves as today; frames with no tokens take the old
  `check`/`commit` and the old `ce_present` path; `ce_backend_ops` is
  unchanged and `ce_set_backend_ready_ops` is optional.
- The one visible change is `CE_ENGINE_SIZE` if core-token grows the engine
  (a per-buffer table of 64 `u64` is about 512 bytes plus any state;
  **inferred**, **to confirm against core-token**). A program that sizes its
  storage with the macro just recompiles. A binary built against the old header
  gets `ce_abi_check() == false` or a NULL from `ce_engine_init`: loud, not
  silent. If binary compatibility with old headers is wanted, keep the token
  table in caller storage (`ce_ready_table_init(engine, storage, size)`): one
  more init step; not recommended for a pre-1.0 static library.
- Callers that never bind a token cannot reach the new status codes.

## 8. Test hooks for `ffi-fence` (design)

Host C tests in `crates/composition-ffi-staticlib/tests/c`: a pending token
refuses or defers submit; `signal` then present succeeds; `fail` gives
`CE_ERR_READY_FAILED` or `CE_EVENT_DROPPED` plus `ce_ready_state`; a frame with
a token and no ready ops gives `CE_ERR_BACKEND_NO_READY` with no state change;
the existing `smoke.c` is unchanged; `ce_abi_check` and `ce_abi_check_ready`
pass; `scripts/check-ffi-header.sh` passes. Both thumbv7em builds stay green.
These would be host results only.

## 9. Points to confirm against core-token

1. Token width, reserved 0, and whether the core holds token state.
2. Per buffer versus per layer (design doc §7).
3. Is a pending token refused at `present`, or accepted and waited on?
4. Error mapping: `DisplayEvent::Dropped` or a new variant for a failed token.
5. How tokens reach `DisplayBackend::check` / `commit` (shape of §3.3).
6. Whether `Capabilities` gains an acquire flag, and its name.
7. Engine growth, hence the new `CE_ENGINE_SIZE`.
