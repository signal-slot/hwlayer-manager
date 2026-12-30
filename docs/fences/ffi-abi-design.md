# C ABI design note: readiness tokens

Status: design note, host-level only. It changes no code and no header (the
release fd export described in part 2 has since landed, implemented (host)),
and it makes no hardware claim. Tags: **read from source (this repository)** for what
the files below say, **inferred** for reasoning drawn from them. Nothing was
run to write this note.

The C readiness ABI has already landed in `composition_engine.h`, so part 2
describes it as written. It does not propose a second shape.

## 1. Core API to expose

All **read from source (this repository)**.

| Item | Where |
|---|---|
| `ReadyToken(pub u64)`, opaque, compared for equality only, several buffers may share one | `crates/composition-core/src/readiness.rs:41` |
| `ReadinessState::{Pending, Failed, TimedOut}(ReadyToken)` | `readiness.rs:45` |
| `Engine::finish_write_pending(buffer, token)` | `crates/composition-core/src/engine.rs:242` |
| `Engine::readiness(buffer)` | `engine.rs:259` |
| `Engine::readiness_signalled(token) -> usize` | `engine.rs:269` |
| `Engine::readiness_failed(token) -> Result<usize, Error>` | `engine.rs:295` |
| `Engine::set_readiness_timeout(Option<u64>)`, `None` waits forever | `engine.rs:202` |
| `DisplayBackend::waits_for_readiness(&self) -> bool`, default `false` | `crates/composition-core/src/backend.rs:106` |

- A pending buffer is refused with `PresentError::BufferNotReady` unless
  `waits_for_readiness()` is true. Then the backend gets the token through
  `set_readiness` and must not report a latch before the token signalled
  (`backend.rs:100-106`, `engine.rs:236-241`).
- `readiness_failed` fails with `EventQueueFull` and changes nothing if the
  events do not fit (`engine.rs:291-294`).

## 2. C forms (as in the header)

All **read from source (this repository)**:
`crates/composition-ffi/include/composition_engine.h:399-509` and
`crates/composition-ffi/src/lib.rs:1544-1680`.

```c
ce_status ce_finish_write_ready(ce_engine *engine, uint32_t buffer, uint64_t token);
int32_t   ce_buffer_readiness(const ce_engine *engine, uint32_t buffer, uint64_t *token);
int32_t   ce_readiness_signalled(ce_engine *engine, uint64_t token);
int32_t   ce_readiness_failed(ce_engine *engine, uint64_t token);
ce_status ce_set_readiness_timeout(ce_engine *engine, uint64_t ticks);
ce_status ce_set_readiness_ops(ce_engine *engine, const ce_readiness_ops *ops, size_t ops_size);
#define CE_SET_READINESS_OPS(engine, ops) \
	ce_set_readiness_ops((engine), (ops), sizeof(ce_readiness_ops))
```

- The token is a plain nonzero `uint64_t`. Token 0 is refused with
  `CE_ERR_INVALID_ARGUMENT` by `ce_finish_write_ready`, `ce_readiness_signalled`
  and `ce_readiness_failed`. `ce_finish_write` still means "complete".
- `ce_buffer_readiness` returns `CE_READINESS_NONE` (0), `_PENDING` (1),
  `_FAILED` (2) or `_TIMED_OUT` (3), or -1 for an unknown buffer or a NULL
  engine. `*token` may be NULL and is written unless the result is NONE.
- `ce_readiness_signalled` and `ce_readiness_failed` return the number of
  buffers that were pending (0 changes nothing) or a negative `ce_status`;
  `ce_readiness_failed` can return `CE_ERR_EVENT_QUEUE_FULL` with no change.
- `ce_set_readiness_timeout(ticks)` maps 0 to `None`; time comes from
  `ce_advance_time`.
- `ce_readiness_ops` is a separate vtable, so `ce_backend_ops` keeps its
  layout: required `set_readiness(ctx, buffer, token)`, optional
  `clear_readiness(ctx, buffer)` and `readiness_failed(ctx, token)`.
  `ce_set_readiness_ops` takes a copy; NULL removes it; a wrong `ops_size` or
  a NULL `set_readiness` gives `CE_ERR_INVALID_ARGUMENT` and changes nothing.
  Registering the ops is what makes `waits_for_readiness()` true
  (`lib.rs:1047`).
- A failed or timed-out token refuses the buffer with
  `CE_ERR_BUFFER_NOT_READY` until it is written again. A submission a waiting
  backend holds is reported as `CE_EVENT_DROPPED`, its buffers as
  `CE_EVENT_RELEASED`. No new status code and no new event kind exist for
  readiness.
- **Release fd export (`ce_buffer_release_fd`): implemented (host), read from
  source and host-tested** (`crates/composition-ffi/tests/release_fd.rs`; the C
  test `crates/composition-ffi-staticlib/tests/c/release_fd.c` is added in
  parallel and cited by path). It follows the `ce_readiness_ops` pattern: a
  separate struct `ce_release_fence_ops` (one hook, `take_release_fd`),
  registered with the size-checked `ce_set_release_fence_ops` (wrong
  `ops_size`, NULL engine or NULL hook: `CE_ERR_INVALID_ARGUMENT`, nothing
  changed; NULL `ops` removes it). No struct layout changed, so
  `ce_abi_check` still passes. `ce_buffer_release_fd(engine, buffer,
  int32_t *fd_out)`: on `CE_OK` the caller owns the fd and must close it; at
  most one take per `CE_EVENT_RELEASED`; errors `CE_ERR_INVALID_ARGUMENT`,
  `CE_ERR_UNKNOWN_BUFFER`, `CE_ERR_NO_RELEASE_FENCE` (new, -40: no hook, no
  Released since the last take, or no fence), `CE_ERR_BACKEND_PLATFORM` (hook
  returned `CE_OK` with an invalid fd) or the hook's own code. This is the
  one new status code. No C backend in this repository registers the hook yet,
  and a C producer on a Linux board (SCM_RIGHTS to an external producer)
  has not been measured. No claim about hardware or M1 to M3. Full text:
  `docs/sync-fences.md` §3.4.

## 3. Constraints

- **no_std and thumbv7em.** **read from source (this repository)**: the new
  functions are plain `extern "C"` in `composition-ffi`, take scalars and one
  `*mut u64`, and use no allocation. `composition-core` stays `no_std`.
  The thumbv7em build must stay green (`CONTRIBUTING.md`).
- **Error codes.** **read from source (this repository)**: `ce_status` is
  `int32_t`, 0 is success, negative is an error. The `int32_t` count returns
  mix a count (>= 0) with a status (< 0). That is safe because a count cannot
  exceed the buffer table and no status is positive.
- **NULL handling.** **read from source (this repository)**: a NULL engine
  gives `CE_ERR_INVALID_ARGUMENT` (or -1 from `ce_buffer_readiness`);
  `ce_buffer_readiness` accepts a NULL `token`.
- **Header in step with `lib.rs`.** **read from source (this repository)**:
  `scripts/check-ffi-header.sh` and `scripts/check-ffi-header-sync.sh` exist.
  Any new function lands with its prototype in the same commit.
- **fd versus flag index.** **read from source (this repository)**: the header
  says the token is "a sync_file fd number on Linux, an index into a flag
  table on an MCU". The library copies it and never interprets, duplicates or
  closes it. The caller keeps ownership of whatever it names, and a waiting
  backend takes its own reference in `set_readiness`. **inferred**: on Linux
  the fd must stay open until the backend has duplicated it, so a caller that
  closes its fd right after `ce_finish_write_ready` is wrong unless the
  backend already holds a copy.
- **Context.** **read from source (this repository)**: the engine is not
  thread-safe. **inferred**: an interrupt handler on an MCU must set a flag
  and let the main loop call `ce_readiness_signalled`.

## 4. Recommendation (inferred)

- Keep the landed shape: an opaque `uint64_t` token, with the `ce_readiness_ops`
  hooks in a separate vtable. It is the first of the two shapes the plan
  considered. The alternative, an `int` fd plus a `uint32_t` flag index, would
  put an fd type into a header shared with the MCU and add a second path in
  every function. `docs/fences/syncobj-vs-syncfile.md` §5 reaches the same
  conclusion: the token is a small id into a table the backend owns, and a
  `sync_file` is the interchange form on Linux.
- Caller rule to document: pick a token that is not an fd the caller closes
  early. A table index owned by the glue is safer than a raw fd number,
  because a closed and reused fd number would alias another token.
- Open point for `ffi-fence` and later items: the header has no ABI version
  number, only `ce_abi_check` size checks. Adding the ops struct did not change
  an existing struct, so it needs none today. A later change to
  `ce_readiness_ops` needs a size check like `ce_abi_check_advise`.
- This note claims nothing about boards. Whether a backend can honour an
  in-fence on a given board is a separate board result, not made here.
