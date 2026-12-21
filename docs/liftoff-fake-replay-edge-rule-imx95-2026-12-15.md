# Fake replay of the iMX95 frame file with the edge rule, strict vs `edge=accept`, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Status: **host (2026-12-15)**: fake-device replay only. Portability evidence only; no hardware claim, no M1, M2 or M3 claim. Tags: **host-observed (host, 2026-12-15)** = a figure this page's replay printed; **earlier report** = a figure copied from the cited page; **read from source** = taken from the repository. Host paths in the raw files are replaced by `<tmp>` and `<repo>`.

Closes the gap named in §7.2 of `docs/liftoff-board-comparison-2026-12-14.md` (the iMX95 file was not replayed with the edge rule). Method: `docs/liftoff-fake-replay-edge-rule-2026-12-14.md`. Raw files: `docs/liftoff-fake-replay-edge-rule-imx95-2026-12-15/` (`commands.sh`, `control/`, `edge-accept/`, `frames-edge-accept/`).

## 1. What was run

- `liftoff-crosscheck run <frames> --driver <fake driver>`, release binary of the tip this item started from. Driver from `tools/liftoff-crosscheck/build-liftoff.sh`: libliftoff `c4226a7`, fake libdrm (host-observed, 2026-12-15). The full `ninja` built without the examples problem recorded in H3 of the 2026-12-03 board page.
- **control**: `frames/board/imx95-m1.xcheck` unchanged. Its profile line is `profile imx95dpu` with no `edge=` field, so the rule is `strict` (read from source: `notes/model-rules.md` R7a).
- **edge-accept**: a copy in `frames-edge-accept/` whose only change is `profile imx95dpu` -> `profile imx95dpu edge=accept` (`diff` shows that one line). The item text said `profile generic edge=accept`; this file's line is `imx95dpu`, so the field was added to that line, not to a `generic` one. The committed file was not edited.
- Each run: 34 frames, two settings, 68 result lines (host-observed, 2026-12-15). `structural` uses the core profile `generic` with an accept-all check; `full` uses the file's profile `imx95dpu` with the model check (as printed in the output headers). The libliftoff side is the same in both.
- Same caveat as the 2026-12-14 page: classes compare the planner's plan with libliftoff's all-layers reading on the fake model; they are not a board's classes.

## 2. Counts (host-observed, 2026-12-15)

| Setting | control (strict) | edge-accept |
| --- | --- | --- |
| `structural` | both-accept 19 / both-reject 3 / core-only 9 / liftoff-only 3 | **21** / 3 / **7** / 3 |
| `full` | 21 / 4 / 9 / liftoff-only 0 | **23** / 4 / **7** / 0 |

Total 34 frames per cell. The "findings" list at the foot of the output shrinks from 21 to 17 lines.

## 3. Changed result lines

`diff` of the result lines (origin text removed) shows exactly **four changed lines**: frames `combo-off-screen` and `combo-partly-off-screen`, in each setting. All other 32 frames have the same class, core planes and libliftoff planes in both replays (host-observed, 2026-12-15). The only other diff lines are the `input:` path, the class counts and the findings list.

| Frame | control (both settings) | edge-accept (both settings) |
| --- | --- | --- |
| 25 `combo-off-screen` | core-only: core accept (plane 31), libliftoff reject, placed 1/2, planes 31 + composed, 25 tests | both-accept: core accept (31), libliftoff accept 2/2 on 83,31, 2 tests |
| 26 `combo-partly-off-screen` | core-only: core accept (31,51), libliftoff reject, placed 1/2, 11 tests | both-accept: core accept (31,51), libliftoff accept 2/2 on 83,31, 2 tests |

(Frame numbers are those of the 2026-12-03 board page, §6.) The core's planes are unchanged by the rule.

## 4. Against earlier results

- **Control against the earlier host run.** `docs/liftoff-board-imx95-2026-12-03/host-fake-run.txt` (earlier report, 2026-12-03) has structural 19 / 3 / 9 / 3 and full 21 / 4 / 9. Today's control prints the same counts, and `diff` against that file shows only the `input:` path and the driver path line (host-observed, 2026-12-15). The strict replay is therefore unchanged since 2026-12-03.
- **Against the board page** `docs/liftoff-board-imx95-2026-12-03.md`, §6.1 and §6.2 (earlier report, observed there on the board; **not** re-observed here):
  - Frame 26 (partly off-screen): the board accepted libliftoff's unclipped request on plane 59 (`placed=2/2`). The strict fake refused it (`destination outside the output`). `edge=accept` gives libliftoff 2/2 on the fake as well, so the rule **removes** this frame's divergence and moves the fake to the board's answer. The board page marked it as contradicting R7 geometry; the replay confirms that the edge rule is the whole difference on the host.
  - Frame 25 (wholly off-screen): the board composed the layer, i.e. libliftoff was refused on every plane (the page marks this as inferred from the composing, no errno logged), and the strict fake agreed ("None. R7 ... agrees with the kernel"). `edge=accept` makes the fake accept it as a plane, so with the rule this frame **moves away** from the board's answer. Accepting wholly-outside destinations is what vc4 did on the Pi 5 (earlier report, RPi5 2026-11-29), not what the DPU did.
  - So for this file the two frames split: a blanket `edge=accept` is right for 26 and wrong for 25 against the board page. `edge=clip` (accepts partly-outside, refuses wholly-outside; read from source, R7a) would match both. It was **not run** (not asked); it is the obvious next replay if the owner wants an iMX95 edge setting.
- The same 25/26-like shape on the other boards (2026-12-14 replay §3): core-only frames 25 and 26 become both-accept there too. The iMX95 differs in the `full` setting only by its count of other core-only frames (7 left, from the zpos duplicate frames 12-15, 30-32 of the board page §6.2, which the edge rule does not touch).

## 5. Findings and limits

- The rule moves exactly the two frames the earlier iMX95 report predicted, and nothing else; the three structural liftoff-only frames (upscale/downscale, board page §6.2) are unchanged.
- The seven remaining core-only frames are zpos-state frames, a different cause; not examined here.
- Not measured: `edge=clip`; any board; the real driver. The board's evidence on frames 25 and 26 is only what the 2026-12-03 page recorded.
- Not done: any change to `frames/board/*.xcheck` or topologies. For the planner: if the owner decides on edge settings for committed board files, the iMX95 file would need `edge=clip`, not `accept`, to match its board page on both frames.
