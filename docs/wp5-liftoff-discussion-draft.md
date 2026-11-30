# Draft: a discussion post to libliftoff (WP5)

**UNSENT DRAFT for the owner. Not sent, no upstream acceptance is implied or promised.** Date: 2026-11-29. Nobody has posted, mailed or filed this text anywhere. It is not a result of the SoW and promises nothing; the owner may discard it.

Tags as in [`platform-capabilities.md`](platform-capabilities.md): **observed**, **read from source**, **inferred**, **not measured**. Facts missing from the repository are `<TBD: ...>`.

## Draft post text

Title: `<TBD: owner picks title and venue; libliftoff's contribution route is not read, see libliftoff-licence-source.md>`

> **Who we are.** An open-source project building a hardware-layer (KMS plane) manager in Rust, with a small C API. `<TBD: owner adds an affiliation line, or none>`
>
> **What we built.** An advisory planner: `composition_core::advise` (Rust) and `ce_advise` (C ABI). Given a scene's layers and the plane capabilities, it reports per layer "plane" or "compose" with a reason, and commits nothing. Per-driver capability data is a `DriverProfile`, for drivers whose limits KMS does not expose as properties.
>
> **What the existing cross-check shows.** We ran libliftoff at `c4226a7` and our planner on the same frames on one Linux build host, against a fake libdrm answered by a Rust model (report of 2026-11-28; no board, no hardware claim). Inputs: a synthetic i.MX95 stream, probe dumps of two boards' topologies (recorded 2026-11-28) and hand-written topologies. With the full model (driver limits included) the report lists no libliftoff-only frame in any of the swept inputs, and a few core-only ones (1 of 432 on the synthetic stream; 8 of 570 on the hand-written RK3588 topology), classed as expected differences, plus one open lead (L-1, blend). With the structural model, which lacks driver limits, libliftoff accepted frames we refused (72 of 432 on the synthetic stream), all classed as scaling or source-size limits. These counts describe how two planners treat recorded or synthetic input. They do not say which is better.
>
> **Question.** Would libliftoff be interested in (a) per-driver capability/limit data, or (b) an advisory hook that reports why a layer was not placed? If so, in what form: data file, patch, separate library, or neither? `<TBD: form the owner prefers>`
>
> **What we are not asking.** No merge commitment, no review of our code now, no change to libliftoff's API or default behaviour. We make no speed or quality claim over libliftoff (not measured).

## Performance statements

- Any advantage over libliftoff in speed, allocation cost or placement quality: **not measured**. The cross-check compares outcomes, not time.
- Host-only figure, not in the post text: `advise` alone with an accept-all check, 2 to 8 layers, medians about 1.5 us to 225 us, p99 up to about 378 us; one machine, no pinning, observed 2026-11-28 ([`advise-host-metrics.md`](advise-host-metrics.md)). No libliftoff on the same scenes, no board, no real `TEST_ONLY` check.

## Owner must decide before sending

- **Licence.** This repository is Apache-2.0 (read from source, 2026-11-28, as recorded in [`wp5-proposal.md`](wp5-proposal.md)). libliftoff is MIT: read from source (2026-11-29) in the LICENSE text, the meson `license:` field and the README at the default-branch tip (`c4226a7`), per [`libliftoff-licence-source.md`](libliftoff-licence-source.md). The same at the `v0.5.0` tag (`8b08dc1c14fd`) is not read. Whether to offer under Apache-2.0 or MIT is the owner's call; this draft decides nothing.
- **Human sign-off.** Who certifies any contribution and whether the project requires it: `<TBD: libliftoff contribution rules not read in the cited docs>`. The text was written with AI assistance.
- **AI-assistance disclosure.** Whether, where and in what words: `<TBD: owner's wording>`.
- **Who sends it.** Sender, account and venue: `<TBD: owner>`. Check the figures against the repository tip first; the report is dated 2026-11-28.
- Owner checklist: [`wp5-owner-checklist.md`](wp5-owner-checklist.md) collects the open owner decisions.

## Sources

- [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md): host run, libliftoff `c4226a7`, 2026-11-28; dumps observed 2026-11-28 or synthetic; no board.
- [`libliftoff-crosscheck.md`](libliftoff-crosscheck.md): design, proposal status, 2026-11-28.
- [`libliftoff-licence-source.md`](libliftoff-licence-source.md): licence read from a clone at the default-branch tip, 2026-11-29; `v0.5.0` tag files not read.
- [`advisory-planner-design.md`](advisory-planner-design.md): API and decisions (§6, owner may revisit), read from source at `03fda2d`.
- [`advise-host-metrics.md`](advise-host-metrics.md): observed on host, 2026-11-28, not a comparison with libliftoff.
- [`wp5-09-profile-options.md`](wp5-09-profile-options.md): DriverProfile recommendation, not a decision, 2026-11-28.
- [`wp5-proposal.md`](wp5-proposal.md): licence table, 2026-11-28.
