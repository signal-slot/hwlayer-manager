# m2scene `--plane-alpha`: what the variant changes

**Scope.** This page holds no board measurement. It says nothing about M1, M2 or M3. It belongs to the non-milestone board figures of SoW §10 (`docs/open-issues.md` X-04). Every statement below is **read from source** at commit `fc01f7dc9058bd476c739e723cec4c8e8734ff69`, files `crates/composition-drm/examples/m2scene.rs`, `crates/composition-drm/src/lib.rs` and `crates/composition-core/src/planner.rs`. Nothing here was run on a device; statements that predict a board's behaviour are marked **inferred**.

## What the option does

- read from source: `--plane-alpha A` sets one field, the `alpha` of the layer `top`. `A` is decimal or `0x`-hex and must fit `u16` (`m2scene.rs`, `parse_args`). The default is `HALF_ALPHA = 0x8000`, the scene's value.
- read from source: nothing else in the scene depends on `A`. `base` keeps alpha `0xffff`. Geometry, buffers, formats (`ARGB8888`, linear), blend (`Premultiplied`) and z order (0 and 1) of both layers are the same.
- read from source: the pixels are static and opaque (`base` B,G,R,A = `20 20 20 ff`, `top` = `ff c0 00 ff`). The half transparency of `top` in the default scene therefore comes only from the plane alpha, not from pixel alpha. With `--plane-alpha 0xffff` the `top` rectangle is opaque light blue and the dark grey `base` is not visible through it.
- read from source: `A` is given to the layer in every frame, to `validate` and `commit`, and to the printed `SCENE` lines. The frame loop (validate, `NONBLOCK|PAGE_FLIP_EVENT` commit, wait for the flip event, two buffer slots, 1 s latch wait) is the same for every `A`.
- read from source: when `A` is not `0x8000` the `RUN` line gets a trailing ` alpha=0x<A>` (four lower-case hex digits, e.g. `alpha=0xffff`). With the default no `alpha=` field is printed. This is the only marker in the log that the run is a variant; the `RESULT` and `CETRACE` lines carry none.
- read from source: when the DRM backend commits, it writes the plane's `alpha` property as `layer.alpha * max / 0xffff` only if the plane has that property (`composition-drm/src/lib.rs`, commit path). A plane without it gets no alpha write.

## Why a board refuses the scene

- read from source: the planner sets `RejectReasons::ALPHA` (`1 << 4`, `0x10`, "the plane has no constant plane alpha") for a layer/plane pair when `layer.alpha != ALPHA_OPAQUE (0xFFFF)` and the plane's `plane_alpha` capability is false (`planner.rs`, `static_reasons`).
- read from source: with the generic profile the capability `plane_alpha` is true exactly when the plane has a DRM property named `alpha` of type range with a maximum above zero (`composition-drm/src/lib.rs`, `discover`). A plane without that property gets `ALPHA`.
- read from source: if no assignment is found and no candidate reached the backend, `validate` fails with `PlanError::NoPlane { layer, reasons }`; m2scene prints it as `no_plane layer=L reasons=0x<hex>`, and the trace carries `result=plan.no_plane layer=L reasons=0x<hex>` (`m2scene.rs`, `error_code`; `composition-trace/src/format.rs`). `layer` and `reasons` are those of the deepest layer the search reached (`deepest`, `deepest_reasons`), not a union over the whole scene.
- read from source: `reasons=0x10` is therefore `ALPHA` alone: the planes tried for that layer failed only for lack of plane alpha. The other bits of the same field, from `RejectReasons`: `0x01` OUTPUT, `0x02` FORMAT, `0x04` SCALING, `0x08` SOURCE_SIZE, `0x20` BLEND, `0x40` TRANSFORM, `0x80` FULL_OUTPUT, `0x100` Z_ORDER, `0x200` RESOURCE, `0x400` IN_USE.
- read from source: `BLEND` (`0x20`) is not expected from a missing `pixel blend mode` property, because a plane without it is taken as premultiplied only (`lib.rs`, "Without the property KMS blends as premultiplied") and the scene asks for `Premultiplied`. A value such as `0x30` would mean a plane also lacked the blend mode. `0x400` alone means too few planes for two layers, which `--plane-alpha` cannot fix.
- read from source: `0xffff` clears `ALPHA` because the comparison is `!= ALPHA_OPAQUE`. Any other value (`0x8000`, `0x4000`, `0`) sets it on a plane without alpha. **Inferred** from that one comparison: on a board that refuses the scene only `0xffff` is expected to be accepted, and a second non-opaque value would be refused the same way.

## What a variant figure can and cannot be compared with

- read from source: the variant changes the plane property written and the pixels on the panel, not the number or pattern of commits. Per-frame work in the userspace loop is the same.
- **inferred**, not measured: a driver may do more or less per frame for an opaque top plane than for a translucent one (blend setup, scanout bandwidth). The source gives no way to say how much. So commit-to-latched time and CPU of a variant run are comparable only with runs of the same board, kernel and `--plane-alpha` value; never with a default-scene run of another board, or of the same board if it accepted the scene.
- A variant figure must not go into the same median or spread as default-scene figures. Keep the repeats of the variant as their own set, labelled with the `alpha=` value of the `RUN` line.
- A variant figure must not be compared with a `--profile imx95` run or with the host `plan_time` figures of `docs/host-metrics.md`: different profile or different path.
- A variant is "a variant, not the scene" (`m2scene.rs` help text). It must not be cited for M2-07 or any milestone.
- The picture check differs too: the default scene shows `top` blended half over `base`, the variant shows it opaque. An `scripts/camera-check.py` EXPECT written for the default colours will not match the variant; the session needs the opaque expectation. None is added here.

## Command lines

`DEV` is the DRM device node and `LOG` a log file; they are placeholders, not board data.

Cross-build (from `scripts/cross-aarch64-README.md`):

```sh
scripts/cross-aarch64.sh --locked -p composition-drm --example m2scene
```

Default scene (first run on every board):

```sh
m2scene --device DEV --profile generic --frames 300 > LOG
```

Variant, after a `plan.no_plane ... reasons=0x10` refusal:

```sh
m2scene --device DEV --profile generic --plane-alpha 0xffff --frames 300 > LOG
```

read from source: `--frames` defaults to 300, `--device` to `/dev/dri/card0`, `--output` to 0. The `# date:` line is the first output line. If DRM master cannot be taken, m2scene exits with status 2 and never stops other processes. `m2scene --dry-run` opens no device and plans on a modelled topology that has plane alpha, so it cannot show the refusal.

## Findings (no code changed)

1. read from source: a refusal shows only as the `reasons=` hex, `VERDICT m2scene: FAIL` and exit status 1 for per-frame errors (status 2 is for open, master and output errors). The `RESULT` line and the trace do not name a variant; only `alpha=` in `RUN` does. The refusal log and the variant log are two files, and the report must link both.
2. read from source: `--plane-alpha` takes `u16` only; a larger value is "bad number".
3. read from source: the help text says the option is meant for drivers without plane alpha (vkms). Which of the four boards refuses the scene is not known from source and was not measured.
