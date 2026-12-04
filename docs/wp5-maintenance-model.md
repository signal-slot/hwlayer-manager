# WP5: maintenance model options for the offered code and DriverProfile data

Date: 2026-11-29. Desk work, written from the tree at commit `210ce3f`. No board was touched, nothing was run, and nothing was sent to any upstream. **This page recommends nothing and decides nothing.** The choice is the owner's. No upstream acceptance is promised: SoW §8 WP5 gives "no guarantee of upstream acceptance", and no maintainer of libliftoff, Weston or AGL has been asked about any route below.

Tags: **observed &lt;date&gt;** (seen on a board, as recorded in the named doc; this page adds none), **read from source (&lt;date&gt;)**, **recorded (&lt;doc&gt;)** (written by an earlier item and not re-read here), **host only**, **inferred**, **not measured**. Options and questions carry no tag; they are not facts.

Sources, all in this repository: [`wp5-proposal.md`](wp5-proposal.md), [`wp5-09-profile-options.md`](wp5-09-profile-options.md), [`wp5-03-decisions.md`](wp5-03-decisions.md), [`wp5-licence-options.md`](wp5-licence-options.md).

## 1. What would need maintaining

| Part | What it is | Tag |
| --- | --- | --- |
| M1 | The advisory planner: Rust `composition_core::advise` (`crates/composition-core/src/advise.rs`) and the C form `ce_advise`, `ce_explain_layer`, `ce_abi_check_advise` (`crates/composition-ffi`, header `composition_engine.h`). Stateless; no engine form exists | recorded ([`wp5-proposal.md`](wp5-proposal.md) §1, O1 and O2); host tests only |
| M2 | `DriverProfile` capability data in `crates/composition-drm/src/profile.rs`: `Generic`, `Imx95Dpu`, `Stm32Ltdc`, `Rk3588Vop2`, `Vc4Hvs5`, `Vc4Hvs6`. Each profile sets per-plane scaling, `max_source`, `blend_modes` and up to four resource groups. It is chosen by the caller, not detected | recorded ([`wp5-09-profile-options.md`](wp5-09-profile-options.md) §2) |
| M3 | The lease route (SoW §4.2 mode 1): a lease fd from `drm-lease-manager`, a plane list in its TOML file. No code of this project in the route beyond the engine and harness | recorded ([`wp5-proposal.md`](wp5-proposal.md) O4); observed 2026-11-27 on one board |

Fact about the data that decides much below: the profile values are mostly **read from source and not measured**. KMS carries none of the scaling limits, `max_source` or shared-resource groups, so a board cannot confirm them by reading properties; only `TEST_ONLY` frames can (recorded, [`wp5-09-profile-options.md`](wp5-09-profile-options.md) §3). The `profile_check` run on the i.MX95 is **not run** (same doc, §2.2 and §6).

## 2. Update triggers and the evidence each needs

These hold under every route; the routes differ in who does the work (section 3).

| Trigger | What changes | Evidence an update would need | Tag |
| --- | --- | --- | --- |
| New SoC or display block | A new `DriverProfile` variant, or `Generic` is enough | A KMS capture on a board (planes, formats, zpos, alpha, blend modes), dated; source reading of the driver for the limits KMS does not show; a `TEST_ONLY` run (`profile_check`, per-frame comparison of planner and kernel) with the log kept under `crates/composition-drm/tests/data/<soc>/`. Existing directories: `rk3588`, `bcm2711`, `bcm2712` (none for the i.MX95) | inferred, from how the existing profiles are documented ([`wp5-09-profile-options.md`](wp5-09-profile-options.md) §2.3); directories read from source 2026-11-28 |
| New driver quirk, or a kernel change to a limit | Edit one value of an existing profile | A dated `TEST_ONLY` observation that refuses or accepts the case, naming kernel version and SoC revision (the i.MX95 vertical scaler rule depends on revision, the 2048 scaled-source limit on the kernel) | read from source 2026-11-28 ([`wp5-09-profile-options.md`](wp5-09-profile-options.md) §2.2) |
| Kernel or BSP bump | Possibly nothing; possibly any value | A re-run of the capture and `profile_check` on a board running the new kernel. A source re-reading alone leaves the tag "read from source". The kernel 6.18 reading of the i.MX95 groups has no 6.18 board run | inferred; not measured |
| Quirk found by a user of the offered code | A report, then one of the rows above | The reporter's board, kernel and a `TEST_ONLY` log; a maintainer would need the same board or another one to reproduce | inferred |
| Change to an advisory-planner-design §6 item | Behaviour or ABI of M1 | The §6 items are open ([`wp5-03-decisions.md`](wp5-03-decisions.md), all "Decision: open (owner)"). A change to a struct changes `ce_abi_check_advise`, the header and the C test `tests/c/advise.c` together | read from source 2026-11-28 ([`wp5-03-decisions.md`](wp5-03-decisions.md) §7) |
| Change to `plan` or to the capability types | M1 follows, since `advise` takes the caller's `&Capabilities` and shares `static_reasons` and a copy of `clip_to_output` | The equivalence tests of `advise` against `plan` | read from source 2026-11-28 ([`wp5-03-decisions.md`](wp5-03-decisions.md) §0, §12) |
| Upstream consumer API change (libliftoff, Weston, AGL) | The adapter or the data form on the consumer side | Out of this project's control; no consumer exists | inferred; not measured |

Rule for tags in updates (a proposal, not a fact): a profile value keeps "read from source" until a dated board `TEST_ONLY` observation backs it, and a value is never relabelled observed on the strength of a source reading. Host results (the cross-check, host tests) are labelled host only and do not count as board evidence (recorded, [`wp5-proposal.md`](wp5-proposal.md) §6.1 point 6).

Stand-alone cost of one new-SoC update, any route: board access, a kernel source reading, a capture, a `TEST_ONLY` run and a dated record. The effort is **not measured**.

## 3. Options by route

### Option K: keep in this project (no upstream route)

- **Who maintains:** the owner and any contributors of this repository. Whoever has the boards. This is the only route that needs nobody else's agreement (inferred, same reasoning as [`wp5-09-profile-options.md`](wp5-09-profile-options.md) §5).
- **Review load:** the repository's own review; the existing checks (fmt, clippy, `cargo test --workspace`, the two `thumbv7em` builds, inferred 2026-11-29: the checks the project requires before merge) cover M1 and M2 on the host. No external reviewer's time.
- **Update triggers:** all rows of section 2 reach the owner directly. A user outside the project has no channel except an issue here (inferred).
- **Test evidence:** as section 2; the project's board access decides how fast it can be produced. The boards used so far: the Verdin iMX95, RK3588, STM32MP257, CM4 and Pi 5 (recorded in `docs/platform-capabilities.md`; not re-read here).
- **Staying in step:** nothing to synchronise. Risk (inferred): the data goes stale when the one person with the board is unavailable, and a consumer outside the project never sees it.
- **Licence effect:** none; Apache-2.0 stays ([`wp5-licence-options.md`](wp5-licence-options.md) §2.1).

### Option L: libliftoff

What would reach libliftoff depends on how far the proposal goes (recorded, [`wp5-proposal.md`](wp5-proposal.md) §4.2): an issue with ideas and data, a small patch only if maintainers ask, otherwise nothing. Two sub-cases:

**L1: ideas and data in an issue; code stays here.**
- **Who maintains:** nobody upstream owns anything. This project stays the owner of M1 and M2. libliftoff's maintainers would hold only a text.
- **Review load:** one issue for the maintainers to read, written by a human (Weston's rules, which libliftoff follows, bar AI agents from creating issues; read from source 2026-11-28, [`wp5-proposal.md`](wp5-proposal.md) §3.1 and §3.2). Beyond that, no review obligation.
- **Update triggers:** as section 2; upstream reacts to none of them.
- **Staying in step:** the data in the issue is a snapshot. A later change here does not reach it unless a human posts again. The issue text should carry the commit and date of the data (proposal).

**L2: a patch or data table inside libliftoff (only if the maintainers say they want it).**
- **Who maintains:** libliftoff's maintainers own the merged code. libliftoff is MIT, "Copyright (c) 2019 Simon Ser" (read from source 2026-11-28, [`wp5-licence-options.md`](wp5-licence-options.md) §2.2). Whether anyone there would take on a per-driver table is **not known**; nothing was asked ([`wp5-09-profile-options.md`](wp5-09-profile-options.md) §4 option C and §6).
- **Review load (inferred):** a per-driver table in a generic library adds an entry to review and test for each SoC. libliftoff has no per-driver model today and learns limits only from test commits (read from source at `c4226a7`, 2026-11-28). The data would be useful to its allocator only if it saves test commits, and that benefit is **not measured** ([`wp5-09-profile-options.md`](wp5-09-profile-options.md) §4 option C). A C reimplementation (licence option C) would also need its own tests, since the Rust tests pin only the Rust behaviour ([`wp5-licence-options.md`](wp5-licence-options.md) §4).
- **Update triggers:** a new SoC or quirk would mean a new upstream patch each time, by a human submitter with a DCO sign-off (Weston's contribution rules apply to libliftoff, per its README; read from source 2026-11-28). The submitter is the person with the board, so the work stays with this project's side (inferred).
- **Test evidence:** the same dated board `TEST_ONLY` log as section 2 is the natural attachment. libliftoff has a test layout of its own that was not read here (not measured).
- **Staying in step:** two copies exist unless this project drops its own. Options: (a) this repository keeps the source of truth and exports a snapshot, upstream edits stay upstream; (b) this repository follows upstream and stops editing the data; (c) the data lives only upstream and this project reads it. (a) needs a diff step at each release; (b) and (c) depend on upstream's pace. Which one is the owner's decision; none is evaluated.
- **Licence effect:** MIT for the offered files; the owner decisions in [`wp5-licence-options.md`](wp5-licence-options.md) §6 come first. The Apache-2.0 patent grant does not travel with the upstream copy (inferred there).

### Option G: AGL layer (`meta-agl-drm-lease`, `drm-lease-manager`)

What the proposal says AGL could receive (recorded, [`wp5-proposal.md`](wp5-proposal.md) §5.2): a report from a non-R-Car platform (an i.MX95 needs an explicit `planes` list in the TOML file), and possibly a recipe that builds the engine or harness as a `drm-lease-manager` client. AGL does not receive the advisory planner or `DriverProfile` data under this route, since neither is part of the lease route (inferred). The `meta-agl-drm-lease` licence is not read (recorded, [`wp5-proposal.md`](wp5-proposal.md) §2), and AGL's contribution rules were not read.

- **Who maintains:** for a report or documentation text, the AGL layer's maintainers own what they merge. For a recipe, the layer's maintainers would own the recipe file and this project the code it builds. Whether the layer can build Rust is not read (recorded, [`wp5-proposal.md`](wp5-proposal.md) §5.2).
- **Review load:** unknown. The AGL review process was not read (not measured). The AGL Weston lease patches carry `Upstream-Status: Pending` and were written for Weston 13.0.x (read from source at `meta-agl` tag `unagi_20.92.0` 2026-11-28, recorded in [`weston-imx-lease.md`](weston-imx-lease.md)), which suggests the layer follows its own Weston version rather than Weston's `main` (inferred).
- **Update triggers:** a new SoC where the shared planes need listing in the TOML file (the i.MX95 case is observed 2026-11-27); a `drm-lease-manager` change (the pinned commit is `68c48758c46d`, recorded); a Weston version change in the layer. A recipe would add a trigger at each engine release.
- **Test evidence:** the lease route evidence is a dated board run: the lessee sees exactly the listed planes, and the `two-plane`, `rotate` and external-producer runs pass (observed 2026-11-27 on the Verdin iMX95, [`m1-imx95-report.md`](m1-imx95-report.md) Condition 6, recorded). A new platform would need its own dated run. A recipe also needs a build record on an AGL image; none exists.
- **Staying in step:** for text, a snapshot, with the same stale-data risk as L1. For a recipe, the recipe pins a version of this repository; each engine release then needs a recipe bump by someone who can build the layer (inferred).
- **Licence effect:** the layer's licence is not read, so no statement is made. `drm-lease-manager` is Apache-2.0 (recorded, [`wp5-proposal.md`](wp5-proposal.md) §2), so running it next to this engine raises no licence question (inferred there).

### Weston hook (outside the three routes the item names)

[`wp5-proposal.md`](wp5-proposal.md) §5 also describes an RFC for a plane-assignment hook in Weston. It is listed here only because it would hang maintenance on Weston's maintainers: a hook in `libweston/backend-drm/state-propose.c` would have to follow Weston's DRM backend, which changes between releases (Weston 12.0.5 and 16.0.2 differ in what they allow below the renderer buffer; recorded in [`weston-release-read.md`](weston-release-read.md), cited in the proposal §5.2). No hook exists and nothing is drafted. Maintenance for it is **not assessed**.

## 4. Side by side (inferred)

| | K: keep here | L1: libliftoff issue | L2: libliftoff patch or table | G: AGL report or recipe |
| --- | --- | --- | --- | --- |
| Owner of the code after the step | this project | this project | libliftoff maintainers, with this project as supplier | this project; AGL owns its recipe or text |
| Needs an outside party's agreement | no | no (a maintainer may ignore it) | yes; not asked | yes for a recipe; not asked |
| Review load on this project | own checks | writing one issue, by a human | each patch, by a human, with DCO sign-off | writing the report; recipe bumps if one is accepted |
| Review load on others | none | reading one issue | review of each per-driver change | unknown (AGL process not read) |
| Update needs a board | yes | yes | yes | yes, for a new platform |
| Copies to keep in step | one | one, plus a stale text | two (or one, if this project drops its own) | one, plus text or recipe |
| Licence work first | none | none | owner decisions in the licence options note | not assessable (layer licence not read) |

## 5. What the owner decides

1. Which route or routes to take: K only; K plus L1 or G; or ask libliftoff or AGL about L2 or a recipe. Asking is outward-facing and a human's to do.
2. Who is the named maintainer of M1 and M2 in this project, and who holds the boards. The repository has no record of this (inferred: `CONTRIBUTING.md` has no maintainer or sign-off text, read from source in [`wp5-licence-options.md`](wp5-licence-options.md) §2.1).
3. The evidence standard for a profile update: whether "read from source" values may be offered at all before `profile_check` runs on the board (the brief [`wp5-09-profile-options.md`](wp5-09-profile-options.md) §4 option B asks for that run first).
4. If a form is offered: which copy is the source of truth (section 3, L2 staying in step).
5. The items of [`wp5-03-decisions.md`](wp5-03-decisions.md) that change what is maintained: items 1, 3, 6, 7, 11 and 12 (number of composition buffers, weighting, the engine form, ABI versioning, capability input, name and place).
6. Whether a data form for M2 is worth writing before anyone has said they would read it (wp5-09 option B; consumer **not established**).

## 6. What this page does not claim

- No upstream acceptance, interest or contact.
- No measured maintenance effort, review time or benefit to any consumer (**not measured**).
- Nothing about AGL's or libliftoff's review practice beyond what is cited; the AGL contribution rules and the layer licence were not read.
- No licence advice; see [`wp5-licence-options.md`](wp5-licence-options.md).
- No new board observation.
