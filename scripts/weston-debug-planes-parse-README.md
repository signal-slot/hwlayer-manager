# weston-debug-planes-parse

Turns a Weston log that carries the **`drm-backend`** debug scope into the
plane assignment the DRM backend reported: per repaint and per output, and per
view, the final placement (a plane id and its type, or renderer composition),
plus the reason lines Weston logged for views that were **not** placed on a
plane. This is the second assignment source of
`docs/wp5-compositor-trial-plan.md` §5.D.2; the first is the kernel's debugfs
state dump, read by `scripts/drm-state-parse.py`.

Python 3 standard library only. Run with `-I`, and pass every path as an
argument:

    python3 -I scripts/weston-debug-planes-parse.py [--json] [--last] [FILE|-]

It never touches a device, a board, DRM, debugfs or any configuration. It reads
a file or stdin, so the caller saves the log first (`weston -l`, the flight
recorder dump, or `weston-debug -o`) and hands the text over.

## The strings come from Weston 12.0.5

Every message pattern in the parser is one **quoted in
`docs/weston-plane-debug-source.md`**, which was read from upstream Weston
12.0.5 at tag `12.0.5` (commit `3d2cd99`). The parser adds no format of its
own.

**Another Weston version may print different strings: not checked.** The
NanoPC-T6's version is being read by a separate item (`weston-src-read`), and
nothing here was compared against it, against NXP's `weston-imx` fork, or
against a log from any board. If a build differs, its lines come out as
*unrecognised* or *unparsed* (below) rather than being mis-parsed — that is the
intended failure mode.

## Weston 14.0.2 lines

The 12.0.5 strings above are unchanged and their output is byte-identical to
before. On top of them the parser reads the 14.0.2 strings listed in
`docs/weston-14.0.2-state-propose-delta.md`, checked against upstream
`libweston/backend-drm/state-propose.c` at tag `14.0.2`:

| 14.0.2 line | What the parser reports |
|---|---|
| `[repaint] view %p on underlay plane %lu` (the plane name now comes from `drm_output_get_plane_type_name`) | a plane placement whose type is `underlay`: `view ...: plane 80 (underlay)`; in `--json` `plane_type` is `underlay` |
| `[plane] could not use overlay planes, attempting to find underlay plane` | reason `underlay-search` on the view being evaluated, once per view; also a `plane-underlay-search` plane note |
| `[plane] not adding plane %d to candidate list: ... hole on primary plane will not work` | the refused hole: reason `hole-refused: plane N: <full text>` on the view being evaluated (a view with no plane ends as `renderer`, so the reason sits under the renderer fallback); also a `plane-hole-refused` plane note |
| `[plane] next overlay zpos to use %lu, next underlay zpos to use %lu` | plane note `plane-next-zpos-split`, detail `overlay N underlay M` |
| `[view] not assigning view %p to a plane (occluded by renderer views), current lowest zpos change to %lu` | reason `not-assigning`, detail `occluded by renderer views, current lowest zpos change to N` |
| `[view] not assigning view %p to plane: renderer-only mode` | reason `not-assigning: renderer-only mode` |
| `[view] view %p will be placed on the renderer` | reason `renderer-fallback` (no detail) |

Limits: the plane-walk lines carry no view pointer, so they are attached to the
view of the **last** `[view] evaluating view` line of the repaint. The text is
a reading of the source, not checked against a 14.0.2 board log. Lines of 14.0.2
that are not listed here (the cursor lines tagged `[%s]`, the in-fence reject)
still show up as unrecognised or unparsed.

## What it prints

Plain text, one block per repaint:

    output HDMI-A-1 (id 82): repaint 1: composition planes-only
      view 0x55d100010240: plane 79 (overlay)
      view 0x55d100010280: plane 78 (primary)
      view 0x55d1000102c0: renderer
        reason (line 9): not-assigning: on multiple outputs
    summary: outputs=1 repaints=1 views=3 plane=2 renderer=1 not-placed=0

A view is `plane <id> (<type>)` when the backend logged the final
`[repaint] view %p on <primary|overlay|cursor> plane %lu` line, `renderer` for
`[repaint] view %p using renderer composition`, and `not-placed` when the
repaint reported no final line for it at all. Reason kinds are `not-assigning`
(`[view] not assigning view %p to plane (<reason>)`), `ignoring`
(`[view] ignoring view %p ...`) and `test-failed`
(`[view] not placing view %p on plane %lu: atomic test failed`).

Outputs are grouped, in the order their first repaint appeared, and repaints
are numbered **per output** from 1. The `index` is therefore not a global log
position; `line` inside each record is the 1-based line of the input.

### `--json`

One JSON document on stdout: `outputs` (each with `repaints`, and each repaint
with `composition`, `complete`, `strategy`, `plane_notes`, `kernel`, `atomic`
and `views`), plus `startup`, `counts`, `unparsed_tag_lines`,
`preamble_lines` and `unknown_lines`. Each view record carries `view`, `line`,
`placement`, `plane_id`, `plane_type`, `final_line`, `provisional_plane_id`,
`test_failed`, `computed_zpos`, `placed_type` and `reasons`.

The text form reports placement and reasons only. `--json` additionally keeps
the commit context — whether a `testing` (TEST_ONLY) or `applying` state
followed each repaint, the `[PLANE:%lu] FORMAT:` and property-write lines, and
a failed commit — because that is what a trial record needs to say whether
Weston's intent survived the commit. The note is explicit that the TEST_ONLY
verdict itself is **not** in this log.

### `--last`

Keeps only the last **complete** repaint of each output. A repaint counts as
complete once the backend logged at least one final per-view placement line,
which is what `drm_assign_planes` emits at the end of its per-output pass. An
output whose repaints are all incomplete is left out. This is the option for a
trial scene: drive one scene, then read the assignment that was actually in
force, without wading through the repaints before it.

## Where the source note leaves a string open

`docs/weston-plane-debug-source.md` quotes some strings only partly. In each
case the parser matches **the documented prefix only** and keeps the remainder
as opaque text, rather than guessing a format:

| Line in the note | What is quoted | How it is handled |
|---|---|---|
| `[view] ignoring view %p ...` (775, 782, 801) | prefix only; the three call sites differ | prefix matched, rest kept verbatim as `detail` |
| `[plane] not trying plane %d: ...` (581, 589, 596) | the whole string for the first reason, `...` for the other two | prefix `[plane] not trying plane <N>:` matched, rest kept as `reason` |
| `[atomic] drmModeAtomicCommit` / `... (no tear fallback)` (1482, 1488) | the second elides the prefix | prefix matched; `no tear fallback` in the rest selects the `commit-no-tear` kind |
| `[repaint] Using %s composition` (1018) | the mode-name set is not given | name kept as opaque text, not validated |
| `[view] view %p has been placed to %s plane ...` (644) | the plane-name set for this line is not given | one word accepted, stored as `placed_type`, kept apart from the final line's `plane_type` |

Two more limits worth knowing:

- **The view pointer.** `%p` is matched as `0x` followed by hex, which is how
  glibc prints it. That shape was **not checked against a board log**. A
  pointer that does not match makes the line unrecognised, not mis-parsed.
- **Line prefixes.** The note documents no prefix on a `drm_debug` line, apart
  from the tabs it says show nesting. Leading whitespace is stripped. If a
  line carries a *journal or flight-recorder* prefix before the tag, the parser
  retries with everything before the first `[` removed; that is tolerance, not
  a documented format, and a prefix containing a `[` defeats it.

A view that Weston rejects at plane level (`[plane] not trying plane %d: ...`)
is recorded under the repaint as `plane_notes`, **not** attached to a view:
the note does not say which view a plane rejection was about, so attaching one
would be a guess. Such a view shows as `not-placed` with no reason line.

## Exit status and unrecognised lines

- `0` — at least one drm-backend line was recognised.
- `1` — nothing was recognised at all.
- `2` — the input file could not be read.

Unrecognised lines are **not fatal**: they are counted, listed on stderr (the
first eight, then a count), and reported as `unknown_lines` in the JSON. They
never change the exit status. A line whose tag is known but whose text matches
nothing documented is counted separately as `unparsed_tag_lines`, with a stderr
note that the Weston build may differ from 12.0.5 — that is the signal to
re-read `state-propose.c` for the build actually on the board.

## Fixtures

`scripts/weston-debug-planes-parse-fixtures/` holds six logs. **All are
synthetic**: written for this parser from the strings quoted in
`docs/weston-plane-debug-source.md` (the two `weston14-*` ones from
`state-propose.c` 14.0.2, with a `#` header that says so; the header lines are
reported as unrecognised on stderr, which is harmless), with invented pointers, plane ids, output
names and view counts. None is a capture from a board, and none was checked
against a real Weston. They are fixtures, not evidence.

| Fixture | What it covers |
|---|---|
| `planes-only.log` | one output, one repaint; two views on planes, one on renderer with a `not-assigning` reason |
| `two-outputs.log` | two outputs, five repaints: planes-only, mixed with a failed atomic test and an ignored view, renderer-only, a no-tear fallback commit, one unrecognised line, and a trailing repaint with no final line (for `--last`) |
| `startup-and-scene-graph.log` | startup capability lines, `zpos property not found`, a scene-graph dump, `FORMAT:` and property writes, and a failed commit |
| `weston14-underlay.log` | Weston 14.0.2: a mixed repaint with a view on an underlay plane, the underlay search line, split zpos lines and a renderer fallback (header marks it synthetic) |
| `weston14-hole-refused.log` | Weston 14.0.2: a refused hole on the primary, an occluded-by-renderer view, and a renderer-only repaint (header marks it synthetic) |
| `no-drm-backend-lines.log` | no drm-backend line at all: exit status 1 |

## Test

    sh scripts/weston-debug-planes-parse.test.sh