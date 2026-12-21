# WP5 document map: a reading order for reviewers and the owner

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Date: 2026-11-30. Desk work. This page is an index only: nothing was run, observed or measured for it, and it adds no claim. Each line says what a document is and gives the evidence kind **as that document states it for itself** (**observed**, **read from source**, **inferred**, **not measured**, **plan only**, **unsent draft**); where a document mixes kinds, the headline kind is given and the document holds the detail and the dates. SoW §8 WP5 gives no guarantee of upstream acceptance, and nothing here promises any.

Scope: the documents of the WP5 work on the tip (SoW §8 WP5, [`open-issues.md`](open-issues.md) WP5-01 to WP5-09). Read the SoW §4.1, §4.2 and §8 WP5 text first, then the groups below in order. Existing indexes of the same material: [`wp5-evidence-index.md`](wp5-evidence-index.md) (deliverables and their status) and [`wp5-evidence.md`](wp5-evidence.md).

## 1. Proposal and justification

- [`wp5-proposal.md`](wp5-proposal.md): the upstreaming proposal (libliftoff, Weston, AGL meta-agl-drm-lease); desk work, nothing posted upstream.
- [`wp5-gap-analysis.md`](wp5-gap-analysis.md): the gap analysis the proposal rests on (W5-01 to W5-11); desk analysis, nothing measured.
- [`wp5-why-not-liftoff.md`](wp5-why-not-liftoff.md): SoW §4.1 "why not reuse libliftoff" evidence table; desk work.
- [`wp5-not-measured.md`](wp5-not-measured.md): the advantages marked **not measured**, and what would settle each.
- [`wp5-reviewer-faq.md`](wp5-reviewer-faq.md): questions an upstream maintainer could ask, with pointers to the evidence; adds no evidence.
- [`wp5-upstream-sequence.md`](wp5-upstream-sequence.md): proposed order of upstream steps; proposal for the owner.
- [`wp5-risk-register.md`](wp5-risk-register.md): risks of the upstreaming work; desk work.
- [`wp5-upstream-activity.md`](wp5-upstream-activity.md): activity of libliftoff, drm-lease-manager and meta-agl-drm-lease, from clones; draws no conclusion on acceptance.
- [`wp5-evidence-index.md`](wp5-evidence-index.md): index of WP5 deliverables and their evidence; adds no new claim.
- [`wp5-evidence.md`](wp5-evidence.md): checklist of what the SoW asks for and what exists; adds no result.

## 2. Licence and contribution

- [`third-party-licences.md`](third-party-licences.md): licences of dependencies and build inputs; read from source, every fit statement inferred and not legal advice.
- [`../NOTICE`](../NOTICE): the repository's third-party notice file.
- [`../CONTRIBUTING.md`](../CONTRIBUTING.md): the repository's contribution guidelines.
- [`wp5-licence-options.md`](wp5-licence-options.md): Apache-2.0 or MIT for offering code; options, not legal advice, no recommendation.
- [`wp5-relicensing-steps.md`](wp5-relicensing-steps.md): repository changes if the owner chose MIT or a dual licence; draft for the owner.
- [`upstream-contribution-policy-read.md`](upstream-contribution-policy-read.md): Weston/freedesktop and libliftoff contribution rules; read from source.
- [`agl-contribution-policy-read.md`](agl-contribution-policy-read.md): AGL's contribution rules; read from source.
- [`wp5-dco-workflow.md`](wp5-dco-workflow.md): DCO and human sign-off workflow for AI-assisted commits; draft for the owner, not legal advice.
- [`libliftoff-licence-source.md`](libliftoff-licence-source.md): libliftoff licence and version; the page itself says it is only partly done.
- [`weston-licence-headers-source.md`](weston-licence-headers-source.md): licence headers of Weston's DRM backend files; read from source.
- [`agl-layer-licence-source.md`](agl-layer-licence-source.md): licence of the meta-agl-drm-lease layer; read from source.

## 3. Lease route

- [`wp5-lease-route-sequence.md`](wp5-lease-route-sequence.md): the route step by step (compositor, drm-lease-manager, harness); assembled from earlier records and a read of this repository's code.
- [`agl-integration.md`](agl-integration.md): running the engine under AGL with a lease next to Weston; assembled from existing docs, no new hardware result.
- [`wp5-lease-security-notes.md`](wp5-lease-security-notes.md): who holds DRM master and who can reach whom on the route; each statement carries its own tag.
- [`wp5-dlm-offer.md`](wp5-dlm-offer.md): what, if anything, could be offered to drm-lease-manager; list for the owner.
- [`dlm-client-api-source.md`](dlm-client-api-source.md): drm-lease-manager client interface; read from source.
- [`dlm-service-config-source.md`](dlm-service-config-source.md): daemon and service configuration; read from source.
- [`dlm-aarch64.md`](dlm-aarch64.md): pinned build of drm-lease-manager for aarch64; source read and a recorded cross-build.
- [`drm-lease-source.md`](drm-lease-source.md): what a DRM lessee can see and TEST_ONLY; kernel-side facts with the lease observed on one board, as the page states.
- [`drm-lease-v1-clients-source.md`](drm-lease-v1-clients-source.md): who serves and uses `wp_drm_lease_device_v1`; read from source, status partial.
- [`weston-drm-lease-source-read.md`](weston-drm-lease-source-read.md): Weston's built-in lease support; read from source plus a board check.
- [`weston-lease-conflict-source.md`](weston-lease-conflict-source.md): settles a conflict between two earlier lease readings; read from source.
- [`weston-lease-history-source.md`](weston-lease-history-source.md): history of `wp_drm_lease_device_v1` in Weston main; read from a clone.
- [`weston-lease-version-matrix.md`](weston-lease-version-matrix.md): Weston version and lease support across the images; assembled from merged reads, nothing run.
- [`weston-imx-lease.md`](weston-imx-lease.md): Weston on the Verdin iMX95 image and leases (WP5-01); source reads and board observations, each dated in the page.
- [`weston-imx-nxp-read.md`](weston-imx-nxp-read.md): NXP weston-imx 12.0.5 against upstream 12.0.5; read from source.
- [`weston-imx-12.0.4-source.md`](weston-imx-12.0.4-source.md): NXP weston-imx 12.0.4 (the board's version) lease, plane and master code; read from source, no board result.
- [`weston-release-read.md`](weston-release-read.md): released Weston's DRM plane assignment; read from source.
- [`weston-plane-debug-source.md`](weston-plane-debug-source.md): how Weston 12.0.5 reports its plane assignment; read from source.
- [`weston-kms-modes-release-read.md`](weston-kms-modes-release-read.md): upstream Weston 12.0.5 `kms.c` and `modes.c` for plane and lease relevance (WP5-02 remainder); read from source.
- [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md): the meta-agl-drm-lease Weston patches read in full; read from source.
- [`agl-weston-version-source.md`](agl-weston-version-source.md): which Weston AGL ships and how lease is configured; read from source.
- [`agl-compositor-lease-source.md`](agl-compositor-lease-source.md): agl-compositor's DRM lease support at a pinned tag; read from source, nothing built or run.
- [`wp5-agl-lease-test-plan.md`](wp5-agl-lease-test-plan.md): test plan for the route on an AGL image; plan only.
- [`wp5-yocto-recipe-sketch.md`](wp5-yocto-recipe-sketch.md): design sketch for shipping the engine and lease client in a Yocto/AGL image; bitbake not run.

## 4. Advisory planner evidence

- [`advisory-planner-design.md`](advisory-planner-design.md): design note for `advise` / `ce_advise` (WP5-03); stateless forms implemented, read from source, no timing claimed.
- [`engine-advise-stateful-design.md`](engine-advise-stateful-design.md): design note for a stateful `Engine::advise`; design only.
- [`advice-to-plan-design.md`](advice-to-plan-design.md): options for converting an `Advice` into a binding `Plan` (WP5-03 open item); proposal for the owner, nothing decided.
- [`ce-engine-advise-sketch.md`](ce-engine-advise-sketch.md): C sketch of a stateful `ce_engine_advise`; design only, unimplemented and undecided.
- [`wp5-api-stability.md`](wp5-api-stability.md): API and ABI stability statement; draft for the owner, promises no stability.
- [`wp5-offer-packaging.md`](wp5-offer-packaging.md): packaging forms for upstream consumers; desk work.
- [`wp5-maintenance-model.md`](wp5-maintenance-model.md): maintenance model options; decides nothing.
- [`wp5-release-notes-draft.md`](wp5-release-notes-draft.md): release notes for the offered crates; draft, no release made.
- [`wp5-cargo-package-dryrun.md`](wp5-cargo-package-dryrun.md): cargo package dry run of the offered crates; observed on the host.
- [`wp5-msrv-offered.md`](wp5-msrv-offered.md): MSRV of the offered crates; host record.
- [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md): `advise` and `DriverProfile` mapped onto libliftoff's API; read from source.
- [`wp5-liftoff-port-sketch.md`](wp5-liftoff-port-sketch.md): what a libliftoff-side form could look like; design sketch.
- [`weston-advise-hook-sketch.md`](weston-advise-hook-sketch.md): where Weston's DRM backend could consult `advise`; design sketch, not a patch.
- [`libliftoff-crosscheck.md`](libliftoff-crosscheck.md): design of the cross-check against libliftoff (WP5-04); proposal.
- [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md): cross-check report of 2026-11-28; host run against a fake kernel, no hardware claim.
- [`liftoff-crosscheck-rerun-2026-11-29.md`](liftoff-crosscheck-rerun-2026-11-29.md): rerun on the integration tip; observed on the host.
- [`libliftoff-tests-source.md`](libliftoff-tests-source.md): libliftoff's test suite read for reusable cases; read from source.
- [`libliftoff-issues-read.md`](libliftoff-issues-read.md): libliftoff issues and commits on allocation cost and limits; statements by their authors, not measured here.
- [`wp5-04-crosscheck-plan.md`](wp5-04-crosscheck-plan.md): plan for the cross-check on i.MX95 board data; plan only.
- [`wp5-06-board-bench-plan.md`](wp5-06-board-bench-plan.md): plan for board benchmarks of `advise`; plan only.
- [`wp5-06-benchmark-method.md`](wp5-06-benchmark-method.md): board benchmark method; proposal, nothing run.
- [`wp5-bench-package-run.md`](wp5-bench-package-run.md): one run of the host benchmark package; observed on the host only.
- [`liftoff-board-expect-imx95-source.md`](liftoff-board-expect-imx95-source.md): expected TEST_ONLY verdicts on the i.MX95 DPU; read from source, a prediction.
- [`liftoff-board-expect-bcm2712-source.md`](liftoff-board-expect-bcm2712-source.md): expected TEST_ONLY verdicts on vc4/HVS6 (BCM2712); read from source, a prediction.
- [`bcm2712-hvs-plane-source.md`](bcm2712-hvs-plane-source.md): BCM2712 HVS plane limits the Pi 5 capability xcheck does not state; read from source, 2026-12-20.
- [`rk3572-vop2-rotate-tiled-source.md`](rk3572-vop2-rotate-tiled-source.md): RK3572 VOP2 rotation and reflection with tiled and RFBC buffers, and the format-count limit (finding C2); read from source, 2026-12-20.
- [`liftoff-board-model-rule-map.md`](liftoff-board-model-rule-map.md): fake-kernel rules against a real TEST_ONLY answer; read from source and inferred.
- [`liftoff-board-pending-rows.md`](liftoff-board-pending-rows.md): draft rows for files other plans were changing; drafts, not results.
- [`wp5-09-profile-options.md`](wp5-09-profile-options.md): keep `DriverProfile::Imx95Dpu` here or offer it; owner decision brief.

## 5. Demo and reproducibility

- [`wp5-demo.md`](wp5-demo.md): clean checkout to the M1 demo on the Verdin iMX95 (WP5-08); read the page for its status and what was run.
- [`wp5-demo-troubleshooting.md`](wp5-demo-troubleshooting.md): failure points of the demo path, each with its source tag.
- [`wp5-demo-board-checklist.md`](wp5-demo-board-checklist.md): operator checklist for the demo on the Verdin iMX95 (leave the board as found); plan only, adds no observation.
- [`wp5-repro-host.md`](wp5-repro-host.md): reproducibility of the Rust aarch64 cross-build; observed on the host only.
- [`wp5-evidence-plan.md`](wp5-evidence-plan.md): plan for the demo and benchmark evidence; plan.

## 6. Coexistence

- [`wp5-coexistence-survey.md`](wp5-coexistence-survey.md): read-only survey of three DRM boards; not the trial.
- [`docs/platform-capabilities.md` (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal): the CM4 coexistence record (WP5-07); observed, dated in the page.
- [`wp5-coexistence-implications.md`](wp5-coexistence-implications.md): what that record shows and does not show for the lease route; desk work.

## 7. Compositor trial

The WP5-03 trial of a real Weston against `composition_core::advise`, per board. Differences are reported, not graded; nothing here counts toward M1, M2 or M3. Each line gives the page's own evidence kind.

Plan, tools and notes:

- [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md): plan for a compositor trial on hardware; plan only.
- [`wp5-trial-advise.md`](wp5-trial-advise.md): the `trial_advise` tool that prints the advice in the plan's §4 table form; host only, timings not measured.
- [`wp5-trial-tools.md`](wp5-trial-tools.md): overview of the trial tool chain in the order a board session uses it; assembled from the tools' own READMEs.
- [`wp5-trial-source-notes.md`](wp5-trial-source-notes.md): which source note sorts which TEST_ONLY refusal, per board; index, keeps each note's tag.
- [`wp5-trial-scenes-source.md`](wp5-trial-scenes-source.md): candidate Weston client scenes for the trial; read from source.

Per-board scenes and capability data (host inputs):

- [`wp5-trial-scenes-rk3588.md`](wp5-trial-scenes-rk3588.md): RK3588 (NanoPC-T6) scenes and TEST_ONLY frame files; host only.
- [`wp5-trial-scenes-imx95.md`](wp5-trial-scenes-imx95.md): i.MX95 capability data and scenes for §5.B; host only.
- [`wp5-trial-scenes-imx8mp-x2.md`](wp5-trial-scenes-imx8mp-x2.md): i.MX8M Plus (Armadillo-X2) capability data and scenes; host only.
- [`wp5-trial-scenes-ok3572.md`](wp5-trial-scenes-ok3572.md): RK3572 (OK3572-C) capability data and scenes; host only.
- [`wp5-trial-scenes-rpi5.md`](wp5-trial-scenes-rpi5.md): Raspberry Pi 5 (BCM2712) capability data and scenes; host only.

Runbooks (step lists for a board session; nothing run for them):

- [`wp5-trial-runbook-nanopc-t6.md`](wp5-trial-runbook-nanopc-t6.md): NanoPC-T6 (RK3588, VOP2).
- [`wp5-trial-runbook-imx95.md`](wp5-trial-runbook-imx95.md): Verdin iMX95 (§5.B), for when the board is back on the farm.
- [`wp5-trial-runbook-x2.md`](wp5-trial-runbook-x2.md): Armadillo-X2 (i.MX 8M Plus, LCDIF).
- [`wp5-trial-runbook-ok3572.md`](wp5-trial-runbook-ok3572.md): OK3572-C (RK3572, VOP2).

Records (dated board sessions):

- [`wp5-trial-nanopc-t6-look-2026-12-19.md`](wp5-trial-nanopc-t6-look-2026-12-19.md): NanoPC-T6 read-only look; observed 2026-12-19.
- [`wp5-trial-nanopc-t6-2026-12-19.md`](wp5-trial-nanopc-t6-2026-12-19.md): NanoPC-T6 advice and kernel TEST_ONLY per scene, Weston blocked by image; observed 2026-12-19.
- [`wp5-trial-rpi5-2026-12-19.md`](wp5-trial-rpi5-2026-12-19.md): Raspberry Pi 5 read-only look, blocked by image; observed 2026-12-19.
- [`wp5-trial-x2-2026-12-20.md`](wp5-trial-x2-2026-12-20.md): Armadillo-X2 advice and kernel TEST_ONLY per scene, Weston blocked by image; observed 2026-12-20.
- [`wp5-trial-ok3572-2026-12-20.md`](wp5-trial-ok3572-2026-12-20.md): OK3572-C Weston against advise, with TEST_ONLY; observed 2026-12-20.
- [`wp5-trial-rpi5-testonly-2026-12-20.md`](wp5-trial-rpi5-testonly-2026-12-20.md): Raspberry Pi 5 advice and kernel TEST_ONLY per scene, Weston blocked by image; observed 2026-12-20.

Scout records (read-only looks for an installed compositor):

- [`wp5-compositor-scout-x2-2026-12-19.md`](wp5-compositor-scout-x2-2026-12-19.md): Armadillo-X2, Weston 14.0.2+imx-3 in a container image; observed 2026-12-19.
- [`wp5-compositor-scout-ok3572-2026-12-19.md`](wp5-compositor-scout-ok3572-2026-12-19.md): OK3572-C; observed 2026-12-19.
- [`wp5-compositor-scout-nanopc-t6-2-2026-12-20.md`](wp5-compositor-scout-nanopc-t6-2-2026-12-20.md): the second NanoPC-T6, as possible fallback; observed 2026-12-20.

Summary and requests to the farm owner:

- [`wp5-trial-summary.md`](wp5-trial-summary.md): one page over the board records; copied from them, adds no measurement.
- [`wp5-nanopc-t6-compositor-request.md`](wp5-nanopc-t6-compositor-request.md): request for a compositor on the NanoPC-T6 image; a request, nothing changed on a board.
- [`wp5-rpi5-compositor-request.md`](wp5-rpi5-compositor-request.md): request for a compositor on the Raspberry Pi 5 image; a request, no board touched.

## 8. Owner decisions and unsent drafts

- [`wp5-owner-checklist.md`](wp5-owner-checklist.md): one checklist of the open owner decisions; index only, nothing decided.
- [`wp5-03-decisions.md`](wp5-03-decisions.md): decision brief for the advisory planner (design §6 items); nothing decided.
- [`wp5-agl-discussion-draft.md`](wp5-agl-discussion-draft.md): unsent draft of an AGL discussion post.
- [`wp5-liftoff-discussion-draft.md`](wp5-liftoff-discussion-draft.md): unsent draft of a libliftoff discussion post.
- [`wp5-weston-discussion-draft.md`](wp5-weston-discussion-draft.md): unsent draft of a Weston issue.
- [`wp5-ai-disclosure-draft.md`](wp5-ai-disclosure-draft.md): unsent draft of an AI-assistance disclosure.

## Not yet merged

No WP5 document is known to be unmerged as of this page. A walk-through record of `wp5-demo.md` may still change that page.
