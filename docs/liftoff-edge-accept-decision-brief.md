# Decision brief: `edge=accept` in the committed board frame files

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Date written: 2026-12-15; §3.1, §6 and §7 updated 2026-12-15 with the four host replays of that day. For: the owner of `tools/liftoff-crosscheck/frames/board/*.xcheck`.

Status: **a decision brief, not a decision.** Portability evidence only; no M1, M2 or M3 claim. Nothing was run for this page and no frame, topology or other page was changed; it only reads the repository and the cited pages. Tags: **read from source** = read in the file cited (path:line); **observed (board, date)** = copied from the cited page, which observed it; **inferred** = this page's reading.

The question (from `docs/liftoff-fake-replay-edge-rule-2026-12-14.md` §6 and `docs/liftoff-board-comparison-2026-12-14.md` §7.4): should the committed board frame files carry `edge=accept` on their `profile` line?

## 1. What the rule does in the fake model

- `profile <name> [edge=strict|clip|accept]`; absent means `strict`. Parsed in `tools/liftoff-crosscheck/src/xcheck.rs:689-703` (`Edge` enum at `xcheck.rs:71-84`, doc comment: only the model reads it, the C drivers ignore `profile` lines). Written back only when not `strict` (`xcheck.rs:1093-1098`). All read from source.
- Applied in the model's per-plane check at `tools/liftoff-crosscheck/src/model.rs:258-283` (read from source):
  - `strict`: a destination not wholly inside the output is refused with `EINVAL` (`model.rs:263-271`).
  - `clip`: clipped to the output; refused only if nothing is left (`model.rs:272-281`).
  - `accept`: as `clip`, but a destination with nothing left is accepted as an invisible plane (falls through `_ => {}`); the plane still passes every other rule. Doc: `model.rs:36-47`.
- Rule text: `tools/liftoff-crosscheck/notes/model-rules.md` R7a (line 78 onwards). Whether an invisible plane counts towards a resource group is **inferred**, not observed on any board (same R7a).
- Where it matters: only in the fake replay, where the Rust model answers libliftoff's `TEST_ONLY` over the pipe. On a board run the kernel decides, so the field changes nothing there (read from source: R7a "no C change is needed"; stated in `docs/liftoff-fake-replay-edge-rule-2026-12-14.md` §1: "the real board runs read the same files (the field does nothing there)"). Whether `real.rs` ever reads `edge` was not traced for this page; `real.rs:180-187` reads `profile` only (read from source). Treat "no effect on board runs" as read from the cited page, not re-verified.

## 2. Which files set which rule

Topologies (`tools/liftoff-crosscheck/topologies/`, `profile` lines, read from source):

| Topology file | Rule | Line | Basis stated in the file |
| --- | --- | --- | --- |
| `rk3572-ok3572-c.xcheck` | accept | 56 | observed 2026-12-13, OK3572-C |
| `rk3588-nanopc-t6.xcheck` | accept | 51 | observed 2026-12-13, NanoPC-T6 |
| `rk3588.xcheck` | accept | 37 | inferred for this recording from the NanoPC-T6 run |
| `bcm2711-rpi4.xcheck` | accept | 51 | observed 2026-12-08, Pi 4 |
| `bcm2711.xcheck` | accept | 14 | inferred from the Pi 4 |
| `bcm2712.xcheck` | accept | 14 | observed 2026-11-29, Pi 5 |
| `bcm2711-reterminal.xcheck` | strict (no field) | 43 | the file says it leaves the rule to `bcm2711-rpi4.xcheck` and the notes (line 40) |
| `stm32mp257.xcheck`, `stm32mp257f-dk.xcheck` | strict | 16, 52 | no observation used (R7a "Set in") |
| `am62p-verdin.xcheck` | strict | 51 | no observation used |
| `imx95-observed.xcheck` | strict (`profile imx95dpu`) | 23 | see §4: the DPU refused a wholly off-screen layer |

Board frame files (`tools/liftoff-crosscheck/frames/board/`, read from source): **every one is `strict`** (no `edge=`). `profile` lines: `rpi5-bcm2712` 16, `rpi4-bcm2711` 27, `stm32mp257f-dk` 32, `reterminal-cm4` 30, `ok3572-c-rk3572` 28, `nanopc-t6-rk3588` 33, `verdin-am62p` 33, `imx95-m1` 14 (`profile imx95dpu`). So a topology and the frame file of the same board can disagree: e.g. `rpi5-bcm2712.xcheck` copies `topologies/bcm2712.xcheck` (its header says so, line 2) but not its `edge=accept`.

## 3. Per board file: which frames change under accept

Only what the existing replay page shows. `docs/liftoff-fake-replay-edge-rule-2026-12-14.md` §3 (host-observed, 2026-12-14, fake replay) replayed four files with `profile generic` -> `profile generic edge=accept`. For each, exactly frames 25 `combo-off-screen` and 26 `combo-partly-off-screen` change, in both settings; the other 33 frames are identical:

| Board file | Frames that change | Control -> accept (page §2, §3) |
| --- | --- | --- |
| `ok3572-c-rk3572` | 25, 26 | core-only -> both-accept (28/5/2 -> 30/5/0) |
| `nanopc-t6-rk3588` | 25, 26 | core-only -> both-accept (27/6/2 -> 29/6/0) |
| `rpi4-bcm2711` | 25, 26 | core-only -> both-accept (structural 28/2/2/3 -> 30/2/0/3; full 28/5/2 -> 30/5/0) |
| `rpi5-bcm2712` | 25, 26 | core-only -> both-accept (structural 27/3/2/3 -> 29/3/0/3; full 27/6/2 -> 29/6/0) |

### 3.1 Addition 2026-12-15: the four later host replays (host replay, read from the pages)

Added 2026-12-15. Each row is **read from the cited page**, which is a host fake replay (strict control vs a copy with `edge=accept`); nothing was re-run for this brief. Same caveat as above: fake-model classes, not a board's classes. Counts are both-accept / both-reject / core-only / liftoff-only per setting; "other" is a class that is not one of those four.

| Board file | Page | Control -> accept, `structural` | Control -> accept, `full` | Frames that change |
| --- | --- | --- | --- | --- |
| `stm32mp257f-dk` | `docs/liftoff-fake-replay-edge-rule-stm32mp257-2026-12-15.md` §2, §3 | 0/9/0/0 + 26 other (`invalid-assignment(core)`) -> identical | 0/9/0/0 + 26 other (`core-error`) -> identical | none (zero changed result lines); frames 25, 26 stay `invalid-assignment(core)` / `core-error`: `blend mode Opaque not listed` (planes 34, 42) |
| `imx95-m1` (`profile imx95dpu`) | `docs/liftoff-fake-replay-edge-rule-imx95-2026-12-15.md` §2, §3, §4 | 19/3/9/3 -> 21/3/7/3 | 21/4/9/0 -> 23/4/7/0 | 25, 26 (core-only -> both-accept); the other 7 core-only frames (zpos duplicates 12-15, 30-32) do not move |
| `reterminal-cm4` | `docs/liftoff-fake-replay-edge-rule-reterminal-2026-12-15.md` §2, §3, §4 | 27/3/2/3 -> 29/3/0/3 | 27/6/2/0 -> 29/6/0/0 | 25, 26 (core-only -> both-accept), as on the Pi 4 |
| `verdin-am62p` | `docs/liftoff-fake-replay-edge-rule-verdin-am62p-2026-12-15.md` §2, §3 | 0/12/0/0 + 23 other (`invalid-assignment(core)`) -> identical | 0/12/0/0 + 23 other (`core-error`) -> identical | none; frames 25, 26 stay `invalid-assignment(core)` / `core-error` (`plane 31: blend mode Opaque not listed`) |

Readings, each from the cited page:

- **stm32mp257f-dk and verdin-am62p: the rule is inert.** The replay is dominated by a blend-mode artefact (opaque layers against a blend enum that does not list `Opaque`), which the edge rule cannot move. These two files say nothing about `edge=accept` until the blend problem is removed (the DK page leaves its cause unexamined; the AM62P page calls its reading inferred). The AM62P page was built from `940ecbfa`, not `3dcb3ceb` as the 2026-12-14 replay was, so its build is not identical to the earlier one.
- **imx95-m1: frame 25 points to `edge=clip`, not `accept`.** Against the board page (2026-12-03, earlier report) `accept` fixes frame 26 (the board accepted the partly off-screen layer) but moves frame 25 away from the board (the DPU refused the wholly off-screen layer). The page says `edge=clip` would match both; it was **not run**. Frames 12-15 and 30-32 are core-only for a different cause (zpos duplicates), so no edge setting clears the file's core-only count.
- **reterminal-cm4: frames 25 and 26 move to both-accept**, the same two frames and the same direction as on the Pi 4 (the page's Pi 4 comparison). It agrees with the reTerminal board run of 2026-12-14 on those two frames.

Updated row for the files without a replay before 2026-12-15: all four board files now have a replay page; frames 25 and 26 are known to change for `reterminal-cm4` and `imx95-m1` only.

## 4. Which kernels were observed to accept off-screen destinations

Copied from the pages cited by the topology headers, `model-rules.md` R7a, and the replay page §4 (each tagged observed on its own page):

- Raspberry Pi 5 (vc4), observed 2026-11-29: accepted a wholly outside destination (plane 657), clipped a partly outside one (`docs/liftoff-board-rpi5-2026-11-29.md`).
- Raspberry Pi 4 (vc4, kernel 6.12.62), observed 2026-12-08: accepted wholly off-screen (plane 686), clipped partly (`docs/liftoff-board-rpi4-2026-12-08.md`, H4).
- Raspberry Pi 4 family, reTerminal CM4, observed 2026-12-14: libliftoff placed the fully off-screen layer and the kernel accepted it; the partly off-screen one accepted (`docs/liftoff-board-reterminal-2026-12-14.md`, frames 25, 26 rows, lines 237 and 252). It cites H4 for the rule, so it is a repeat on another device, not a new rule.
- NanoPC-T6 (RK3588, VOP2), observed 2026-12-13 (`docs/liftoff-board-nanopc-t6-2026-12-13.md`, R9; topology header).
- OK3572-C (RK3572, VOP2), observed 2026-12-13 (`docs/liftoff-board-ok3572-c-2026-12-13.md`, §5.1, §5.2, L-b): accepted, logging `is invisible`.

Not accepting, or not observed:

- i.MX95 (Verdin iMX95 DPU), 2026-12-03: libliftoff composed the fully off-screen layer; the page says the DPU refused it on every plane, "inferred from libliftoff composing the layer (no errno logged)" (`docs/liftoff-board-imx95-2026-12-03.md:206`). A frame file with `edge=accept` would replay this board **against** that observation.
- STM32MP257F-DK, 2026-12-13: libliftoff did not run on frames 25, 26 (`skipped:crtc-inactive`, `docs/liftoff-board-stm32mp257f-dk-2026-12-13.md:622-640`), so there is no observation either way. A run with the planned `liftoff-modeset` option may produce one.
- Verdin AM62P: no observation found for this question in the pages read (not searched exhaustively).

## 5. Options

### (a) Keep `strict` in the frame files; use copies for accept replays
How: as the 2026-12-14 replay did (`sed` copy, `frames-edge-accept/`, see its `commands.sh`), or via the planned `scripts/liftoff-frame-variant.sh`.
- Dated pages: unchanged. Every earlier replay (`control/`) stays reproducible from the committed file as it is, and the `strict` default stays the thing the older counts (28/5/2 etc.) refer to. The accept replay needs its copy kept with the page.
- Runner: no change. Board runs read the same files either way. Cost: each accept replay needs a copy step, and a reader who replays a frame file expecting the board's verdicts gets core-only on frames 25 and 26 for the four accepting boards (the artefact the 2026-12-14 note describes).

### (b) Put `edge=accept` in the frame files of boards with observed evidence
Candidates by §4: `ok3572-c-rk3572`, `nanopc-t6-rk3588`, `rpi4-bcm2711`, `rpi5-bcm2712`, and (observed 2026-12-14, repeat of Pi 4) `reterminal-cm4`. Not `imx95-m1`, `stm32mp257f-dk`, `verdin-am62p`.
- Dated pages: a replay of the committed file after the edit gives different counts than the "control" figures on the 2026-12-14 replay page and than the fake replays quoted by earlier reports (RPi5 2026-11-29, Pi 4 2026-12-08, OK3572-C 2026-12-13), whose command line named the same path. Those pages would need a note that their path now means the accept variant; their cited raw outputs are unaffected. Any frame-file hash or line-number citation (e.g. `profile` lines above) moves by zero lines (one word added), but content hashes change.
- Runner: no change (the field is ignored on boards). Fake replays and any test that replays these files change results on frames 25 and 26 (both-accept instead of core-only). Any test that pins today's counts for these files would need updating; **not checked** here which tests do.
- It makes the file match its topology and board evidence, and removes the artefact.

### (c) Take the rule from the topology
Today the frame file carries its own `profile` line and the topology is only copied from (§2). Option (c) would mean the tool reads the rule from the named topology (the frame file's `origin` already names it), or the frame file stops stating it.
- Dated pages: same effect as (b) on replays (the four-plus-one files change), and also changes any file whose topology differs from its frame file in other ways; it needs a precedence rule when both exist.
- Runner: **needs a code change** in the reader/model (`xcheck.rs` currently takes `edge` from the file's own `profile` line, `xcheck.rs:689-703`) and a decision for synthetic files and files with no topology link; the C drivers are unaffected. It would also start applying `accept` to topologies that were only *inferred* (`rk3588.xcheck`, `bcm2711.xcheck`) and would change the `bcm2711-reterminal` file from the family's rule only if it were edited. It is the largest change and the least reproducible: an old frame file replays differently after a topology edit.

## 6. Recommendation (a recommendation, not a decision)

Inferred reasoning: prefer **(b), limited to the files with observed evidence, done as one dated commit that also records the change in `frames/board/README.md` and in the replay page's successors** , *if* the owner wants committed files to replay as the boards behaved. Do not include `imx95-m1` (the DPU refused a wholly off-screen layer, §4; the 2026-12-15 replay shows `accept` fixes frame 26 but breaks frame 25, so it stays `strict`, or would need `edge=clip`, which was not replayed, §3.1), `stm32mp257f-dk` or `verdin-am62p` (their replays are inert until the blend artefact is removed, so they show nothing for or against `accept`, §3.1; revisit the DK after its `liftoff-modeset` run). `reterminal-cm4` is supported by §3.1 as a candidate, as on the Pi 4. Do (c) only if more topologies and frame files are expected to drift; it costs code and loses reproducibility.

If the owner wants every dated page to stay replayable verbatim from the committed path, choose **(a)** instead; the cost is the copy step, which the planned frame-variant script reduces. The two safe common points: no change to `imx95-m1`, and the three replays that were running have merged (§3.1); they change nothing for the DK, and the iMX95 stays strict.

## 7. What this brief does not cover

- Anything beyond the four 2026-12-15 pages' own figures (§3.1); the blend artefact on the DK and AM62P files was not investigated, and `edge=clip` on `imx95-m1` was not replayed.
- Which tests pin current counts of the board frame files (not searched).
- Any board result of `edge=clip`, or whether accept or clip matches a kernel exactly (the replay page measured neither).
