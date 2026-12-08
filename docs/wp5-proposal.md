# WP5 upstreaming proposal: libliftoff, Weston and AGL meta-agl-drm-lease

Date: 2026-11-28; refreshed 2026-11-29 from the merged source reads listed in section 9. Desk work. No board was touched for this page, nothing was run or measured for it, and nothing was posted upstream.

This is the "upstreaming proposal" deliverable of SoW §8 WP5. The gap analysis it rests on is [`wp5-gap-analysis.md`](wp5-gap-analysis.md). The page says what this project could offer to two upstream targets, in what form, under which licence, and what the owner must still decide:

1. libliftoff;
2. Weston, and AGL's `meta-agl-drm-lease` layer with `drm-lease-manager`.

The 2026-11-29 refresh cites the reads that landed after the first draft: [`upstream-contribution-policy-read.md`](upstream-contribution-policy-read.md), [`agl-contribution-policy-read.md`](agl-contribution-policy-read.md), [`wp5-licence-options.md`](wp5-licence-options.md), [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md), [`weston-drm-lease-source-read.md`](weston-drm-lease-source-read.md), [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md), [`dlm-client-api-source.md`](dlm-client-api-source.md), [`agl-weston-version-source.md`](agl-weston-version-source.md), [`libliftoff-licence-source.md`](libliftoff-licence-source.md), [`wp5-03-decisions.md`](wp5-03-decisions.md), [`wp5-09-profile-options.md`](wp5-09-profile-options.md). Where a read replaced a statement of the first draft, the text below says so.

**No upstream acceptance is promised.** SoW §8 WP5 says the deliverable comes with "no guarantee of upstream acceptance". Nothing here has been shown to an upstream maintainer.

## Tags

Every factual statement carries one of these:

- **observed &lt;date&gt;**: seen on a board on that date (for example 2026-11-27), as recorded in the named document. This page adds no observation.
- **read from source (&lt;date&gt;)**: read in a named file at a named commit on that date. "(this repo)" means this repository at the commit this page was written on.
- **recorded (&lt;doc&gt;)**: written by an earlier item in the named document, and not re-read here.
- **inferred**: a conclusion from the tagged rows.
- **host only**: run on a development host (host tests, the cross-check harness, host metrics). Not a hardware result.
- **not measured**: no document records a figure.

Proposals and owner questions carry no tag. They are not facts.

## 1. What could be offered

| # | Item | Where it is | State |
| --- | --- | --- | --- |
| O1 | Stateless advisory planner, Rust: `composition_core::advise` (`advise`, `explain_layer`, `Advice`, `Blocker`, `AdviceError`, `AdviseOptions`). For a frame it says which layers go on which planes, which contiguous run the caller must compose into one buffer, and why. It never commits, keeps no state between calls and is deterministic | [`crates/composition-core/src/advise.rs`](../crates/composition-core/src/advise.rs) | read from source (2026-11-28, this repo); host tests only ([`advisory-planner-design.md`](advisory-planner-design.md) status paragraph) |
| O2 | The same as a C ABI: `ce_advise`, `ce_explain_layer` and `ce_abi_check_advise` (macro `CE_ABI_CHECK_ADVISE()`). Takes the caller's `ce_capabilities`, a `ce_buffer_entry` table and an optional `check` callback, for example a DRM `TEST_ONLY` commit. Nothing allocates | [`composition_engine.h`](../crates/composition-ffi/include/composition_engine.h), [`crates/composition-ffi/src/lib.rs`](../crates/composition-ffi/src/lib.rs) | read from source (2026-11-28, this repo); a C caller linked against the static library on the host only. No board and no compositor has called it (advisory-planner-design §7) |
| O3 | `DriverProfile` capability data: shared hardware (fetch units, scalers) as resource groups with a capacity. `DriverProfile::Imx95Dpu` fills them for the i.MX95 DPU | `crates/composition-drm/src/profile.rs`; [`platform-capabilities.md`](platform-capabilities.md) | Topology it assumes: observed 2026-11-28 ([`platform-capabilities.md`](platform-capabilities.md)). Resource-group values: read from source (driver 6.6.157-7.8.0), **not measured** (KMS does not show them). Brief: [`wp5-09-profile-options.md`](wp5-09-profile-options.md) (recommends keeping it project-local and preparing a data form; decides nothing) |
| O4 | The standalone leased-output route (SoW §4.2 mode 1): the engine takes a lease fd from AGL `drm-lease-manager`, discovers exactly the leased objects and owns that output. No Weston change | `crates/composition-drm`, `tools/drm-harness`, [`dlm-aarch64.md`](dlm-aarch64.md) | observed 2026-11-27 on the Verdin iMX95 with `drm-lease-manager` `68c48758c46d` and planes 31 and 51 in the TOML file ([`m1-imx95-report.md`](m1-imx95-report.md), Condition 6) |
| O5 | Ideas and findings, not code: typed refusal reasons per layer, resource groups, the cross-check findings (lead L-1, the zpos restacking question) | [`wp5-gap-analysis.md`](wp5-gap-analysis.md) §4; [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md) | host only |

The engine form of the advisory planner (`Engine::advise`, `ce_engine_advise`) does not exist (read from source (2026-11-28, this repo)). It is not offered.

## 2. Licences

| Project | Licence | Basis |
| --- | --- | --- |
| This repository | Apache-2.0. `LICENSE` names no copyright holder; `NOTICE` uses the placeholder "The hwlayer-manager contributors" | read from source (2026-11-28, this repo): `LICENSE`, `NOTICE`, `Cargo.toml`; [`third-party-licences.md`](third-party-licences.md) §1 |
| libliftoff | MIT, "Copyright (c) 2019 Simon Ser" | read from source (2026-11-28, `c4226a7`): `LICENSE` and `README.md`, as recorded in [`wp5-licence-options.md`](wp5-licence-options.md) §2.2 and [`upstream-contribution-policy-read.md`](upstream-contribution-policy-read.md); also [`third-party-licences.md`](third-party-licences.md) §3.4. [`libliftoff-licence-source.md`](libliftoff-licence-source.md) now records a clone read on 2026-11-29 at the default-branch tip `c4226a79b7a52f59bb51789b1eda112658609125` (version `0.6.0-dev`, a dev commit after `v0.5.0`, not a tag): `LICENSE` (21 lines, "MIT License"), the `meson.build` `license: 'MIT'` field and the `README.md` "## License" section all say MIT (read from source, 2026-11-29). None of the 26 `.c`/`.h` files has an SPDX header or any licence text, so the licence is stated at project level only (read from source, 2026-11-29). The same reads at the `v0.5.0` tag were not done (not read). That doc's earlier dual-licence wording for this project was corrected on 2026-12-01: this repository is Apache-2.0 only (first row), so MIT is not a licence it uses today. No upstream acceptance is promised |
| Weston | MIT, X.org wording of the Expat licence (`COPYING`), five copyright lines | recorded ([`third-party-licences.md`](third-party-licences.md) §3.5; [`wp5-licence-options.md`](wp5-licence-options.md) §2.2, read 2026-11-28 at `c8d00e2`). Per-file headers: [`weston-licence-headers-source.md`](weston-licence-headers-source.md) records a read at tag `16.0.2` (commit `530ae6c769d2fd55ea5157542654810be81a3193`): all 15 `*.c`/`*.h` files of `libweston/backend-drm` carry the MIT permission text, none carries an SPDX line, and no other licence was found there (read from source, 2026-11-29). Only that directory was read; the other Weston directories were not read, so a file under another licence elsewhere in Weston is not excluded. The libliftoff headers are read in [`libliftoff-licence-source.md`](libliftoff-licence-source.md) (row above): none of the 26 `.c`/`.h` files has an SPDX header or licence text (read from source, 2026-11-29, `c4226a7`) |
| drm-lease-manager and libdlmclient | Apache-2.0; `Copyright 2020-2021 IGEL Co., Ltd.` in the source headers | recorded ([`third-party-licences.md`](third-party-licences.md) §3.1, read 2026-11-28 through the Gerrit REST API at `68c48758c46d`) |
| AGL `meta-agl`, layer `meta-agl-drm-lease` | Layer `LICENSE`: a mix of MIT and GPLv2. Metadata (`.bb`, `.bbappend`, `.inc`) is MIT unless stated. `drm-lease-manager_git.bb` declares `Apache-2.0`; `drm-lease-manager-init.bb` declares `MIT`. The new files `drm-lease.c` and `drm-lease.h` of the AGL Weston patch carry "Copyright © 2021 IGEL Co., Ltd." with the MIT (Expat) text | read from source (2026-11-28 and 2026-11-29, `meta-agl`): [`agl-contribution-policy-read.md`](agl-contribution-policy-read.md) §2.4; [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md) rows 26-28, 33. The recipes were not checked one by one (row 27). This replaces the first draft's "not read" |

What follows for an offer. All of it is **inferred, not legal advice**:

- **To libliftoff or Weston as code:** both are MIT. Code from this repository can go into them only if its copyright holders offer it under MIT. The repository names no holder yet, so first the owner must name one.
- **Apache-2.0 patent grant:** it does not travel with code that is offered under MIT.
- **Dual licence:** offering O1/O2 as "Apache-2.0 OR MIT" would allow both uses. That needs the consent of every copyright holder of the files concerned.
- **As a separate library:** an Apache-2.0 library linked into an MIT program does not conflict. The combined work carries both notices. No relicensing is needed.
- **To `drm-lease-manager` or AGL:** the licence of `drm-lease-manager` is the same as this repository's (Apache-2.0). Recipes and metadata offered to `meta-agl-drm-lease` would be MIT. AGL's AI-assistant page lists Apache-2.0 for source developed by AGL as a project (inferred; [`agl-contribution-policy-read.md`](agl-contribution-policy-read.md) §2.4, read through a fetch helper).
- **The three options:** [`wp5-licence-options.md`](wp5-licence-options.md) §4 sets out A (relicense the offered files under MIT), B (`Apache-2.0 OR MIT`) and C (a clean reimplementation in C under MIT) with their trade-offs, and recommends none. Its §6 lists what the owner decides first. Whether upstream would take Apache-2.0 code was not asked: **not measured**.
- **Ideas and data (O5):** findings written up in an issue are not code. They need no licence decision. A copy of the cross-check frame files would still be Apache-2.0 files of this repository.

## 3. Upstream contribution rules

### 3.1 Weston

Read from source (2026-11-28): a shallow clone of `https://gitlab.freedesktop.org/wayland/weston.git`, branch `main`, made on 2026-11-28. Its head is `c8d00e2a1dbc98f4a8fb6473a4b485ffce409f3a`, committed 2026-11-27, the same commit that the gap analysis read. Files read in full: `CONTRIBUTING.md`, `LLM-USAGE.md` and `AGENTS.md`. The same files were later read at tag `16.0.2` (see "Tag `16.0.2`" below). In the quotes, Weston's relative links are shown as code so that they do not point into this repository.

**DCO and sign-off.** `CONTRIBUTING.md`, section "Formatting and separating commits":

> Your commit messages must also include a Signed-off-by line with your name
> (or pseudonym) and email address which indicates that you agree to the
> [Developer's Certificate of Origin 1.1]`(DCO-1.1.txt)`.

> **Agreeing to DCO 1.1 is mandatory.** Patches without a Signed-off-by cannot
> be accepted, but using a pseudonym is fine as long as the email address is
> yours personally.

**AI contributions.** `CONTRIBUTING.md`, section "LLM-Policy", points to `LLM-USAGE.md` ("Please read it before opening a MR if you want to use any LLM or AI tools"). `LLM-USAGE.md` says, under "Upstream interaction rules":

> AI agents must not use any API, CLI, or web UI automation to:
>
> - create, edit, or close issues ("work items"),
> - post comments on merge requests, issues, or commits, nor
> - open or update merge requests.
>
> Prose written by an AI agent must not be forwarded upstream unless it is
> concise, and fully reviewed and copyedited by a human first.

and under "Signed-off-by and Developer Certificate of Origin":

> AI agents MUST NOT add Signed-off-by tags.
>
> Only humans can legally certify the [Developer Certificate of
> Origin]`(DCO-1.1.txt)`.

and under "Responsibility":

> The human contributor is solely responsible for all code committed to Weston
> repositories.

`AGENTS.md` adds:

> - Do not write documentation, commit messages, merge-request text, or code
>   comments for the human unless they explicitly ask you to draft a rough version
>   for review. The human must write the final commit message and any code
>   comments they want to keep.

**Licence and review.** `CONTRIBUTING.md`, section "Licensing": "New source code files should specify the MIT Expat license in their boilerplate". Section "Review" lists, among others: "The code license is the same MIT licence the project generally uses."; "Stable ABI or API additions must be justified by actual use cases, not only by speculation."; "The code does not depend on API or ABI which has no working free open source implementation.". Section "Increasing requirements" limits new or newer dependencies for the "DRM-backend" and the other foundational components.

These quotes agree with the gap analysis' summary ([`wp5-gap-analysis.md`](wp5-gap-analysis.md) §2). Full rows: [`upstream-contribution-policy-read.md`](upstream-contribution-policy-read.md).

**Tag `16.0.2` (read from source, 2026-11-29, commit `530ae6c`).** This replaces the first draft's "not compared". [`upstream-contribution-policy-read.md`](upstream-contribution-policy-read.md) (last section) records that `LLM-USAGE.md` and `AGENTS.md` are **not present** at `16.0.2` (they are on `main` `c8d00e2`) and that `16.0.2` `CONTRIBUTING.md` has no LLM section. Its DCO rule is the same: "Your patches must also include a Signed-off-by line ..." and "Agreeing to DCO 1.1 is mandatory." So at the tag the sign-off is mandatory and personal, and the text says nothing about AI-authored code. Whether the `main` AI rules apply to a merge request based on `16.0.2` is not answered by the source (D12). **DCO 1.1 body (read from source, 2026-12-08):** `DCO-1.1.txt` was fetched at commit `530ae6c769d2fd55ea5157542654810be81a3193` (tag `16.0.2`, Weston GitLab raw file; 1421 bytes, sha256 `53a0a460f8eccb279580aa16013c5f98936eba73554d267632f5ea83d8e890b1`) and read in full. It is the Linux Foundation text, version 1.1. By contributing, "I certify" that: (a) the contribution was created in whole or in part by me and I have the right to submit it under the open source licence indicated in the file; or (b) it is based on previous work that, to the best of my knowledge, is under an appropriate open source licence and I have the right to submit it with modifications under the same licence (unless permitted to submit under a different one); or (c) it was provided directly to me by another person who certified (a), (b) or (c) and I have not modified it; and (d) I understand that the project and the contribution are public and that a record of it, including my personal information and my sign-off, is kept indefinitely and may be redistributed. The certification is made by "me", the person signing off. The text does not mention AI tools, so it does not say whether AI-assisted work can satisfy (a) to (c); that remains the owner's decision (D3, D12) and is not decided here. A human must still sign off, and the limits on AI-authored contributions above stand. Reading the text promises no upstream acceptance. Any freedesktop.org-wide AI policy is not read.

Before any contact, a human should read the files again at the then-current `main`.

### 3.2 libliftoff

Read from source (2026-11-28): `README.md` at `c4226a79b7a52f59bb51789b1eda112658609125`, in the libliftoff clone in the project's dependency directory (its `HEAD` is that commit). The GitLab API gave the same commit as the head of `master` on 2026-11-28 (committed 2026-08-24). Under "## Contributing" the README says:

> Report bugs and send pull requests on [GitLab][gitlab].
>
> We use the Wayland/Weston style and contribution guidelines, see [Weston's contributing document][weston-contributing].

The `weston-contributing` link points at Weston's `CONTRIBUTING.md` on branch `master` ([`upstream-contribution-policy-read.md`](upstream-contribution-policy-read.md), libliftoff table). The working tree at that commit has no `CONTRIBUTING.md`, `AGENTS.md` or `LLM-USAGE.md` of its own (read from source (2026-11-28): file list). So libliftoff's own rules are Weston's, and section 3.1 applies, including the DCO (inferred: the README names "contribution guidelines" and does not say whether `LLM-USAGE.md` is meant too). libliftoff has no separate statement on AI contributions.

### 3.3 AGL (`meta-agl`, `drm-lease-manager`)

Read from source (2026-11-28) in [`agl-contribution-policy-read.md`](agl-contribution-policy-read.md) §2 and §3. This replaces the first draft's "not read". Pin: `meta-agl` `master` `3cb893411904a7fe1ff27e9c76011c8210f012ce`. Pages of the AGL docs chapter marked "via fetch helper" in that doc were not opened by that read, so they must be read again before anything is quoted upstream. The proposal may state:

- **Route.** Code goes through AGL's Gerrit with a Linux Foundation account and `git review`. Each commit needs a `Signed-off-by:` line and a `Change-Id:`, and a Jira identifier (`Bug-AGL: [SPEC-<id>]`) is asked for. A change needs two non-author approvals to merge (via fetch helper). `meta-agl-drm-lease/README.md` names `agl-dev-community@lists.automotivelinux.org` as maintainer and patch address.
- **DCO.** The AGL guidelines ask for a sign-off so that the author of the change adheres to the DCO (via fetch helper).
- **AI policy.** AGL has its own rule, on the page `docs.automotivelinux.org/en/master/07_How_To_Contribute/08_AI-coding-assistants/`, read directly by that item; `ai-coding.md` in the layer points to it. AI agents must not add `Signed-off-by`, the human certifies the DCO and is solely responsible, and contributions carry an `Assisted-by: AGENT_NAME:MODEL_VERSION [TOOL1] [TOOL2]` tag. Whether this repository's `Co-Authored-By` trailers are acceptable to AGL is not stated by the source (D11).
- **Licence.** Layer metadata is MIT (section 2).

It must not state that no CLA exists. None was found in the pages read, but seven chapter pages, the wiki and the linked `docs/contributing.md` were not read, and the wiki says it shuts down on 2026-12-31. A CONTRIBUTING file of the `src/drm-lease-manager` Gerrit project was not read either. It must not predict any review outcome. The AGL Weston lease patches carry `Upstream-Status: Pending` (read from source (2026-11-29), [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md) row 23).

### 3.4 What this means for this repository

- Most commits of this repository are written with an AI coding assistant: 486 of the 622 commits reachable from the first draft's parent commit name it as co-author in a trailer (read from source (2026-11-28, this repo): `git log`).
- Under Weston's rules (section 3.1), no such commit can be sent to Weston or libliftoff as it is. A human would have to write or take over the change, review it and add their own `Signed-off-by`. A human would also have to open any issue or merge request. Under `AGENTS.md`, a human would have to write the final commit message and merge-request text too. Text drafted from this page counts as AI prose and would need full human review and copyediting (inferred from the quotes).
- [`../CONTRIBUTING.md`](../CONTRIBUTING.md) says the project has **no sign-off policy yet** and lists it as an open owner decision (read from source (2026-11-29, this repo); the first draft said it had no DCO text at all). It has no DCO text and no `Signed-off-by` rule, so this repository's history gives no DCO record to point at.
- AGL asks for `Assisted-by:` and a human sign-off. Weston, on `main`, asks for a human sign-off and bars agents from issues and merge requests (3.1, 3.3). The two agree on who signs and differ in form (inferred). Who the human submitter is, is the owner's choice (D10).
- This page posts nothing and contacts nobody.

## 4. Target 1: libliftoff

The concept-by-concept mapping onto libliftoff's public API is [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md). It read `include/libliftoff.h` at `c4226a7` first hand. Its statements about `alloc.c`, `layer.c`, `plane.c` and `device.c` rest on earlier notes (second hand) and need a first-hand read before any is quoted to libliftoff (that doc, §0 and §5).

### 4.1 What would be offered

| Offer | Why it could matter to libliftoff | Evidence |
| --- | --- | --- |
| Typed refusal reasons per layer, as an idea (O5) | libliftoff returns only `liftoff_layer_needs_composition()` and a candidate-plane query. Its reasons are debug-log text | read from source at `c4226a7` (recorded, [`wp5-gap-analysis.md`](wp5-gap-analysis.md) §4). Usefulness to libliftoff users: **not measured** |
| Resource groups (shared scalers and fetch units) as an idea, with the i.MX95 DPU as the example (O3, O5) | libliftoff learns about shared hardware only from the kernel's test commit | recorded (gap analysis §4). Whether it saves test commits: **not measured**. Whether libliftoff's maintainers want per-driver data: not asked ([`wp5-09-profile-options.md`](wp5-09-profile-options.md) §6) |
| Cross-check findings, as data (O5) | Lead L-1: libliftoff skips a property the plane lacks when the layer's value is 0, so an ARGB layer marked opaque lands on a plane without `pixel blend mode`. Also the zpos restacking difference on the observed i.MX95 plane set | host only, 2026-11-28 ([`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md), "Lead L-1" and "Step (f)"). Whether either matters on a kernel: **not measured** |
| The advisory planner (O1/O2) as a separate library, **not** as a patch to `alloc.c` | It answers the same question as `liftoff_output_apply` (planes plus a composed remainder), with a bounded, allocation-free search | read from source (2026-11-28, this repo). Same answers as libliftoff on hardware: **not measured** |

Not offered: the engine's buffer lifecycle, the `Plan` commit path or the `no_std` targets. libliftoff has no buffer or presentation state at all (recorded, gap analysis §4). So these have no place in it (inferred).

### 4.2 Form

[`libliftoff-api-mapping.md`](libliftoff-api-mapping.md) §3 ranks three forms (all inferred): (1) an out-of-tree helper, with `composition_core::advise`, `ce_advise` and `DriverProfile` published as they are next to `liftoff_output_apply`, which needs nothing from libliftoff's maintainers; (2) a narrow hint API in libliftoff, a per-layer refusal reason after `liftoff_output_apply`, which would be new C under MIT designed against `alloc.c` (not designed); (3) a profile file, the largest change, ranked last. A hook that lets the caller supply the test commit, and anything that makes libliftoff `no_std`, are not offers. None is decided.

In order. Each step waits for the one before it.

1. **An issue, written by a human:** typed refusal reasons and resource groups, with the cross-check findings as data. No code.
2. **Only if maintainers ask:** a small patch by a human author under MIT. This needs the licence decision D1 (section 7).
3. **Otherwise:** keep O1/O2 here as a separate library that a compositor may call next to, or instead of, libliftoff. This needs no upstream step.

Not proposed: a libliftoff-compatible front over the C ABI. It is large, and the contract difference blocks it (recorded, gap analysis §4 option 4).

### 4.3 Licence

- **Ideas:** no licence decision.
- **Code into libliftoff:** MIT, which needs D1 and D2. A hint API would be new C written for libliftoff, not a port of the Rust ([`libliftoff-api-mapping.md`](libliftoff-api-mapping.md) §3), so [`wp5-licence-options.md`](wp5-licence-options.md) Option C is the nearest fit. Options A and B apply if the Rust files themselves are offered.
- **Separate library:** stays Apache-2.0. The combined work carries both notices (inferred).
- **Sign-off:** libliftoff follows Weston's guidelines by a README line, including the DCO, and has no AI policy of its own (read from source (2026-11-28), 3.2). Whether Weston's `main`-only AI rules are meant is not stated (inferred).

### 4.4 Interfaces or patches libliftoff would need

None for the separate-library form. For refusal reasons in libliftoff itself, a new public query next to `liftoff_layer_needs_composition()` (inferred). No such patch is drafted.

## 5. Target 2: Weston, and AGL meta-agl-drm-lease with drm-lease-manager

### 5.1 What upstream has today

| Fact | Tag |
| --- | --- |
| Upstream Weston has no lease code at tags `12.0.5` and `16.0.2`: a whole-word search for `lease` and for `drm.?lease` / `wp_drm` has no hit, and there is no lease protocol XML | read from source (2026-11-28): [`weston-drm-lease-source-read.md`](weston-drm-lease-source-read.md) T1-T8, K1. That doc did not search `main` `c8d00e2`. The "none at `main`" statement is recorded in [`wp5-gap-analysis.md`](wp5-gap-analysis.md) and [`weston-release-read.md`](weston-release-read.md) row R1. Which release introduced `wp_drm_lease_device_v1`, its meson option and its `weston.ini` keys is not established there (K5-K7) |
| NXP `weston-imx` has no lease code at `weston-imx-12.0.5`, `14.0.2` and `15.0.1` | recorded ([`weston-imx-lease.md`](weston-imx-lease.md) rows S3-S5; read from source 2026-11-28) |
| The board image's Weston reports version 12.0.4 | observed 2026-11-27 ([`m1-imx95-report.md`](m1-imx95-report.md), "Condition 7 fields") |
| Weston 12.0.5 and 16.0.2 have no hook where `advise` could be consulted. The only plane-assignment entry point is `weston_output::assign_planes`, built on private backend state. Neither can refuse a frame | recorded ([`weston-release-read.md`](weston-release-read.md) §1, §7; read from source 2026-11-28) |
| AGL `meta-agl-drm-lease` makes Weston a lease **client** of `drm-lease-manager` (`--drm-lease=<name>`, meson option `-Ddrm-lease=true`, no `weston.ini` key). Three patches: an imported DRM fd (`device_fd`), the lease client (`compositor/drm-lease.c`, through `libdlmclient`) and an output-enable repaint fix. `Upstream-Status: Pending` in all three, dated 2024-05. Its README says it is tested on Renesas R-Car Gen3 | read from source (2026-11-29): [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md) rows 1-13, 22-25, 32 (branch `unagi` `d0f97441e3fb`; the patch blobs equal those of tag `unagi_20.92.0`). Earlier partial read: [`weston-imx-lease.md`](weston-imx-lease.md) rows S7-S9 |
| The layer appends to Weston **13.0.x** on branch `unagi` and **15.0.x** on branch `vimba` (the first draft said only 13.0.x). AGL carries no Weston recipe of its own; the point release comes from the OE-core revision of the manifest, which was not read. The layer is enabled by the feature `agl-drm-lease` in `AGL_FEATURES`. AGL has no `weston-imx` recipe. A search for `liftoff` in the recipes of `meta-agl` found nothing; whether libliftoff comes in through the OE-core Weston recipe was not read | read from source (2026-11-28): [`agl-weston-version-source.md`](agl-weston-version-source.md) §2, §5, §6. `vimba` as the current branch is inferred there |
| The AGL patches contain no handler for a revoked or lost lease and never call `release_drm_lease()`. A wrong lease name makes Weston fall back to the normal device search. Three small defects: an uninitialised `drm_fd`, a `device_fd > 0` test against a `<0` comment, and non-static definitions in a header without a guard | read from source (2026-11-29): [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md) rows 14-19. What Weston does after a loss: not read |
| The client interface of `drm-lease-manager`: four functions in `dlmclient.h`; a blocking `dlm_get_lease` with no timeout; a `SOCK_SEQPACKET` socket protocol with **no version field**; a refusal is the server closing the connection (`EACCES`); the library gives no revoke notification | read from source (2026-11-28, `68c48758c46d`): [`dlm-client-api-source.md`](dlm-client-api-source.md) §1, §2, §5 |
| The daemon pin differs by source. `docs/dlm-aarch64.md` and the M1 run use `68c48758c46d` (project version `0.1.0`). AGL's recipe at tag `unagi_20.92.0` has `SRCREV` `8ec09a65cd5b` (`PV` 0.2), and the `unagi` and `vimba` branch tips have other `SRCREV`s. Whether the daemon built here is the one AGL ships is not shown | read from source (2026-11-29 and 2026-11-28): [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md) rows 28-31; [`agl-weston-version-source.md`](agl-weston-version-source.md) §4. Ancestry between the commits: **not measured** |
| `drm-lease-manager` gives a default lease per connector with one CRTC and the planes usable only with it. On i.MX95 the overlays are shared by both CRTCs, so they must be listed in the TOML file | recorded ([`platform-capabilities.md`](platform-capabilities.md) "AGL drm-lease-manager"; read from source at `68c48758c46d`) |
| With `planes = [31, 51]` the lessee saw exactly planes 31 and 51, and two-plane, `rotate` and external-producer runs passed. Weston was stopped during every run | observed 2026-11-27 ([`m1-imx95-report.md`](m1-imx95-report.md), Condition 6) |
| Weston owning one connector while the engine holds a lease on another: no evidence. The Verdin setup has one panel | recorded ([`m1-imx95-report.md`](m1-imx95-report.md); open issue WP5-07). Coexistence: **not measured** |

### 5.2 What would be offered

| Offer | Recipient | Form | Evidence behind it |
| --- | --- | --- | --- |
| The standalone leased output as a use of `drm-lease-manager` with no Weston change (O4) | AGL (`meta-agl-drm-lease` README or the lease-manager documentation) | A report from a non-R-Car platform: an i.MX95 needs an explicit plane list because its overlays are shared. Text only | observed 2026-11-27 (M1 Condition 6). Platforms other than i.MX95: **not measured** |
| A recipe that builds this engine (or the harness) as a `drm-lease-manager` client | `meta-agl-drm-lease` | First a Jira item or a mail to `agl-dev-community` by a human (D10). A recipe (MIT metadata) only if AGL wants one. No recipe is written; whether the layer can build Rust is not read | none; proposal |
| A review of AGL's Weston lease patches: the defects of [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md) rows 15-17 and the missing revoke handling (row 18) | AGL, the patch authors | Text written by a human (D14). It claims nothing about the planner. A second Weston lease implementation is **not** proposed: it would duplicate the existing client patches (that doc, row 34, inferred), and a lease-source mode would duplicate what the daemon does ([`weston-drm-lease-source-read.md`](weston-drm-lease-source-read.md) §4, inferred). Whether Collabora or IGEL already sent the patches on was not checked (row 35) | read from source (2026-11-29); proposal |
| A plane-assignment hook in Weston's DRM backend that consults `ce_advise` | Weston | An RFC issue by a human, with the mismatches of [`weston-release-read.md`](weston-release-read.md) §7 listed. Not a patch | read from source (2026-11-28): no hook exists. That Weston gains anything from it: **not measured** |
| Refusal reasons as a debug aid for Weston's per-view trial and error | Weston | Idea in the same RFC | recorded (advisory-planner-design §5, inferred there). Value: **not measured** |
| Nothing for Weston itself in mode 1 | — | — | SoW §4.2 mode 1; observed 2026-11-27 that the lease route ran with no Weston fork (M1 Condition 6) |

The Weston hook would have to handle these mismatches. All of them are recorded ([`weston-release-read.md`](weston-release-read.md) §7, inferred there):

- `advise` composes one contiguous run at its own place in the stack. Weston's renderer buffer sits on the primary plane at the lowest zpos.
- 12.0.5 cannot place any plane below the renderer buffer. 16.0.2 can, but only with opaque underlays.
- Weston must never refuse a frame, so a hook would have to fall back to Weston's own walk whenever `advise` reports `Budget` or `Backend` blockers.

### 5.3 Licence

- **Weston patch:** MIT, which needs D1 and D2, plus the human sign-off of section 3.1.
- **`ce_advise` as an external library called from Weston:** no licence conflict as such (inferred). Weston's review list asks for "the same MIT licence the project generally uses", and its "Increasing requirements" rules limit new dependencies of the DRM backend (read from source (2026-11-28), §3.1). So an external Apache-2.0 library in the DRM backend is unlikely to pass review unless it is offered under MIT, or is optional (inferred). Weston has not said either way about this case.
- **AGL recipe or documentation:** the layer's metadata is MIT (section 2). Nothing is offered to `drm-lease-manager` itself.
- **Running `drm-lease-manager` next to this engine:** two Apache-2.0 programs, no question (inferred).

### 5.4 Interfaces or patches needed

- **Mode 1 (standalone leased output):** none in Weston. In `drm-lease-manager`, none: the plane list is configuration. Observed 2026-11-27 on one board.
- **Mode 2 (Weston-owned output):** a patch to `libweston/backend-drm/state-propose.c` (`drm_assign_planes` or `drm_output_propose_state`). It would build a `ce_frame` from `paint_node_z_order_list`, call `ce_advise` with a `check` that wraps `drm_pending_state_test`, and fall back to the existing walk. This is recorded ([`weston-release-read.md`](weston-release-read.md) §7, inferred there). No such patch exists.
- **Weston as lease source:** a feature to write, not to configure (recorded, [`weston-imx-lease.md`](weston-imx-lease.md) §1). Not proposed.

## 6. Why not reuse libliftoff (SoW §4.1)

SoW §4.1 asks to "reuse existing established DRM/KMS or libliftoff concepts where advantageous, avoiding unnecessary duplicate algorithms". The argument below uses only what the repository records. Each point says what backs it. Where nothing backs it, it says **not measured**.

### 6.1 Points backed by source or by a recorded run

1. **Different contract.** libliftoff returns the best partial allocation and the caller composites the rest. The engine's planner puts every layer on a plane or refuses the frame (SoW §6). Tag: recorded (gap analysis §4, read from source at `c4226a7` and in this repo). The advisory planner (O1) adds the libliftoff-like question as a separate call and leaves `Plan` binding (read from source (2026-11-28, this repo)). **Correction from [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md) §2.3 (inferred there):** the all-or-nothing contract is true of `plan` and `ce_present`, not of `advise`. With composition enabled `ce_advise` returns a partial answer like `liftoff_output_apply`, and a refused frame without a composition target is `Ok` with every layer composed. So the contract difference does not justify not reusing libliftoff for the advisory entry point; points 2-5 carry that argument.
2. **Memory model.** libliftoff calls `malloc` and `calloc` in every `liftoff_output_apply` and uses `clock_gettime` and linked lists. `composition-core` is `no_std`, has no dependencies and allocates nothing, so it builds for `thumbv7em-none-eabihf`. Tag: recorded (gap analysis §4) and read from source (2026-11-28, this repo). This is what blocks libliftoff on the MCU targets of SoW §5 (inferred).
3. **Buffer lifecycle.** libliftoff has no notion of buffers beyond `FB_ID`, and no latch or release events (recorded, gap analysis §4). The engine tracks them. On the Verdin iMX95, `rotate` with 3 buffers per plane ran 3000 frames with 0 dropped, 0 missed vblanks and 5998 releases in order (observed 2026-11-27, [`m1-imx95-report.md`](m1-imx95-report.md), Condition 5). This shows that the lifecycle works on one board. It is not a comparison with libliftoff, which has no such part.
4. **Named refusals.** On the board, `combos` accepted 16 frames and refused 4 in the planner with named reasons: 7 layers (`OUTPUT | IN_USE`), 2x downscale (`SCALING`), 90° rotation (`TRANSFORM`), unknown format (`FORMAT`). 0 frames were refused by `TEST_ONLY`. Tag: observed 2026-11-27 (M1 report, Condition 4). libliftoff gives no reason through its API (recorded, gap analysis §4).
5. **Shared hardware modelled before the kernel is asked.** `DriverProfile::Imx95Dpu` holds resource groups that libliftoff does not model. The values are read from source and **not measured** on the board (M1 report, Condition 2).
6. **Host cross-check, 2026-11-28 (host only).** On a fake kernel model with libliftoff `c4226a7`, the two planners agree on the `fill`, `zperm`, `fmt`, `tie` and `alpha0` families of every swept input. Every difference falls into an expected class, or is lead L-1. With the full model, no input has a liftoff-only frame. Tag: host only ([`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md), "Summary per input and model setting" and "Triage of every difference"). So, on these inputs, the engine does not repeat libliftoff's answers by accident, and it does not miss frames that libliftoff takes once shared hardware is modelled. This holds within the harness only (inferred).

### 6.2 Points that count the other way

Also from the record, and part of an honest answer:

- **Search limit.** On `search-effort` `eight-argb-two-nv12-late` the engine stopped with `LimitExceeded` under its default limits. libliftoff gave an answer on the same frame. Tag: host only (cross-check report, "Triage", S7-7).
- **zpos on disjoint overlays.** libliftoff keeps relative zpos only between intersecting layers, so on `calibration/zpos-disjoint-inverted` it placed a frame that the engine refused with `Z_ORDER`. Tag: host only (cross-check report, S7-2).
- **The i.MX95 core-only frames rest on an untested assumption.** On the observed i.MX95 plane set the engine accepted 156 (structural) and 177 (full) frames that libliftoff refused. All of them depend on the engine restacking plane zpos. Whether the i.MX95 driver allows that in one atomic commit is not shown. Tag: host only, with input observed 2026-11-28 (cross-check report, "Step (f)"). Until a board answers it, those frames are **not** an advantage.
- **Reuse between frames.** libliftoff reuses the previous allocation when nothing material changed. The engine's planner does not (recorded, gap analysis §4).
- **More general for KMS, and in production.** libliftoff takes any KMS property by name, and its README says it is used in production by gamescope on Steam Deck devices (read from source (2026-11-28), libliftoff `README.md` at `c4226a7`).

### 6.3 Figures, and what they do not show

| Figure | Value as recorded | Tag | What it does not show |
| --- | --- | --- | --- |
| Planner time on a development host (`Engine::validate` with the fake backend, which accepts everything) | Found plans about 140 ns (1 layer, 2 planes) to about 770 ns (4 layers, 16 planes) median; 2.9 µs for 16 `plain` layers on 16 planes; `LimitExceeded` after about 60 µs median at the worst case | host only, 2026-11-28 ([`host-metrics.md`](host-metrics.md)) | Anything about a board. It is not compared with any board figure here |
| `Engine::validate` on the Verdin iMX95, `TEST_ONLY` included | median 135-142 µs, p99 208-310 µs | observed 2026-11-27 ([`m1-imx95-report.md`](m1-imx95-report.md), "Condition 7 fields") | How much of it is the planner and how much the kernel. Any comparison with libliftoff |
| Submit to latched, `rotate`, master fd | median 11 168 µs, p99 14 490, max 15 020 | observed 2026-11-27 (same) | Input-to-photon latency (not measured) |
| Harness CPU, `rotate` | 34.4 % of one core, almost all of it the harness redrawing both buffers | observed 2026-11-27 (same) | Planner cost alone |
| libliftoff planning time, on host or board | — | **not measured** | — |

The two time rows are not compared with each other. One is a host CPU with a fake backend, the other a board with a kernel test commit.

### 6.4 Claimed advantages without a measurement

Each of these may be argued. None is recorded, so each is **not measured**:

- fewer `TEST_ONLY` commits than libliftoff's per-node test: **not measured**;
- lower planning latency than libliftoff on any target: **not measured**;
- lower CPU, memory or power in a compositor: **not measured**;
- more frames shown on planes on real i.MX95 hardware: **not measured** (the host model only; see 6.2);
- a smaller footprint on an MCU than any alternative: **not measured** (`size_of::<Advice>()` is pinned by a host test, not measured on a board);
- a compositor accepting `advise`'s output: **not measured** (advisory-planner-design §7).

### 6.5 Conclusion

The engine does not reuse libliftoff for these reasons: its binding planner has a different contract (refuse or place everything; this does not hold for `advise`, 6.1 point 1), it is `no_std` with bounded memory, it owns the buffer lifecycle, and libliftoff needs an owned DRM fd and has no resource-group or scaling-limit data ([`libliftoff-api-mapping.md`](libliftoff-api-mapping.md) §4). The memory, fd and API facts are in the source of both projects, but libliftoff's side is read first hand only for its header (inferred, from 6.1 points 1-3 and 5). That libliftoff cannot be made `no_std` was not tested. It does reuse libliftoff's concepts where the evidence supports that: the advisory form (O1) answers libliftoff's question. The cross-check uses libliftoff as a reference. Intersection-aware zpos and allocation reuse are open ideas to take over (recorded, gap analysis §4 option 3). No performance advantage over libliftoff is claimed. [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md) §4 lists speed, fewer allocations, better allocations and lower power or latency as **not measured**, and so does 6.4.

## 7. Owner decisions

None of these is settled. The proposal cannot go upstream before D1-D3, D9 and D10 are settled. D10-D14 were added by the 2026-11-29 refresh; D1-D9 keep their numbers.

| # | Decision | Options | Blocks |
| --- | --- | --- | --- |
| D1 | Licence of anything offered as code (options A, B, C of [`wp5-licence-options.md`](wp5-licence-options.md) §4) | Keep Apache-2.0 (separate library only); MIT for the offered files (A); "Apache-2.0 OR MIT" for `composition-core` and `composition-ffi` (B); a clean reimplementation in C under MIT (C) | §4.2 step 2, §5.3 Weston patch |
| D2 | Copyright holder | Name the holder in `LICENSE`/`NOTICE` (today a placeholder) | D1; any relicensing |
| D3 | Sign-off policy | Adopt a DCO with human `Signed-off-by` in [`../CONTRIBUTING.md`](../CONTRIBUTING.md); decide who the human author and reviewer of upstream changes is, given that this repository's commits are AI-assisted and Weston's rules (§3.1) bar AI agents from opening issues or merge requests and from adding `Signed-off-by`, and AGL's rules (§3.3) bar tool-added sign-offs and ask for `Assisted-by` | every upstream contact |
| D4 | Whether `DriverProfile::Imx95Dpu` is offered at all (open issue WP5-09; [`wp5-09-profile-options.md`](wp5-09-profile-options.md) options A keep project-local, B offer as data, C a libliftoff hook, D drop; the brief recommends A and preparing B, and decides nothing) | Project-local only; offered as data in an issue; not offered. Its resource-group values are read from source and not measured | §4.1 second row |
| D5 | The advisory-planner-design §6 items that the implementation took ([`wp5-03-decisions.md`](wp5-03-decisions.md) §1-§14), which the owner may revisit (as in open issue WP5-03) | See the list below | what O1/O2 look like when offered |
| D6 | The items left open in advisory-planner-design §6 (as in WP5-03; [`wp5-03-decisions.md`](wp5-03-decisions.md) §6, §9, §11) | See the list below | a Weston hook (§5.4), any engine-side offer |
| D7 | Lead L-1: keep the strict opaque-blend rule? | Keep it (the report proposes no core change); relax it to match libliftoff and the kernel | the L-1 issue text (§4.1) |
| D8 | Whether to rely on zpos restacking on i.MX95 | Wait for a board answer; restrict the profile to the current zpos | any claim based on "Step (f)" (§6.2) |
| D9 | Which target first, and whether to contact either | AGL report on the lease route (has board evidence); libliftoff issue (host data only); Weston RFC (no evidence of benefit) | all of §4 and §5 |

| D10 | Who is the human submitter and signs off, and whether that person has or will get a Linux Foundation ID | A named person for Weston and libliftoff merge requests; the same or another for AGL Gerrit. For AGL, whether to open a Jira item first ([`agl-contribution-policy-read.md`](agl-contribution-policy-read.md) §3) | every upstream contact (refines D3) |
| D11 | How AI assistance is disclosed | `Assisted-by:` as AGL documents it; Weston's `AGENTS.md` asks for human-written commit and merge-request text; this repository's `Co-Authored-By` trailers are not shown to be acceptable to either | D3, D10 |
| D12 | Which Weston rule set applies to a change based on a release | The `main` rules (`LLM-USAGE.md`, `AGENTS.md`) or the `16.0.2` rules (DCO only). The source does not say ([`upstream-contribution-policy-read.md`](upstream-contribution-policy-read.md), last section) | D3 |
| D13 | Which `drm-lease-manager` commit the lease route pins | `68c48758c46d` (what was built and run) or AGL's recipe `SRCREV` (`8ec09a65cd5b` at tag `unagi_20.92.0`; [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md) rows 28-31) | any report to AGL about the lease route |
| D14 | Whether to send AGL a review of its Weston lease patches (their defects and the missing revoke handling) | Send nothing; a human-written note to the patch authors or to `agl-dev-community` | §5.2 |

**D5: §6 items taken by the implementation**, which the owner may revisit (as in open issue WP5-03, [`advisory-planner-design.md`](advisory-planner-design.md) §6):

- one contiguous composition buffer (§6.1);
- advise only, no software compositor (§6.2);
- the fewest composed layers, ties to the lowest stacking run, no per-layer priority (§6.3);
- `UnknownBuffer`, `InvalidSource`, `InvalidDestination`, `UnknownOutput` and `TooManyLayers` are whole-call errors; a layer that cannot be clipped becomes `Placement::Compose` with `Blocker::Clip` (§6.4);
- a separate `Blocker` enum, with no new `RejectReasons` or `CE_REJECT_*` bits (§6.5);
- deterministic advice (§6.8);
- no conversion of `Advice` into `Plan` (§6.9);
- buffers need not be `Ready` (§6.10);
- the caller's `&Capabilities` as input (§6.11);
- function `advise` in module `advise`, no separate crate (§6.12);
- ABI versioning through a second check function, `ce_abi_check_advise`, with `ce_abi_check` and `CE_ENGINE_SIZE` unchanged (§6.7);
- a refused frame without a composition target is `Ok`, with every layer composed (§6.13).

**D6: §6 items left open** (as in WP5-03):

- the stateful engine form (`Engine::advise`, `ce_engine_advise`), not decided (§6.6);
- conversion of `Advice` to `Plan`;
- more than one composition buffer (`k` targets or a subset search);
- a smaller capability input form, not decided (§6.11);
- the libliftoff cross-check (WP5-04). The host sweep exists ([`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md)). A board-backed comparison does not.

## 8. What this proposal does not claim

- No upstream acceptance, and no contact with any upstream. SoW §8 WP5 gives no guarantee.
- No measured advantage over libliftoff or Weston (§6.4).
- Weston's AI/LLM files are read at `main` `c8d00e2` (2026-11-28 and 2026-11-29) and shown absent at `16.0.2`. Later `main` commits were not compared. The body of `DCO-1.1.txt` is read at `16.0.2` (read from source, 2026-12-08, §3.1). Any freedesktop.org-wide AI policy was not read (§3.1).
- AGL: seven chapter pages, the wiki, `docs/contributing.md` and the rules of the `src/drm-lease-manager` Gerrit project were not read, and several AGL quotes came through a fetch helper (§3.3).
- libliftoff: only the header is read first hand for the API mapping. The SPDX headers, the `meson.build` licence field and the release tag are unread (§2, §4).
- Nothing about the Weston on a board beyond the recorded `12.0.4` version string. Lease support in the image's Weston is open issue WP5-01, The NXP `weston-imx` read is in [`weston-imx-lease.md`](weston-imx-lease.md) and [`weston-imx-nxp-read.md`](weston-imx-nxp-read.md) and is not folded in here.
- No coexistence result (WP5-07). No clean-checkout demo (WP5-08).
- Fit statements on licences are inferred, not legal advice.

## 9. Sources

In this repository:

- [`../SoW.md`](../SoW.md) §4.1, §4.2, §8 WP5
- [`wp5-gap-analysis.md`](wp5-gap-analysis.md), [`wp5-evidence-plan.md`](wp5-evidence-plan.md), [`wp5-evidence.md`](wp5-evidence.md)
- Source reads folded in (2026-11-29 refresh): [`upstream-contribution-policy-read.md`](upstream-contribution-policy-read.md), [`agl-contribution-policy-read.md`](agl-contribution-policy-read.md), [`wp5-licence-options.md`](wp5-licence-options.md), [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md), [`weston-drm-lease-source-read.md`](weston-drm-lease-source-read.md), [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md), [`dlm-client-api-source.md`](dlm-client-api-source.md), [`agl-weston-version-source.md`](agl-weston-version-source.md), [`libliftoff-licence-source.md`](libliftoff-licence-source.md), [`wp5-03-decisions.md`](wp5-03-decisions.md), [`wp5-09-profile-options.md`](wp5-09-profile-options.md)
- [`advisory-planner-design.md`](advisory-planner-design.md)
- [`weston-imx-lease.md`](weston-imx-lease.md), [`weston-release-read.md`](weston-release-read.md)
- [`libliftoff-crosscheck.md`](libliftoff-crosscheck.md), [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md)
- [`third-party-licences.md`](third-party-licences.md), [`dlm-aarch64.md`](dlm-aarch64.md)
- [`m1-imx95-report.md`](m1-imx95-report.md), [`host-metrics.md`](host-metrics.md), [`platform-capabilities.md`](platform-capabilities.md)
- [`open-issues.md`](open-issues.md) (WP5-01 to WP5-09)
- [`../NOTICE`](../NOTICE), [`../CONTRIBUTING.md`](../CONTRIBUTING.md), [`../LICENSE`](../LICENSE)

Upstream:

- libliftoff `README.md` at `c4226a79b7a52f59bb51789b1eda112658609125`, read 2026-11-28.
- Weston `CONTRIBUTING.md`, `LLM-USAGE.md` and `AGENTS.md` at `c8d00e2a1dbc98f4a8fb6473a4b485ffce409f3a` (`main` on 2026-11-28), read 2026-11-28; the same files at tag `16.0.2` (`530ae6c769d2fd55ea5157542654810be81a3193`), read 2026-11-29.
- AGL `meta-agl` `master` `3cb893411904a7fe1ff27e9c76011c8210f012ce` (contribution files) and branch `unagi` `d0f97441e3fb909155e0547a5cbf8ae913db6175` (lease layer), read 2026-11-28 and 2026-11-29, as cited in the source reads above.
