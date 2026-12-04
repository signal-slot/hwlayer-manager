# Judging the AR24/AB24 alpha picture on the Armadillo-X2 KVM

Criterion set before measuring, for the alpha case of the X2 board sessions (items x2-probe, x2-measure; SoW §5.3 evidence, counts toward no milestone). Nothing here is measured on a board. Tags: **observed 2026-11-28** = a fact recorded in [imx8mp-x2-board.md](imx8mp-x2-board.md) and its [observed dumps](platform-capabilities.md#nxp-imx8m-plus-lcdifv3); **read from source** = a kernel file recorded in [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md); **inferred** = reasoning or host arithmetic, including the synthetic dry run named below.

## The question

The primary plane lists AR24 and AB24, and a full-screen AR24 buffer passed `TEST_ONLY` (observed 2026-11-28) — but `TEST_ONLY` is a check acceptance, not a picture, and the recorded session left open whether the alpha channel changes the picture (observed 2026-11-28). This file fixes, before any commit, what each picture outcome means and how [camera-check.py](../scripts/camera-check.py) tells the cases apart.

## What the source reading says about the alpha byte

- Mainline `mxsfb/lcdif`: the `X`-variant formats map to the ARGB8888/ABGR8888 layer codes "but the alpha is not exposed"; no `alpha`, `pixel blend mode` or `zpos` property is created; the register map names layer 0 only, no blender; the `DISP_PARA` background-colour fields exist and are never written (read from source, `imx8mp-lcdif-source.md` sections 3–4).
- Vendor `imx-lcdifv3` (`lf-6.6.52-2.2.2`, plane file only read): advertises AR24 and AB24 and programs the layer format for the primary, but creates no alpha or blend property there, and overlay planes are a TODO; what it writes for AR24 beyond the format code was not read (read from source, section 9).
- The board's own `6.12.105-0-at` source was not read. No file read here says whether the hardware ignores the alpha byte or blends with it; the picture decides that (inferred).

## The pattern to commit

Plane 35, CRTC 37 (LCDIF3 → HDMI-A-1, the only connected output; plane 32 drives nothing), 1920x1080 at (0,0), unscaled, framebuffer added without a modifier flag (observed 2026-11-28 for the geometry rule, the cap, and the plane states). An AR24 pixel is the word `0xAARRGGBB`, alpha in the high byte (little-endian memory: B, G, R, A). Four full-height vertical bands, 480 px each:

| band | stored colour | alpha byte | AR24 word |
| --- | --- | --- | --- |
| `a00` | white (255,255,255) | 0x00 | 0x00FFFFFF |
| `a80` | white (255,255,255) | 0x80 | 0x80FFFFFF |
| `aff` | white (255,255,255) | 0xFF | 0xFFFFFFFF |
| `red` | red (255,0,0) | 0xFF | 0xFFFF0000 |

- Straight alpha: store the colour at full intensity and vary only the alpha byte. A premultiplied buffer would make the two outcomes below look identical (inferred; as the mismatch table of [alpha-mode-expect.py](../scripts/alpha-mode-expect.py) shows).
- `plane_commit`'s pattern writers fill 0xff in the alpha byte (read from the example source), so the bands need x2-probe's new pattern. `red` is the opaque control band: the fbdev console cannot show a solid red field, so it proves the pattern reached the screen.
- AB24 (`0xAABBGGRR`): same bands with the R and B bytes swapped (red band 0xFF0000FF, whites unchanged); its format acceptance is a separate x2-measure case, the judgement below identical.

## The two outcomes and the two expectation files

- **Outcome A — per-pixel alpha ignored**: the scan-out outputs each stored RGB as it is. All three white bands show full colour — `a00` included: alpha 0 shows white.
- **Outcome B — blended against black**: out = (alpha/255) × colour, so the bands darken in proportion: `a00` black, `a80` about (128,128,128), `aff` full colour.

`alpha-ignored.json` (hypothesis A; regions are band centres, kept away from band edges; tolerance 60 is the value the recorded X2 KVM frame passed at, distances 30.8–37.2, observed 2026-11-28):

```json
{
  "rotation": 0,
  "panel": "full",
  "tolerance": 60,
  "regions": [
    {"name": "a00", "rect": [0.07, 0.40, 0.18, 0.60], "expect": [255, 255, 255]},
    {"name": "a80", "rect": [0.32, 0.40, 0.43, 0.60], "expect": [255, 255, 255]},
    {"name": "aff", "rect": [0.57, 0.40, 0.68, 0.60], "expect": [255, 255, 255]},
    {"name": "red", "rect": [0.82, 0.40, 0.93, 0.60], "expect": [255, 0, 0]}
  ]
}
```

`alpha-vs-black.json` (hypothesis B): the file above with two values changed — `a00` `"expect": [0, 0, 0]` and `a80` `"expect": [128, 128, 128]`.

```
python3 scripts/camera-check.py FRAME.jpg alpha-ignored.json
python3 scripts/camera-check.py FRAME.jpg alpha-vs-black.json
```

Decision: exactly one `VERDICT: PASS` names the outcome. The files differ only at `a00` and `a80`, whose expectations are 441 and 220 apart, and camera-check's distance is Euclidean RGB, so no measured colour is within 60 of both (inferred). Both files failing means neither model holds: record the measured colours (`--json`) as a third behaviour; do not retune tolerances to force a verdict.

## Margins (inferred)

Computed and dry-run on the host against synthetic band frames, not the board. With the recorded KVM shift — commanded 255 measured 235, black floor near 16 (observed 2026-11-28) — outcome A measures `a00` near (235,235,235), outcome B near (16,16,16) and `a80` near (126,126,126). Against the wrong file the discriminating bands fail at distance 407–414 (`a00`) and 185–223 (`a80`); against the right file every band passes at distance ≤ 35. Recorded capture noise is at most 37.2 (observed 2026-11-28), so the margin over noise is at least 125. `scripts/alpha-mode-expect.py --overlay ffffff --alpha 128 --under 000000` models the same colours (`straight` #808080, `none` #ffffff, separable: 127 > 2×60).

## Capture practice (from the recorded 2026-11-28 X2 run)

- Hold at least 20 s and capture during the hold, after checking that the frame shows the `red` band: the KVM picture lagged the board by several seconds, and a frame 8 s into a 30 s hold showed the pattern (observed 2026-11-28).
- `panel full` and `rotation 0` are in the file (a KVM frame is upright and edge to edge); a JPEG frame needs Pillow or a PNG conversion; strip the saved frame's metadata with [check-photo-metadata.py](../scripts/check-photo-metadata.py), as the recorded capture was (observed 2026-11-28); keep regions away from band edges, per the KVM section of [camera-check-README.md](../scripts/camera-check-README.md).
- The picture is one evidence half: keep the commit log lines (`TEST_ONLY`, `COMMIT`, `RECOVER`, `RESTORE`) beside the verdict lines; run text outputs through [scrub-kms-dump.py](../scripts/scrub-kms-dump.py) into the session's record (a dated section of `docs/platform-capabilities.md`). No addresses or host names go into files.

## What stays unknown even after one clean verdict

- A hypothesis-B PASS shows the visible output is proportional to alpha, not how the driver produces it: the vendor register layer behind `lcdifv3_set_pix_fmt` was not read, and the read mainline map has no blender (read from source; open question 1 of [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md)).
- A premultiplied reading is observationally identical to "ignored" in this test: straight content premultiplied-blended over black shows the stored colour (inferred). Telling the two variants of "shown as stored" apart needs another pattern and is out of scope.
- The blend partner is unmeasured: the `DISP_PARA` background colour is never programmed by the read driver (read from source) and its reset value on this board is unknown. If `a00` measures a constant colour neither near-black nor white, or `a80` measures far from 128 (a gamma-space blend would give about 187), that is the third behaviour: record the colours, match neither file (inferred).
- Only the LCDIF3 → HDMI path the KVM sees is covered. LVDS-1 is forced off and enabling it is a boot-chain change out of scope; the GPU and 2D core are unread (open questions 1–2 of [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md)). A KVM frame shows the HDMI output, not a panel.
