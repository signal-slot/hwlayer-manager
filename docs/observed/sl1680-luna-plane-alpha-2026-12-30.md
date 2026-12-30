# Luna SL1680: plane alpha on the NV12 overlay, 2026-12-30

> **Non-milestone picture test.** This page says nothing about M1, M2 or M3 and
> takes **no timing figure** from its runs. It is not a metrics page.

**Question.** On 2026-12-30 the NV12 top layer of `m2scene` was opaque at the
default plane alpha `0x8000`
([metrics page, Picture](sl1680-luna-metrics-2026-12-30.md#picture)). The inferred
cause: the backend writes property value 4095, which the driver source reads as
"global alpha off" ([source page](../sl1680-yuv-overlay-source.md) §5).

**Answer.**

1. **The overlay does blend NV12 at another alpha** (observed 2026-12-30).
   `--plane-alpha 0xC000` (property 6143) shows a half blend. The default
   (property 4095) is opaque again.
2. **Supported: the value 4095 is why the layer is opaque**, so the backend's
   scaling does not fit this driver (inferred 2026-12-30, from 1).
3. **Not supported: "because the flag is off".** `--plane-alpha 0x4000` (property
   2047) also has the flag bit clear, and it blends (observed 2026-12-30). What
   fits all three runs is that the low 12 bits alone set the opacity, and in 4095
   they are at their maximum, `0xFFF` (inferred 2026-12-30).

Raw files: [sl1680-luna-plane-alpha-2026-12-30/](sl1680-luna-plane-alpha-2026-12-30/).
Board address, host name, serial and UART path are left out.

## Runs

Three runs of `m2scene --device /dev/dri/card0 --profile generic --frames 7200
--top-format NV12`, in this order. The third value, `0x4000`, was added because its
property value has the same low 12 bits as `0xC000` and differs only in the flag
bit.

| Run | Option | Property value on plane 32, in the dump during the run | Flag bit, low 12 bits | Top layer on screen |
|---|---|---|---|---|
| `alpha-c000` | `--plane-alpha 0xC000` | 6143 = `0x17FF` | 1, `0x7FF` | half blend, (22, 121, 140) |
| `alpha-4000` | `--plane-alpha 0x4000` | 2047 = `0x07FF` | 0, `0x7FF` | half blend, (22, 121, 140) |
| `default-8000` (control) | none, `0x8000` | 4095 = `0x0FFF` | 0, `0xFFF` | opaque, (13, 210, 252) |

Property values and colours: observed 2026-12-30 (`*.props-during.txt`,
`*.check-*.txt`). The split into flag and low bits is read from source
(`value & 0xF000`, `value & 0xFFF`; [source page](../sl1680-yuv-overlay-source.md)
§5), on a related tree not proven to be the running code.

`RUN`, `RESULT` and `VERDICT` lines (observed 2026-12-30):

```text
RUN date=2026-12-30 side=linux stage=B tool=m2scene-0.1.0 time=2026-12-30T12:27:03Z frames=7200 mode=device alpha=0xc000 top_format=NV12
RESULT frames=7200 committed=7201 latched=7201 dropped=0 timeouts=0
VERDICT m2scene: DONE

RUN date=2026-12-30 side=linux stage=B tool=m2scene-0.1.0 time=2026-12-30T12:30:28Z frames=7200 mode=device alpha=0x4000 top_format=NV12
RESULT frames=7200 committed=7201 latched=7201 dropped=0 timeouts=0
VERDICT m2scene: DONE

RUN date=2026-12-30 side=linux stage=B tool=m2scene-0.1.0 time=2026-12-30T12:33:27Z frames=7200 mode=device top_format=NV12
RESULT frames=7200 committed=7201 latched=7201 dropped=0 timeouts=0
VERDICT m2scene: DONE
```

No value was refused. In every frame `base` was on plane 40 and `top` on plane 32,
at 750,405, 640x360 (`assign=` in the logs, observed 2026-12-30).

## Picture checks

`camera-check.py` on each capture, against `m2scene-expect.py --width 1920 --height
1080 --top-format NV12 --plane-alpha A`. Both base regions pass in every check
(distance 3.5). The table gives verdict and distance of `top_over_base`, tolerance
40; the overall verdict is the same (observed 2026-12-30).

| Capture | `0xC000`, (8, 152, 199) | `0x8000`, (16, 112, 144) | `0x4000`, (24, 72, 88) | `0xffff` opaque, (0, 192, 255) |
|---|---|---|---|---|
| [alpha-c000.jpg](sl1680-luna-plane-alpha-2026-12-30/alpha-c000.jpg) | **FAIL 68.1** (own alpha) | PASS 11.5 | FAIL 71.5 | FAIL 136.9 |
| [alpha-4000.jpg](sl1680-luna-plane-alpha-2026-12-30/alpha-4000.jpg) | FAIL 68.1 | PASS 11.5 | **FAIL 71.5** (own alpha) | FAIL 136.9 |
| [default-8000.jpg](sl1680-luna-plane-alpha-2026-12-30/default-8000.jpg) | FAIL 78.7 | **FAIL 145.9** (own alpha) | FAIL 214.6 | PASS 22.4 |

The lines for the run at `0xC000` and for the control, own alpha first, then opaque:

```text
FAIL  top_over_base    measured ( 22.0,121.0,140.0) expected (  8.0,152.0,199.0) distance   68.1 tol  40.0
VERDICT: FAIL
FAIL  top_over_base    measured ( 22.0,121.0,140.0) expected (  0.0,192.0,255.0) distance  136.9 tol  40.0
VERDICT: FAIL

FAIL  top_over_base    measured ( 13.0,210.0,252.0) expected ( 16.0,112.0,144.0) distance  145.9 tol  40.0
VERDICT: FAIL
PASS  top_over_base    measured ( 13.0,210.0,252.0) expected (  0.0,192.0,255.0) distance   22.4 tol  40.0
VERDICT: PASS
```

So **every run fails the check for the alpha it asked for**. At `0xC000` and
`0x4000` the layer blends, but at about one half, not at 0.75 or 0.25.

### What the tolerance can and cannot tell

The KVM is no colour instrument. From base to opaque the expected colour moves by
276, so a tolerance of 40 is about 0.14 of the alpha range (inferred 2026-12-30,
arithmetic).

- **It can** separate opaque, 0.75, 0.5 and 0.25: neighbours are about 69 apart,
  and each capture passes for one of the four only.
- **It cannot** fix the alpha within that 0.14, separate `0x7FF / 0xFFF` from an
  exact half, or judge the YUV conversion.
- Taking the KVM's own base (30, 30, 30) and opaque (13, 210, 252) as end points,
  the blended colour is at 0.51 in green and 0.50 in blue (inferred 2026-12-30).
- The two blended captures measure the same colour. A small difference between
  them could still be hidden by the capture.

### Each capture shows its own run

The KVM lagged by about a minute at the start of each run (`kvm-captures.txt`).
Before each run, and again after it started, it showed a panel with no scene; the
kept capture came after that. All kept run captures were taken while the run was
still going (`session-times.txt`; observed 2026-12-30).

## Reading the result

| Explanation | Fits? | Tag |
|---|---|---|
| Plane 32 never blends NV12 | no: 6143 and 2047 blend | observed 2026-12-30 |
| Alpha is linear over 0..8191, as the backend assumes | no: 6143 and 2047 look the same, 4095 is opaque | observed 2026-12-30 |
| Flag bit clear means opaque | no: 2047 blends | observed 2026-12-30, flag meaning read from source |
| Low 12 bits set the opacity, flag bit irrelevant for the NV12 picture | yes, all three runs | inferred 2026-12-30 |
| 2047 was ignored and the setting of 6143 stayed | unlikely: the next value with the flag clear, 4095, did take effect, and the panel after the run differed (below) | inferred 2026-12-30 |

The last row is not excluded fully: `0x4000` was run only after `0xC000`, not from a
state of 4095. Only two values of the low 12 bits were seen, so that the opacity is
linear in them is not measured.

**What the scaling does under this reading (inferred 2026-12-30, not run):** opacity
rises to full at `0x8000`, falls to nothing just above it (`0x8004` gives 4096,
low bits 0) and rises again up to `0xffff`. Only values near 0 and `0xffff`
come out as asked.

## Side finding: the panel after a run

After the `0xC000` run ended, a dark purple rectangle, (60, 2, 63), stayed where the
top layer had been, for as long as it was watched
([after-alpha-c000-exit.jpg](sl1680-luna-plane-alpha-2026-12-30/after-alpha-c000-exit.jpg)).
After the `0x4000` run the panel was black
([after-alpha-4000-exit.jpg](sl1680-luna-plane-alpha-2026-12-30/after-alpha-4000-exit.jpg);
both observed 2026-12-30). So the flag bit, or the order of the runs, does change
something. The source page says the driver pushes a null frame when the buffer is
freed (§8); that this frame is the rectangle is inferred, and the cause was not
investigated. A client that leaves plane 32 at 6143 can leave a visible mark.

## Session and restore

Build at commit `3d0531d5861d` with `scripts/cross-aarch64.sh --locked -p
composition-drm --example m2scene` (and `props`), rustc 1.100.1. Both binaries have
the sha256 given on the [metrics page](sl1680-luna-metrics-2026-12-30.md#commands).
Each run was held by its ssh session with
[run.sh](sl1680-luna-plane-alpha-2026-12-30/run.sh), which dumps `props` 15 s into
the run and once after it. Kernel `6.12.11`, `HDMI-A-1` at 1920x1080.

| Check | Result (observed 2026-12-30) |
|---|---|
| Display before | no DRM holder found, no active display unit (`detect.txt` is empty), panel black; nothing was stopped |
| `props` after the three runs | one difference to the first dump: plane 32 `zpos` 1, was 2 (`props-after-runs.txt`). Alpha was 4095 again because the control ran last |
| `zpos` put back | `RESTORED plane=32 prop=34 (zpos) value=2` (`restore-zpos.txt`) |
| Final `props` dump, all planes | equal to the first: `diff-exit=0` (`props-diff.txt`) |
| `display-state.sh compare` | `compare-exit=0` (`compare.txt`) |
| DRM holders, `keyhole` | `HOLDER none`; container still exited, unit inactive; as before |
| `m2scene` left | none (`pgrep-m2scene.txt`) |
| Session directory under `/tmp` | removed (`session-removed.txt`) |
| Panel | black, as before (`after-restore.jpg`) |

No package or module was installed and the board was not rebooted.

## Not measured

- Other alpha values, `YUYV`, and the RGB plane 40 at a non-opaque alpha.
- `0x4000` from a state of 4095.
- Any timing.
