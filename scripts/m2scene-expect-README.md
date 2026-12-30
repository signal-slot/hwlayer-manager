# m2scene-expect

`scripts/m2scene-expect.py` prints the expectation file (JSON) that
`scripts/camera-check.py` takes for the fixed two-layer scene that
`crates/composition-drm/examples/m2scene.rs` draws with `--profile generic`.
Python 3, standard library only. No board, camera or picture is used.

## Usage

```sh
python3 scripts/m2scene-expect.py --width 1920 --height 1080 > expect.json
python3 scripts/m2scene-expect.py --width 800 --height 480 --plane-alpha 0xffff > expect.json
python3 scripts/m2scene-expect.py --width 1920 --height 1080 --top-format NV12 > expect.json
python3 scripts/camera-check.py picture.png expect.json --panel full --rotation 0
```

- `--width W --height H`: the panel's mode (required).
- `--plane-alpha A`: the value given to `m2scene --plane-alpha` (decimal or
  0x-hex). Default `0x8000`, the scene's own. Any other value is the documented
  variant, not the scene; the expected top colour changes with it.
- `--top-format AR24|NV12|YUYV`: the value given to `m2scene --top-format`.
  Default `AR24`, the scene's own (no option there). `NV12` and `YUYV` are the
  YUV-top variant; see below.

The output is deterministic: `rotation 0`, `panel full`, tolerance 40
(camera-check's default) and three regions.

| region | what it covers | expected RGB |
|---|---|---|
| `base_tl` | top-left corner area, base only | 32,32,32 |
| `base_br` | bottom-right corner area, base only | 32,32,32 |
| `top_over_base` | middle half of the top rectangle | top blended over base at the plane alpha: 16,112,144 at 0x8000; 0,192,255 at 0xffff |

## The YUV-top variant

With `--top-format NV12` or `YUYV`, `m2scene` draws the same top colour
(RGB 0,192,255) converted to limited-range BT.601, and rounds the top size down
to even numbers (minimum 2). The script rounds the rectangle the same way. The
expected colours stay the RGB ones. A panel path that decodes these values as
BT.709 instead shifts the opaque colour by about 15 at most per channel (green
192 to about 177; red and blue do not move; computed, not observed). That is
inside the tolerance of 40.

## What it mirrors

Constants and functions of `m2scene.rs`: `HALF_ALPHA` (0x8000), `BASE_PIXEL`
(0x20,0x20,0x20), `TOP_PIXEL` (B,G,R = 0xff,0xc0,0x00, so RGB 0,192,255),
`scene()` (base fills the output; top destination at x = W*500/1280,
y = H*300/800) and `top_size()` (W/3 x H/3). The same list is a comment in the
script; change both when the scene changes. The rectangles scale with the mode;
the colours do not.

## What it judges

Only that the scene is on the panel: a dark grey background with a lighter,
blended rectangle in the expected place. It makes no timing, latency,
milestone (M1, M2, M3) or conformance claim. A pass says nothing about frame
pacing or the planes the driver used.

## Findings

- The blend is computed as `top*a + base*(1-a)` with `a = alpha/65535`
  (premultiplied, opaque top pixel). A panel or driver that blends differently
  (gamma, a different alpha scale) can differ by more than the tolerance; the
  region would then fail although the scene is on the panel. Judge such a
  board by its picture, then widen the tolerance by hand.
- Region edges are not expressed: camera-check compares region means only, so
  the exact rectangle position and size (boundaries) are not checked. The
  regions are kept clear of the edges on purpose.
- The scene's `--dry-run` and the modelled 1280x800 `DOC_SIZE` are not
  covered; only a real mode size is.
- m2scene scales the top rectangle from the mode; if a driver scans out a
  different mode than the one passed in `--width/--height`, the regions are
  wrong.

## Test

`sh scripts/m2scene-expect.test.sh` checks exact output for 1920x1080,
800x480, the alpha variant and the YUV-top rectangle, and runs the output through camera-check's own
checker on a synthetic picture (pass with the top layer, fail without it).
