# Reviewer checklist: PRs that touch fences

For plan #474 and later fence work. Design: [sync-fences.md](../sync-fences.md)
§3 to §7. Source reads: [vkms-source.md](vkms-source.md),
[imx95-dpu-source.md](imx95-dpu-source.md), [vc4-source.md](vc4-source.md),
[property-presence.md](property-presence.md),
[test-matrix.md](test-matrix.md),
[imx95-board-check-design.md](imx95-board-check-design.md). The repository
conventions in `CLAUDE.md` apply on top of this list. Tick each box or say
why it does not apply.

## composition-core (§3.1)

- [ ] `no_std`, and `#![forbid(unsafe_code)]` is still present.
- [ ] `Cargo.toml` has no dependencies (`scripts/check-core-no-deps.sh`).
- [ ] No file descriptor type and no OS type in core: the token is opaque.
- [ ] Host tests cover: pending refuses submit, signalled allows it, a
      timeout or error becomes an observable drop or refusal.
- [ ] Callers that do not use fences compile and behave unchanged, and an
      existing test shows it.

## composition-drm (§3.2)

- [ ] Every fd has one owner. In-fence fds are closed exactly once, on
      every path, including the error and the refused-commit paths.
- [ ] An OUT_FENCE_PTR fd that the kernel wrote is closed or handed to the
      caller, also when the commit itself fails.
- [ ] Any new `unsafe` is confined to the smallest block with a `SAFETY:`
      note and is not added to a crate that forbids it.
- [ ] IN_FENCE_FD is set only on planes, and OUT_FENCE_PTR only on the CRTC,
      and only where the driver lists the property. The recorded topologies
      under `crates/composition-drm/tests/data` show the lists
      ([property-presence.md](property-presence.md)).
- [ ] A commit without a fence adds no fence property.
- [ ] Fence failures use the existing backend errors, not a new silent path.

## composition-ffi (§3.4)

- [ ] `include/composition_engine.h` changed in the same commit as
      `crates/composition-ffi/src/lib.rs`
      (`scripts/check-ffi-header-sync.sh`).
- [ ] The new symbols have a C test under
      `crates/composition-ffi-staticlib/tests/c`.
- [ ] Ownership of any fd crossing the ABI is written in the header.

## Builds and tests

- [ ] `cargo fmt --check`, `cargo clippy -D warnings`,
      `cargo test --workspace` pass.
- [ ] Both `thumbv7em` builds pass.
- [ ] Commit subjects start with `engine:`, `drm:` or `ffi:`
      (`scripts/check-commit-subjects.sh`).
- [ ] vkms: the `#[ignore]` test ran through `scripts/vkms-vm-test.sh`
      and the result is quoted, or the PR says "not run" and why. Nothing
      loads vkms or touches DRM, udev or seat settings on the dev node.

## Claims in docs and PR text

- [ ] Each claim carries one tag: **host**, **vkms**, **read from source**
      (or **inferred** from it). None claims a result from a board.
- [ ] No claim of M1, M2 or M3 from host, vkms or source reads. Board
      checks stay with the later plans (M1 #453, M2 #455, M3 #465).
- [ ] Source pins (tag or SHA) are given for kernel and driver reads.
- [ ] No board addresses, host names, logins or secrets
      (`scripts/check-no-board-secrets.sh`).
- [ ] `scripts/check-doc-tags.sh <file>` and `scripts/check-doc-links.sh`
      pass for the changed docs.
