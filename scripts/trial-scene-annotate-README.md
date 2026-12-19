# trial-scene-annotate.py

Fills the `compositor=` fields of a `trial_advise` scene
([`docs/wp5-trial-advise.md`](../docs/wp5-trial-advise.md)) from two reads
of the DRI debugfs `state` file of one trial scene
([docs/wp5-compositor-trial-plan.md](../docs/wp5-compositor-trial-plan.md)
§5.D.1: take the dump twice and compare). Instead of typing what Weston did
with each view, the tool reads it off the kernel's plane assignment.

Python 3, standard library only. Run it with `-I`:

```sh
python3 -I scripts/trial-scene-annotate.py SCENE DUMP_A DUMP_B [--crtc N]
```

It prints the annotated scene to stdout and reports the interesting facts on
stderr. It only reads the three text files named on the command line; it
never opens debugfs itself - copy the dumps off the board first (same rule
as [drm-state-assign.py](drm-state-assign-README.md)).

## What it does

1. **Refuse on disagreement.** The two dumps must agree on the active planes,
   with the same rule as `drm-state-assign.py --diff` (CRTC, fb size, format,
   modifier, src, dst, zpos; fb ids, refcounts and the allocator are
   ignored). The parsing and the diff are not copied: the script loads
   `drm-state-assign.py` from its own directory as a module with `importlib`.
   If the dumps disagree, a message with one line per difference goes to
   stderr, nothing goes to stdout, and the exit status is 1.
2. **Match.** Each scene layer is matched to an active plane by all three
   of
   - the `crtc-pos` destination rectangle against the layer's
     `dst=x,y,w,h` (normalised to `WxH+X+Y`),
   - the framebuffer `size=` against the layer's `size=WxH`, and
   - the framebuffer format against the layer's `format=<fourcc>`.

   `src`, `zpos` and `modifier` are not compared - Weston may crop, order
   and allocate differently from the scene's assumption, and a match on
   geometry plus buffer shape is the comparison the trial wants.
3. **Annotate.** Matched views get `compositor=plane:<plane id>`, views with
   no matching plane get `compositor=renderer` (Weston drew them into another
   buffer). An existing `compositor=` token on a layer line is replaced in
   place; a missing one is appended at the end of the line's code, before any
   `#` comment. Every other token, comment and line - including `scene`,
   `output`, blank lines and comments - is kept, in order.

## CRTC selection

The active planes that take part in matching are those on one CRTC:

| given | CRTC used |
| --- | --- |
| `--crtc N` | N |
| no `--crtc`, scene has `output <id>` | that id (the scene's output id is the CRTC id here, as in `composition-drm`) |
| neither | every active plane |

If the selected CRTC has no active plane, every view reads
`compositor=renderer` and a note says so on stderr (exit stays 0).

## stderr reports

- `unmatched plane <id> (renderer output?)` - one per active plane on the
  CRTC that no view matched, typically Weston's primary plane carrying the
  renderer's output for views the scene composites. Planes involved in an
  ambiguity are not listed.
- `ambiguous: layer <name> matches planes <a>, <b>` - a layer matches more
  than one plane.
- `ambiguous: plane <id> matches layers <a> <b>` - a plane is matched by
  more than one layer.

Ambiguous layer lines are left exactly as they are (a previously typed
`compositor=` value stays, unverified, which stderr has just flagged);
unambiguous views are still annotated. Exit 3.

## Exit status

| status | meaning |
| --- | --- |
| 0 | the scene was annotated (stdout) |
| 1 | the two dumps do not agree on the active planes |
| 2 | usage or input error: missing argument, unreadable file, a scene `trial_advise` could not read (a `layer` line without a readable `size=`/`format=`/`dst=`, no layer lines at all), a dump without a `plane[N]` block |
| 3 | an ambiguous match; the involved layers are left unannotated |

## Test

```sh
sh scripts/trial-scene-annotate.test.sh
```

Fixtures are in `scripts/trial-scene-annotate-fixtures/`; they are synthetic
dumps in the drm_atomic print format that `drm-state-assign.py`'s samples
use, with scenes in the documented format, and hold no farm identifiers:

| File | Content |
| --- | --- |
| `views.scene` | three views: `video` on a scaled overlay plane, `panel` rendered (no plane of its shape), `cursor` with a hand-typed `compositor=plane:1` that must be replaced; a trailing comment on the cursor line |
| `views-a.state` | the scene on CRTC 39: plane 31 a full-screen XR24 primary (Weston's background, matches no view), plane 42 the NV12 overlay scaled to 960x540+100+100, plane 51 a 64x64 AR24 plane, plane 55 idle, an inactive CRTC 50 |
| `views-b.state` | the same scene with new fb ids and refcounts (agrees with a) |
| `views-c.state` | plane 42 moved by 20 px (disagrees with a) |
| `ambig.scene` | `video` matching two identical planes, `dup1`/`dup2` both matching plane 52, and `extra` cleanly matching plane 51 |
| `ambig-a.state` | planes 42 and 43 identical NV12 overlays, plane 51, plane 52 |
| `ambig-b.state` | the same with new fb ids (agrees with a) |

The synthetic samples are not an observation from a board.

## Limits

- The tool trusts the scene's `size=`/`format=`/`dst=` as recorded from the
  real clients (trial plan §5.A.4); it matches the dumps against them, it
  cannot check them.
- No `TEST_ONLY` commit and no kernel verdict - that is the harness's job;
  this tool only records what the kernel's current state says Weston chose.
- A scene with two views of identical shape but different intent (two
  same-sized same-place windows) is ambiguous by construction: it gets exit
  3 and the lines stay unannotated for a human to resolve, e.g. from Weston
  debug output.
