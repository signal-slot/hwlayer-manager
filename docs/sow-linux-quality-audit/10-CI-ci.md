## 10-CI CI for the §10 checks

> ## 10. Quality, CI and instrumentation

| ID | Requirement | Where met | Status | Tag | Gap covered by |
|---|---|---|---|---|---|
| 10-CI | SoW §10 is titled "Quality, CI and instrumentation": the quality checks run in continuous integration. The heading has no CI bullet of its own, so this row records what the repository's CI runs and does not run. | `.github/workflows/ci.yml`, `docs/ci.md`, `docs/msrv.md`, `scripts/check-all.sh` | partial | read from source; 5b8a4a2e95822110722098975619379b692903df | X-01, plan 480 |

### Evidence notes

**10-CI.** Read at commit 5b8a4a2e95822110722098975619379b692903df: `.github/workflows/ci.yml`, `docs/ci.md`, `docs/msrv.md`, `scripts/check-all.sh`, `scripts/check-all-README.md` and the X-01 row of `docs/open-issues.md`. The workflow `ci` runs on every pull request to `main` and every push to `main`, on `ubuntu-latest`. It has three jobs, all host-only:

- `checks`: `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings`; `cargo test --locked --workspace` (this includes the C tests compiled with the runner's `cc`, and the fake-backend, trace and drm-crate tests that need no device); a `cargo build` of `composition-core` for `thumbv7em-none-eabihf`; the release build of `composition-ffi-staticlib` for the same target with `--no-default-features --features panic-handler`; and a cross-build for aarch64 Linux (musl, static) of `composition-drm`, its `probe` example and the `drm-harness` binary through `scripts/cross-aarch64.sh`. The cross-build only compiles and links.
- `arm-backend`: compiles `backends/twoplane/ce_twoplane.c` for Cortex-M7 and Cortex-R5 with clang and links it with the engine library through `scripts/check-arm-link.sh`. Nothing runs.
- `msrv`: Rust 1.83.0, the floor measured in `docs/msrv.md` (observed 2026-11-28, host Linux x86_64); it runs `cargo build --workspace --locked`, `cargo test --workspace --locked` and the two `thumbv7em-none-eabihf` builds. It does not run clippy or rustfmt.

What CI does not run: the vkms tests stay `#[ignore]` and only `scripts/vkms-vm-test.sh` (a QEMU kernel boot, outside CI) runs them, so no DRM atomic commit is exercised in CI (X-01). No board program, board scenario (`scripts/board-scenarios.sh`), camera check or metric collection runs in CI. A green CI run therefore says nothing about hardware, and this row claims no hardware result. `scripts/check-all.sh` mirrors the pull-request steps of the `checks` job locally (its README says the step list must follow `ci.yml`); with `--cross` it adds the aarch64 builds and with `--lint` it adds lint scripts and script self-tests that are not CI steps. Its default steps, as read, have no equivalent of the `arm-backend` and `msrv` jobs.

MSRV job on a PR: `docs/ci.md` and `docs/msrv.md` both state that the `msrv` job was added on 2026-11-28 and had not yet run on a pull request at that date; X-01 says it needs a green run on a PR to count. No dated record of a green run was found in the repository, so whether it has run green is not measured. The 1.83.0 floor itself was observed on the host on 2026-11-28 outside CI (see `docs/msrv.md`).

Status is partial: host checks, the thumbv7em builds and the aarch64 cross-build are in CI; vkms tests and every board test are not, and the MSRV job has no recorded green run. The open gap is X-01 (vkms job, MSRV green run). CI work is also tracked under plan 480; this audit takes nothing from it beyond that name and does not duplicate it. Sibling audits that may overlap (plan 476 for §6/§7, plan 477 for `docs/sow-risks.md`, plan 481 for `docs/sow-architecture-audit.md`) were not on main at the pin above, so they are not linked.
