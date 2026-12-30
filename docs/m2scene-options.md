# m2scene: command-line options, exit codes and output lines

Date: 2026-11-29, updated 2026-12-30 (`--top-format`, line numbers). Evidence tag:
read from source (no device was run for this page).

This page is a reference for the non-milestone board-metrics sessions (SoW §10
figures, `docs/open-issues.md` X-04). It says nothing about M1, M2 or M3.

Source read (read from source): `crates/composition-drm/examples/m2scene.rs` at
commit `52c14ef6f746df37a48ed39550ed200e1b0f306c`. Line numbers below are of
that file at that commit.

## Build

Read from the README of the script (`scripts/cross-aarch64-README.md`): the
script cross-builds for `aarch64-unknown-linux-musl` (static, linked with the
toolchain's `rust-lld`) and exits non-zero unless every executable it built is
`ARM aarch64`. It passes any cargo arguments through; executable paths go to
stdout, progress to stderr.

```sh
scripts/cross-aarch64.sh --locked -p composition-drm --example m2scene
```

The README lists the no-argument recipe (probe and drm-harness) and CI's
explicit lines; `--example m2scene` follows its "any cargo build args" form
and is not one of the lines it lists. Host run form from the source doc
comment (lines 4-5): `cargo run -p composition-drm --example m2scene -- [options]`.

## Options

Read from source: lines 4-21 (doc comment), 104-105 (`USAGE`), 118-174
(`Options`, `parse_args`). Options take their value as the next argument
(`--opt VALUE`; no `--opt=VALUE` form). Arguments are parsed left to right, a
later repeat overrides an earlier one.

| Option | Default | Meaning |
|---|---|---|
| `--device PATH` | `/dev/dri/card0` | DRM device node to open. |
| `--frames N` | `300` | Number of frames to commit (`u32`, decimal). |
| `--output N` | `0` | Index into the backend's reported outputs (`caps.outputs`), not a connector id or name. Selects the output whose mode is used. |
| `--profile P` | `generic` | `generic` (`DriverProfile::Generic`) or `imx95` (`DriverProfile::Imx95Dpu`). Any other value is a usage error. |
| `--plane-alpha A` | `0x8000` | Plane alpha of layer `top`, decimal or `0x`-prefixed hex, `u16`. `0x8000` is the scene; any other value is a variant and the `RUN` line gets ` alpha=0x<4 hex digits>` (lines 1111-1127). Meant for drivers without plane alpha, which refuse the scene with `plan.no_plane ... reasons=0x10` (lines 11-14). |
| `--top-format F` | `AR24` | Pixel format of layer `top`: `AR24` (the scene), `NV12` or `YUYV`, spelled exactly so. `NV12` and `YUYV` are a variant and the `RUN` line gets ` top_format=NV12` or ` top_format=YUYV`; an explicit `AR24` prints no marker. Any other value is a usage error. Combines with `--plane-alpha`. See [the YUV-top variant](#the-yuv-top-variant---top-format). |
| `--dry-run` | off | Opens no device; prints the RUN line, the scene and the plan on a modelled topology at the docs' 1280x800, then exits (lines 808-842). The model is i.MX95-DPU-like for the scene, and one RGB plane plus one YUV-only overlay for `--top-format NV12` or `YUYV`. Not a hardware result. |
| `-h`, `--help` | | Prints `USAGE` to stderr, exits 2. |

Notes (read from source):

- There is no connector option; the output is chosen only by `--output`.
- A decimal `--plane-alpha` is parsed with `number`; a bad hex or decimal gives
  `bad number <text>` (lines 150-159, 176-178).
- `--frames 0` is accepted by the parser; the loop then does not run and
  `committed` stays 0, so no blank frame is committed (lines 1028, 1066).
- What the `--plane-alpha` variant changes is left to
  [`docs/m2scene-plane-alpha-variant.md`](m2scene-plane-alpha-variant.md).

## The YUV-top variant (`--top-format`)

Read from source, `m2scene.rs` at the commit above unless another file is named.
It exists for an output with one RGB plane and an overlay that takes only YUV,
such as the HDMI CRTC of the Luna SL1680 (observed 2026-12-29,
[`sl1680-luna-metrics-2026-12-29.md`](observed/sl1680-luna-metrics-2026-12-29.md)).
The planner rightly refuses the scene there, with `FORMAT` (`0x2`) among the
`reasons`. The variant is a different scene: its figures are not like-for-like
with a run of the default scene.

- **What changes:** the buffer format of `top`, and its size where a third of
  the output is odd. `base`, positions, z order, blend mode, plane alpha
  (`0x8000` unless `--plane-alpha` is given) and the frame loop are those of
  the scene.
- **Geometry** (lines 252-261): the width and height of `top` are a third of
  the output, rounded down to even numbers, at least 2. At 1920x1080 that is
  640x360, as in the scene; at 1366x768 it is 454x256 instead of 455x256. The
  destination position is not rounded: at 1920x1080 it is (750, 405).
- **Colour** (lines 304-310): the scene's (R, G, B) = (0, 192, 255) in
  limited-range BT.601, (Y, Cb, Cr) = (138, 184, 39), opaque. The backend sets
  no `COLOR_ENCODING` or `COLOR_RANGE` property, so how a display engine
  converts it back is the driver's default, and the colour on a panel may
  differ from the scene's (inferred). vkms on Linux 6.17, for one, defaults to
  full range (observed 2026-12-30 in a VM; not a hardware result).
- **Buffers** (`crates/composition-drm/src/lib.rs`, lines 313-366 and 794-844):
  dumb buffers from `DrmBackend::create_dumb_buffer`. `NV12` is one allocation
  with the Y plane first and the interleaved CbCr plane at `pitch * height`,
  both with the same pitch, given to the framebuffer as two planes of one
  handle. `YUYV` is one plane of 16 bits per pixel, bytes Y, Cb, Y, Cr.
- **Both formats are offered** so that a driver that refuses one can be tried
  with the other. Which driver accepts which is not measured here. A driver may
  refuse the format as early as the framebuffer: the run then ends with
  `VERDICT m2scene: FAIL dumb buffer 2: <error>` and exit 1, with no frame
  validated.
- **`SCENE` line:** `top` shows the real fourcc, `format=NV12` or `format=YUYV`.
- **Dry run** (lines 740-784, 815-819): plans on `model=rgb-primary-yuv-overlay`,
  one primary plane (XR24, AR24, XB24, AB24) and one overlay (NV12, NV21, UYVY,
  VYUY, YUYV, YVYU), both with plane alpha, no scaling and zpos 0..=2, after
  planes 40 and 32 of the page above. It is a model, not a hardware result; the
  model refuses the default scene, which a host test checks.

## Exit codes

Read from source: lines 86-87, 928-931 (`fail`), 1129-1139 (`main`), 945, 949-957,
961-970, 1103-1108, 833-839.

| Code | Trigger |
|---|---|
| 0 | `VERDICT m2scene: DONE` (device run with no errors) or `DONE dry run`. |
| 1 | A run that failed: dumb-buffer creation, register, draw or finish error; `validate` or `commit` error at some frame (`frame N: <code>`); a submission not latched within the 1 s wait (`LATCH_WAIT`, line 114); device lost; a blank-frame wait failing. Also the dry run when the modelled topology refuses the scene. The `RESULT` line is still printed first for device runs. |
| 2 | Usage error (unknown argument, missing value, bad number, unknown profile, unknown top format, `-h`); `cannot open <device>`; DRM master unavailable (`acquire_master_lock` failed: another process holds it, and the example never stops other processes); no output with the index given by `--output`. |

Exit 2 for usage errors prints only to stderr (message, then `USAGE`) and no
`# date:` line. Exit 2 for device problems prints `VERDICT m2scene: FAIL
<reason>` on stdout after the `# date:`, `RUN`, `DEVICE` and `KERNEL` lines;
the `RESULT` line is not printed in those cases.

## Lines printed

Read from source: lines 56-83 (output doc comment), 271-297, 808-842, 924,
933-1109, 1111-1127, 1142-1146. All on stdout unless noted.

| Line | When | Content |
|---|---|---|
| `# date: YYYY-MM-DD` | First, after argument parsing (UTC system clock) | The date line `scripts/trace-to-metrics.py` needs. |
| `# not a hardware result: host dry run` | `--dry-run` only | |
| `RUN date=... side=linux stage=B tool=m2scene-<version> time=<ISO 8601 UTC> frames=N mode=device\|dry-run [alpha=0xNNNN] [top_format=NV12\|YUYV]` | After the date line | `alpha=` only when `--plane-alpha` differs from `0x8000`; `top_format=` only for `--top-format NV12` or `YUYV`, always after `alpha=`. A line with neither is the scene. |
| `DEVICE <path>` | Device run (`(not opened)` suffix in a dry run) | |
| `KERNEL <osrelease>` | Device run | From `/proc/sys/kernel/osrelease`, `unknown` if unreadable. |
| `DRIVER <name> profile <Profile>` | Device run, after the device opened | Driver name from the backend. |
| `MODE 1280x800@60.000Hz output 0 (crtc 31)` (literal example) | Device run, after master and output lookup | Fields: `{width}x{height}@{refresh}Hz`, refresh printed as whole Hz, a dot and three digits of the milli-Hz remainder; then the output index and the CRTC id. Source (read from source): `m2scene.rs:972-980`. |
| `SCENE layer=base\|top buffer=a,b format=F src=... dst=... zorder=Z blend=premultiplied alpha=0xAAAA` | Two lines, before the trace header | `F` is `AR24`; for `top` it is the `--top-format` value. `top` carries the `--plane-alpha` value. |
| `CETRACE v=1 ev=hdr ...` | Before the first frame | Header; `clock=monotonic_ns`, or `rel_ns` if the monotonic base cannot be read. |
| `CETRACE v=1 ev=validate\|commit\|latched\|released ...` | Per frame | Also `dropped`, `latch_timeout`, `device_lost`, `caps_changed` events when they occur (lines 575-669). |
| `CLEANUP K buffer(s) still on screen, ...` | If buffers are still submitted or scanning at the end | |
| `NOTE ...` | Dry run banner; or when the final blank frame is refused (lines 1081-1084) | |
| `RESULT frames=N committed=C latched=L dropped=D timeouts=T [device_lost=1]` | End of a device run, also on exit 1 | `committed` counts every successful commit including the final empty frame, so a 300-frame run can show 301. `latched`, `dropped` and `timeouts` count the matching trace events. |
| `PLAN` / `PLANNED` | Dry run only | The plan on the modelled topology; `PLAN model=imx95-dpu-m2_scene` for the scene, `PLAN model=rgb-primary-yuv-overlay` for the YUV-top variant. |
| `VERDICT m2scene: DONE\|FAIL <reason>` | Last line | Matches the exit code (0 / 1 or 2). |

The `CETRACE` line format (fields, units, `t` and `at` as `CLOCK_MONOTONIC`
nanoseconds, `tev` and `vseq` on `latched`, `dur` on `validate` and `commit`)
is defined in `docs/trace-format.md`; this page does not restate it.

## Per-frame behaviour (read from source)

Lines 47-54 and 1028-1062: for each frame, `validate`, a non-blocking `commit`
(the backend uses `NONBLOCK | PAGE_FLIP_EVENT`, per the doc comment), then a
wait for that submission's page-flip event, up to 1 s, before the next frame.
Frames alternate between two buffer slots. After the loop, one empty frame is
committed so the last buffers come back (lines 1065-1088). The example
interprets none of the times itself (lines 85-86).

## What this page does not say

It reports no measured figure and no board result. Where the source and a
board's behaviour could differ (for example which driver accepts the scene),
only a session's observed page can say, with its own date.
