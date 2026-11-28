# C ABI design note for readiness tokens

Scope: how the core readiness API could appear in `composition_engine.h`.
Docs only, no code or header change; the real ABI belongs to the `ffi-fence`
item. Host reading only; no hardware or M1 to M3 claim. Tags: **read from
source (this repository)** for facts, **inferred** for the rest.

## 1. Core API to expose

All read from source (this repository):

- `ReadyToken(pub u64)`: opaque, `Copy`, compared for equality only; several
  buffers may share one (`crates/composition-core/src/readiness.rs:41`, doc at
  `:34`). `ReadinessState` has `Pending`, `Failed`, `TimedOut`
  (`readiness.rs:45`).
- `Engine::finish_write_pending(buffer, token)`
  (`crates/composition-core/src/engine.rs:242`): finishes a buffer whose
  content is complete once `token` signals.
- `Engine::readiness_signalled(token) -> usize` (`engine.rs:269`): the client
  reports the token signalled; returns the number of buffers cleared.
- `Engine::readiness_failed(token) -> Result<usize, Error>` (`engine.rs:295`):
  the client reports the token failed.
- `Engine::set_readiness_timeout(Option<u64>)` (`engine.rs:202`): ticks a
  buffer may stay pending before it counts as failed.
- `Engine::readiness(buffer) -> Option<ReadinessState>` (`engine.rs:257`):
  query, useful for a C getter.
- `DisplayBackend::waits_for_readiness()`
  (`crates/composition-core/src/backend.rs:106`): backend-side switch;
  `set_readiness` (`backend.rs:123`) must refuse a token it cannot wait for,
  never ignore it. Not a C-visible call; a C caller sees it only as the
  refusal status.

## 2. C forms

The header has no readiness function today (read from source, this
repository: `composition_engine.h` has `ce_finish_write` at `:319` and
`CE_ERR_BUFFER_NOT_READY` at `:68`; `ce_finish_write` in
`crates/composition-ffi/src/lib.rs:848` takes only `(engine, buffer)`). If
`ffi-fence` has landed since, describe its functions here instead; this note
does not copy them. Two candidate shapes (inferred):

**A. Opaque `uint64_t` token (mirrors `ReadyToken`)**

```c
ce_status ce_finish_write_pending(ce_engine *engine, uint32_t buffer, uint64_t token);
ce_status ce_readiness_signalled(ce_engine *engine, uint64_t token, uint32_t *cleared);
ce_status ce_readiness_failed(ce_engine *engine, uint64_t token, uint32_t *cleared);
ce_status ce_set_readiness_timeout(ce_engine *engine, uint64_t ticks); /* 0 = off */
```

The fd or flag lives in a backend-owned table keyed by token, filled by a
backend-side call (Linux glue). The C ABI is the same on every platform.

**B. fd plus flag index, passed to the call**

```c
ce_status ce_finish_write_fence(ce_engine *engine, uint32_t buffer,
                                int32_t fd, uint32_t flag_index);
```

Linux uses `fd` (`-1` = unused), an MCU uses `flag_index`. Closer to
sync-fences §3.4 (`docs/sync-fences.md:226`), but it puts two platform
concepts in every caller and still needs a token for signalled and failed.

## 3. Constraints

- `no_std` and thumbv7em: `composition-ffi` is `no_std` unless `std`
  (`lib.rs:12`) and is the crate that allows `unsafe` (`lib.rs:8-13`; read
  from source). New functions must not allocate or use `std::os`/`libc`; a
  raw `int` is fine, an `OwnedFd` is not (inferred).
- Error codes follow the `ce_*` style: `ce_status` is `i32`, `CE_OK = 0`,
  `CE_ERR_*` negative, with an `Error`-to-code map near `lib.rs:640-680`
  (read from source). Readiness needs new codes for "unknown token", "token
  already failed" and "backend cannot wait" (inferred); none exist today.
- Null pointers: existing functions return `CE_ERR_INVALID_ARGUMENT` for a
  null `engine` (`lib.rs:848-854`, read from source). Output pointers such as
  `cleared` should accept NULL or reject it with the same code, stated in the
  header (inferred).
- Header in step: `lib.rs` and `composition_engine.h` change in one commit.
  `ce_abi_check` guards struct sizes only (header `:297`), so do not grow
  `ce_layer` or `ce_event` in place (sync-fences §3.4, read from source). A
  new `ce_capabilities` flag changes `sizeof` and needs the check updated.
- Ownership (inferred): on Linux a passed fd is owned by the engine on
  success and by the caller on failure; a negative fd is
  `CE_ERR_INVALID_ARGUMENT`. On an MCU there is no fd; a flag index is
  borrowed, and the backend polls it or is told by `ce_readiness_signalled`.
  Shape A keeps this question out of the common C ABI.

## 4. Recommendation (inferred)

Take shape A. The token is an id, as `docs/fences/syncobj-vs-syncfile.md` §5
(item 2) already recommends: the core and header stay independent of the
fence kind, one set of prototypes serves Linux and MCU, and the fd or flag
lives in a backend-side table. Add a Linux-only
`ce_set_acquire_fence(engine, token, fd)` behind a feature rather than an fd
in the common call, and add the new `CE_ERR_*` codes. State the
fd-ownership rule (engine owns on success) in the header comment. Existing C
callers stay unchanged: no existing prototype changes.
