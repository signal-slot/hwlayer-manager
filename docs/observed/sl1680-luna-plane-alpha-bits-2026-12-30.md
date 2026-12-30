# Luna SL1680: which bits of the plane alpha set the opacity, 2026-12-30

> **Non-milestone picture test.** This page says nothing about M1, M2 or M3 and
> takes **no timing figure** from its runs. It is not a metrics page.

**Question.** The [first alpha page](sl1680-luna-plane-alpha-2026-12-30.md) saw the
NV12 overlay (plane 32) blend at property values 6143 and 2047 and stay opaque at
4095. Which encodings of the property (range 0..8191) fit, once more values are
shown?

**Answer.**

1. **4096 makes the layer invisible**, on every background tried (observed
   2026-12-30). The first page had only inferred this.
2. **The opacity follows the low 12 bits, close to `low / 4095`**: about 0, 1/4, 3/4
   and 1 at low bits 0, 1023, 3071 and 4095 (inferred 2026-12-30 from the colours).
3. **The flag bit `0x1000` does not change the shown layer.** 1023 and 5119 give the
   same colours, and so do 4095 and 8191 (observed 2026-12-30).
4. **The flag bit does change what stays on the panel after the client exits**
   (observed 2026-12-30, [below](#after-the-client-exits)).
5. Of the seven encodings written down before the session, six are excluded and
   one remains ([table](#candidates)). The cause in the driver is not known.

Raw files: [sl1680-luna-plane-alpha-bits-2026-12-30/](sl1680-luna-plane-alpha-bits-2026-12-30/).
Board address, host name, serial and UART path are left out.

## Candidates

Written before the first run ([predictions.txt](sl1680-luna-plane-alpha-bits-2026-12-30/predictions.txt)).
"low" is `value & 0xFFF`, "flag" is `value & 0x1000`. The predicted opacities are
inferred; the bottom row is this session's result.

| Encoding | 4096 | 1023 | 5119 | 7167 | 4095 | 8191 | Result |
|---|---|---|---|---|---|---|---|
| Linear, `value / 8191` (what the backend assumes) | 0.50 | 0.12 | 0.62 | 0.87 | 0.50 | 1 | excluded by 4096, 4095, 5119 |
| Flag clear means opaque; flag set means `low / 4095` | 0 | 1 | 0.25 | 0.75 | 1 | 1 | excluded by 1023 |
| **`low / 4095`, flag ignored** | 0 | 0.25 | 0.25 | 0.75 | 1 | 1 | **remains** |
| Two levels: bit 11 set is opaque, clear is half | 0.50 | 0.50 | 0.50 | 1 | 1 | 1 | excluded by 4096, 5119, 7167 |
| Saturating, `min(value, 4095) / 4095` | 1 | 0.25 | 1 | 1 | 1 | 1 | excluded by 4096, 5119, 7167 |
| Low 8 bits only, `/ 255` | 0 | 1 | 1 | 1 | 1 | 1 | excluded by 1023, 5119, 7167 |
| Flag clear means the write is ignored and the old low bits stay | 0 | 0.75 | 0.25 | 0.75 | 1 | 1 | excluded by 1023, which was run straight after 7167 |
| *Computed from the captures, over grey* | *0.00* | *0.24* | *0.24* | *0.75* | *1.00* | *1.00* | |

What remains is a family, not one formula. These data do not separate `/ 4095` from
`/ 4096`, a use of only the upper few of the 12 bits, or a slightly bent curve
through the same points (inferred 2026-12-30).

## Runs

Each value was shown in two scenes:

- **Scene A**, as on the first page: `m2scene --profile generic --top-format NV12
  --plane-alpha A`, light blue over grey (32, 32, 32).
- **Scene B**, for more backgrounds: the unchanged `plane_commit` example, plane 40
  with eight RGB colour bars and plane 32 with four NV12 quadrants (red, green, blue,
  white) at the same place, 750,405, 640x360. Its `alpha=N` sets the property value
  directly. The layer lies over the green, magenta and red bars.

`m2scene` reaches every value exactly (`floor(A * 8191 / 65535)`), so no nearest
value was needed. No value was refused in either scene.

| Value | Flag, low bits | `m2scene` option | Read back during scene A | Read back during scene B |
|---|---|---|---|---|
| 4096 = `0x1000` | 1, `0x000` | `--plane-alpha 0x8004` | 4096 | 4096 |
| 5119 = `0x13FF` | 1, `0x3FF` | `--plane-alpha 0x9ffd` | 5119 | 5119 |
| 7167 = `0x1BFF` | 1, `0xBFF` | `--plane-alpha 0xdfff` | 7167 | 7167 |
| 1023 = `0x03FF` | 0, `0x3FF` | `--plane-alpha 0x1ff9` | 1023 | 1023 |
| 8191 = `0x1FFF` | 1, `0xFFF` | `--plane-alpha 0xffff` | 8191 | 8191 |
| 4095 = `0x0FFF` (control) | 0, `0xFFF` | none, `0x8000` | 4095 | 4095 |

The table is in run order (observed 2026-12-30, `*.props-during.txt`,
`session-times.txt`). A came before B, except for the control, where B came first so
that the default scene ended the session. A run of B therefore started with its value
already set by A, except at 4095, where it changed 8191 to 4095.

In all runs plane 32 had `zpos` 1, plane 37 `zpos` 1 (it has no `alpha`), and plane 40
`alpha` 8191 and `zpos` 0. In every frame of A `base` was on plane 40 and `top` on
plane 32 (`assign=` in the logs, observed 2026-12-30).

Lines printed by scene A:

```text
4096  RESULT frames=5400 committed=5401 latched=5401 dropped=0 timeouts=0
      VERDICT m2scene: DONE
5119  RESULT frames=1500 committed=1501 latched=1501 dropped=0 timeouts=0
      VERDICT m2scene: DONE
7167  RESULT frames=1500 committed=1501 latched=1501 dropped=0 timeouts=0
      VERDICT m2scene: DONE
1023  RESULT frames=1500 committed=1501 latched=1501 dropped=0 timeouts=0
      VERDICT m2scene: DONE
8191  RESULT frames=1500 committed=1501 latched=1501 dropped=0 timeouts=0
      VERDICT m2scene: DONE
4095  RESULT frames=1500 committed=1501 latched=1501 dropped=0 timeouts=0
      VERDICT m2scene: DONE
```

All six runs of B printed `TEST_ONLY ok`, `COMMIT ok`, `RECOVER ok`, `RESTORE ok` and
`VERDICT plane_commit: DONE` (observed 2026-12-30, `bars-*.log`). `DONE` means the run
ended; it is no picture verdict.

## Colours

Mean colours from the kept KVM captures (observed 2026-12-30). The opacity is inferred:
the position of the layer's colour between the background in the same capture and the
layer's colour at 8191, least squares over RGB
([measure.py](sl1680-luna-plane-alpha-bits-2026-12-30/measure.py),
[measured.txt](sl1680-luna-plane-alpha-bits-2026-12-30/measured.txt)). So 8191 is 1.00
by definition; that it is opaque shows in scene B, where no bar shines through.

**Scene A**, background (31, 31, 31):

| Value | Inside the NV12 layer | Opacity |
|---|---|---|
| [4096](sl1680-luna-plane-alpha-bits-2026-12-30/scene-4096.jpg) | (31, 31, 31), same as the background | 0.00 |
| [1023](sl1680-luna-plane-alpha-bits-2026-12-30/scene-1023.jpg) | (27, 73, 86) | 0.24 |
| [5119](sl1680-luna-plane-alpha-bits-2026-12-30/scene-5119.jpg) | (27, 73, 86) | 0.24 |
| [7167](sl1680-luna-plane-alpha-bits-2026-12-30/scene-7167.jpg) | (20, 165, 196) | 0.75 |
| [4095](sl1680-luna-plane-alpha-bits-2026-12-30/scene-4095.jpg) | (14, 210, 252) | 1.00 |
| [8191](sl1680-luna-plane-alpha-bits-2026-12-30/scene-8191.jpg) | (14, 210, 252) | 1.00 |

**Scene B**, four of the eight regions, and the range of the opacity over all eight:

| Value | Red over green (25, 254, 5) | Blue over magenta (230, 0, 249) | White over magenta | Green over red (210, 0, 1) | Opacity, min to max (mean) |
|---|---|---|---|---|---|
| [4096](sl1680-luna-plane-alpha-bits-2026-12-30/bars-4096.jpg) | (25, 254, 5) | (230, 0, 249) | (230, 0, 249) | (210, 0, 1) | 0.00 to 0.00 (0.00) |
| [1023](sl1680-luna-plane-alpha-bits-2026-12-30/bars-1023.jpg) | (72, 219, 6) | (181, 0, 251) | (242, 28, 250) | (181, 54, 3) | 0.12 to 0.25 (0.20) |
| [5119](sl1680-luna-plane-alpha-bits-2026-12-30/bars-5119.jpg) | (72, 219, 6) | (181, 0, 251) | (242, 28, 250) | (181, 54, 3) | 0.12 to 0.25 (0.20) |
| [7167](sl1680-luna-plane-alpha-bits-2026-12-30/bars-7167.jpg) | (181, 54, 3) | (59, 0, 230) | (251, 179, 253) | (70, 217, 4) | 0.75 to 0.82 (0.79) |
| [4095](sl1680-luna-plane-alpha-bits-2026-12-30/bars-4095.jpg) | (210, 0, 1) | (2, 1, 219) | (235, 235, 235) | (25, 254, 5) | 1.00 to 1.00 (1.00) |
| [8191](sl1680-luna-plane-alpha-bits-2026-12-30/bars-8191.jpg) | (210, 0, 1) | (2, 1, 219) | (235, 235, 235) | (25, 254, 5) | 1.00 (the reference) |

The spread in scene B is likely the KVM: it shows pure red as (210, 0, 1) and white as
235, so it is not linear on saturated colours (inferred 2026-12-30). The grey scene is
the better one for the size of the opacity; the bars show that the result does not
depend on one background.

## Picture check

`camera-check.py` on scene A against `m2scene-expect.py --width 1920 --height 1080
--top-format NV12 --plane-alpha A`, tolerance 40 (observed 2026-12-30,
`scene-*.check.txt`). Both base regions pass everywhere (distance 1.7). The overall
verdict is that of `top_over_base`:

| Value | Alpha that was asked for | Alpha as `low / 4095` | Opaque |
|---|---|---|---|
| 4096 | `0x8004`: **FAIL 139.8** | `0x0000`: PASS 1.7 | FAIL 277.6 |
| 5119 | `0x9ffd`: **FAIL 104.6** | `0x3ffc`: PASS 3.7 | FAIL 208.4 |
| 7167 | `0xdfff`: PASS 35.6 | `0xbffc`: PASS 17.9 | FAIL 67.9 |
| 1023 | `0x1ff9`: PASS 33.4 | `0x3ffc`: PASS 3.7 | FAIL 208.4 |
| 8191 | `0xffff`: PASS 23.0 | same | PASS 23.0 |
| 4095 | `0x8000`: **FAIL 145.8** | `0xffff`: PASS 23.0 | PASS 23.0 |

At 7167 and 1023 the asked alpha passes only because it is within the tolerance (about
0.14 of the alpha range); alone, these two do not exclude the linear encoding. 4096,
5119 and 4095 do.

**Control against the first page.** At 4095 the layer measured (13, 210, 252) there and
(14, 210, 252) here, with distances 145.9 and 145.8 to `0x8000` and 22.4 and 23.0 to
opaque. Same result.

## After the client exits

The first page names a dark purple rectangle that stayed at the layer's place after the
6143 run. **It cannot serve as a background for the layer**: it shows on plane 32's own
place only when no client runs, and the next scene covers it. So it was measured for
each value as a second picture, after `m2scene` had exited (observed 2026-12-30,
`after-scene-*.jpg`). The purple-like background under the layer is the magenta bar of
scene B.

| Value left on plane 32 | Flag | Colour left at the layer's place |
|---|---|---|
| 4096 | 1 | (0, 0, 0), nothing visible |
| 5119 | 1 | (30, 1, 32) |
| 6143 (first page) | 1 | (60, 2, 63) |
| 7167 | 1 | (91, 2, 96) |
| 8191 | 1 | (122, 0, 124) |
| 1023, 4095, and 2047 (first page) | 0 | (0, 0, 0), nothing visible |

- With the flag set, the rectangle's red is 0.25, 0.49, 0.75 and 1 of its value at 8191.
  That is again `low / 4095` (inferred 2026-12-30).
- With the flag clear, nothing is visible. 1023 came between 7167 and 8191, which both
  left a mark, so the order of the runs does not explain it (inferred 2026-12-30).
- So the flag bit has an effect, but not on the client's own NV12 picture. Why was not
  investigated.

A client that leaves plane 32 at any value with the flag set and low bits above 0 can
leave a visible mark; 8191, which the backend writes for a fully opaque layer, leaves
the brightest one.

## Limits

- The KVM is no colour instrument. An opacity from it is good to roughly 0.05 over grey
  and 0.13 over the bars (inferred 2026-12-30 from the spread).
- "Same colours" means the same means to within 1; a smaller difference could be hidden.
- The KVM lags by two captures: after each change the first two still showed the
  picture before, the third and fourth the new one. The fourth was kept
  (`kvm-captures.txt`). It was a count of captures here, not the minute the first page
  reports.
- `bars-4095` came straight after `bars-8191` and looks the same, so its capture alone
  does not prove that it is fresh. The lag pattern of the other runs and the scene A
  control support it.
- One run per value and scene.

## Session and restore

Build at commit `e1a5cd870845` with `scripts/cross-aarch64.sh --locked -p
composition-drm --example m2scene --example props --example plane_commit`, rustc 1.100.1.
`m2scene` and `props` have the sha256 given on the
[metrics page](sl1680-luna-metrics-2026-12-30.md#commands); all three are in
`sha256.txt`. Each run was held by its ssh session with
[run.sh](sl1680-luna-plane-alpha-bits-2026-12-30/run.sh). Kernel `6.12.11`, `HDMI-A-1`
at 1920x1080.

| Check | Result (observed 2026-12-30) |
|---|---|
| Display before | no DRM holder found, no active display unit (`detect.txt` is empty), panel black; nothing was stopped |
| Plane properties before | plane 32 `alpha` 4095, `zpos` 2; plane 37 `zpos` 1; plane 40 `alpha` 8191, `zpos` 0 |
| After the runs | one difference: plane 32 `zpos` 1, was 2 (`props-after-runs.txt`). Alpha was 4095 again because the default scene ran last |
| `zpos` put back | `RESTORED plane=32 prop=34 (zpos) value=2` (`restore-zpos.txt`) |
| Final `props` dump, all planes | equal to the first: `diff-exit=0` (`props-diff.txt`) |
| `display-state.sh compare` | `compare-exit=0` (`compare.txt`): every unit as before, that is, inactive |
| DRM holders, `keyhole` | `HOLDER none`; container still exited, unit inactive; as before |
| Test programs left | none (`pgrep.txt`) |
| Session directory under `/tmp` | removed (`session-removed.txt`) |
| Panel | black, as before (`after-scene-4095.jpg`, taken after the restore) |

**There was no display unit to bring back**: none was active before the session.
No package or module was installed and the board was not rebooted.

## Not measured

- Values between the ones above, so the exact curve and the number of bits used.
- `YUYV` and the other YUV formats, and the RGB plane 40 below full alpha.
- Any timing.
