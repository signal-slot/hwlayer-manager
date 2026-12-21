# liftoff-crosscheck

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Cross-check of the `composition-core` planner against libliftoff (WP5-04).
Design: `docs/libliftoff-crosscheck.md` (section 8 describes this layout).

This crate is **outside the root workspace** (its `Cargo.toml` has an empty
`[workspace]` table) and is **not in CI**. Recorded or synthetic topologies give
**no hardware claim**; every result line is labelled with the `origin` of its
input (`observed`/`source`/`synthetic`, date, text) and the model setting.

Modules: `xcheck` (the input format `xcheck 1`: reader and writer), `state`
(`PlaneState`, shared), `probe` (probe text to xcheck), `model` (the
test-commit model, the fake kernel), `core_side` (composition-core planner
runs), `pipe` (the C driver's `TEST_ONLY` pipe), `compare` (design section 6),
`sweep` (the frame generator) and `real` (the real-device mode, section
"Real device"; the modules before it never open a device).

## Assumption for the project owner: one model, over a pipe

The design leaves open whether the test-commit model is written once or twice.
This crate takes the design's stated preference: **the Rust side answers every
libliftoff `TEST_ONLY` commit over a pipe from its own model (`model.rs`), so
the rules exist once.** The C driver has no model (see `c/PROTOCOL.md`).

## Usage

Build libliftoff at the pinned commit `c4226a7`, the fake libdrm and the C
driver; the last line printed is the driver's path (libliftoff is fetched into
`$CONNECTED_DEPS_DIR/libliftoff` or taken from the argument, never vendored):

```sh
tools/liftoff-crosscheck/build-liftoff.sh
```

Build prerequisites: a C compiler, `meson` and `ninja`, `git` or `curl`. Without meson/ninja on `PATH` the script makes a Python venv under `$CONNECTED_DEPS_DIR`; if `python3 -m venv` lacks `ensurepip`, create it with `--without-pip`, bootstrap pip with get-pip, and `pip install meson ninja` there (never system-wide).

Then, from `tools/liftoff-crosscheck/`:

```sh
# Probe text to xcheck (profile generic, no constraints; truncated or missing
# format lists are flagged in comments, or refused):
cargo run -- convert fixtures/rk3588.probe.txt

# A dump without per-plane format lists (the BCM dumps) is refused. Two
# explicit opt-ins: take the lists from a named topology file (planes with the
# same id and kind; the file is named in the origin), or keep them empty
# (flagged `formats incomplete`; run and sweep refuse such a topology):
cargo run -- convert fixtures/bcm2711-cm4.probe.txt --formats-from topologies/bcm2711.xcheck
cargo run -- convert fixtures/bcm2711-cm4.probe.txt --allow-missing-formats

# Compare the frames of one file, both model settings, every frame listed;
# --trace adds each TEST_ONLY request with the model's answer and reason:
cargo run -- run fixtures/imx95-synthetic.xcheck --driver <driver> [--trace] \
    [--frame-budget-ms MS]

# Generate frames for the file's topology (its first output) and compare them;
# the file's own frames are compared too, as family `file`:
cargo run -- sweep fixtures/imx95-synthetic.xcheck --driver <driver> \
    [--out DIR] [--samples N] [--seed N] [--frame-budget-ms MS]
```

`--formats-from FILE`: each plane the dump prints without formats gets the
format list of the plane with the same id in `FILE`; a plane `FILE` lacks (or
lists without formats) stays without, and a plane of another kind there is
refused. The output says which planes were filled from which file (comment
and origin text: `formats of planes [..] copied from <file name> (<origin
kind> <date>), not printed in this dump`). Nothing is invented: what is copied
carries the source file's own origin, not the dump's.

`run` and `sweep` refuse a topology in which a plane that reaches an output
has no format list, with a message naming the planes: core could place no
layer there while libliftoff would see no `IN_FORMATS` blob, so the result
would compare a gap, not the planners.

`--frame-budget-ms MS`: the same wall-clock budget per frame for each side
(design plan section 4, fairness). libliftoff gets it as its own `timeout_ns`
(the driver's `--timeout-ns`; the model's answers over the pipe count against
it); core runs with a check that gives up once the budget is spent, and its
whole call is timed (the model check included). A frame on which a side used
its whole budget is `not-compared(timeout:<core|liftoff|both>)`, never an
agreement or a disagreement, and is kept as a finding file for replay. The
budget is printed in the report header. Default: no budget, which changes
nothing against earlier runs (core's `SearchLimits`, the driver's 60 s
default timeout); a libliftoff deadline then still counts as
`not-compared(timeout:liftoff)`. A time bound depends on the host: a frame
near the budget may fall on either side of it in another run, which is why a
timeout is never compared.

Where the time goes without a budget (measured 2026-12-08 on an x86_64 host,
`topologies/bcm2711.xcheck`, no hardware claim): libliftoff's exhaustive
search on the `zperm` frames with disjoint layers. In the driver's own
accept-all mode it made 147 518 test commits for an 8-layer frame (about
2.7 s) and 537 973 for a 9-layer frame (about 10 s), several times more per
added layer; in a sweep every commit is a pipe round trip to the model (about
30 000 per second). With `--frame-budget-ms 1000`, the first `zperm` file
(250 frames, 2 to 11 layers) ran in 5.4 minutes; 70 (structural) and 71
(full) frames, all disjoint ones with 7 or more layers, were
`not-compared(timeout:liftoff)`, the rest both-accept.
`tests/sweep_bounds.rs` reproduces the growth on 4 to 6 layers and the bound
on a 10-layer frame (with the built driver; skipped without it).

`sweep` writes into `DIR/<topology>/` (default `$TMPDIR/liftoff-crosscheck-sweep`;
keep it outside the repository): one xcheck file per generated family and chunk
(`<topology>.<origin>.<family>.<chunk>.xcheck`), one single-frame file per
finding under `findings/`
(`<topology>.<origin>.<family>.<index>.s<case seed>.<model>.xcheck`), and
`findings.txt` with the full report. Each of these files replays with `run`.
The printed report has a summary table per model setting (classes, and classes
per family) and the first 20 findings per class with their frame files.

The dated results are in `docs/liftoff-crosscheck-report.md`. The frame files
it cites are committed under `findings/` (index in `findings/README.md`).

### What is compared

Per frame and per model setting (`compare.rs`, design section 6):

- `model=structural`: core with `profile generic` (explicit `scaling`,
  `max_source`, `full_output` and `group` lines of the file stay) and the
  accept-all check; libliftoff answered by the structural model.
- `model=full`: core with the file's profile and the model as its backend
  check; libliftoff answered by the full model.

libliftoff runs twice per file; a frame whose outcome differs is `unstable`.
Accepted means: core returned a plan; libliftoff applied and put every visible
layer on a plane (a partial allocation is a rejection, `placed=m/n` keeps the
count). Each side's assignment is replayed through the model (validity, not
equality). Classes: `both-accept`, `both-reject`, `core-only`, `liftoff-only`,
`invalid-assignment(core|liftoff)`, `core-error(<PlanError>)` (any error other
than `NoPlane`), `skipped(<reason>)` (core's not-well-formed refusals, the
driver's `skipped:`), `not-compared(timeout:<core|liftoff|both>)` (a side
used its per-frame budget, or libliftoff reached its deadline, in either run;
classed before `unstable`; this replaces the former `skipped(deadline)`),
`unstable`. Frames with alpha-0 layers are
their own class (`alpha0` on the line): core plans them without those layers,
as libliftoff drops them.

An output with id 0 is given a fresh id in the file handed to the driver only
(the driver uses the output id as CRTC id, and `CRTC_ID=0` means "no CRTC").

Edge rule: `profile <name> edge=strict|clip|accept` sets what the model does
with a destination that crosses or leaves the output. `strict` (the default,
and the behaviour of every file without the field) refuses it; `clip` clips
it to the output (the source by the same ratio) and refuses only what is
empty after clipping; `accept` also takes a wholly off-screen destination as
an invisible plane. The C drivers skip `profile` lines, so only the Rust
model reads it. Details and the topologies that set it (with their cited
board runs): `notes/model-rules.md`, R7a.

### Generator

`sweep.rs`, a pure function of topology, name, seed and sample count:
families `fill`, `zperm`, `fmt`, `scale`, `tie`, `alpha0`, `rand`
(`notes/frame-generator.md`), every layer inside the output, SplitMix64 with a
per-case seed, `GEN_VERSION` bumped by any change that alters frames.

No family but `rand` keeps more than `FAMILY_CAP` (500) frames. A larger one
is thinned deterministically instead of stopping the sweep (`zperm` from 13
planes on the output, for example `topologies/bcm2712.xcheck`: 504 frames):
evenly spaced groups are kept (`zperm` keeps the disjoint and overlapping
frame of an order together), every kept frame keeps its name and index of the
whole family, and the report prints a `thinned:` line. Families at or below
the cap are unchanged, so `GEN_VERSION` stays 1.

## Real device

`real` (`src/real.rs`) runs the Rust planners against a DRM device instead of
the model, and joins the output of the real-device C driver, which runs
libliftoff on the same device and frame file. It is the only command that
opens a device. It sends atomic `TEST_ONLY` checks through `composition-drm`'s
backend, used as it is, and **commits nothing**. It needs DRM master on the
device (stop the compositor first, as the board's rules say, and restore it
after). **Never run it on a development host**; the host tests
(`tests/real.rs`) use a stub around `composition-fake` only. A result
describes one device, kernel and boot: **no hardware milestone is claimed**.

```sh
liftoff-crosscheck real <frames.xcheck> --device /dev/dri/cardN \
    [--liftoff <driver output file>] [--iterations N] --out <result file>
```

What it does per frame of the file (`N` iterations each, default 100):

- **advise**: `composition_core::advise` with the device's `TEST_ONLY` check
  as the callback and a composition target (XR24, linear, opaque, the size of
  the output; one dumb buffer per output). Recorded: verdict, layers on planes
  (`advise_planes`, `advise_placed`), composed layers with their `Blocker`
  (`advise_composed`, `advise_blockers`), the target's plane, candidates,
  checks and the kernel's refusals (`advise_refusals`, errno names).
- **engine**: `composition_core::planner::plan` (`plan=`, the static answer
  with no check) followed by `Engine::validate` (`engine=`, the planner with
  the `TEST_ONLY` check), with the validated assignment and the refusals.
- **times**: `std::time::Instant` around one whole call with its checks,
  median and p99 (nearest rank) over the `N` iterations (`*_median_ns`,
  `*_p99_ns`); `*_stable=0` says the iterations did not all give the same
  result. The engine's time covers `plan` plus `validate`. The header states
  `N`, the date and the build profile; a time is that dated measurement and
  nothing more.

Inputs taken from the file: buffers, frames, the `profile` line and the
scaling limits **per plane**: each plane line's own `scaling=` (a plane
without one, the cursor included, gets none; KMS reports no limits, and
without them a plane is offered no scaled layer). `composition-drm` takes one
limit for all planes, so `real` leaves that option unset and wraps the device
(`PerPlane`) so that the capabilities seen by `advise`, the static planner and
`Engine` carry each file plane's limits, matched by plane id (planes not in
the file keep the device's; under `profile imx95dpu` nothing is overridden).
The header's `options` line lists them as `scaling=<plane-id>=<limits>,...`.
The rest of the **capabilities are the device's**, not the file's plane lines,
and a frame's `output=` must be a CRTC id of the device (else
`skipped=unknown-output`).
Each `buffer` line becomes a dumb buffer (XR24, AR24, XB24, AB24, RG16) or,
for NV12, NV21, NV16 and NV61, one 8-bit dumb buffer imported again as a
two-plane DMA-BUF; a buffer that cannot be made is a `# note:` line and its
frames are `skipped=buffer-<id>-not-made`. Layers with alpha 0 are left out,
as libliftoff drops them (`alpha0=`); layer numbers are always the file's.

A candidate of `advise` that composes layers names the composition target as
a layer that is not in the frame, which the backend cannot check. `real`
builds the same configuration as a frame of its own (target buffer included),
plans it again and gives the device the plan with the same planes, zpos and
rectangles; `advise_unmatched` counts candidates for which that failed (they
are passed over). The `advise` time includes this second planning.

### The C driver's output (`--liftoff`)

One line per frame and a final count; `#` lines and empty lines are skipped,
anything else is an error, and so is a missing `done` line:

```
frame <index> <name> liftoff verdict=<accept|reject:<errno-name>|skipped:<reason>> placed=<m>/<n> planes=<layer>:<plane-id|->,... composed=<layer>,...|- apply_ns=<n> test_ns=<n>[ comp=<plane-id|->]
frame <index> <name> skipped:<reason>
done frames=<n>
```

The trailing `comp=` appears only when the frame file opts in to libliftoff's
composition layer (below). `real` checks it and does not carry it into the
result file; it is read from the driver's own output (`liftoff.out`).

The join is by frame index, and every line's name must be the name of the
file's frame at that index, counted from 0 or from 1 (whichever fits all
lines); otherwise the output belongs to another frame file and is refused.

### Composition-layer opt-in (C drivers)

By default neither C driver calls `liftoff_output_set_composition_layer`, so
libliftoff has no composition target, while `advise` has one: frames with more
layers than planes are then not comparable
(`docs/liftoff-board-ok3572-c-2026-12-13.md`, §L-a). A frame file opts in with
one header line, after `origin` and before the first `frame`:

```
liftoff-composition-layer on        # or off (the default)
```

With `on`, both drivers add to every frame one extra libliftoff layer and set
it with `liftoff_output_set_composition_layer`: the whole output (the fake
driver: the `output` line's size; the real driver: the CRTC's mode) from an
XR24, linear framebuffer of that size (the fake driver: a framebuffer of the
fake device with an id above every id of the file; the real driver: a dumb
buffer, made and freed per frame like the layers' buffers). It sets `FB_ID`,
`SRC_*`, `CRTC_*` and `zpos` 0; `alpha`, `pixel blend mode` and `rotation`
stay unset, so the planes' defaults apply, and the format has no alpha
channel, so the layer is opaque. The frame's layers then take zpos 1 and up
(their order is unchanged): the composition layer is at the bottom, as in
libliftoff's `example/compositor.c` at the pin (libliftoff's header documents
no position). The result line gains one field, `comp=<plane-id>` or `comp=-`
(composition layer on no plane: libliftoff did not need it or could not place
it); `layers`, `placed`, `planes` and `composed` still count the frame's layers
only. With `off` or without the line, every output is byte-identical to the
format without the opt-in. Details: `c/PROTOCOL.md`, `c/real/PROTOCOL-real.md`.

The opt-in reaches `scripts/liftoff-board-run.sh` through the frame file
alone. The Rust reader (`src/xcheck.rs`) accepts the line and drops it: the
Rust planners do not use it, and `run` and `sweep`, which write the file anew
for the fake driver, therefore always run the fake driver with it off. To run
the fake driver with it on, call the driver on the file directly (as
`c/selftest.sh` does). The Rust model has no record of the composition
framebuffer and would refuse it as an unknown framebuffer.

### Modeset opt-in (real driver)

The real driver skips a frame whose CRTC has no mode as
`skipped:crtc-inactive` (`docs/liftoff-board-ok3572-c-2026-12-14.md`, lead
L-e). A frame file opts in to testing such frames with one header line, after
`origin` and before the first `frame`:

```
liftoff-modeset on                  # or off (the default)
```

With `on`, the real driver takes the first connected connector that can drive
the CRTC and is not bound to a different active CRTC, its preferred mode (else its first), and adds the connector's
`CRTC_ID`, the CRTC's `MODE_ID` (a blob of that mode, destroyed after the
frame) and `ACTIVE=1` to libliftoff's request; `liftoff_output_apply` and the
final commit get `DRM_MODE_ATOMIC_ALLOW_MODESET`, and every commit stays
`TEST_ONLY`, so the CRTC stays off. No connector or mode:
`skipped:no-mode`; every candidate on another active CRTC:
`skipped:modeset-no-free-connector`. A CRTC that has a mode, `off`, or no line: unchanged output.
The result line gains no field; which frames had a modeset is on the driver's
stderr. The Rust reader accepts the line and drops it; the fake driver does
not take it (the fake device has no CRTC mode state). Details:
`c/real/PROTOCOL-real.md`, "Modeset opt-in".

### Composition modifier (C drivers)

The composition framebuffer is linear by default. A plane that lists XR24
with AFBC modifiers only (the RK3588 Cluster primary) cannot take it, which
left the composition layer on no plane in the NanoPC-T6 comp run (lead L-d,
`docs/liftoff-afbc-composition-buffer-design.md`). A frame file that already
has `liftoff-composition-layer on` may add one header line, after `origin`
and before the first `frame`:

```
liftoff-composition-modifier 0x0800000000000041   # Arm AFBC 16x16|SPARSE; 0x0 = linear (the default)
```

Allowed: `0x0`, or Arm AFBC with 16x16 or 32x8 blocks and no `TILED` bit
(other flag bits pass through); anything else, a second or late line, or the
line without `liftoff-composition-layer on` exits 1. The real driver then makes
the composition buffer as one dumb buffer of the AFBC layout of the mode's
size and adds it with `drmModeAddFB2WithModifiers`; a layout it cannot match
is `skipped:comp-layout`, and composition-buffer failures also print a
`composition-fb:` line on stderr. The fake driver gives its composition
framebuffers that modifier, so libliftoff's `IN_FORMATS` check runs on it as
on a device. It is independent of `liftoff-modeset`. The result line gains no
field; the Rust reader checks the spelling and drops the line. `TEST_ONLY`
only; not measured on a board. Details: `c/real/PROTOCOL-real.md`,
"Composition modifier", and `c/PROTOCOL.md`.

### The result file (`--out`)

`#` header lines (format version `liftoff-crosscheck real 1`, `date` in UTC,
`kernel` as `uname -srm`, `driver`, `device`, `libliftoff` pin, `input` file
name, `origin`, `options`, `device-outputs`, `device-planes`, `iterations`,
`timing`, `claim`, `note`), then one line per frame of the file, a
`# classes:` count and `done frames=<n>`. The header is taken at run time and
names no host and no address. A frame line is `frame <index> <name>` followed
by `key=value` words: `layers`, `alpha0`, `skipped` (Rust side not run), the
`advise_*`, `plan`, `engine*` and `liftoff*` fields, and last `class`:

| `class` | Meaning (`advise` against libliftoff) |
| --- | --- |
| `same-split` | both accepted, same number of layers on planes (the planes may differ) |
| `advise-more-planes` | both accepted, `advise` put more layers on planes |
| `liftoff-more-planes` | both accepted, libliftoff put more layers on planes |
| `both-reject` | both refused |
| `verdict-disagree` | one accepted, the other refused |
| `not-compared(<reason>)` | `no-liftoff`, `liftoff-skipped` or `advise-skipped` |

`advise=accept` means a configuration passed the device's check: every layer
on a plane, or some on planes and the rest in the composition target.
`advise=reject:no-direct-assignment` appears only when no composition target
could be made.

### Building for a board

The board binary is a static aarch64 build, linked by the toolchain's
`rust-lld` as `scripts/cross-aarch64.sh` does (see `docs/imx95-board.md`).
From the repository root, the script sets the linker variables and runs the
cargo command below it (observed 2026-11-29 on an x86_64 host with rustc
1.99.0: a statically linked aarch64 ELF); its output is
`target/aarch64-unknown-linux-musl/release/liftoff-crosscheck` under the
repository root, because the script sets `CARGO_TARGET_DIR`:

```sh
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml
```

The same by hand, with the `aarch64-unknown-linux-musl` target installed:

```sh
host=$(rustc -vV | sed -n 's/^host: //p')
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="$(rustc --print sysroot)/lib/rustlib/$host/bin/rust-lld" \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-C linker-flavor=ld.lld -C link-self-contained=yes -C target-feature=+crt-static -C relocation-model=static" \
cargo build --manifest-path tools/liftoff-crosscheck/Cargo.toml --release --target aarch64-unknown-linux-musl
```

By hand the binary is
`tools/liftoff-crosscheck/target/aarch64-unknown-linux-musl/release/liftoff-crosscheck`.

## Checks

Run from the repository root:

```sh
cargo fmt --manifest-path tools/liftoff-crosscheck/Cargo.toml --check
cargo clippy --manifest-path tools/liftoff-crosscheck/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path tools/liftoff-crosscheck/Cargo.toml
```

The comparison tests use a stub libliftoff side and need no C build; the
driver test in `tests/driver.rs` builds the driver and is skipped with a note
when it cannot.
