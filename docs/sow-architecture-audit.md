# SoW §2, §3 and §12 coverage audit

Date: 2026-11-29

Purpose: a requirement-by-requirement audit of `SoW.md` §2 (scope boundaries and the seven principles), §3 (system architecture, including §3.2 platform boundary and §3.3 backend contract) and §12 (proposed repository structure) against the tree at the commit this doc was written from. This file is the skeleton plus the completed §12 comparison; the §2 and §3 tables are filled by a later item. It is desk and host work only and claims no hardware result.

Sibling audits:

- SoW §6/§7: [sow-6-7-coverage.md](sow-6-7-coverage.md) (plan 476).
- SoW §11/§13: path to be linked (plan 477; the file is not in the tree at this commit).

Related: [sow-traceability.md](sow-traceability.md), [open-issues.md](open-issues.md) (neither is edited by this audit), [platform-capabilities.md](platform-capabilities.md) (source of the evidence tags).

## Legend

Status:

- **met on host**: implemented and pinned by a host test or build. No board claim.
- **met on board**: as above, plus an existing doc records a dated board observation (the row gives the date).
- **partial**: part is met; the row says which part is not.
- **not met**: nothing in the tree meets it.
- **out of scope by design**: the SoW or the repository deliberately does not provide it.

Evidence tags (as in `platform-capabilities.md`):

- **observed**: seen by running something, on a stated date.
- **read from source**: read from this repository's files at this commit; not run for this row.
- **inferred**: a conclusion drawn from what was read, not stated by it.

## §2 In scope

Placeholder: filled by the §2/§3 item.

| Requirement | Where met (file, symbol, test) | Status | Evidence tag | Gap covered by |
| --- | --- | --- | --- | --- |

## §2 Out of scope

Placeholder: filled by the §2/§3 item (each bullet gets a check that the code does not grow into it).

| Requirement | Where met (file, symbol, test) | Status | Evidence tag | Gap covered by |
| --- | --- | --- | --- | --- |

## §2 Principles

Placeholder: filled by the §2/§3 item (each of the 7 principles gets concrete evidence).

| Requirement | Where met (file, symbol, test) | Status | Evidence tag | Gap covered by |
| --- | --- | --- | --- | --- |

## §3.1 Core responsibilities

Placeholder: filled by the §2/§3 item.

| Requirement | Where met (file, symbol, test) | Status | Evidence tag | Gap covered by |
| --- | --- | --- | --- | --- |

## §3.2 Platform boundary

Placeholder: filled by the §2/§3 item (bounded-memory mode and C ABI).

| Requirement | Where met (file, symbol, test) | Status | Evidence tag | Gap covered by |
| --- | --- | --- | --- | --- |

## §3.3 Backend contract

Placeholder: filled by the §2/§3 item (buffer registration, immutable metadata, readiness, timeout/cancellation, event ordering, device loss, reconfiguration, Plan bound to validated state).

| Requirement | Where met (file, symbol, test) | Status | Evidence tag | Gap covered by |
| --- | --- | --- | --- | --- |

## §12 Repository structure

`SoW.md` §12 says the names are placeholders and that existing code stays where it is until migration is justified. Each row compares one proposed path with the tree. All rows are **read from source**: paths were checked with `ls` at this commit and no row claims a run. Status here means how closely the tree matches the proposal: met on host (same name and role), partial (role exists under another name or layout), not met (no counterpart).

Two structural facts explain most rows:

- The backend contract (`DisplayBackend`, `BackendError`) lives in `crates/composition-core/src/backend.rs`, not in a separate crate.
- There is no `composition-imx95` or `composition-am62p` crate. The MCU-side backend is `backends/twoplane`, and the Zephyr applications are under `tests/board/` and `tests/zephyr/`, not under top-level `examples/`.

### Crates

| Proposed path | Real counterpart | Status | Evidence tag | Note |
| --- | --- | --- | --- | --- |
| `crates/composition-core` | `crates/composition-core` (`src/`: `types.rs`, `caps.rs`, `planner.rs`, `engine.rs`, `presentation.rs`, `readiness.rs`, `advise.rs`, `fixed.rs`, `limits.rs`, `trace.rs`; `tests/`) | met on host | read from source | Same name and role. Dependency check: `scripts/check-core-no-deps.sh`; size: `scripts/core-size.sh`. |
| `crates/composition-backend-api` | none as a crate; the contract is `crates/composition-core/src/backend.rs` | partial | read from source | Role met, layout differs: merged into core. A backend crate therefore depends on the whole core. |
| `crates/composition-drm` | `crates/composition-drm` (`src/lib.rs`, `fence.rs`, `profile.rs`, `profile/`; `tests/`; `examples/`) | met on host | read from source | Same name. Linux DRM/KMS atomic backend; also takes a DRM lease descriptor like a device node (module header of `src/lib.rs`; `tests/lost_master.rs`). Board results are in `docs/m1-imx95-report.md`, not re-read here. |
| `crates/composition-dlmclient` | none as a crate. Nearest: `docs/dlm-client-api-source.md`, `docs/drm-lease-source.md`, `docs/dlm-aarch64.md`, `scripts/build-dlm-aarch64.sh` (builds the C `libdlmclient`) | not met | read from source | No Rust adapter calls `dlm_get_lease`. The lease fd comes from outside and is handed to `composition-drm`. The SoW marks the adapter optional. |
| `crates/composition-imx95` | none as a crate. Nearest: `backends/twoplane` (`src/imx95.rs`, `ce_twoplane.c`, `ce_twoplane.h`, `arm/`), `tests/board/imx95_m7*`, `docs/imx95-m7-backend-contract.md`, `docs/imx95-twoplane-port.md` | partial | read from source | The Zephyr i.MX95 adapter exists as the twoplane backend plus board apps. Board status is in `docs/m2-status.md`; not re-read. |
| `crates/composition-am62p` | none as a crate. Nearest: `crates/composition-core/tests/am62p_dss.rs`, `crates/composition-fake/tests/am62p_*.rs`, `tests/board/am62p_r5f*`, `docs/am62p-*.md`, `scripts/am62p-*` | partial | read from source | Host model and R5F test apps exist; no adapter crate. The SoW calls AM62P secondary (M3). |
| `crates/composition-ffi` | `crates/composition-ffi` (`src/lib.rs`, `include/`, `tests/`) and `crates/composition-ffi-staticlib` (`src/lib.rs`, `tests/c/`, `tests/c_api.rs`) | met on host | read from source | `staticlib` is a split that produces the linkable library. Header sync: `scripts/check-ffi-header*.sh`. |

### Examples

| Proposed path | Real counterpart | Status | Evidence tag | Note |
| --- | --- | --- | --- | --- |
| `examples/imx95-drm-leased-output/` | `crates/composition-drm/examples/` (`twoplane.rs`, `plane_commit.rs`, `m2scene.rs`, `probe.rs`, ...), `tools/drm-harness`, `docs/m1-imx95/` (`lease-run.md`, `master-run.md`) | partial | read from source | Same function, other location. Top-level `examples/` holds only `examples/c`. |
| `examples/imx95-zephyr/` | `tests/board/imx95_m7*` (`_engine`, `_latch`, `_overlay`, `_scanout`, `_scene`, `_scmi_probe`), `tests/zephyr/qemu_engine`, `tests/zephyr/display_dummy`, `docs/imx95-zephyr/` | partial | read from source | Code is under `tests/board/` and `tests/zephyr/`; `docs/imx95-zephyr/` holds dated observations, not code. |
| `examples/am62p-zephyr/` | `tests/board/am62p_r5f`, `tests/board/am62p_r5f_m3_03` | partial | read from source | R5F apps under `tests/board/`. |
| `examples/host-simulator/` | `crates/composition-fake`, its `examples/` (`plan_bench.rs`, `plan_time.rs`, `advise_bench.rs`, `profile_table.rs`), `scripts/host-demo.sh`, `docs/host-demo.md`, `examples/c` | met on host | read from source | The simulator is a crate, not an example dir. |

### Tests

| Proposed path | Real counterpart | Status | Evidence tag | Note |
| --- | --- | --- | --- | --- |
| `tests/scenarios/` | `crates/composition-fake/tests/` (`engine.rs`, `lifecycle.rs`, `soak.rs`, `*_scenarios.rs`, `rk3588_*`, `sow6_*`, `sow7_*`), `crates/composition-drm/tests/` (recorded and vkms scenarios), `docs/board-scenarios.md`, `scripts/board-scenarios.sh` | partial | read from source | Per-crate layout. Top-level `tests/` holds only `tests/board` and `tests/zephyr`. |
| `tests/planner/` | `crates/composition-core/tests/` (`planner_props.rs`, `caps_props.rs`, `fixed_props.rs`, `advise*.rs`, `linux_candidates.rs`, `mcu_candidates.rs`), `crates/composition-fake/tests/planner.rs` | partial | read from source | Per-crate layout. |
| `tests/presentation/` | `crates/composition-core/tests/presentation_model.rs`, `crates/composition-fake/tests/` (`lifecycle.rs`, `event_order.rs`, `readiness*.rs`, `pending_busy.rs`), `crates/composition-ffi-staticlib/tests/` (`event_order.rs`, `not_ready.rs`) | partial | read from source | Per-crate layout. |

### Docs

| Proposed path | Real counterpart | Status | Evidence tag | Note |
| --- | --- | --- | --- | --- |
| `docs/architecture.md` | `docs/architecture.md` | met on host | read from source | Exists. |
| `docs/platform-capabilities.md` | `docs/platform-capabilities.md`, plus per-SoC `*-source.md`, `am62p-platform-capabilities-draft.md`, `am62p-imx95-matrix.md` | met on host | read from source | Exists and defines the observed / source / inferred tags. AM62P content is in a draft file. |
| `docs/buffer-lifecycle.md` | none by that name. Nearest: `docs/buffer-validation.md`, `docs/sync-fences.md`, `docs/fences/` (`ffi-abi-design.md`, `test-matrix.md`) | partial | read from source | Lifecycle topics are spread over these files; no single doc. |
| `docs/agl-integration.md` | none by that name. Nearest: `docs/drm-lease-source.md`, `docs/dlm-client-api-source.md`, `docs/weston-drm-lease-source-read.md`, `docs/weston-imx-lease.md`, `docs/wp5-lease-route-sequence.md`, `docs/wp5-coexistence-survey.md`, `docs/agl-weston-version-source.md` | partial | read from source | AGL material exists as source readings and WP5 notes; no integration guide. |
| `docs/validation.md` | none by that name. Nearest: `docs/testing.md`, `docs/ci.md`, `docs/board-tests.md`, `docs/buffer-validation.md`, `docs/sow-traceability.md` | partial | read from source | Test and CI content exists; the SoW-named doc does not. |

### Real crates and directories that §12 does not propose

| Path | What it is | Note |
| --- | --- | --- |
| `crates/composition-fake` | fake backend and simulator used by most host tests | Counterpart of `examples/host-simulator`. |
| `crates/composition-trace` | trace format, parser and sink (`docs/trace-format.md`) | Keeps trace parsing out of the core. |
| `crates/composition-ffi-staticlib` | static-library wrapper of the C ABI | Split from `composition-ffi`. |
| `backends/twoplane` | two-plane backend in C with Rust glue (`src/imx95.rs`) and `tests/` | See `docs/twoplane-backend.md`. |
| `tools/drm-harness`, `tools/vm-init`, `tools/liftoff-crosscheck` | DRM run harness, VM init for vkms, libliftoff cross-check | `liftoff-crosscheck` is outside the workspace (own `Cargo.toml` and lock file). |
| `scripts/` | board, check and measurement scripts with `*.test.sh` | CI gates: `check-all.sh`, `check-core-no-deps.sh`, `core-size.sh`. |
| `tests/board`, `tests/zephyr` | Zephyr applications for boards and QEMU | See the examples and tests rows. |
| `examples/c` | C example for the advise API | Only content of top-level `examples/`. |
| `docs/` subdirs `design`, `fences`, `imx95-zephyr`, `m1-imx95`, `observed`, `sow-linux-quality-audit`, `sow-risks` | design notes, source readings, dated observations | `docs/` also holds many per-SoC and WP files. |
| `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`, `NOTICE`, `LICENSE`, `SoW.md` | project files | None is proposed in §12. |

The workspace `Cargo.toml` lists nine members: core, trace, fake, drm, ffi, ffi-staticlib, `backends/twoplane`, `tools/vm-init` and `tools/drm-harness`.

## Proposed edits

Placeholder: filled by the §2/§3 item. Candidates already visible from §12:

- `docs/sow-traceability.md`: add rows for §12 (the mapping above), in particular the missing `composition-dlmclient` adapter and the three missing docs (`buffer-lifecycle.md`, `agl-integration.md`, `validation.md`).
- `docs/open-issues.md`: add a row for "no Rust `libdlmclient` adapter; lease fd supplied from outside", and one for the three missing docs.
- `docs/architecture.md`: record that `composition-backend-api` was merged into `composition-core/src/backend.rs`, and the real layout of examples and tests.
