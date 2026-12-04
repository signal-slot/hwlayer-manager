# drm-state-assign.py

Reads the atomic state that the kernel writes to the DRI debugfs `state` file
(`/sys/kernel/debug/dri/<N>/state`, needs root on the board) and prints which
planes are active, on which CRTC, with which buffer and geometry. It serves the
board runs and the compositor trial
([docs/wp5-compositor-trial-plan.md](../docs/wp5-compositor-trial-plan.md),
§5.D.1 and §5.B.4: take the dump twice and compare).

Python 3, standard library only. Run it with `-I`:

```sh
python3 -I scripts/drm-state-assign.py DUMP           # markdown table
python3 -I scripts/drm-state-assign.py --json DUMP    # same data as JSON
python3 -I scripts/drm-state-assign.py --diff A B     # do two dumps agree?
```

`DUMP` is a file or `-` for stdin. The script only reads text; it never opens
debugfs itself. Copy the file off the board first.

## Input

The format of `drm_atomic_plane_print_state`, `drm_atomic_crtc_print_state` and
`drm_atomic_connector_print_state` (`drivers/gpu/drm/drm_atomic.c`):
`plane[N]: name`, then `crtc=`, `fb=`, the framebuffer lines (`allocated by =`,
`format=`, `modifier=`, `size=`), `crtc-pos=`, `src-pos=` (16.16 fixed point
printed as `W.FFFFFFxH.FFFFFF+X.FFFFFF+Y.FFFFFF`), `rotation=`,
`normalized-zpos=`; and the `crtc[N]` and `connector[N]` blocks. The compact
form with several `key=value` pairs on a line, as quoted in
[docs/platform-capabilities.md (BCM2711 section)](../docs/platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal),
is read too. Unknown keys are kept and ignored. Lines under `layers:` (per-plane
`size[N]=`, `pitch[N]=`, and the GEM `obj[N]:` lines with `size=<bytes>`,
`name=`, `refcount=`) are skipped, so they do not overwrite the framebuffer's
own `size=WxH`. The parser was checked against the observed dump
`docs/platform-capabilities.md` (BCM2711 section).

A plane is active when its `crtc` is not `(null)` and its `fb` is not 0.

## Output

Table columns: plane id, plane name, CRTC id (and name, resolved from the
`crtc[N]` blocks), fb size, fb format (fourcc), src and dst as `WxH+X+Y`
(fractions printed only when not zero), and zpos (`normalized-zpos`, hex in the
dump, decimal here). Rows are ordered by CRTC, zpos, plane id.

`--json` prints `planes` (the same rows plus `fb`, `modifier`, `allocated_by`),
`crtcs` (id, name, enable, active) and `connectors` (id, name, crtc).

`--diff A B` compares per plane the CRTC, fb size, format, modifier, src, dst
and zpos, and which planes are active. It ignores fb ids, refcounts and the
allocator, which change between two dumps of the same scene. It prints
`AGREE: ...` and exits 0, or `DISAGREE: ...` with one line per difference and
exits 1. Exit 2 is a usage or input error (also for any command when the file
has no `plane[N]` block). With `--json` it prints `{"agree", "differences"}`.

## Test

```sh
bash scripts/drm-state-assign.test.sh
```

Samples are in `scripts/testdata/drm-state-assign/`:

| File | Content |
| --- | --- |
| `two-planes-a.state` | Synthetic, built from the print functions of the kernel source: two active planes on one CRTC (zpos 0 and 1), one idle plane, two CRTCs, two connectors. Ids follow the i.MX95 numbering, names and sizes are invented. |
| `two-planes-b.state` | The same scene with new fb ids and refcounts (agrees with a). |
| `two-planes-c.state` | zpos of both planes swapped and plane 51 moved by 20 px (disagrees with a). |
| `cm4-excerpt.state` | Excerpt of the CM4 snapshot in `docs/platform-capabilities.md` (BCM2711 section), in compact form. |
| `cm4-full-run.state` | Scrubbed excerpt of `docs/platform-capabilities.md` (BCM2711 section), section "during run B", in the full kernel format (with `layers:` and `obj[0]:`). Observed on a CM4, 2026-11-28. |
| `cm4-full-restored.state` | The same file's section "after the session (restored)"; plane 127 is idle there. |

The synthetic samples are not an observation from a board.
