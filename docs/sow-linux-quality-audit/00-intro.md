# SoW §4 and §10 coverage audit: Linux / AGL backend, quality, CI and instrumentation

This is a requirement-by-requirement audit of `SoW.md` §4 "Linux / AGL backend" and §10 "Quality, CI and instrumentation". Each requirement gets one row that says where the repository meets it, how far, how that was learned, and which open issue or plan covers any gap. The audit adds no measurement of its own. Every status comes from a file, a test or a document of this repository, and that source is named in the row.

## Scope

Covered:

- §4.1 DRM Lease integration, bullets 1 to 6, and the §4.1 "Important" paragraph (the engine owns the whole leased output; producers send buffers and do not commit the CRTC themselves).
- §4.2 Weston coexistence: the standalone leased-output mode, the Weston-owned output mode, and the statement that an elementary producer harness suffices for Milestone 1.
- §10 bullets 1 to 6 (unit tests, fake-backend property and fuzz tests, hardware integration tests, structured traces, image and camera verification, performance metrics with one sub-row per metric), plus a CI sub-row.

Excluded, because they are later audits:

- §5 Zephyr / MCU backend (5.1 to 5.4).
- §1 objectives.

## Method

There is one row per requirement, in a table with these columns:

| Row ID | Requirement | Where met | Status | Tag | Gap |
| --- | --- | --- | --- | --- | --- |

- **Row ID**: the SoW section and bullet, for example `4.1-3`, `4.2-2`, `10-6` or `10-CI`. Sub-rows add a suffix.
- **Requirement**: the SoW text, shortened.
- **Where met**: file and symbol, or test name, as a path that exists in the working tree.
- **Status**, exactly one of:
  - `met on host`: met by code and tests that run on a development host, in CI or on vkms (a virtual kernel driver). No board evidence.
  - `met on board`: met, and an existing document records the board result. The row must cite that document and its observed date.
  - `partial`: part of the requirement is met; the Gap column says what is not.
  - `not met`: nothing in the repository meets it yet.
  - `out of scope by design`: the SoW itself or a recorded decision excludes it.
- **Tag**, how the evidence was obtained, as `platform-capabilities.md` uses them:
  - `observed <YYYY-MM-DD>` (for example 2026-11-28): a dated measurement on a real board.
  - `read from source <pin>`: read from driver, library or tool source at a pinned commit or tag. Not run.
  - `inferred`: a conclusion drawn from the evidence, not stated by it.
  - `not measured`: no measurement exists. Every timing, latency, power or bandwidth claim without a dated measurement carries this tag.
- **Gap**: an open-issues row ID (for example `X-02` or `WP5-07`, see `open-issues.md`) or `plan <n>` for every `partial` and `not met` row, so a gap is not tracked twice. Rows that need no follow-up hold `-`.

Rule: no hardware claim comes from host, CI or vkms runs. A row backed only by those is `met on host` at most, and its tag is never an observed date.

## Related audits

Sibling audits cover other SoW sections. Rows that overlap them point to them instead of repeating their content.

- Plan 476 audits SoW §6 and §7. Its output file is not in the tree at the time of writing.
- Plan 477 audits SoW §11 and §13. Its output file is not in the tree at the time of writing.
- Plan 481 audits SoW §2, §3 and §12. Its output file is not in the tree at the time of writing.

Related documents: [SoW traceability](../sow-traceability.md), [platform capabilities](../platform-capabilities.md), [open issues](../open-issues.md).
