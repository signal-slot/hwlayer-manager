# `advise` on the example scene: host record

Evidence tag: **observed 2026-11-29 (host)**.

This is output of a program run on a development host. It is **not** a
hardware result and **not** a result of `DriverProfile` data on a board. The
three capability sets in the example are hand-written sketches (read from
source, `crates/composition-core/examples/advise_profiles.rs`, header
comment): "not the output of `DriverProfile::apply`, not observed on a board
and not a measurement". Do not quote the lines below as per-profile hardware
behaviour of AM62P, i.MX95 or STM32MP257.

## Command and environment

| Item | Value |
|---|---|
| Command | `cargo run -p composition-core --example advise_profiles` |
| Toolchain | `rustc 1.99.0 (b940084d7 2026-09-28)` (observed 2026-11-29, host) |
| Commit | `210ce3fcdc79241a9e55dd28f3fecb3a6185ffa3` (integration tip, clean tree) |
| Date | 2026-11-29 |

`crates/composition-fake` only has the timing examples `advise_bench`,
`plan_bench` and `plan_time`; they print timings, not placements, and are not
part of this record (not run).

## Output (observed 2026-11-29, host)

```text
== am62p-like (2 planes, 1 scaler)
  ui      compose    blocker=Combination
  video   compose    blocker=Combination
  ui2     compose    blocker=Combination
  cursor  plane 41   blocker=None
  promoted=1
== imx95-like (6 planes, shared units)
  ui      plane 1    blocker=None
  video   plane 2    blocker=None
  ui2     plane 3    blocker=None
  cursor  plane 4    blocker=None
  promoted=4
== ltdc-like (3 planes, no scaling)
  ui      compose    blocker=Combination
  video   compose    blocker=Static
  ui2     plane 42   blocker=None
  cursor  plane 49   blocker=None
  promoted=2
```

## The scene (read from source)

1920x1080 output, bottom to top: `ui` XRGB8888 1:1 opaque; `video` NV12
1280x720 upscaled 1.5x to the whole output; `ui2` ARGB8888 640x1080
premultiplied at x=1280; `cursor` ARGB8888 64x64 premultiplied. `advise` is
called with a `ComposeTarget` of XRGB8888 linear opaque and an accept-all
backend check. Source: `main()` of the example.

## What each block shows (read from source, with the observed output)

`Blocker` is documented in `crates/composition-core/src/advise.rs`
(`pub enum Blocker`): `Static` means no plane can take the layer on its own,
`Combination` means some plane can take it alone but not together with the
others, or it lies inside a run that had to be composed for other layers.

- **am62p-like**: two planes, only the primary has a scaler (`am62p_like()`).
  Three layers end up composed with `Combination`; the cursor takes plane 41.
  This shows the `Combination` blocker: with two planes for four layers the
  lower layers fall into one composed run. It does not show that a real
  AM62P behaves this way.
- **imx95-like**: six planes, with shared scaler/YUV units of capacity 4 and
  one unit each for horizontal and vertical scaling (`imx95_like()`). All
  four layers get planes, `promoted=4`, no blocker. This shows that this
  scene fits within the modelled `resource_groups` limits.
- **ltdc-like**: three planes, no scaling, premultiplied blend only, NV12 on
  one plane (`ltdc_like()`). `video` is `Static` (no plane here scales), `ui`
  is composed with `Combination` since it lies in the composed run beneath,
  and `ui2` and `cursor` get planes 42 and 49. This shows `Static` versus
  `Combination`.

## Not measured

- Behaviour on any board; no hardware was used.
- `DriverProfile::apply` output: the example cannot use it (`composition-drm`
  depends on `composition-core`), so the capability sets are sketches, not
  repository `DriverProfile` data.
- Whether the advice matches what a kernel driver accepts (no atomic test
  commit).
- Timing, memory or footprint of `advise`.
- Comparison with libliftoff's result for the same scene.
- Other scenes, other output sizes, a non-accepting backend check, and the
  `Budget`, `Backend` and `Clip` blockers (not triggered by this scene).
- Other toolchains or hosts.
