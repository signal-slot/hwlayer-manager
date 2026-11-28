# examples/c — a minimal C consumer of `ce_advise`

A small C99 program shows how a C project would call the stateless advisory
planner (`ce_advise`) through the hand-written C interface of the engine. It
builds one scene, asks for advice, and prints the advice in a fixed text form.

This is a **host-only demo**. It builds and runs on the machine you run it
on. It touches no board, shows no display, takes no lease, and measures
nothing about hardware or performance (**not measured**).

## What the demo does

`advise_min.c` fills one `ce_capabilities` table and calls `ce_advise` once,
with no check callback (no backend). The table mirrors one output of the
observed i.MX95 DPU capture in `docs/imx95-probe-2026-11-28.txt` (observed
2026-11-28): the LVDS output (crtc 39, 1280x800 at 59.993 Hz), the primary
plane 31 and one overlay plane 51, zpos 0..=5 mutable, plane alpha, blend
modes none / premultiplied / coverage, scaling not claimed, and one of each
plane's 13 reported formats (XR24 for the primary, AR24 for the overlay).

The table carries only that observed subset. It does not transcribe the
scaling limits or the shared hardware units of `DriverProfile::Imx95Dpu`
(read from source, not measured), the other reported formats, or the second
output. The C interface has no profile enum: profile data reaches a C caller
as a plain capability table, which is also what the proposal offers
upstream.

The scene is one 1280x800 XR24 background and one 128x128 AR24 sprite at
z_order 1. The advice puts both layers on planes, so the caller composes
nothing:

```text
status: CE_OK (0)
layer_count: 2
layer 0: placement=plane blocker=none plane=31 plane_index=0 zpos=0 source=0,0 1280x800 destination=0,0 1280x800
layer 1: placement=plane blocker=none plane=51 plane_index=1 zpos=1 source=0,0 128x128 destination=64,0 128x128
compose: none
```

`ce_advise` is deterministic by design (the same input always gives the same
advice), which is what makes that output comparable with
`advise_min.expected`.

## How to run

From the repository root:

```sh
sh examples/c/build-and-run.sh
```

The script:

1. builds the host static library with
   `cargo build --locked -p composition-ffi-staticlib --lib --release`
   and takes its path from Cargo's JSON messages (the target directory
   layout is not a stable interface);
2. compiles `advise_min.c` with `cc -std=c99 -Wall -Wextra -Werror -pedantic`
   (`$CC` overrides the compiler) against
   `crates/composition-ffi/include/composition_engine.h`;
3. links it with `libcomposition_engine.a` plus `-lpthread -ldl -lm` (what
   the Rust standard library needs on a Linux host);
4. runs the program and compares its output with `advise_min.expected`.

Exit status is 0 only when the output matches. Scratch files go under
`${TMPDIR:-.}` and are removed on exit. Needs a Linux host (the link flags
above are for a Linux libc), cargo, and a C compiler. This runs nothing in
Cargo's target directory beyond the normal build, and nothing on any board.

## Files

| File | What it is |
| --- | --- |
| `advise_min.c` | the C99 program: capability table, one frame, one `ce_advise` call, advice printed |
| `advise_min.expected` | the output the program printed on 2026-11-29 on this repository tip |
| `build-and-run.sh` | build, compile, link, run, compare; prints `PASS` on a match |
| `README.md` | this file |

See also `docs/wp5-proposal.md` for why `ce_advise` is offered to C
upstreams.
