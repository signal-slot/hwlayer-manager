# AM62P: how the M3 session establishes latched count against commits (method note)

This note says which evidence counts for "latched count against commits" (the GO bit) in the M3 board session and report, what each piece can and cannot show, and how to record a result. It is a method, written before the session. It makes no hardware claim: no value here was observed on a board. Every statement about hardware below is tagged *read from source* (`docs/am62p-dss-gobit-source.md`) or *inferred*; nothing here was taken from a board run.

Background: `docs/am62p-dss-gobit-source.md` (the GO bit, shadow registers, the latch at VSYNC, and in "What the board run can measure" the commit count against the latched count).

## The three pieces of evidence

### 1. The firmware's RESULT counts

The board test (`tests/board/am62p_r5f/`) prints, per scene, `commits <c> latched <l> (+<d>, expected +<d>)` and a final `RESULT PASS|FAIL` line (formats in `scripts/am62p-console-compare-README.md`). The console is read from the remoteproc trace buffer and cut out with `scripts/am62p-trace-extract.py`.

- Expectation (inferred from the backend's documented accounting, `docs/twoplane-backend.md`, section "GO-bit timing cases"; host behaviour only): several commits before one vsync give one latch of the last commit's state, so a scene that commits twice between vsyncs can show a latched change below its commit change; the superseded submission is reported DROPPED, not PRESENTED, and its buffers are released. A scene's `+d` and `released` fields are compared with the host's, not with a rule "latched equals commits" in every frame.
- Shows: the firmware's own count of commits and its own count of latched commits, and its verdict that they agree per scene. This is the primary evidence for "latched equals commits".
- Does not show: which register value the firmware read to count a latch, or that the DSS really latched. The count is the firmware's view of the driver, not an independent measurement. It does not show GO-bit timing inside a frame.
- Compared with the host: `scripts/am62p-console-compare.py board.txt host.txt`. The per-scene change (`+d`), the expected `+d`, `released`, `presented` and the `ok`/`FAIL` verdict are hard comparisons. The absolute `commits` and `latched` and the `vsyncs` total are soft fields (reported as `DIFF soft (not a failure)`), because they depend on what the driver did before scene 1 and on timing. A soft difference alone is therefore not a failure and not a pass criterion; do not report it as either.
- Weakness: a trace buffer that wrapped or was truncated loses lines. A scene with no line is `MISSING`, which is a failure of the comparison, not a result.

### 2. Register snapshots before and after a scene

The session saves a `regdump`-format snapshot (`scripts/am62p-dss-regs-README.md`) before and after a scene and diffs them: `python3 -I scripts/am62p-dss-regs-diff.py BEFORE AFTER` (`scripts/am62p-dss-regs-diff-README.md`).

- Shows: which plane and video-port fields differ between the two snapshots, including the video-port GO bit. The GO bit is visible only in `regdump`. A `drm-state` snapshot has no GO bit, so the diff never shows it there. A `drm-state` file therefore cannot support a GO-bit statement.
- Does not show: when inside the frame the bit was set or cleared. A snapshot is one instant. A GO bit read as clear after a scene means "no latch pending at that instant", not "every commit latched". A snapshot taken while the R5F owns the registers can race with the R5F's own writes. The diff compares two files and checks neither against the hardware.
- Caveat on trust: the field positions in `scripts/am62p-dss-regs.py` (the table in `scripts/am62p-dss-regs-README.md`) have not been checked against the kernel's tidss definitions. A separate plan item is checking them. Until that item reports, a GO-bit line in a diff is a pointer for the reader, not evidence. Say so in the report. Also, the `regdump` text is a capture format that the script itself defines; how the session obtains it from the board is part of the session's own recording, and the report names the method used.

### 3. The host reference cases

`backends/twoplane/tests/late_commit.rs` runs three cases through a fake panel that models the GO bit as its commit count: `late_commit_after_go_set`, `two_commits_one_frame`, `commit_without_vsync`. The fake panel latches only at its simulated frame start.

- Shows (as in `docs/twoplane-backend.md`, "GO-bit timing cases"): a commit after the latch and before the next vsync is counted but not latched, and latches at the next vsync; two commits before one vsync give one latch (the second's state), the first is reported DROPPED and released, and only the second is PRESENTED; a commit with no vsync is counted, not latched, reports nothing and releases nothing, and is held back, not lost. The test marks the DROPPED event and its release order as current behaviour; the backend doc does not specify them further. This is the reference for what to expect, and for reading a board difference.
- Safety buffer (`docs/twoplane-backend.md`, "Safety buffer release rule"): a safety buffer superseded on screen is released like any superseded buffer; the safety buffer on screen is never released. The host check is `backends/twoplane/tests/release_accounting.rs`. On the board, expect `released` to count superseded buffers only (inferred; no board run yet).
- Does not show: any behaviour of the AM62P DSS (what the hardware does when GO is set again before the copy, or when a shadow register is written between GO and the copy, is not answered by source: inferred only, see `docs/am62p-dss-gobit-source.md`). It is a model of the backend's accounting. A board result that differs from it means the model (or the study it follows) needs correction; one that matches it does not confirm the model.
- Related reference: `docs/twoplane-backend.md`.

## How the pieces combine

| question | counts as evidence | not enough alone |
|---|---|---|
| latched equals commits, per scene | RESULT lines (piece 1), hard fields, `ok` verdict | soft absolute counts |
| GO bit visible in hardware state | `regdump` diff (piece 2), after the field check item has reported | `drm-state`; the firmware counts |
| the board differs from the expected accounting | piece 1 hard DIFF, read against piece 3 | a soft DIFF |
| GO-bit timing inside a frame | not covered by this method | any of the three |

A claim "latched equals commits" in the report cites piece 1. A claim about the GO bit as a register value cites piece 2 and states whether the field positions had been checked when the session ran. Piece 3 is cited only as the expectation.

## Recording a result

Each statement in the report carries one of two states:

- **observed** (with the run's date, for example 2026-12-01): the evidence file of the session (console extract, snapshot pair, diff output) exists in the session directory, and the report names it. The date is the day of the run.
- **not measured**: the piece was not run, was unreadable (for example the trace buffer wrapped), or cannot show the thing (for example no `regdump`). Write the reason in one clause.

Do not write "passed" or "latched" without one of the two. Host results (piece 3, a comparison against the host reference) are labelled host, never observed. A scene whose line is missing is not measured. Keep board addresses and credentials out of the saved files.
