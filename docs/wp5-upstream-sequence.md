# WP5: proposed sequence of upstream steps

Date: 2026-11-29. Desk work. No board was touched, nothing was run or measured for this page, and nobody upstream was contacted. It is a proposal for the owner to follow, change or drop.

**Upstream acceptance is not promised.** SoW §8 WP5 asks for an upstreaming proposal "with no guarantee of upstream acceptance". Each step below can end in silence, a refusal or a request for something else. After any refusal, the fallback is to keep the offered code in this repository as a separate library (inferred; [`wp5-proposal.md`](wp5-proposal.md) §4.2 step 3).

## Tags

- **read from source (&lt;date&gt;)**: read in a named file; the named document carries the commit.
- **recorded (&lt;doc&gt;)**: stated in the named document and not re-read here.
- **observed** with a date (for example 2026-11-27): seen on a board on that date, as recorded in the named document.
- **host only**: a host run, not a hardware result.
- **inferred**: a conclusion from the rows around it.
- **not measured**: no document records a figure.

Steps, preconditions and "who acts" are proposals and carry no tag.

## Who acts

- **Owner:** takes decisions, owns the repository and the licence.
- **Human with DCO sign-off:** required for anything sent to Weston or libliftoff. Weston's `LLM-USAGE.md` bars AI agents from creating issues or merge requests, from posting comments, and from adding `Signed-off-by`. The human must write the final commit message and merge-request text (recorded, [`wp5-proposal.md`](wp5-proposal.md) §3.1; read from source 2026-11-28 there). libliftoff points to Weston's guidelines and has no rules of its own at the commit read (recorded, [`wp5-proposal.md`](wp5-proposal.md) §3.2). AGL's rules (Gerrit, sign-off) were not read in that page (recorded, same page §3.3).
- **AI assistant (this project's tooling):** may draft text for the human to review, rewrite and send. It sends nothing and signs nothing.

## Step 0: owner decisions

**Preconditions:** none.

**Who acts:** the owner.

**What to settle, in this order** (inferred from [`wp5-proposal.md`](wp5-proposal.md) §7: D1 to D3 and D9 gate everything):

1. Copyright holder (D2). `NOTICE` carries a placeholder today (recorded, [`wp5-licence-options.md`](wp5-licence-options.md) §6).
2. Licence of anything offered as code (D1): Option A (MIT for the offered files), B (`Apache-2.0 OR MIT`) or C (clean C reimplementation under MIT), all in [`wp5-licence-options.md`](wp5-licence-options.md). Ideas and data offered in an issue need no licence decision (recorded, [`wp5-proposal.md`](wp5-proposal.md) §4.3).
3. Sign-off policy (D3): who is the human author and reviewer of upstream changes, and whether to adopt a DCO in `CONTRIBUTING.md`. 486 of 622 commits name an AI co-author (recorded, [`wp5-proposal.md`](wp5-proposal.md) §3.4; read from source 2026-11-28 there), so the history gives no DCO record.
4. The advisory-planner items of design §6 (D5, D6), in [`wp5-03-decisions.md`](wp5-03-decisions.md). Each ends `Decision: open (owner)`, and that brief takes none of them.
5. `DriverProfile::Imx95Dpu`: offered or project-local (D4; [`wp5-09-profile-options.md`](wp5-09-profile-options.md)).
6. Which target first, and whether to contact either (D9).

A consolidated checklist (`wp5-owner-checklist.md`) is being written by another item and is not merged at the time of writing. Read it next to the documents above once it is.

**Evidence:** the decision briefs exist (recorded, the documents named above). The effect of any option on upstream's view is not measured, and cannot be until someone asks.

**Exit:** D1 to D3 and D9 are answered. If not, stop here, because nothing below is sendable (recorded, [`wp5-proposal.md`](wp5-proposal.md) §7).

## Step 1: evidence the owner may want before any contact

**Preconditions:** none. It can run beside step 0.

**Who acts:** the owner decides whether it is worth doing. An AI assistant or a human can run it.

The cross-check plan [`wp5-04-crosscheck-plan.md`](wp5-04-crosscheck-plan.md) lists what would move WP5-04 (cross-check) and WP5-06 (benchmarks) forward: host reproduction, frames for the i.MX95 topology, an `advise` side of the harness, then, only if wanted, board runs.

| Evidence | State |
| --- | --- |
| `plan` against a host model of the kernel, compared with libliftoff | host only, 2026-11-28 ([`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md)) |
| Lead L-1 (libliftoff skips a property the plane lacks when the layer's value is 0) and the zpos restacking difference | host only, 2026-11-28 (same report) |
| `advise` against libliftoff on the i.MX95 plane set | not measured (plan only) |
| Time, power or memory of `advise` or libliftoff on a board | not measured |
| Any advantage over libliftoff (fewer composed layers, better placement, lower time, better reasons) | not measured ([`wp5-proposal.md`](wp5-proposal.md) §6.4) |

**Exit:** the owner either accepts that the first contact carries only the host-only data and says so, or waits for board data.

## Step 2: unsent discussion drafts

**Preconditions:** step 0 settled D2, D3 and D9. The human who will send has read the target's current contribution files again, because the proposal read Weston at one `main` commit only.

**Who acts:** an AI assistant drafts. The human rewrites, copyedits and sends. The AI must not post, and Weston asks that forwarded prose be concise (recorded, [`wp5-proposal.md`](wp5-proposal.md) §3.1).

Three drafts are being written by other items, and none is merged at the time of writing: `3ec4792b:docs/wp5-liftoff-discussion-draft.md`, `3ec4792b:docs/wp5-agl-discussion-draft.md` and `3ec4792b:docs/wp5-weston-discussion-draft.md`. They are unsent. The human may discard any of them.

Suggested order, from the evidence available (inferred from [`wp5-proposal.md`](wp5-proposal.md) §5.1 and §7 D9):

1. **AGL, on the lease route.** It is the only target with board evidence. With `planes = [31, 51]` the lessee saw exactly planes 31 and 51, and two-plane, `rotate` and external-producer runs passed, observed 2026-11-27 ([`m1-imx95-report.md`](m1-imx95-report.md), Condition 6). Other platforms are not measured. AGL's rules still have to be read first.
2. **libliftoff, as an issue.** Host data only (step 1).
3. **Weston, as an RFC issue.** There is no evidence of benefit (not measured). Open it last, if at all.

**Exit:** the human decides per draft: send, rewrite or drop. Replies, if any, are the only input to step 3.

## Step 3: first patch form

**Preconditions:** a maintainer asked for code, or the owner chose to send an unsolicited patch, which the proposal does not suggest. Step 0 settled D1. A human holds authorship and `Signed-off-by`.

**Who acts:** a human with DCO sign-off for Weston and libliftoff. The owner acts for this repository's side. No patch is drafted anywhere (recorded, [`wp5-proposal.md`](wp5-proposal.md) §4.4, §5.4).

### 3a libliftoff

| Item | Content |
| --- | --- |
| First form | An issue by a human: typed refusal reasons and resource groups as ideas, with the cross-check findings as data. No code ([`wp5-proposal.md`](wp5-proposal.md) §4.2 step 1) |
| Patch form, only if asked | A small C patch by a human under MIT. For refusal reasons, a new public query next to `liftoff_layer_needs_composition()` (inferred, [`wp5-proposal.md`](wp5-proposal.md) §4.4). `advise` itself is not offered as a patch to `alloc.c` ([`wp5-proposal.md`](wp5-proposal.md) §4.1) |
| Licence | MIT for code into libliftoff (needs D1, D2) |
| Evidence | Host-only cross-check. The effect on libliftoff users and on test commits is not measured |

### 3b Weston and AGL `meta-agl-drm-lease`

| Item | Content |
| --- | --- |
| AGL first form | A report, text only: `drm-lease-manager` works on i.MX95 when the overlay planes are listed in its TOML file. No code change in Weston or in `drm-lease-manager` (recorded, [`wp5-proposal.md`](wp5-proposal.md) §5.2, §5.4) |
| AGL recipe | Only if AGL asks. No recipe exists, and whether the layer can build Rust is not read |
| Weston first form | An RFC issue by a human listing the mismatches in [`weston-release-read.md`](weston-release-read.md) §7. Not a patch |
| Weston patch form, only if asked | A change to `libweston/backend-drm/state-propose.c` that builds a `ce_frame`, calls `ce_advise` with a `check` wrapping `drm_pending_state_test`, and falls back to Weston's own walk. None exists (recorded, [`wp5-proposal.md`](wp5-proposal.md) §5.4) |
| Licence | MIT for a Weston patch. An external Apache-2.0 library in the DRM backend is unlikely to pass review unless it is optional or offered under MIT (inferred, [`wp5-proposal.md`](wp5-proposal.md) §5.3) |
| Sign-off | A human writes the final commit message and merge-request text and adds `Signed-off-by`. The AI adds nothing |

Open facts that limit the AGL step:

- The Weston on the Verdin image reported 12.0.4, observed 2026-11-27 ([`m1-imx95-report.md`](m1-imx95-report.md)).
- Lease support in that image's Weston is open issue WP5-01.
- AGL's patches are `Upstream-Status: Pending` and target Weston 13.0.x (recorded, [`weston-imx-lease.md`](weston-imx-lease.md)).
- A Weston-owned output beside a leased one has a coexistence record in [`docs/platform-capabilities.md` (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal). Read its result there. It is not an i.MX95 result (inferred).

**Exit:** a patch exists only after a maintainer's request. If none comes, take the separate-library form, which needs no upstream step.

## Step 4: evidence each step needs

| Step | Evidence that exists | Not measured |
| --- | --- | --- |
| 0 owner decisions | decision briefs ([`wp5-03-decisions.md`](wp5-03-decisions.md), [`wp5-licence-options.md`](wp5-licence-options.md)) | effect of any option on acceptance |
| 1 cross-check | host only, 2026-11-28 ([`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md)); plan in [`wp5-04-crosscheck-plan.md`](wp5-04-crosscheck-plan.md) | board-backed comparison; timings; any advantage over libliftoff |
| 2 drafts | gap analysis ([`wp5-gap-analysis.md`](wp5-gap-analysis.md)) and proposal ([`wp5-proposal.md`](wp5-proposal.md)); lease route observed 2026-11-27 on one board | other platforms; Weston-side benefit |
| 3 patch | none; no patch drafted | that either upstream gains anything |

## What this page does not claim

- No upstream acceptance, reply or interest, and no contact has been made.
- No advantage over libliftoff or Weston: every one is not measured.
- No legal advice. Licence and DCO statements are inferred from the quoted rules.
- Unmerged items named above (`wp5-owner-checklist.md` and the three discussion drafts) were not read for this page.
