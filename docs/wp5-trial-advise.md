# `trial_advise`: advice for a recorded capability set and a scene

Tool of `docs/wp5-compositor-trial-plan.md` §5.A.5. It prints the advice of `composition_core::advise` in the table form of that plan's §4. Host-only: nothing here is a hardware result, and every timing is **not measured**.

Code: `crates/composition-fake/examples/trial_advise.rs`. Tests: `crates/composition-fake/tests/trial_advise.rs` (fake backend only). Sample scenes: `crates/composition-fake/tests/data/trial-scenes/`.

RK3588 (NanoPC-T6) capability set from the 2026-12-13 recorded probe: `crates/composition-fake/tests/data/trial-scenes/rk3588-nanopc-t6.xcheck` (test `tests/trial_advise_rk3588.rs`); its output is 81, so a scene needs `output 81` there.

## Run

```
cargo run -p composition-fake --example trial_advise -- <caps.xcheck> <scene> [--no-compose]
```

- `<caps.xcheck>`: a recorded capability set, an `xcheck` v1 topology file (`docs/libliftoff-crosscheck.md` §5), for example `tools/liftoff-crosscheck/topologies/imx95-observed.xcheck`. The tool reads `origin`, `profile` (`generic`, `imx95dpu` or `imx8mp` = `DriverProfile::Imx8mpLcdifv3`, applied through `DriverProfile::apply`), `output`, `plane`, `format` and `group` lines. `buffer`, `frame` and `layer` records are skipped. The reader is a small copy of the harness's: this crate cannot depend on the harness, and the harness is not changed here.
- `<scene>`: the text format below.
- `--no-compose`: forbid composition (`AdviseOptions::compose = None`). The default allows composition into one ARGB8888 linear, premultiplied buffer.
- Exit status 2 and a one-line message on a file it cannot read; the message names the line.

The check closure of `advise` accepts every legal assignment, so the advice is the planner's answer. No `TEST_ONLY` commit is made: the kernel column always reads `not measured`. A trial record fills it in from the board.

## Scene format

Line based, `#` starts a comment, tokens separated by whitespace, `key=value` fields.

```
scene <name>                      # optional, one word
output <id>                       # optional, default: the first output of the caps
layer <view> size=WxH format=<fourcc> modifier=0x<hex> dst=x,y,w,h
      [src=x,y,w,h] [z=<i32>] [alpha=<0..65535>] [blend=opaque|premul|coverage]
      [transform=normal|rot90|rot180|rot270|flip_h|flip_v]
      [compositor=plane:<id>|renderer]
```

(One `layer` per line in a file.) `size`, `format` and `modifier` are the metadata of the client's buffer, as the compositor allocated it (trial plan §5.A.4). `src` defaults to the whole buffer, `z` to the line's position, `alpha` to opaque, `blend` to opaque, `transform` to normal. Layers are in frame order; `<view>` is the name in the table's first column.

`compositor=` records what the compositor did with the view, read from the source the record names (trial plan §5.D). Without it the column says `not recorded` and `same?` is `-`. The tool does not read a DRM dump; the field is typed in.

## Table

Columns as in §4: view; compositor (plane or renderer); advise (plane, or compose with the blocker and, for a static blocker, the reasons common to all planes); same?; kernel accepts advice. `same?` is `yes` for equal planes or for renderer against compose, `no` for a different plane or plane against compose or renderer against plane, `n/a` for a hidden layer, `-` if the compositor value is not recorded. The footer gives the promoted count, the composed run (stack positions, inclusive), the same-placement count, the candidates tried, and `timing: not measured`.

## Example output

```
cargo run -p composition-fake --example trial_advise -- \
    tools/liftoff-crosscheck/topologies/imx95-observed.xcheck \
    crates/composition-fake/tests/data/trial-scenes/ui-video-mix.scene
```

```
scene: ui-video-mix
output: 39 1280x800
caps origin: observed 2026-11-28 imx95-probe-2026-11-28.txt at commit eab4162
advice: planner only, composition allowed

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| desktop | plane 31 | plane 31 (zpos 0) | yes | not measured |
| video | plane 51 | plane 51 (zpos 1) | yes | not measured |
| panel | renderer | plane 59 (zpos 2) | no | not measured |
| tiled | not recorded | compose (blocker: static, FORMAT) | - | not measured |

promoted: 3 of 4 views on planes
compose run: 3..3 (stack positions, inclusive), target on plane 67
same placement: 2 of 3 compared views
candidates: 1
timing: not measured
```

This scene is synthetic and its `compositor=` values are made up to show the columns. It is not a Weston result, and the `caps origin` line is only the label of the recorded file. The other sample, `m1-two-layer.scene`, is the M1 two-layer scene of `docs/wp5-demo.md` on the same topology; its compositor values are the M1 harness's assign records, not a compositor's.

## Limits

- No kernel verdict, no timing, no hardware claim. "Same" compares the advice with a typed-in value only.
- The scene's buffers are what the file says. A trial scene whose metadata cannot be read from the real clients is dropped (§5.A.4); the tool cannot check this.
- Capability data are the recorded files'; a plane outside `MAX_PLANES` or a format outside `MAX_FORMATS` is refused, not cut.
