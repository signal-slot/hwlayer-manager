# Judging one KVM picture of the m2scene scene with camera-check

Status: method page, written 2026-11-29. No picture was taken and no device was used for it. Every statement is tagged **read from source**, **observed <date>** or **inferred**. Nothing here is observed on a KVM frame of `m2scene`; no such frame is cited.

**A picture check says nothing about M1, M2 or M3.** It belongs to the non-milestone board figures of plan 475 (SoW §10, `docs/open-issues.md` X-04). It confirms that the scene is on the HDMI output of a board during a metrics session. It is not milestone evidence (inferred).

Sources: `scripts/camera-check.py`, `scripts/camera-check-README.md`, `crates/composition-drm/examples/m2scene.rs`. `scripts/m2scene-expect.py` does not exist on the base this page was written on, so no expectation file is cited; the example below is built by hand from the scene (inferred) and is not a tested file.

## What `--panel full` and `--rotation 0` mean

- `--panel full` (read from source, `panel_corners` in `scripts/camera-check.py`): the panel corners are the picture's own corners after rotation, `(0,0)`, `(w-1,0)`, `(w-1,h-1)`, `(0,h-1)`. It overrides `"panel"` in the expectation file. `--panel auto` instead looks for a bright area in a dark surround, which a KVM frame does not have (read from source, README "Using a KVM capture").
- `--rotation 0` (read from source, `prepare`): no rotation. Without `--rotation` the script uses `"rotation"` from the file, and 180 if the file has none, because the board camera sees the panel upside down. Only 0, 90, 180 and 270 are accepted.
- Regions are fractions of the picture, `rect = [u0, v0, u1, v1]`, u right, v down. The capture size therefore does not matter (read from source). Each region is the mean of a 16x16 sample grid; the distance is the Euclidean RGB distance to `expect`; the region passes if the distance is within `tolerance` (default 40 at top level, per-region override) (read from source).

Command (read from source, README):

```
python3 scripts/camera-check.py frame.png expect.json --panel full --rotation 0
```

PNG and PPM load without Pillow. A JPEG frame needs Pillow or conversion to PNG (read from source, README).

## Where the expected regions come from

The scene is fixed by `m2scene.rs` (read from source: function `scene`, constants `BASE_PIXEL`, `TOP_PIXEL`, `HALF_ALPHA`). With output size W x H, the mode the backend reports:

| Layer | Geometry | Pixels | Tag |
| --- | --- | --- | --- |
| `base` | full output, z_order 0 | opaque dark grey, R=G=B=0x20 (32,32,32) | read from source |
| `top` | W/3 x H/3 at (W*500/1280, H*300/800), z_order 1, plane alpha default 0x8000 | opaque (R,G,B) = (0, 192, 255) from the ARGB8888 byte order B,G,R,A = ff,c0,00,ff | geometry read from source; the RGB reading of the byte order is inferred (the source comment says "light blue") |

As fractions of the picture, `top` covers u 0.3906..0.7240 and v 0.3750..0.7083 (inferred from the formulas above; integer division moves the edge by under one pixel). Everything outside that rectangle shows `base`.

Expected colours (inferred, not yet compared with any capture):

- Base only, for example `rect [0.05, 0.05, 0.30, 0.25]`: (32, 32, 32).
- Top with `--plane-alpha 0xffff` (opaque): (0, 192, 255).
- Top with the default 0x8000 and a driver that blends premultiplied: about 0.5*(0,192,255) + 0.5*(32,32,32) = (16, 112, 143). This depends on the driver's blend formula and on the KVM's colour handling; the README says to record the measured colour rather than assume it (read from source, README "50% plane alpha").
- Keep regions well inside one area, away from edges, because scaling and compression blur them (read from source, README). For `top`, for example `rect [0.45, 0.45, 0.65, 0.62]`.

A hand-built expectation (inferred; the tolerance is a starting point, to be tightened only after a calibration frame of the same KVM):

```json
{
  "rotation": 0,
  "panel": "full",
  "tolerance": 60,
  "regions": [
    {"name": "base", "rect": [0.05, 0.05, 0.30, 0.25], "expect": [32, 32, 32]},
    {"name": "top",  "rect": [0.45, 0.45, 0.65, 0.62], "expect": [16, 112, 143]}
  ]
}
```

If a board only accepts the scene through the `--plane-alpha` variant, the `top` expectation follows the alpha used, and the picture is marked as a variant (inferred).

## What a pass or fail line looks like

Read from source (`report` in `scripts/camera-check.py`): one line per region, then a verdict.

```
PASS  base             measured ( ... ) expected ( 32.0, 32.0, 32.0) distance    x.x tol  60.0
FAIL  top              measured ( ... ) expected ( 16.0,112.0,143.0) distance    x.x tol  60.0
VERDICT: FAIL
```

The numbers are placeholders for the layout, not output of a run. Exit status is 0 for `VERDICT: PASS`, 1 for `VERDICT: FAIL`, 2 for a usage or input error such as an unreadable file or a region outside the picture (read from source). `--json` prints the same result as JSON (read from source). A pass means each sampled mean lies within tolerance, nothing more (inferred).

The distance column shows the margin. Base grey (32,32,32) and a blended top (16,112,143) are about 138 apart (inferred, arithmetic), so a tolerance of 60 separates them; a tolerance above about 138 would stop doing so.

## What a KVM capture can and cannot show

- It shows the HDMI signal the display pipeline sent to the KVM, edge to edge, with no perspective, surround or room light (read from source, README). It is not a photograph of a panel.
- It does not show a DSI or LVDS panel, its timing, backlight or colour response (read from source, README). On the reTerminal the NanoKVM captured HDMI-A-1 while DSI-1 was the other connected connector (observed 2026-11-28, `docs/platform-capabilities.md` (BCM2711 section)). So a picture says nothing about a DSI output (inferred).
- With more than one connector, the log must say which connector `m2scene` drove; the picture does not (read from source, README).
- It is not bit exact: scaling and compression make it a check of colour regions and layout. Limited-range conversion in the KVM is possible and unmeasured (read from source, README).
- It cannot show that two hardware planes were used rather than one flattened buffer; the plane assignment in the log does. The picture is the visual half only, and a picture without its log, or a log without the picture, is not a pass (read from source, README).
- It can fail to capture at all. The only KVM attempt on an STM32MP257F-DK recorded so far gave no picture because the KVM's MCP relay path failed, so no frame was checked (observed 2026-11-28, `docs/platform-capabilities.md` (STM32MP257 section)).
- A KVM may capture nothing at some low display modes. This was reported by an earlier recon of plan 475, whose date is not recorded on this page; it is not verified here. Do not rely on it; record the capture size, or the lack of a frame, in the session page.
- The script has no crop option and does not report the frame size; a letterboxed capture would need explicit corners (read from source, README "Open points").
- The scene is static: `m2scene` commits the same pixels every frame (read from source), so one frame shows the scene but says nothing about timing, dropped frames or latency (inferred). `m2scene` ends with an empty commit (read from source), so take the frame while it is running.
