# Fake replay of the STM32MP257F-DK frame file, strict against edge=accept, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures, and the superseded or internal pages, that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Status: **host (2026-12-15)**. Host fake-device results only: no hardware claim, portability evidence only, no M1, M2 or M3 claim. Tags: **host-observed (host, 2026-12-15)** = a figure this page's replay printed; **read from source** = taken from the repository at the tip `940ecbfa`; **earlier page** = a figure copied from the cited page.

Raw files: `docs/liftoff-fake-replay-edge-rule-stm32mp257-2026-12-15/` (`commands.sh` holds the exact commands; `control/`, `edge-accept/`, `frames-edge-accept/`). The driver path is replaced by a placeholder in the raw `.out` files. The method is that of `docs/liftoff-fake-replay-edge-rule-2026-12-14.md`; §7.2 of `docs/liftoff-board-comparison-2026-12-14.md` said the DK file had not been replayed with the edge rule.

## 1. What was run

- `liftoff-crosscheck run <frames> --driver <fake driver>`, release binary built with `cargo build --release --manifest-path tools/liftoff-crosscheck/Cargo.toml` at tip `940ecbfa` (rustc 1.100.1, GCC 13.3.0). Driver built by `tools/liftoff-crosscheck/build-liftoff.sh`: libliftoff `c4226a7`, fake libdrm 2.4.124 (host-observed, 2026-12-15). Both runs exited 0 with empty stderr.
- **control**: `frames/board/stm32mp257f-dk.xcheck`, unchanged. Its line 32 is `profile generic` with no `edge=` field, so the rule is `strict` (read from source: `notes/model-rules.md` R7a; same as the 2026-12-14 page).
- **edge-accept**: a copy in `frames-edge-accept/` whose only change is line 32 -> `profile generic edge=accept` (`sed`; `diff` against the committed file shows that one line). The topology file `topologies/stm32mp257f-dk.xcheck` sets no edge rule (`grep -i edge` finds nothing; read from source), so `edge=accept` is the rule the 2026-12-14 page used, not one taken from the topology. `frames/board/` and `topologies/` were not edited.
- 35 frames, 70 result lines (35 x `structural` and `full`) per replay, plus 52 lines in the divergence list at the foot (host-observed, 2026-12-15).
- Reading caveat as on the 2026-12-14 page: the `run` classes compare the planner against libliftoff on the fake model; they are not a board's classes.

## 2. Class counts

Host-observed, 2026-12-15. Identical for control and edge-accept.

| Setting | both-accept | both-reject | core-only | liftoff-only | other | total |
| --- | --- | --- | --- | --- | --- | --- |
| `structural` | 0 | 9 | 0 | 0 | 26 `invalid-assignment(core)` | 35 |
| `full` | 0 | 9 | 0 | 0 | 26 `core-error(BackendRejected)` | 35 |

Control against edge-accept: **zero changed result lines.** After removing the trailing `file=` path (the only text that differs), all 122 `[observed...]` lines (70 result lines and 52 divergence lines), the class tables and the headers are equal (`diff`, host-observed 2026-12-15). There is no per-frame line that changes.

## 3. Why the edge rule changes nothing here

- The two off-screen frames, `combo-off-screen` and `combo-partly-off-screen`, are where the rule moved frames 25 and 26 on the four boards of the 2026-12-14 page. Here they are in the `invalid-assignment(core)` / `core-error` group in both replays: structural, core accepts a plane set (`planes=34` and `34,42`), but the model's check of that assignment fails, and libliftoff places `0/2` (`comp,comp`). With the rule the replay still reports `placed=0/2` (host-observed).
- The 26 frames of that group (every frame that is not a `both-reject`) all fail the same way, in both replays: 25 of the 26 structural frames say `core: plane 34: blend mode Opaque not listed` and 1 says the same for plane 42 (host-observed; the `detail=` fields of the 52 structural lines are 50 plane 34 and 2 plane 42, each frame appearing twice, once in the table section and once in the divergence list). In `full` the same frames are `core-error(BackendRejected { candidates: n })`.
- Source of that failure (read from source): the topology lists `blend=premul` only on planes 34, 42 and 49 (`topologies/stm32mp257f-dk.xcheck` lines 68, 95, 126; the LTDC planes have no `pixel blend mode` property, the file's own comment at line 38). The frames set layers that ask for default `Opaque`. This is not an edge-rule matter, so `edge=accept` cannot move it. The strict `both-reject` frames are the ones whose refusal is decided by the core before that check: plane count (`combo-4..7-layers`, `combo-4-layers-beyond-planes`: `NoPlane IN_USE`), blend (`combo-argb-opaque`, `combo-blend-coverage`: `NoPlane BLEND`), scaling (`combo-downscale-2x`: `NoPlane SCALING`) and format (`combo-unsupported-format-HWLX`: `NoPlane FORMAT | BLEND`).
- The 9 both-reject frames are the same in both replays and agree in kind with the board run of 2026-12-13 (`NoPlane` refusals on frames 19, 21 and the plane-count and scaling frames), per `docs/liftoff-board-stm32mp257f-dk-2026-12-13.md` §5 (earlier page; not re-compared line by line here).

**Finding for the planner (a lead, not settled here):** the host replay of this frame file is dominated by a blend-mode artefact of the fake-model profile (`invalid-assignment(core)`, `Opaque not listed`) that is independent of the edge rule. I did not check whether the profile (`generic`) or the topology `blend=premul` is the cause, because changing either is outside this item. Until it is understood, the host replay of the DK file cannot say anything about the edge rule or about libliftoff against the core on this topology.

## 4. Against the earlier host page

`docs/liftoff-crosscheck-stm32mp257-host-2026-12-13.md` replayed the probe converted file, `topologies/stm32mp257.xcheck` (sweeps) and the six `findings/stm32mp257*.xcheck`, **not** `frames/board/stm32mp257f-dk.xcheck`, and used `edge=off`. So no frame-by-frame comparison exists. What is comparable: its sweeps count `core-only` and `liftoff-only` frames of the DK topology (topology `structural`: 11 core-only, 22 liftoff-only; `full`: 11 / 0; earlier page, 2026-12-13); this replay has none of those classes in either setting (0 core-only, 0 liftoff-only). The difference follows from the two inputs (random sweep frames against the 35 board frames, which hit the blend artefact in §3), not from a change of the tool; the artefact's cause was not examined.

## 5. Limits

- The replay says nothing about the DK, its kernel or its LTDC driver, and nothing about the C real driver, composition layers or per-plane scaling in `real`. Edge `clip` was not replayed.
- `edge=accept` is not what the board run of 2026-12-13 or the next board run uses (the real run reads the same file; the field does nothing there). The frame file was not changed.
- Not done by this item: any change to `frames/board/stm32mp257f-dk.xcheck` or the topology, any investigation of the blend artefact (§3).
