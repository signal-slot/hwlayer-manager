# FAQ for upstream reviewers of the WP5 proposal

Date: 2026-11-29. Desk work. No board was touched, nothing was run or measured for this page, and nothing was posted upstream.

This page answers questions that a libliftoff, Weston or AGL maintainer could ask about [`wp5-proposal.md`](wp5-proposal.md). It adds no evidence. Each answer links the document that holds the evidence, with that document's tag and date. **No upstream acceptance is promised, and no maintenance commitment is made.** SoW §8 WP5 gives no guarantee of acceptance.

Tags, as in the proposal: **observed &lt;date&gt;** (seen on a board), **read from source (&lt;date&gt;)**, **inferred**, **host only** (run on a development host, not a hardware result), **not measured**. An open owner decision is written as "open (owner)" and points to the decision list in [`wp5-proposal.md`](wp5-proposal.md) §7 (D1 to D9) and to [`wp5-03-decisions.md`](wp5-03-decisions.md) (written 2026-11-28; every item there ends with "Decision: open (owner)").

## What is offered

### Q1. What exactly would you give us?

Four things, listed in [`wp5-proposal.md`](wp5-proposal.md) §1: a stateless advisory planner in Rust (`composition_core::advise`), the same as a C ABI (`ce_advise`, `ce_explain_layer`, `ce_abi_check_advise`), `DriverProfile` capability data, and the standalone leased-output route. Ideas without code (typed refusal reasons, resource groups, cross-check findings) are a fifth item. The planner and the C ABI are read from source (2026-11-28, this repo) and have host tests only; no compositor and no board has called them ([`advisory-planner-design.md`](advisory-planner-design.md) status paragraph). The form of each offer is the owner's choice (D9, [`wp5-proposal.md`](wp5-proposal.md) §7).

### Q2. Do you want us to merge Rust into libliftoff or Weston?

No. Both projects are C, and the proposal does not offer a Rust patch to either. The proposed order is an issue written by a human with no code, a small patch only if maintainers ask, and otherwise a separate library that a compositor may call ([`wp5-proposal.md`](wp5-proposal.md) §4.2, §5.2; proposal text, not a fact). Whether any step is taken is open (owner), D9.

### Q3. Why not extend libliftoff instead of writing a new planner?

Three reasons are recorded, and all three come from reading the sources. The contracts differ: libliftoff returns the best partial allocation and the caller composites the rest, while the engine's `Plan` puts every layer on a plane or refuses the frame (recorded, [`wp5-gap-analysis.md`](wp5-gap-analysis.md) §4; read from source 2026-11-28). libliftoff allocates in every `liftoff_output_apply`, which blocks it on the MCU targets, and it has no buffer lifecycle (read from source (2026-11-28), [`wp5-proposal.md`](wp5-proposal.md) §6.1). The advisory form (O1) answers libliftoff's own question as a separate call. That is a design argument. No patch to libliftoff was drafted or tried ([`wp5-proposal.md`](wp5-proposal.md) §4.4).

### Q4. Is it faster, or does it use fewer test commits, than libliftoff? (not measured)

Not shown. Planning time against libliftoff, fewer `TEST_ONLY` commits, lower CPU, memory or power, and a smaller footprint are all **not measured** ([`wp5-proposal.md`](wp5-proposal.md) §6.4; read 2026-11-29). The only comparison is a host cross-check on a fake kernel model (host only, 2026-11-28, [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md)). It also lists cases that go the other way, for example a frame where the engine stopped with `LimitExceeded` and libliftoff answered ([`wp5-proposal.md`](wp5-proposal.md) §6.2). A board-backed comparison is only planned ([`wp5-04-crosscheck-plan.md`](wp5-04-crosscheck-plan.md), a plan written 2026-11-28, no result).

### Q5. Why Rust?

The repository records what the choice gives, not a comparison with C. `composition-core` is `no_std`, has no dependencies and builds for `thumbv7em-none-eabihf`; every crate except `composition-ffi` forbids `unsafe` ([`../CONTRIBUTING.md`](../CONTRIBUTING.md), read from source 2026-11-29; build jobs in [`ci.md`](ci.md), read from source 2026-11-28). That fits the SoW's MCU targets (inferred). No document measures a defect rate, build effort or review effort against a C implementation (**not measured**). For a C project the Rust source is not a practical patch, which is why the proposal offers a C header and separate library (Q2).

## Interface and licence

### Q6. What is the C ABI, and do you promise it is stable?

The ABI is one hand-written header, [`composition_engine.h`](../crates/composition-ffi/include/composition_engine.h), with layout checks at start-up: `ce_abi_check` and, for the advise structs, `ce_abi_check_advise` with `CE_ABI_CHECK_ADVISE()` (read from source, 2026-11-28). The header and `crates/composition-ffi/src/lib.rs` must change in the same commit ([`../CONTRIBUTING.md`](../CONTRIBUTING.md), read 2026-11-29). **No stability or versioning promise is written anywhere in the repository**, and none is made here. How the advise structs are versioned is a choice the implementation took and the owner may revisit (open (owner), [`wp5-03-decisions.md`](wp5-03-decisions.md) item 7; [`wp5-proposal.md`](wp5-proposal.md) D5). No external consumer of the header is recorded.

### Q7. Under which licence?

The repository is Apache-2.0. libliftoff and Weston are MIT ([`third-party-licences.md`](third-party-licences.md) §3.4, §3.5, read from source 2026-11-28; summary in [`wp5-proposal.md`](wp5-proposal.md) §2). Code can go into an MIT project only if its copyright holders offer it under MIT; a separate Apache-2.0 library linked into an MIT program is not a conflict (inferred, not legal advice). The choice between Apache-2.0, MIT or a dual licence, and the naming of the copyright holder (`NOTICE` has a placeholder today), are open (owner): D1 and D2 in [`wp5-proposal.md`](wp5-proposal.md) §7, options in [`wp5-licence-options.md`](wp5-licence-options.md).

### Q8. Who signs off the patches? Weston wants a DCO and limits AI contributions.

Most commits in this repository are written with an AI coding assistant (486 of 622 name it as co-author, read from source 2026-11-28, [`wp5-proposal.md`](wp5-proposal.md) §3.4). Weston requires a human `Signed-off-by` and its `LLM-USAGE.md` bars AI agents from adding one or from opening issues and merge requests (read from source 2026-11-28 at `c8d00e2`, [`upstream-contribution-policy-read.md`](upstream-contribution-policy-read.md)). So no commit of this repository can be sent as it is. A human would write or take over each change, review it and sign it off. Who that human is, and whether this repository adopts a DCO, is open (owner): D3. [`../CONTRIBUTING.md`](../CONTRIBUTING.md) has no sign-off text today. AGL's own rules were read only partly ([`agl-contribution-policy-read.md`](agl-contribution-policy-read.md), 2026-11-28).

## Data and evidence

### Q9. How is `DriverProfile` data kept current?

There is no process. A profile is a function that adds limits that KMS does not show, such as shared fetch units and scalers, to the capabilities that a probe found ([`driver-profile-table.md`](driver-profile-table.md), read from source 2026-11-28; the table is regenerated by running its example). The `Imx95Dpu` values are read from the vendor driver source and are **not measured** on the board ([`platform-capabilities.md`](platform-capabilities.md); [`m1-imx95-report.md`](m1-imx95-report.md), Condition 2, 2026-11-28). The plane topology of that board was observed 2026-11-28. Whether a per-driver table is offered at all, or stays project-local, is open (owner): D4, [`wp5-09-profile-options.md`](wp5-09-profile-options.md). No one has committed to keep it current for future kernels.

### Q10. What was measured on hardware?

On the Verdin iMX95, in runs of 2026-11-27 ([`m1-imx95-report.md`](m1-imx95-report.md), observed 2026-11-27): a `rotate` run of 3000 frames with 0 dropped frames and releases in order; 16 accepted and 4 refused frames in the planner with named reasons; `Engine::validate` with `TEST_ONLY` at a median of 135 to 142 µs; submit to latched at a median of about 11.2 ms. Planner cost alone, bandwidth, power, input-to-photon latency and the CPU and memory of `drm-lease-manager` are **not measured** (same report, "Condition 7 fields"). Other boards have observation files under `docs/platform-capabilities.md`; none is a compositor trial. Nothing was measured on any board for `advise` itself (**not measured**; host figures only, [`advise-host-metrics.md`](advise-host-metrics.md), observed on host 2026-11-28, not a hardware result).

### Q11. Does the planner agree with libliftoff?

On a host model, mostly. For the `fill`, `zperm`, `fmt`, `tie` and `alpha0` input families the two agree, and every difference falls into an expected class or into lead L-1 (host only, 2026-11-28, [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md)). That harness uses a fake kernel model, so it says nothing about a real driver. On the observed i.MX95 plane set the engine accepted frames that libliftoff refused; they rest on restacking plane zpos in one atomic commit, which no board has confirmed ([`wp5-proposal.md`](wp5-proposal.md) §6.2). Whether to rely on that is open (owner): D8. Keeping L-1's strict opaque-blend rule is also open (owner): D7.

## Footprint, tests and maintenance

### Q12. What are the dependency and `no_std` footprint, and the Rust version needed?

`composition-core` has no `[dependencies]` section and is `no_std` (read from source, 2026-11-29, `crates/composition-core/Cargo.toml`). CI builds it, and the engine static library without `std`, for `thumbv7em-none-eabihf`, and links freestanding images for Cortex-M7 and Cortex-R5 (read from source 2026-11-28, [`ci.md`](ci.md)); nothing runs in that job. `scripts/core-size.sh` prints section sizes of those builds, host cross-build sizes and not a board result. This page quotes no size figure, because none is recorded in the documents it read. The declared minimum Rust version is 1.83; the offered crates (`composition-core`, `composition-ffi`, the staticlib) build and test on 1.83.0 (host only, 2026-11-29, [`wp5-msrv-offered.md`](wp5-msrv-offered.md)). Crates that link the Linux DRM route use external crates; their licences are listed in [`third-party-licences.md`](third-party-licences.md) (read from source 2026-11-28).

### Q13. How is it tested?

Host unit tests, fake-backend property and fuzz tests, C tests compiled against the header, and, for `advise`, tests for equivalence with the planner, minimality, determinism and a layout pin ([`testing.md`](testing.md); [`wp5-03-decisions.md`](wp5-03-decisions.md) §0, read from source 2026-11-28, names the files and says the brief did not re-run them). CI runs fmt, clippy with `-D warnings`, `cargo test --workspace`, the two `thumbv7em` builds, an aarch64 cross-build and a minimum-version job ([`ci.md`](ci.md), read from source 2026-11-28). A green CI run shows the host and compile-only results. It says nothing about hardware (`ci.md`). The hardware scenarios are documented in [`testing.md`](testing.md) with their own gaps.

### Q14. Who maintains it, and for how long?

Not stated, and no commitment is made here. `NOTICE` names "The hwlayer-manager contributors" and no legal entity ([`third-party-licences.md`](third-party-licences.md) §1, read from source 2026-11-28; [`wp5-licence-options.md`](wp5-licence-options.md) §2.1). Who would answer upstream questions, follow kernel and compositor changes, and keep profile data current is open (owner): D2 and D3 in [`wp5-proposal.md`](wp5-proposal.md) §7. A reviewer should not assume more than the SoW's own statement of no guarantee.

## Weston, AGL and the compositor side

### Q15. Does Weston need a change to use this?

Not for the standalone leased output. On the Verdin iMX95 the engine ran on a lease from AGL `drm-lease-manager` at `68c48758c46d` with no Weston fork; Weston was stopped during every run (observed 2026-11-27, [`m1-imx95-report.md`](m1-imx95-report.md), Condition 6). On `main` `c8d00e2` Weston has no lease code and no hook where `advise` could be consulted (recorded, [`weston-release-read.md`](weston-release-read.md), read from source 2026-11-28). A hook in the DRM backend would be a patch that nobody has written, and its benefit is **not measured**. Whether to write an RFC at all is open (owner): D9, D6.

### Q16. Does a compositor work next to `drm-lease-manager`?

One observation on a reTerminal CM4, 2026-11-28 ([`docs/platform-capabilities.md` (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal)): a compositor and the lease manager cannot both hold DRM master of the same card, so side by side failed. Two lease clients on two connectors ran at the same time, but the second one was the test harness, not a compositor. The compositor on that image is not a lease client of `drm-lease-manager`, so the route that would work is a compositor that is itself a lease client (inferred in that file). No result exists for Weston or for the i.MX95 (**not measured**, open issue WP5-07 in [`open-issues.md`](open-issues.md)).

### Q17. Which Weston is on the target board?

The board image's Weston reported version 12.0.4 (observed 2026-11-27, [`m1-imx95-report.md`](m1-imx95-report.md), "Condition 7 fields"). Whether that build has lease support is open issue WP5-01 ([`open-issues.md`](open-issues.md)), and the proposal says so ([`wp5-proposal.md`](wp5-proposal.md) §8). The AGL Weston lease patches target 13.0.x and carry `Upstream-Status: Pending` (recorded, [`weston-imx-lease.md`](weston-imx-lease.md), read from source 2026-11-28). The NXP `weston-imx` tags 12.0.5, 14.0.2 and 15.0.1 have no lease code (same document).

### Q18. Can a compositor with a stateful policy use `advise` today?

Not as a finished feature. The stateless forms exist; the engine form `Engine::advise` (with state between frames, to avoid plane flapping) is a design note only, with no code ([`engine-advise-stateful-design.md`](engine-advise-stateful-design.md), proposal, inferred, 2026-11-28). The stateless planner is deterministic and keeps nothing between calls ([`advisory-planner-design.md`](advisory-planner-design.md), read from source 2026-11-28). Whether to build the engine form is open (owner): [`wp5-03-decisions.md`](wp5-03-decisions.md) item 6 and D6. Whether any compositor accepts the advice is **not measured**.

## What this page does not do

- It promises no acceptance by libliftoff, Weston or AGL, and no maintenance.
- It decides no owner question. D1 to D9 stay open in [`wp5-proposal.md`](wp5-proposal.md) §7; the open decisions are collected in [`wp5-owner-checklist.md`](wp5-owner-checklist.md).
- It adds no measurement. Where the repository has none, the answer says **not measured**.
- Licence statements are inferred, not legal advice.
