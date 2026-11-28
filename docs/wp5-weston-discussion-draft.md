# UNSENT DRAFT: Weston issue on an optional advisory plane-assignment input

Date: 2026-11-29. Desk work. Nothing was run or measured for this page, no board was touched, and **nothing has been sent to Weston or anyone else.**

**Status: unsent draft. The owner decides whether it is sent at all.**

Read this before using the text below:

- freedesktop.org projects require a **human DCO sign-off** (`Signed-off-by`, Developer's Certificate of Origin 1.1). AI agents must not add one. Weston's `LLM-USAGE.md` also bars AI agents from creating, editing or closing issues and from posting comments or merge requests. Prose written by an AI agent must not be forwarded upstream unless it is concise and fully reviewed and copyedited by a human first. Source: [`wp5-proposal.md`](wp5-proposal.md) §3.1, read from source (2026-11-28) at Weston `main` `c8d00e2`. A human should re-read those files at the then-current `main` before any contact.
- This page was drafted by an AI assistant. **The owner must rewrite the text, or take full responsibility for it, before any of it is sent.** The draft is a starting point for the owner's own wording, not a finished message.
- The sender, the account and the wording are the owner's choice. This page names no sender.
- **No upstream acceptance is promised or implied**, by this page or by the text in section 2.

## Tags

- **observed &lt;date&gt;**: seen on a board on that date (for example 2026-11-27), as recorded in the named document. This page adds no observation.
- **read from source (&lt;date&gt;)**: read in a named file at a named commit or tag. "(this repo)" is this repository on 2026-11-29.
- **recorded (&lt;doc&gt;)**: written by an earlier item in the named document and not re-read here.
- **inferred**: a conclusion from the tagged rows.
- **host only**: run on a development host. Not a hardware result.
- **not measured**: no document records a figure.

Notes to the owner (section 1) and the draft body (section 2) follow these tags. The draft body is written so that every sentence can stay or go without the others breaking.

## 1. Notes to the owner (not part of the issue text)

1. **Weston has no hook for this today.** Weston 12.0.5 and 16.0.2 have no point where an external planner could be consulted. The only plane-assignment entry point is `weston_output::assign_planes`, built on private backend state, and neither release can refuse a frame (recorded ([`weston-release-read.md`](weston-release-read.md) §1, §7), read from source 2026-11-28). So the question below is a design question. It is not a request to review code.
2. **Evidence that Weston gains anything: none.** Every advantage in section 2 is **not measured**. The proposal ranks the Weston RFC last because of this ([`wp5-proposal.md`](wp5-proposal.md) D9: "Weston RFC (no evidence of benefit)").
3. **Licence.** This repository is Apache-2.0. Weston is MIT and its review list asks for "the same MIT licence the project generally uses". Its "Increasing requirements" rules limit new dependencies of the DRM backend (read from source (2026-11-28), [`wp5-proposal.md`](wp5-proposal.md) §3.1, §5.3). Offering any code to Weston needs the owner's decisions D1 (licence) and D2 (named copyright holder). Without them, the draft stays a question and must not offer code. Not legal advice.
4. **Version.** The board image's Weston reports 12.0.4 (observed 2026-11-27, [`m1-imx95-report.md`](m1-imx95-report.md), "Condition 7 fields"). Whether lease support is built into it is open (open issue WP5-01). Upstream Weston has no lease code at `main` `c8d00e2`, nor at tags `16.0.2` and `12.0.5` (recorded, [`weston-release-read.md`](weston-release-read.md) row R1). The draft does not need the image's version. Do not cite it as a reason to ask.
5. **Nothing here depends on the lease route.** The leased-output route (SoW §4.2 mode 1) needs no Weston change (observed 2026-11-27, [`m1-imx95-report.md`](m1-imx95-report.md), Condition 6). The issue is only about mode 2, a Weston-owned output.
6. **Sign-off.** Before any merge request, the owner adopts a DCO policy (D3 in [`wp5-proposal.md`](wp5-proposal.md) §7). [`../CONTRIBUTING.md`](../CONTRIBUTING.md) has no sign-off text today (read from source (2026-11-29, this repo)).
7. **Check the facts again.** If Weston `main` has moved, section 2's statements about the backend may be out of date (this page read Weston at `main` `c8d00e2` and tags `12.0.5` and `16.0.2` only).

## 2. Draft body (for the owner to rewrite)

**Title (draft):** Question: would an optional advisory plane-assignment input in the DRM backend be of interest?

**Body (draft):**

> I would like to ask whether Weston maintainers would want an optional, advisory input to plane assignment in the DRM backend. This is a question. I am not proposing a patch, and I have no patch to attach.
>
> **Why I am asking.** As far as I can read, plane assignment in 12.0.5 and 16.0.2 goes through `weston_output::assign_planes` and the DRM backend's own per-view trial and error against atomic `TEST_ONLY` commits. There is no point where an external component could suggest an assignment, and no way for it to say why a view was kept on the renderer. I would like to know whether that is a gap Weston wants filled, or whether it is out of scope.
>
> **What exists on my side.** A separate project, not part of Weston, has a small advisory planner:
>
> - `composition_core::advise` in Rust, and the same as a C ABI, `ce_advise`. For one frame it returns which layers go on which planes, which contiguous run must be composed into one buffer, and a typed blocker per layer that stays composed (for example `Scaling`, `Format`, `Transform`, `Budget`). It never commits, keeps no state between calls and is deterministic. It takes the caller's capability data and an optional callback, for example a `TEST_ONLY` commit. Nothing allocates. Source: read from source (2026-11-28, this repo), [`wp5-proposal.md`](wp5-proposal.md) §1 (O1, O2). Status: host tests only. No compositor has called it (recorded, [`advisory-planner-design.md`](advisory-planner-design.md) §7).
> - `DriverProfile` data: shared hardware such as fetch units and scalers, modelled as resource groups with a capacity, so that a plane set can be judged before the kernel is asked. One profile exists, for the i.MX95 DPU. Its topology was observed on 2026-11-28 ([`platform-capabilities.md`](platform-capabilities.md)). Its capacity values are read from the driver source and **not measured**, because KMS does not expose them.
> - A host cross-check against libliftoff `c4226a7` on a fake kernel model, 2026-11-28 (**host only**, [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md)). The two planners agree on the `fill`, `zperm`, `fmt`, `tie` and `alpha0` families of every swept input. Every difference falls into an expected class, or is one lead (L-1: libliftoff skips a plane property when the layer's value is 0). With shared hardware modelled, no input has a frame that only libliftoff places. The same report lists cases that count the other way: the planner stopped at its search limit on one input where libliftoff answered, and libliftoff placed one frame with disjoint overlays that the planner refused for stacking order. None of this is a result on a board or inside Weston.
>
> **What I do not know.** All of the following are **not measured**:
>
> - that an advisory input would give Weston more views on planes than its current walk, on any hardware;
> - that it would save `TEST_ONLY` commits, or lower planning time, CPU, memory or power;
> - that Weston gains anything from typed refusal reasons beyond a debugging aid;
> - how it behaves inside Weston at all. Nobody has built a hook.
>
> **Obstacles I already see**, from reading 12.0.5 and 16.0.2 (inferred, [`weston-release-read.md`](weston-release-read.md) §7):
>
> - the planner composes one contiguous run at its own place in the stack, whereas Weston's renderer buffer sits on the primary plane at the lowest zpos;
> - 12.0.5 cannot place any plane below the renderer buffer, and 16.0.2 can only with opaque underlays;
> - Weston must never refuse a frame, so any hook would have to fall back to Weston's own walk whenever the advisory input reports a budget or backend blocker;
> - Weston's review rules ask for MIT code and limit new dependencies of the DRM backend, so an external Apache-2.0 library there may not be acceptable. I have not decided how, or whether, I could offer code.
>
> **The question.** Would maintainers want an optional advisory input of this kind in the DRM backend at all? If yes, what shape would be acceptable: a build-time option, a plugin point, or a small internal interface that Weston's own code could also use? If no, a short reason would help me to stop. Any guidance on the preferred form of a first step would be welcome.
>
> I am not asking for a review, a commitment or a promise of inclusion.

## 3. What the draft does not claim

- No measured advantage over Weston's current walk, or over libliftoff (every advantage is **not measured**, as in [`wp5-proposal.md`](wp5-proposal.md) §6.4).
- No result inside Weston, on any board, or on the lease route (open issues WP5-01 and WP5-07).
- No upstream acceptance, and no contact with any upstream.
- No statement about Weston later than `main` `c8d00e2` and tags `12.0.5` and `16.0.2`.
- Licence fit is inferred, not legal advice.

## 4. Sources

- [`wp5-proposal.md`](wp5-proposal.md) §1, §3.1, §5, §6, §7
- [`weston-release-read.md`](weston-release-read.md), [`weston-imx-lease.md`](weston-imx-lease.md)
- [`advisory-planner-design.md`](advisory-planner-design.md), [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md)
- [`m1-imx95-report.md`](m1-imx95-report.md), [`platform-capabilities.md`](platform-capabilities.md)
- [`../CONTRIBUTING.md`](../CONTRIBUTING.md)
