# Closing report of plan #387: folding the RK3588 / HVS and AM62P staging drafts into platform-capabilities.md

Checked at `8e25a1de` (tip of `main` when this report was written). Host-only documentation work; nothing here was checked on hardware, and this report makes no hardware claim. The record of the board evidence stays in [platform-capabilities.md](platform-capabilities.md) and the docs it cites.

## Summary

The fold of plan #387 did the following in [platform-capabilities.md](platform-capabilities.md):

- added the Rockchip RK3588 (VOP2) section;
- replaced the TI AM62P "Not researched yet" paragraph with the AM62P section (source, observed and inferred parts kept apart);
- merged the HVS rows into the existing BCM2712 and BCM2711 sections without duplicating them;
- updated the Sources list;
- deleted both staging drafts (the RK3588 / Raspberry Pi HVS staging draft and the TI AM62P staging draft; both still readable in git history) and repointed the links to them;
- ran row-by-row rechecks against the cited docs by agents that did not see the first agent's text, and applied their fixes (per-row verdicts, commit-pinned cites for rows whose records were deleted, a newer RPi5 2026-12-08 row).

Rows without a measurement say "not measured". Portability rows do not count toward M1-M3. `docs/open-issues.md` and `docs/sow-traceability.md` were not edited by any commit that can be tied to a plan #387 item. Commit `7a876efb` does edit them and cannot be attributed from git (see (A)). Section (B) lists the rows the owner should update.

Source of the data: refs, dates, commit subjects and diffs come from git. Git holds no plan numbers, so a statement about which plan a commit belongs to cannot come from git alone (see (A)).

## (A) Commits touching `docs/open-issues.md` and `docs/sow-traceability.md`

Output of `git log c28df58..HEAD -- docs/open-issues.md docs/sow-traceability.md` (25 commits, newest first). All are by the same author; dates are author dates.

| Commit | Date | Subject |
|---|---|---|
| `a9e08482` | 2026-12-08 | docs: open-issues X-07: A6 FAIL is historical, next action names the A4 hand-off |
| `2ba31529` | 2026-12-08 | docs: WP5-07 coexistence rerun on the reTerminal CM4 (observed 2026-12-08) |
| `4ca44e1e` | 2026-12-08 | docs: sow-traceability: point W5-08 at wp5-why-not-liftoff |
| `07197d4b` | 2026-12-08 | docs: open-issues X-05 and X-07 cite the 2026-12-08 KVM failure and scenario rerun |
| `9ca084e2` | 2026-12-08 | docs: sow-traceability: SoW 5.4 step 3 rows for RK3588 VOP2 and vc4 HVS5/HVS6 |
| `833d86d1` | 2026-12-08 | docs/observed: restore the X2 2026-11-30 dumps removed by 7a876efb |
| `8f061546` | 2026-12-08 | open-issues: WP5-03 C form no longer 'not implemented'; link the weston-imx 12.0.4 source read in WP5-01 |
| `9fca6a10` | 2026-12-08 | docs: open-issues X-04 links the dated BCM2712 and CM4 metrics pages |
| `d43bee50` | 2026-12-08 | docs: open-issues X-05/X-07: session D capture failure and CRC not-run status |
| `d345eef0` | 2026-12-08 | docs: §5.3 row and i.MX8M Plus observed: A1-A6 not runnable 2026-12-08, Q1 no checkout, no vkms result |
| `3657aee0` | 2026-12-08 | docs: §5.3 traceability row gets the 2026-11-30 X2 measurement results (turn 1) |
| `5ffb7eb7` | 2026-12-04 | docs: WP5-01, WP5-08 and Reproducible demo rows record the board results |
| `7a876efb` | 2026-12-04 | docs: RK3588 section completed, rechecks folded, docs/observed deleted, references repointed |
| `280f46c5` | 2026-12-04 | Update M3 rows of open-issues and sow-traceability from the AM62P board run (2026-11-30) |
| `f60cb4e2` | 2026-12-04 | docs: WP0 Later page adds the BCM2712 rerun of 2026-12-04 |
| `53adc47d` | 2026-12-03 | docs/sow-traceability.md: WP0 Test scenarios row points to wp0-later-scenarios.md |
| `21009a99` | 2026-12-03 | docs: out-fence status in sync-fences, SoW 4.1 row and X-10 follow the merged backend (host) |
| `95ec864d` | 2026-12-01 | docs: sow-traceability §5.3 and WP0 rows list the merged i.MX8M Plus host work |
| `0b37eb47` | 2026-11-30 | docs/open-issues.md: record WP5-07 on the STM32MP257F-DK as blocked by h… (turn 1) |
| `fb9b6883` | 2026-11-30 | docs: fence status after the readiness token, DRM fences and C ABI |
| `b3b408b1` | 2026-11-30 | open-issues: X-04 points at the BCM2712 and BCM2711 CM4 board figures |
| `fdb8facc` | 2026-11-30 | docs: open-issues, traceability and CHANGELOG for the stateful advisor core |
| `e5077f5d` | 2026-11-30 | docs/sow-traceability.md: rows for this plan's second wave of work (turn 1) |
| `2986ea88` | 2026-11-29 | docs: WP5-05, WP5-07 and Upstreaming proposal rows cite merged evidence |
| `47883352` | 2026-11-29 | docs: open-issues X-07 records the STM32MP257 evidence |

### Does 7a876efb belong to plan #386 or #387?

**Cannot tell from git.** Facts git does give:

- `7a876efb` ("docs: RK3588 section completed, rechecks folded, docs/observed deleted, references repointed") was authored 2026-12-04 15:55 UTC. The commit message names no plan, and the repository holds no plan number.
- It is an ancestor of `main` at `8e25a1de`. It was authored 2026-12-04 15:55 UTC, during plan #387's lifetime (from the item list, not git: plan #387's items began 2026-11-29; the earliest fold commits `8f5347bf` and `c6bcdaef` are dated 2026-11-30, the caps-fix and caps-tag-fixes commits in (C) and the draft deletion `4ff4e698` 2026-12-03). Its scope matches no plan #387 item (from the plan's item list, not git).
- Its changes to the two files are link repointing: `docs/observed/...` references become `docs/platform-capabilities.md` references. In `docs/open-issues.md` the word diff touches WP5-07, X-04, X-07, X-08, X-09, M3-01, M3-02 and M3-04; in `docs/sow-traceability.md` it touches the "Other SoCs" line, the AM62P observation paragraph, the WP0 Platform capability matrix and WP0 Test scenarios rows, the WP4 rows, M3-e and §5.3. It also deleted `docs/observed/`; `833d86d1` (2026-12-08) later restored the X2 2026-11-30 dumps it removed.
- From the plan's item list, not from git: the nearest plan items in time are farm-ids-fix (a script fix, started 2026-12-04 01:26) and recheck-fix (2026-12-07). `7a876efb` deleted `docs/observed/` records that this plan re-checks rows against, and later plan items (ghost-fix, ghost-fix-a, and `833d86d1`) repaired the citations it broke. So it is probably not plan #387's commit, but git cannot prove that either way.

So it is neither "#387" nor "#386" as far as the repository shows. Mapping a commit to a plan needs the plan's own records (the item list and agent IDs), which are not in git. The commits other than 7a876efb are not assigned to a plan either: git cannot do that for any of them. The only grouping git supports is by date and subject: the 2026-12-08 commits that add evidence rows (X-04, X-05, X-07, WP5-xx, §5.3, W5-08) are evidence updates from other work, not fold edits, and none of the plan #387 commits listed in (C) touches these two files (checked with `git show --stat`).

## (B) Rows to update after the fold (the owner applies these)

The owner applies these changes. Other open plans are editing both files, so rebase and re-grep first. Line numbers and quotes below are at `8e25a1de`.

**`docs/open-issues.md`**

1. Row M3-04 (line 55). The row ends its first cell with: `The AM62P section of `docs/platform-capabilities.md` still says "Not researched yet" (another plan)`. This is stale: the AM62P section now exists in [platform-capabilities.md](platform-capabilities.md#ti-am62p-dss-toradex-verdin-am62p) and the "Not researched yet" paragraph is gone. Delete that sentence. The last column ("The cells listed as not observed; the `docs/platform-capabilities.md` AM62P section") should keep only the unobserved cells, or name the rows of the section that say "not measured".
2. Row X-07 (line 87). The row starts: "only the STM32MP257 and BCM2711 (CM4) notes record a two-plane run". Platform-capabilities.md now also records the BCM2712 twoplane PASS runs (observed 2026-11-28, BCM2712 section) and the RK3588 two-plane harness run (observed 2026-11-27, made with a patched local copy of `twoplane.rs`; section "RK3588, two-plane harness"). Reword the sentence to name them. Do not add AM62P: it is the M3 board and belongs under M3-01 / M3-04, not under this portability row. Also name the new RK3588 section where the row says capability data is "in `docs/platform-capabilities.md`", and keep the row's "not required for M1-M3" text.

**`docs/sow-traceability.md`**

3. Row WP0 "Platform capability matrix" (line 27): `AM62P "Not researched yet"` in the first cell is stale; point to the TI AM62P section. The status cell says "i.MX95, i.MX8M Plus and AM62P: host only (source)". AM62P has observed rows (2026-11-30), and platform-capabilities.md has observed i.MX8M Plus rows dated 2026-11-30 and 2026-12-08, so that cell is stale as well (outside X-07 / M3-04, listed for the owner). The same cell's "observed 2026-11-27 (STM32MP257 two-plane run)" also leaves out the RK3588 and BCM2712 two-plane runs.
4. Row M3-e (line 106): `docs/platform-capabilities.md` "TI AM62P" ("Not researched yet") is stale; drop the quoted phrase.

**Other docs with the same stale phrase** (not part of the X-07 / M3-04 request; listed for the owner): `docs/m3-evidence-map.md:32`, `docs/m3-roadmap.md:54`, `docs/am62p-imx95-matrix.md:26` and `:105`, `docs/wp4-difference-matrix.md:18` and `:62`, and `docs/liftoff-board-pending-rows.md:174`.

## (C) Main commits of the fold to `docs/platform-capabilities.md`

Grouped by subject; git does not name the plan, so the grouping is by subject and date. Earlier history of the file (the 2026-11-28 `e44e4ac0` section creation and the 2026-11-30 `8f5347bf` and `c6bcdaef` folds from the drafts) is not repeated.

| Commit | Date | Subject |
|---|---|---|
| `5dab63b7` | 2026-12-03 | docs: platform-capabilities: RK3588 rows re-checked against merged records |
| `c7222eb0` | 2026-12-03 | docs: platform-capabilities: BCM2712 recheck fixes (newer 2026-11-29/30 records, tags, Sources) |
| `5c641182` | 2026-12-03 | docs: platform-capabilities: BCM2711 KVM subsection rewritten from the merged glass record, 2026-11-30 load repeat |
| `b69055e3` | 2026-12-03 | docs: platform-capabilities: apply AM62P recheck fixes; README: fix audit link |
| `d88c77b9` | 2026-12-03 | docs: platform-capabilities: fix tag-check findings (vkms date, pin Zephyr links to v4.5.0) |
| `d4c4a124` | 2026-12-08 | docs: platform-capabilities: row-by-row recheck of the RK3588, HVS and AM62P rows |
| `9473ec58` | 2026-12-08 | docs: platform-capabilities: per-row recheck fixes for AM62P, BCM2712, BCM2711, RK3588 |
| `d2d13fc3` | 2026-12-08 | docs: platform-capabilities: pin BCM2712 and RK3588 rows to the commit holding their observed records |
| `3abf2a6c` | 2026-12-08 | docs: platform-capabilities: pin BCM2711 rows to the commit holding their observed records |
| `1d7f7ab1` | 2026-12-08 | (about the X2 / i.MX8M Plus dumps; probably another plan's commit) Point platform-capabilities at the restored X2 2026-11-28 dump directory instead of calling it deleted |
| `5ac8cc7c` | 2026-12-08 | docs: platform-capabilities: fix the rows the c6 check flagged |
| `0b4129d5` | 2026-12-08 | docs: platform-capabilities: apply the unanchored per-row c6 fixes |
| `ba103635` | 2026-12-08 | docs: platform-capabilities: newer RPi5 post-fix record and cites for uncited rows |
| `25e5b58c` | 2026-12-08 | docs: platform-capabilities: fix the rows the c6 re-check flagged |
| `b4904206` | 2026-12-08 | docs: platform-capabilities: fixes from the final c6 row check |

The RK3588 / Raspberry Pi HVS staging draft was removed by `4ff4e698` (2026-12-03, "docs: delete the folded RK/HVS and AM62P staging drafts"); the TI AM62P staging draft was removed by `c6bcdaef` (2026-11-30).

None of the commits above touches `docs/open-issues.md` or `docs/sow-traceability.md`. The 2026-12-03 rows are the caps-fix and caps-tag-fixes items (from the plan's item list, not git).
