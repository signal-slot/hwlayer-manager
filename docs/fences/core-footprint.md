# composition-core: memory footprint of the readiness state

Date: 2026-11-29. Commit: `0de8822` (integration tip). The readiness token
landed in `3e945e7`; the baseline is its parent `8c7c052`.
Host target triple: `x86_64-unknown-linux-gnu` (64-bit, stable rustc, debug
profile; `size_of` does not depend on the profile).

Every number is tagged **host** (measured by running a test on the host <!-- claims-ok -->
target) or **source** (read from the source, not measured). Nothing here is <!-- claims-ok -->
hardware evidence, and nothing here is an M1 to M3 claim.

The test is `crates/composition-core/tests/readiness_footprint.rs`; run it
with `cargo test -p composition-core --test readiness_footprint -- --nocapture`.
`Engine` is measured as `Engine<NullBackend>`, a backend with no fields, so a <!-- claims-ok -->
real backend's own state comes on top.

## Numbers

| Item | Bytes | Tag | Target, commit |
|---|---|---|---|
| `ReadyToken` (`u64` newtype) | 8 | host | x86_64-unknown-linux-gnu, 0de8822 |
| `ReadinessState` (tag + token) | 16 | host | x86_64-unknown-linux-gnu, 0de8822 |
| `BufferId` | 4 | host | x86_64-unknown-linux-gnu, 0de8822 |
| readiness entry (`buffer`, `state`, `since: u64`, padded) | 32 | source | x86_64-unknown-linux-gnu, 0de8822 |
| readiness table (`FixedVec<ReadinessEntry, 64>`: `len` + 64 entries) | 2056 | source | x86_64-unknown-linux-gnu, 0de8822 |
| `Presentation` | 7320 | host | x86_64-unknown-linux-gnu, 0de8822 |
| `Engine<NullBackend>` | 16824 | host | x86_64-unknown-linux-gnu, 0de8822 |
| `Presentation` before the token | 5264 | host | x86_64-unknown-linux-gnu, 8c7c052 |
| `Engine<NullBackend>` before the token | 14752 | host | x86_64-unknown-linux-gnu, 8c7c052 |

`Readiness` and `ReadinessEntry` are private to the crate, so the test cannot
name them; their sizes come from `src/readiness.rs` (`MAX_BUFFERS` = 64 from
`src/limits.rs`) and agree with the host difference below.

## What the readiness state accounts for

- `Presentation`: 7320 - 5264 = 2056 bytes (host), equal to the table size
  derived from source (64 * 32 + 8). That is 28 % of `Presentation` and
  12.2 % of `Engine<NullBackend>` (2056 / 16824; host and source).
- `Engine<NullBackend>`: 16824 - 14752 = 2072 bytes (host): the 2056-byte
  table plus 16 bytes for `readiness_timeout: Option<u64>`. That is +14.0 %
  over the engine before the token (host).
- The table is sized by `MAX_BUFFERS`, not by use: the memory is paid whether
  or not a caller uses a token. Callers without tokens see no behaviour
  change, but they do carry the table.

## thumbv7em-none-eabihf

Measured by the host compiler (a type-size query during a build for this <!-- claims-ok -->
target; no code runs on a device; tag **host build**), commit `0de8822`,
rustc 1.102.0-nightly (c7d5ba59d 2026-11-20), command
`cargo +nightly rustc -Zbuild-std=core --target thumbv7em-none-eabihf -p composition-core --lib -- -Zprint-type-sizes`:

| Item | Bytes | Tag |
|---|---|---|
| `ReadinessEntry` | 32 | host build |
| `Readiness` / `FixedVec<ReadinessEntry, 64>` | 2056 | host build |
| `ReadinessState` | 16 | host build |
| `Presentation` | 7248 | host build |

Entry and table equal the host values: the 8-byte alignment of the `u64`
fields dominates. `Engine<B>` is generic and the library does not instantiate
it, so its size on this target is not measured; neither is the baseline <!-- claims-ok -->
before the token.
