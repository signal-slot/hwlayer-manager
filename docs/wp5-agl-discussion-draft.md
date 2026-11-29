# WP5: draft of an AGL discussion post on meta-agl-drm-lease

**UNSENT DRAFT for the owner. Not sent, no upstream acceptance is implied or promised.**
Date: 2026-11-29. Nobody sends this file; the owner decides whether, where and by whom.

## Draft post (about 30 lines)

Subject: Question: would a lease-route example or test harness be of interest?

Hello AGL community,

We are an open-source project that builds a small hardware-layer composition
engine in Rust, with a C ABI. We are not part of AGL. <TBD: project name and
link, owner to choose what to disclose>.

What we built: an advisory planner, `composition_core::advise` (Rust) and
`ce_advise` (C). Given a capability snapshot and a set of layers it reports
which layers could go on which planes and why a layer is blocked. It does not
commit a frame. We also have a standalone output route that takes a lease fd
from `drm-lease-manager` (via `libdlmclient`, `dlm_get_lease`) and drives
only the leased objects, plus a small test harness for that route.
<TBD: what the AGL-side form would be, e.g. a recipe, an example, a test>.

Our question: would an example or test harness for the lease route be of
interest to the `meta-agl-drm-lease` maintainers, and if so, where would AGL
want it (in the layer, in `drm-lease-manager`, or in the documentation)?

What we are not asking: we are not asking for a review of the planner,
for changes to `drm-lease-manager` or the Weston lease patches, or for any
commitment. We make no performance claim; any advantage over other planners
is not measured. We have not tested on an AGL image <TBD: confirm at send time>.

Thank you,
<TBD: sender>

## Owner must decide before sending

- Licence: Apache-2.0 (this repository) or MIT. AGL's own docs name MIT for layer metadata and Apache-2.0 for AGL-developed source (see the policy read). Not decided here.
- DCO: any patch needs a `Signed-off-by` from a human who certifies it; AI agents must not add one. Not decided here.
- AI-assistance disclosure: the AGL page asks for an `Assisted-by: AGENT_NAME:MODEL_VERSION` tag; whether this project's `Co-Authored-By` trailers are acceptable to AGL is not stated by the source.
- Channel: the `agl-dev-community` list is named as maintainer address in the layer README, and Gerrit is for patches; the choice is open. <TBD: confirm the list is the right place for a question>.
- Sender: who sends it and with which account. <TBD: sender>.
- The open planner items of `advisory-planner-design.md` §6 are still the owner's to revisit.
- Open decisions are meant to be collected in `docs/wp5-owner-checklist.md` (not on this branch when this draft was written; link it once merged).

## Sources

- [agl-weston-version-source.md](agl-weston-version-source.md): `meta-agl-drm-lease` is a directory in `meta-agl`; branches and pins. read from source (2026-11-28)
- [agl-contribution-policy-read.md](agl-contribution-policy-read.md): Gerrit, sign-off, `Assisted-by`, licences, layer README addresses. read from source (2026-11-28)
- [dlm-client-api-source.md](dlm-client-api-source.md): `libdlmclient` API at the pinned commit. read from source (2026-11-28)
- [advisory-planner-design.md](advisory-planner-design.md): `advise` and `ce_advise` status; stateless forms only. read from source (2026-11-28)
- [weston-imx-lease.md](weston-imx-lease.md): AGL Weston lease patches carry `Upstream-Status: Pending`. read from source (2026-11-28)
- [wp5-proposal.md](wp5-proposal.md): the wider WP5 proposal this draft belongs to. read from source (2026-11-28)
