# Judging the AR24/AB24 alpha picture on the Armadillo-X2 KVM

Criterion set before measuring, for the alpha case of the X2 board sessions (items x2-probe, x2-measure; SoW §5.3 evidence, counts toward no milestone). Nothing here is measured on a board. Tags: **observed 2026-11-28** = a fact recorded in [imx8mp-x2-board.md](imx8mp-x2-board.md) and its [observed dumps](platform-capabilities.md#nxp-imx8m-plus-lcdifv3); **read from source** = a kernel file recorded in [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md); **inferred** = reasoning or host arithmetic, including the synthetic dry run named below.

## The question

The primary plane lists AR24 and AB24, and a full-screen AR24 buffer passed `TEST_ONLY` (observed 2026-11-28) — but `TEST_ONLY` is a check acceptance, not a picture, and the recorded session left open whether the alpha channel changes the picture (observed 2026-11-28). This file fixes, before any commit, what each picture outcome means and how [camera-check.py](../scripts/camera-check.py) tells the cases apart.

## What the source reading says about the alpha byte

- Mainline `mxsfb/lcdif`: the `X`-variant formats map to the ARGB8888/ABGR8888 layer codes "but the alpha is not exposed"; no `alpha`, `pixel blend mode` or `zpos` property is created; the register map names layer 0 only, no blender; the `DISP_PARA` background-colour fields exist and are never written (read from source, `imx8mp-lcdif-source.md` sections 3–4).
- Vendor `imx-lcdifv3` (`lf-6.6.52-2.2.2`, plane file only read): advertises AR24 and AB24 and programs the layer format for the primary, but creates no alpha or blend property there, and overlay planes are a TODO; what it writes for AR24 beyond the format code was not read (read from source, section 9).
- The board's own `6.12.105-0-at` source was not read. No file read here says whether the hardware ignores the alpha byte or blends with it; the picture decides that (inferred).

## The pattern to commit

Plane 35, CRTC 37 (LCDIF3 → HDMI-A-1, the only connected output; plane 32 drives nothing), 1920x1080 at (0,0), unscaled, framebuffer added without a modifier flag (observed 2026-11-28 for the geometry rule, the cap, and the plane states). The pattern is what `lcdif_probe alpha` draws (read from source, `crates/composition-drm/examples/lcdif_probe.rs`: `QUADRANT_RGB`, `QUADRANT_ALPHA`, `quadrant_of`, `fill_alpha_quadrants`, `alpha`): four quadrants of one colour, `#ff8000` = (255,128,0), differing only in the alpha byte, printed as `LAYOUT alpha rgb=#ff8000 tl=0x00 tr=0x40 bl=0xc0 br=0xff`.

Quadrant geometry at 1920x1080 (read from source: a pixel is in the right half if x >= width/2 and in the lower half if y >= height/2): tl x 0–959, y 0–539; tr x 960–1919, y 0–539; bl x 0–959, y 540–1079; br x 960–1919, y 540–1079.

An AR24 pixel is the word `0xAARRGGBB`, alpha in the high byte (little-endian memory: B, G, R, A; read from source, `[b, g, r, a]`):

| quadrant | alpha byte | AR24 word | AB24 word |
| --- | --- | --- | --- |
| `tl` | 0x00 | 0x00FF8000 | 0x000080FF |
| `tr` | 0x40 | 0x40FF8000 | 0x400080FF |
| `bl` | 0xC0 | 0xC0FF8000 | 0xC00080FF |
| `br` | 0xFF | 0xFFFF8000 | 0xFF0080FF |

- AB24 is `0xAABBGGRR` (ABGR8888; memory R, G, B, A, read from source `[r, g, b, a]`): the same colour with the R and B bytes swapped in the word, so the displayed colour is again (255,128,0). Its format acceptance is a separate x2-measure case; the judgement below is identical.
- The probe holds three pictures in turn, each for `--seconds`: XR24 (reference: the same alpha values sit in the X byte, which is ignored), then AR24, then AB24; `PHASE alpha format=...` is printed when each goes up (read from source). If an XR24/AR24/AB24 commit fails, the line `RESULT alpha format=... commit=...` says so and no picture is held for it.
- Straight alpha: the colour is stored at full intensity and only the alpha byte varies. A premultiplied buffer would make the two outcomes below look identical (inferred; as the mismatch table of [alpha-mode-expect.py](../scripts/alpha-mode-expect.py) shows).
- `plane_commit`'s pattern writers fill 0xff in the alpha byte (read from the example source), so this pattern needs the `lcdif_probe` example. `br` (alpha 0xFF) is the opaque control: it shows the orange colour in both outcomes and proves the pattern reached the screen (the fbdev console cannot show a solid orange field; inferred).

## The two outcomes and the two expectation files

- **Outcome A — per-pixel alpha ignored**: the scan-out outputs each stored RGB as it is. All four quadrants show (255,128,0) — `tl` included: alpha 0 shows full colour; AR24 and AB24 look like the XR24 reference.
- **Outcome B — blended against black**: out = (alpha/255) × colour, so the quadrants darken in proportion: `tl` black (0,0,0), `tr` about (64,32,0), `bl` about (192,96,0), `br` (255,128,0).

`alpha-ignored.json` (hypothesis A; regions are quadrant centres, kept away from the quadrant edges at x = 0.5 and y = 0.5; tolerance 60 is the value the recorded X2 KVM frame passed at, distances 30.8–37.2, observed 2026-11-28):

```json
{
  "rotation": 0,
  "panel": "full",
  "tolerance": 60,
  "regions": [
    {"name": "tl", "rect": [0.15, 0.15, 0.35, 0.35], "expect": [255, 128, 0]},
    {"name": "tr", "rect": [0.65, 0.15, 0.85, 0.35], "expect": [255, 128, 0]},
    {"name": "bl", "rect": [0.15, 0.65, 0.35, 0.85], "expect": [255, 128, 0]},
    {"name": "br", "rect": [0.65, 0.65, 0.85, 0.85], "expect": [255, 128, 0]}
  ]
}
```

`alpha-vs-black.json` (hypothesis B): the file above with three values changed — `tl` `"expect": [0, 0, 0]`, `tr` `"expect": [64, 32, 0]`, `bl` `"expect": [192, 96, 0]`.

```
python3 scripts/camera-check.py FRAME.jpg alpha-ignored.json
python3 scripts/camera-check.py FRAME.jpg alpha-vs-black.json
```

Run both files on the frame of each phase (XR24, AR24, AB24) and compare AR24 and AB24 against the XR24 frame.

Decision: exactly one `VERDICT: PASS` names the outcome. The files differ at `tl`, `tr` and `bl`, whose expectations are 285, 214 and 71 apart (Euclidean RGB, as in camera-check); `tl` and `tr` are more than 2×60 apart, so no measured colour is within 60 of both there, while `bl` alone is not separable at that tolerance (inferred). Both files failing means neither model holds: record the measured colours (`--json`) as a third behaviour; do not retune tolerances to force a verdict.

## Margins (inferred)

Host arithmetic, not a board measurement (the earlier synthetic dry run was for the vertical-band layout and is not carried over). With the recorded KVM shift — commanded 255 measured 235, black floor near 16 (observed 2026-11-28) — outcome A measures each quadrant near (235,120,16) and outcome B `tl` near (16,16,16). The discriminating quadrants `tl` and `tr` are far apart in both files; `bl` is the weak one and is judged together with them, not alone. Recorded capture noise is at most 37.2 (observed 2026-11-28). `scripts/alpha-mode-expect.py` models the blend colours for a given overlay, alpha and under-colour.

## Capture practice (from the recorded 2026-11-28 X2 run)

- Hold at least 20 s and capture during the hold, after checking that the frame shows the orange quadrant pattern (not the console): the KVM picture lagged the board by several seconds, and a frame 8 s into a 30 s hold showed the pattern (observed 2026-11-28).
- `panel full` and `rotation 0` are in the file (a KVM frame is upright and edge to edge); a JPEG frame needs Pillow or a PNG conversion; strip the saved frame's metadata with [check-photo-metadata.py](../scripts/check-photo-metadata.py), as the recorded capture was (observed 2026-11-28); keep regions away from quadrant edges, per the KVM section of [camera-check-README.md](../scripts/camera-check-README.md).
- The picture is one evidence half: keep the commit log lines (`TEST_ONLY`, `COMMIT`, `RECOVER`, `RESTORE`) beside the verdict lines; run text outputs through [scrub-kms-dump.py](../scripts/scrub-kms-dump.py) into the session's record (a dated section of `docs/platform-capabilities.md`). No addresses or host names go into files.

## What stays unknown even after one clean verdict

- A hypothesis-B PASS shows the visible output is proportional to alpha, not how the driver produces it: the vendor register layer behind `lcdifv3_set_pix_fmt` was not read, and the read mainline map has no blender (read from source; open question 1 of [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md)).
- A premultiplied reading is observationally identical to "ignored" in this test: straight content premultiplied-blended over black shows the stored colour (inferred). Telling the two variants of "shown as stored" apart needs another pattern and is out of scope.
- The blend partner is unmeasured: the `DISP_PARA` background colour is never programmed by the read driver (read from source) and its reset value on this board is unknown. If `tl` measures a constant colour neither near-black nor the stored colour, or `tr` measures far from a quarter of the stored colour (a gamma-space blend would be brighter), that is the third behaviour: record the colours, match neither file (inferred).
- Only the LCDIF3 → HDMI path the KVM sees is covered. LVDS-1 is forced off and enabling it is a boot-chain change out of scope; the GPU and 2D core are unread (open questions 1–2 of [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md)). A KVM frame shows the HDMI output, not a panel.
