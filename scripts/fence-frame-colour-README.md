# fence-frame-colour.py

Colour match of a screen picture against the two frames of the drm-harness
in-fence scenarios (`tools/drm-harness/src/fences.rs` `setup()`):

| frame | bottom plane (whole screen) | top plane (half size, centred) |
|-------|-----------------------------|--------------------------------|
| A     | green `10,C0,10`            | red `E0,10,10`                 |
| B     | yellow `F0,E0,00`           | blue `00,20,80`                |

```sh
python3 -I scripts/fence-frame-colour.py [--rotation 0|180] [--mode WxH]
    [--bottom-region X0,Y0,X1,Y1] [--top-region X0,Y0,X1,Y1] PICTURE...
```

Standard library only: PPM (P6) directly, JPEG through `jpeg_decode.py`
(Pillow is used instead, for any format it reads, when installed).

The top plane is `w/2 x h/2` at `(w/4, h/4)` of the mode (480,270 to
1440,810 at 1920x1080). The tool takes the mean colour of a patch of the
region where only the bottom plane shows (`0.0625,0.40 - 0.1875,0.60` of the
picture, fractions so any picture size maps the mode) and of a central patch of
the top plane (`0.40,0.40 - 0.60,0.60`). The KVM sees the HDMI picture
directly, so there is no perspective; `--rotation 180` mirrors the regions.
`--bottom-region` / `--top-region` override the patches (fractions of the
picture). `--mode` is only checked for syntax: the regions are fractions.

One line per picture:

```
SCREEN-FRAME file=<name> frame=A|B|none|unknown bottom=R,G,B top=R,G,B
```

- `A` / `B`: both patches are near that frame's reference colours and clearly
  nearer than to the other frame.
- `none`: near-black, or the two patches are almost the same colour (a
  uniform picture): no signal or the KVM shows nothing.
- `unknown`: anything else (ambiguous, wrong colours, other content).

Exit 0 when every picture was classified (including `none` and `unknown`), 2
on usage or an unreadable picture.

## What this does not prove

It is a colour match at two patches, nothing more. A picture alone is not
proof that a fence held a frame: a KVM still can be stale or lag the display,
and a matching picture says nothing about when it was taken. The board page
judges the pictures together with the harness log (`step` times, `FENCE-SIGNAL`,
the `fence_hold` record and the VERDICT line) and says what it could not
measure. Capacity of the KVM colour chain is not calibrated; the printed
`bottom=`/`top=` values are there so the page can quote them.
