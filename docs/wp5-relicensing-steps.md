# WP5: repository changes if the owner offers code under MIT or a dual licence

**Draft for the owner, dated 2026-11-28.** Facts below were read from the repository at `7c0d78c` on 2026-11-29 (tag: read from source). This is not legal advice. It lists steps; it chooses no option and changes none of the files it names. Anything marked *inferred* is a non-lawyer's reading.

Starting points: `docs/wp5-licence-options.md` (§4 Options A to C, §6 owner questions), `docs/third-party-licences.md`, `NOTICE`, `CONTRIBUTING.md`, `LICENSE`, and the `license` fields of `composition-core`, `composition-ffi` and `composition-ffi-staticlib`.

## 1. Current state (read from source, 2026-11-29)

| Item | State |
| --- | --- |
| `LICENSE` | one file, the Apache License 2.0 text; it is the only `LICENSE*` file tracked (`git ls-files`). No `LICENSE-MIT` |
| `Cargo.toml` | `[workspace.package] license = "Apache-2.0"` (line 10) |
| The three crates | `crates/composition-core`, `crates/composition-ffi`, `crates/composition-ffi-staticlib` each have `license.workspace = true` (line 8). No crate directory has its own licence file |
| SPDX headers | none in the 35 tracked files of those three crates. The only `SPDX-License-Identifier` lines in `.rs`/`.h` files are in `backends/twoplane/` and `tests/board/am62p_r5f/` (`Apache-2.0`); other files under `tests/board/` carry them too |
| `NOTICE` | "Copyright 2026 The hwlayer-manager contributors"; says Apache-2.0 and points to `LICENSE`; says the repository includes no third-party source |
| `CONTRIBUTING.md` | "Licence" section: contributions are accepted under Apache-2.0. A "Sign-off and AI-authored contributions" section says no sign-off policy exists yet (open owner decision) |
| Other places naming the licence | `README.md` "Licence" section (line 18) and its link list (line 90); `docs/third-party-licences.md` §1 (workspace crates row, copyright-holder row); `docs/wp5-licence-options.md`; `CHANGELOG.md` entries. `.github/` templates and `SECURITY.md` do not name it |
| Dependencies of the offered crates | `composition-core`: no `[dependencies]`. `composition-ffi`: `composition-core` only. `composition-ffi-staticlib`: `composition-ffi` only |

### Offered files (inferred scope, from wp5-licence-options §1)

- `crates/composition-core/` as a whole, since `advise` is built on its types (35 tracked files across the three crates; `advise.rs` is one of them).
- `crates/composition-ffi/` (the `ce_advise` function and `include/composition_engine.h`) and `crates/composition-ffi-staticlib/`.
- `crates/composition-drm/src/profile.rs` (`DriverProfile` data). This file lives in `composition-drm`, whose other files are not offered, and which links MIT `drm*` crates (`docs/third-party-licences.md` §2).

Which of these is really offered is for `docs/wp5-proposal.md` and the owner. A narrower offer (only `advise.rs`, the header and `profile.rs`) shrinks every list below.

## 2. Who must agree

Counted with `git log --format='%an' -- <paths>` at `7c0d78c` on 2026-11-29 (observed 2026-11-29; counts and roles only):

| Paths | Commits touching them | Distinct author names |
| --- | --- | --- |
| the three crates and `crates/composition-drm/src/profile.rs` together | 39 | 1 |
| `crates/composition-drm/src/profile.rs` alone | 11 | 1 |
| whole repository | 729 | 1 |

- Of the 39 commits above, 29 carry a `Co-Authored-By` trailer, the AI-assistant attribution line (observed 2026-11-29: `git log --format=%B`, counted trailer lines).
- Roles: one human author name (the maintainer who commits) and an AI assistant named in trailers. No other human contributor appears in `git log` for these paths. The history does not show whether an employer or client holds the copyright, and no file names a holder (`LICENSE` has only the appendix template; `NOTICE` has the placeholder "contributors").
- Agreement needed for Options A and B (inferred): (1) the one human author; (2) whoever holds the rights in that person's work, if not the same person (employer, client, SoW counterparty; `SoW.md` §12 says naming and licensing need a separate decision); (3) a statement of how the owner treats AI-assisted portions, since copyrightability and who holds rights depends on jurisdiction and is not settled here (`wp5-licence-options` §6 item 3). One author name does not prove one person.
- A later contributor (none today) would have to agree for files they touch. `CONTRIBUTING.md` gives Apache-2.0 only, so their consent to MIT would have to be asked for, or the new text would have to say so (inferred).
- Option C: no consent is needed for newly written code, but whoever writes it and what they read have to be recorded (`wp5-licence-options` §4 Option C).

## 3. Changes per option

Nothing here is made. Each list is what the owner would have to authorise.

### Option A: MIT for the offered parts

Goal: the offered files are published under MIT; the owner may keep Apache-2.0 for the same files here only if the owner holds all rights (inferred).

| Where | Change |
| --- | --- |
| New file `LICENSE-MIT` (or a licence file inside each offered crate directory) | standard MIT text with a named holder; the holder name is not decided (placeholder today) |
| Offered source files (35 files in the three crates, plus `profile.rs`) | add `SPDX-License-Identifier: MIT` as the first line, with a copyright line. They have none today, so every offered file is edited |
| `Cargo.toml` of the three crates | replace `license.workspace = true` with `license = "MIT"` in each (or `license-file`); keep the workspace field `Apache-2.0` for the other crates. A comment should say why they differ |
| `crates/composition-drm/Cargo.toml` | no change to the crate field (inherited `Apache-2.0`); `profile.rs` alone gets a file-level `MIT` SPDX line. Two licences in one crate must be stated in `NOTICE` |
| `NOTICE` | state that the offered paths are MIT (and, if kept, also Apache-2.0), name the holder, and qualify "This product is licensed under the Apache License"; the sentence that no third-party source is included stays true |
| `CONTRIBUTING.md` | "Licence" section: contributions to the offered paths are accepted under MIT; others stay Apache-2.0. Add a sign-off or grant statement if the owner wants one (the DCO decision is open) |
| `README.md` | "Licence" section: add the per-path rule |
| `docs/third-party-licences.md` | §1 workspace crates row and copyright-holder row; the date and commit line |
| `docs/wp5-licence-options.md`, `docs/wp5-proposal.md` | update the status of the decision |
| `CHANGELOG.md` | one entry |
| CI | none required. A licence-header lint is not a project check today; adding one is a separate change |

Side effect (inferred): the express Apache-2.0 patent grant does not apply to MIT copies.

### Option B: `Apache-2.0 OR MIT`

| Where | Change |
| --- | --- |
| New file `LICENSE-MIT` | as in Option A. `LICENSE` stays under its name: renaming it to `LICENSE-APACHE`, as many Rust projects do, would break links to `LICENSE` in README, NOTICE, CONTRIBUTING and docs (inferred) |
| Offered source files | add `SPDX-License-Identifier: Apache-2.0 OR MIT` as the first line |
| `Cargo.toml` | either the workspace field becomes `license = "MIT OR Apache-2.0"` (the whole workspace is then dual, including `composition-drm` and the backends, which widens the grant), or only the three offered crates get that field and `profile.rs` gets a file-level line. The order of the two names is the owner's choice |
| `NOTICE` | say that offered paths (or everything) are available under either licence, and name the holder |
| `CONTRIBUTING.md` | "Licence": contributions are accepted under both. This applies from the date of the change; it does not reach contributions already made under Apache-2.0 only unless their holders agree (Section 2) |
| `README.md`, `docs/third-party-licences.md`, `CHANGELOG.md`, `docs/wp5-*` status lines | as in Option A |
| `docs/third-party-licences.md` §2 fit column | unchanged: dual licensing does not change what the dependencies need |

Side effect (inferred): an Apache-2.0 recipient keeps the patent grant; a recipient who picks MIT does not.

### Option C: clean reimplementation in C under MIT

| Where | Change |
| --- | --- |
| Existing files (`LICENSE`, `Cargo.toml`, the three crates, `NOTICE`, `CONTRIBUTING.md` for the Rust code) | none |
| New files | the C sources get `SPDX-License-Identifier: MIT` and the holder's copyright line, and a `LICENSE-MIT` in a new directory (location is the owner's choice, for instance outside the Cargo workspace so the workspace field stays untouched) |
| `NOTICE` | add the new MIT path and its holder; keep the Apache-2.0 statement for the rest |
| `CONTRIBUTING.md` | a note on the clean-room process: what the author may read (design note, header) and a record of what was read; plus the DCO and AI rules of the upstream that receives it |
| `README.md`, `docs/third-party-licences.md`, `CHANGELOG.md` | add the new path and licence |
| `profile.rs` values | not copied; if any are copied, Option A or B applies to that file |
| Tests | the new code needs its own tests or a cross-check against `composition_core::advise` (`wp5-licence-options` §4) |

Side effect (inferred): no licence change here; the most work; a "derived from" argument stays possible if the process is not recorded.

### Not chosen: keep Apache-2.0

This is the status quo, so every list above is empty. Whether an upstream would take Apache-2.0 code was not asked and is not known (not measured; `wp5-licence-options` §3). The offered form would then have to be something upstream can take without relicensing, for example a design or a patch the human submitter writes under the target's licence (inferred).

## 4. Order of work if an option is chosen (inferred)

1. The owner names the holder and records the agreement of Section 2, outside git or in a note that holds no personal data.
2. One pull request: licence files, SPDX lines, `Cargo.toml`, `NOTICE`, `CONTRIBUTING.md`, `README.md`, `docs/third-party-licences.md`, `CHANGELOG.md`.
3. Run the project checks (`cargo fmt`, `clippy -D warnings`, `cargo test --workspace`, the two thumbv7em builds), `scripts/check-doc-links.sh` and `scripts/check-no-board-secrets.sh`. A `license` field change does not alter code (inferred; not run for this draft).
4. Run a `cargo package --list` or dry run on the offered crates to confirm licence files are included (not measured).

## 5. Not covered

Not read or measured: headers of upstream files; the licence of driver sources behind `DriverProfile` values; the legal effect of any option; the owner's rights position. Nothing here promises that an upstream accepts code under any licence.
