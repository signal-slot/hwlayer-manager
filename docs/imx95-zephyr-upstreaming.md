# i.MX95 M7 under Zephyr: what could go upstream, and how

Date: 2026-11-28. Desk note for the M2 plan. Written from the repository tip
and from Zephyr's contribution pages. **Nothing was built, run or measured, no
board was accessed, and nothing was sent to anyone.** This is not legal advice
and not a promise that upstream would accept anything.

Tags on every fact:

- **read from source**: read in the file named, at the pin in §1, or in this
  repository's tip (the path is given).
- **inferred**: my deduction from what was read; no source says it.
- **not read**: a source that would settle it was not read.

## 1. Pins

| Id | Source | Pin | What was read |
|---|---|---|---|
| ZC | Zephyr contribution pages, `https://github.com/zephyrproject-rtos/zephyr` | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`. The tag is what `scripts/prepare-zephyr.sh` fetches (`ZEPHYR_TAG=v4.5.0`); the commit is the one `docs/am62p-zephyr-upstream-source.md` records for that tag, and the GitHub API returned the same commit for `v4.5.0` on 2026-11-28 (read from source) | Raw files at `https://raw.githubusercontent.com/zephyrproject-rtos/zephyr/41d10b59730406bbab4ca9f1fbbe9e96aafb4966/`: `doc/contribute/guidelines.rst`, `doc/contribute/proposals_and_rfcs.rst`, `doc/contribute/style/devicetree.rst`, `doc/contribute/coding_guidelines/index.rst` (its first part only), `doc/hardware/porting/board_porting.rst`. Fetched 2026-11-28 through a fetch tool, **not** a clone; the tool's summary of the later part of the coding-guidelines page is not relied on |
| ZD | Zephyr driver pin of the DPU study | `main` commit `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7` (2026-11-27) | Not re-read here. DPU facts are taken from `docs/imx95-m7-dpu-driver.md` and `docs/imx95-m7-overlay-design.md`, which pin it |
| UP | `docs/upstream-contribution-policy-read.md` | read 2026-11-28 in that note; Weston `c8d00e2a1dbc98f4a8fb6473a4b485ffce409f3a`, libliftoff `c4226a79b7a52f59bb51789b1eda112658609125` | Weston and libliftoff only. **It does not cover Zephyr**; it is used here for the repository's own sign-off and AI stance, and for the licence-holder question (W5-07) |
| TIP | This repository, commit `67c1cb673bc7597d8334e266ed1c16f1b452459f` | the tip this item started from | `git ls-files` and the files named below |

Pin mismatch to keep in mind: the contribution rules were read at `v4.5.0`; the
driver facts come from `main` of 2026-11-27 (ZD). An upstream pull request
targets `main` (ZC `guidelines.rst`: "Create a topic branch off `main`"), so the
rules must be re-read at submission time (inferred).

Not read: `MAINTAINERS.yml`, `dts/bindings/vendor-prefixes.txt`, the Zephyr
`CODEOWNERS`, the Zephyr `LICENSE` file text, the current `main` of
`doc/contribute/`. Rows that depend on them say *not read*.

## 2. What Zephyr's pages require (ZC)

All read from source (ZC, 2026-11-28) unless marked.

| Topic | Rule | File |
|---|---|---|
| Licence | Zephyr uses Apache-2.0. Code under other licences "needs to be fully understood in context and approved by the Zephyr governing board" | `guidelines.rst` "Licensing" |
| File header | `SPDX-License-Identifier: Apache-2.0`; the recommended copyright line is `SPDX-FileCopyrightText: Copyright The Zephyr Project Contributors`; both at the top in the file's comment syntax. An author of substantial original work may add a line for themselves or their organisation | `guidelines.rst` "Copyright and License Notices" |
| Imported or third-party files | Commit message carries `Origin:`, `License:`, `URL:`, `commit:`, `Purpose:`; `Origin: Original` is assumed if absent | `guidelines.rst` "Identifying Contribution Origin" |
| DCO | `Signed-off-by:` with a legal name and a real email that matches the commit author; "pseudonyms, hacker handles, and the names of groups are not allowed"; CI fails on a mismatch; "Your commit will be rejected without this line" | `guidelines.rst` |
| AI tools | "AI agents **must not** add `Signed-off-by` tags. Only humans can legally certify the DCO." The human reviews all AI-generated code, ensures licensing compliance, adds their own sign-off and takes full responsibility. Contributions should carry `Assisted-by: [Agent Name]:[Model Version] [Tool1] [Tool2]` | `guidelines.rst` "AI Coding Assistants" |
| Commit message | `[area]: [summary]`, title one line and under 72 characters, blank line, non-empty body (an empty body fails CI), body lines usually 75 characters or less; the body says what, why, assumptions and how you know it works; `Link:` for datasheets | `guidelines.rst` "Commit Message Guidelines" |
| Review and CI | Small controlled changes; a bot assigns reviewers from the repository's maintainers file; CI must be green ("All checks have passed") before merge; run `./scripts/ci/check_compliance.py -c <commit range>` locally; twister builds run in CI | `guidelines.rst` |
| Drivers for bus devices | Should use the Zephyr bus APIs (SPI, I2C) where possible | `guidelines.rst` |
| RFC | An RFC issue is recommended for new API surface or changes to stable APIs. It is **not** needed for "Addition of new boards, SoCs or drivers to existing subsystems" | `proposals_and_rfcs.rst` |
| Code style | Linux kernel style with 8-column tabs; the contributed code follows the coding-guidelines subset of MISRA-C 2012 ("all new code should comply"), e.g. no dynamic allocation | `guidelines.rst`; `coding_guidelines/index.rst` |
| DTS style | Tabs, Linux DTS style, dashes in node and property names, underscores in labels | `style/devicetree.rst` |
| New board layout | `boards/<VENDOR>/<board>/`; `<VENDOR>` must be a prefix from `dts/bindings/vendor-prefixes.txt` if the vendor is listed (else `others`); mandatory `board.yml`, `<board>_<qualifiers>.dts`, `Kconfig.<board>`; `Kconfig.<board>` must not select anything outside the board and SoC trees; `doc/index.rst` and an image only if contributing upstream, from `doc/templates/board.tmpl` | `board_porting.rst` |
| New board testing | Every board target must pass the minimum suite `samples/philosophers` and `tests/kernel` (`west twister -p <board> -T samples/philosophers -T tests/kernel`). Recommendations that "are requirements for boards included with Zephyr": a working system clock and tick, `zephyr,console`, valuable on-board components enabled in devicetree, MPU enabled where possible | `board_porting.rst` |
| Not stated in the pages read | How a new vendor prefix is added; maintainer-entry rules; driver test rules (`tests/drivers`); whether a board must have run on hardware; whether a vendor must approve a board | not read / not found in the pages above |

## 3. Pieces, one by one

Status is taken from the tip (TIP) and says "exists" only for a path that
`git ls-files` lists at that commit.

### P1. Verdin iMX95 Cortex-M7 board

| Field | Value |
|---|---|
| Upstream target (inferred) | `boards/toradex/verdin_imx95/`, same file set as the tip's `tests/board/boards/toradex/verdin_imx95/` |
| Status on the tip | **Exists** out of tree: `board.yml`, `Kconfig.verdin_imx95`, `verdin_imx95_mimx9596_m7.dts`, `-pinctrl.dtsi`, `_defconfig`, `.yaml`, `board.cmake` under `tests/board/boards/toradex/verdin_imx95/` (read from source, TIP). Host build only, "not run on any board" (`tests/board/boards/README.md`, read from source, TIP). Build results are recorded there for the pinned main commit and for `v4.5.0` (read from source, TIP). Still open there: the Toradex SM configuration for the M7 console, whether the module's package equals `MIMX9596AVZXN`, and no rpmsg overlay |
| Prerequisites | (1) `toradex` in `vendor-prefixes.txt`: **not read**. (2) `doc/index.rst` and image: **do not exist** on the tip (the directory has no `doc/`, read from source, TIP). (3) The minimum suite `samples/philosophers` + `tests/kernel` on this target: **not run** (the tip records hello builds only); whether a TCM-only 256 KiB target passes it is unknown. (4) A working console: unresolved; the console pads are the EVK's and on the Verdin they are routed elsewhere (read from source, TIP: `tests/board/boards/README.md`), so a board whose console may be silent is a weak submission (inferred). (5) The SoM/carrier split: the file is the module's M7, Mallow carrier facts are not modelled (inferred). (6) A hardware run: no M7 image has run on the board (read from source, TIP: `docs/m2-status.md`) |
| Maintainers | Zephyr: reviewers are assigned by a bot from the maintainers file (ZC); the file was **not read**. Board vendor: Toradex. Nothing in ZC requires a vendor sign-off, and no Toradex statement was read; **a Toradex sign-off is a courtesy and a practical need, not a rule found** (inferred): Toradex owns the hardware, the SM configuration that decides what the M7 may use, and the board name |
| CI / tests | `.yaml` with `supported: uart` exists on the tip. Upstream CI builds boards through twister; no board-specific CI was read |
| Licence | Files carry `SPDX-License-Identifier: Apache-2.0` and no copyright line (read from source, TIP: `grep` of the directory found no copyright text). Matches `LICENSE` (Apache-2.0) and ZC (inferred as a match; the Zephyr `LICENSE` was not read). They are derived from NXP's `imx95_evk` files (read from source, TIP: `tests/board/boards/README.md`); whether upstream's copyright lines on those source files must be carried over was **not checked**, and they are not carried today |
| Dependence on other pieces | None for a console-only board; for the display it depends on P2/P3 |
| Difficulty (inferred) | Lowest of the set, but blocked by the board run and the console |

### P2. LDB / LVDS display bridge driver, binding and DT nodes

| Field | Value |
|---|---|
| Upstream target (inferred) | Driver under `drivers/display/` (the DPU driver's directory); binding `dts/bindings/display/nxp,imx95-ldb.yaml` (and optionally a display-mix CSR binding); disabled nodes in `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`; a `tests/drivers/build_all` entry. The design note names the binding as "L2" and leaves the code location open (`docs/imx95-m7-ldb-driver.md` §8, read from source, TIP); the paths here are my choice |
| Status on the tip | **Design only.** `docs/imx95-m7-ldb-driver.md` exists (read from source, TIP). The out-of-tree driver module `zephyr-drivers/imx95_ldb/` (with `samples/probe`) is now in the tip: host-built on Zephyr v4.5.0 on 2026-12-15 (host build, not run on any board; `docs/m2-status.md` M2-10 row, "Driver module: ... is in the tip, source-studied, never run"). No upstream Zephyr patch exists and nothing is claimed about behaviour |
| Prerequisites | Binding YAML with a channel child-binding (L2); register layer (L3), pixel link and CSR writes (L4), SCMI clock/power glue (L5); the DPU chaining (`nxp,dc`) and enable order, which the note says is **not known** (§5.3); the reference manual, which was **not read** (`docs/imx95-m7-ldb-driver.md` §1, §3); the SM permissions for `PD_DISPLAY` and the LDB PLLs, which gate everything; hardware bring-up (L10). An RFC is not required for a new driver in an existing subsystem (ZC `proposals_and_rfcs.rst`). A `tests/drivers` build test is the expected CI hook (inferred; the driver-test rules were not read) |
| Maintainers | Display subsystem and NXP i.MX95 areas: **not read** (maintainers file). The DSI precedent `dsi_nxp_dwc.c` and the `nxp,dc` property show a chaining shape for reviewers to compare (read from source, `docs/imx95-m7-ldb-driver.md` §9) |
| Licence | The code would be new files under Apache-2.0 with the SPDX line (ZC). The behaviour is derived from Linux (GPL-2.0) and NXP MCUX (BSD-3-Clause) sources that the note names as references. Re-implementing from their sequences without copying code is the intent, but copying text from a GPL driver into an Apache-2.0 file would not be allowed (inferred); the note says it mirrors "the sequence", and a review of provenance belongs in the commit's `Origin:` text (inferred). Licences of those sources: `docs/third-party-licences.md` (not re-read) |
| Dependence | P1 for the board overlay, P3 if the DPU driver must hook the bridge, and the SM verdict |
| Difficulty (inferred) | The design estimates 8-13 working days before board time, "inferred" and "not measured" (read from source, TIP, §8) |

### P3. DPU driver changes: VSYNC/latch events and non-blocking submit

| Field | Value |
|---|---|
| Upstream target | `drivers/display/display_socionext_dpu.c` (path from `docs/imx95-m7-dpu-driver.md` §1, read from source, ZD) and, if the binding changes, `dts/bindings/display/socionext,dpu.yaml` |
| Status on the tip | **No patch exists.** Only the study: the display API already has `supported_events`, `DISPLAY_EVENT_VSYNC`, `DISPLAY_EVENT_FRAME_DONE`, `display_register_event_cb()`, but the DPU driver implements none of it and its ISR records no timestamp (read from source, ZD, via `docs/imx95-m7-dpu-driver.md` §5). `display_write()` is synchronous (a one-slot semaphore with `K_FOREVER`, §8(a)4). The study proposes the changes as "inferred" only. `docs/imx95-m7-latch-measure.md` plans a timestamp hook "a driver patch or a downstream copy". `tests/board/imx95_m7_scanout/` exists on the tip, but a search of its `src/main.c` for "latch" or "timestamp" found nothing (read from source, TIP), so no latch hook is on the tip; `docs/m2-status.md` (M2-04 row) lists the separate latch-counting app `tests/board/imx95_m7_latch/` as in the tip, host-built 2026-12-15 on Zephyr v4.5.0 (host build, not run on any board) |
| Prerequisites | A measured latch result on the board first (M2-04): without a run, the event meaning (latch vs frame boundary vs panel VSYNC) is unconfirmed (read from source, ZD: which interrupt aligns to VSYNC "is not stated in the files read"). The `APP_DPU_DC` base discrepancy of the study (§5) must be settled. The change is behavioural for existing users of the driver (the stock synchronous path must stay); a test that works without hardware is unknown, because the DPU has no emulator (inferred). Adding event callbacks uses an existing API, so an RFC is not needed (inferred from ZC: no new API surface); a non-blocking submit changes `display_write` semantics, so it would need one, or a driver-specific call (inferred) |
| Maintainers | Socionext/NXP display driver owners: **not read**. The driver's last change is `f2f8bed4c19e` (2026-09-16, read from source, `docs/imx95-m7-overlay-design.md` §1) |
| Licence | Edits to an existing Apache-2.0 file keep its header; new lines go under Apache-2.0 (ZC). The authors and copyright of this repository's contribution are undecided (W5-07, `docs/wp5-gap-analysis.md`, read from source, TIP) |
| Dependence | Independent of P1 and P2 in code; needs a board that can run the DPU, which needs the SM verdict (M2-01) |
| Difficulty (inferred) | Small in lines, high in verification cost |

### P4. Multi-plane overlay support in the DPU driver

| Field | Value |
|---|---|
| Upstream target | The same driver, plus an API decision: the display API has no plane concept, so either a driver-private extension or one `socionext,dpu` instance per plane, "which the binding does not model" (read from source, ZD, via `docs/imx95-m7-dpu-driver.md` §8(b) and `docs/imx95-m7-overlay-design.md`) |
| Status on the tip | **Design only**: `docs/imx95-m7-overlay-design.md` (work items O1-O8; the overlay app `tests/board/imx95_m7_overlay/` is in the tip, host-built 2026-12-15 on Zephyr v4.5.0 and not run on any board, per `docs/m2-status.md` "Feasibility 5" row). No overlay code exists |
| Prerequisites | Scanout (P3 first), O1 register probe, O4 atomic-update test, the ownership model (the doc's model A needs the M7 to own the whole DPU; the SM verdict says side-by-side ownership is not expressible, `docs/imx95-verdin-sm-config.md` §5, inferred for Verdin) |
| Maintainers, CI | An API addition would need an RFC (ZC `proposals_and_rfcs.rst`: new API surface). Reviewers: **not read** |
| Licence | Apache-2.0, as P3 |
| Recommendation (inferred) | **Keep out of tree.** It is a new-API proposal for one SoC's DPU, driven by this project's engine, with no hardware result; it is the most likely to be refused or to need a long design discussion. Revisit after O4/O5 produce dated numbers |

### P5. Board-test applications and helper scripts

| Field | Value |
|---|---|
| Pieces on the tip (read from source, TIP) | `tests/board/imx95_m7/`, `imx95_m7_scanout/`, `imx95_m7_engine/`, `imx95_m7_scmi_probe/`; scripts such as `scripts/imx95-m7-rproc.sh` |
| Upstream target | None proposed. The apps use `HWLM_*` options, this project's engine staticlib (`imx95_m7_engine`), and the out-of-tree board; the scripts load images through Linux remoteproc, which is board-session tooling (inferred) |
| Possible generic part (inferred) | The SCMI ownership probe and the DPU register probe could become a Zephyr sample or test if rewritten against upstream APIs only; not planned |
| Licence | Files carry `SPDX-License-Identifier: Apache-2.0` (read from source, TIP: `tests/board/imx95_m7_scanout/CMakeLists.txt` and `src/main.c`), matching `LICENSE` |
| Status | Exist; host-built; not run on a board (`docs/m2-status.md`, read from source, TIP) |

### P6. The composition engine itself

Not a Zephyr piece: a Rust crate set under Apache-2.0 (`LICENSE`), linked into
the apps as a staticlib. Nothing here proposes upstreaming it to Zephyr
(inferred). Zephyr's Rust support and module policy were **not read**.

## 4. Rules that apply to every piece

- **Sign-off.** A named human adds `Signed-off-by` with their legal name and a
  matching email. Agent-made commits here must not add it for the person
  (ZC, read from source; consistent with UP's stance on Weston, inferred as the
  same repository policy). `Assisted-by:` goes in the message (ZC).
- **No agent contact.** This repository's policy note says agents do not open
  or comment on upstream issues or merge requests (UP, read for Weston;
  inferred to carry over). Zephyr's pages do not say that; whether Zephyr
  accepts agent-opened PRs was not found. Treat as a human action.
- **Licence.** `LICENSE` is Apache-2.0 and `NOTICE` says the product is
  Apache-2.0 (read from source, TIP). Zephyr requires Apache-2.0 (ZC), so the
  licences match for original code. The copyright holder for upstream files
  is undecided (W5-07). Zephyr's recommended line is "Copyright The Zephyr
  Project Contributors" (ZC), which is a decision for the owner.
- **Style.** Linux tab style, MISRA-subset coding rules, DTS style (ZC). The
  out-of-tree files have **not** been checked against `check_compliance.py`
  (nothing in the tip records it) (read from source, TIP: not found).
- **Secrets.** Nothing board-specific (addresses, users) in upstream text,
  the same as this repository's own rule (`CONTRIBUTING.md`).
- **Evidence.** Hardware claims in an upstream commit body need dated runs.
  None of these pieces has one today.

## 5. Ordered proposal (inferred)

Order by dependency and by how much evidence each needs; no step is started.

0. **Owner decisions, no code.** Who signs off and under whose copyright
   (W5-07); whether an AI-assisted contribution goes to Zephyr at all (ZC
   allows it with `Assisted-by:` and a human sign-off); whether to approach
   Toradex. Re-read ZC at `main`, `MAINTAINERS.yml` and `vendor-prefixes.txt`.
1. **Finish the evidence the pieces rest on**, in this repository: the SM
   verdict for Verdin (the Toradex file is unread), an M7 run, a console, a
   scanout and a measured latch (M2-01, M2-08, M2-11, M2-03, M2-04). Nothing
   below should be offered before the matching dated result exists.
2. **P3a: DPU event reporting** (`supported_events`, `register_event_cb`, ISR
   timestamp). Smallest, uses an existing API, independent of the board
   piece. Needs the latch result from step 1.
3. **P1: Verdin board.** Run the minimum suite on the target, add `doc/`,
   settle the console and package, check upstream copyright lines, and ask
   Toradex for a sign-off or a maintainer. Submit after step 2 so the board has
   a documented display story, or earlier as a console-only board if the console
   works.
4. **P2: LDB driver, binding and nodes**, after a bring-up (L10) shows the
   enable order. A blocker report, not code, is the outcome if the SM denies
   the registers.
5. **P3b: non-blocking submit**, with an RFC or a driver-specific call, only
   if the engine backend needs it and the comparison runs show a benefit.
6. **P4: overlay** only after O4/O5; default stays out of tree.
7. **P5 and P6** stay in this repository.

Per submission: a topic branch off `main`, one small change per commit,
`[area]: summary` subject under 72 characters, a body that says what, why and
how it was tested, the human `Signed-off-by`, the `Assisted-by` line, local
`check_compliance.py` and twister runs, then a draft PR so CI runs first (ZC).
None of that is done here.

## 6. Not done

- No upstream PR, issue, mail or contact; no Toradex or NXP contact.
- `MAINTAINERS.yml`, `vendor-prefixes.txt`, Zephyr `LICENSE`, driver-test rules
  and the `main` branch's contribution pages were not read.
- No compliance check or twister run on the out-of-tree files.
- The pieces' status is as of the tip above; work in flight elsewhere in the
  plan is not counted.
