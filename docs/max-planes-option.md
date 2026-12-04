# MAX_PLANES: costed options for the owner

Written 2026-11-29 (host UTC) as input to the owner decision named on the
roadmap. It is a finding only: no code was changed, `MAX_PLANES` stays 16.
`MAX_FORMATS` is covered by a separate brief
([`format-modifier-set-option.md`](format-modifier-set-option.md)) and is not discussed here beyond where it shares a cost.

Tags: **observed** (with the date and host UTC), **read from source** (file in
this repository at the commit below), **inferred** (arithmetic or reasoning,
not seen). Repository commit read: `2fd1e59db23cd90fd92e6b154fb504b9e63278b0`.

## 1. Where MAX_PLANES is used

| Fact | Tag | Where |
|---|---|---|
| `MAX_PLANES` is 16; a `const` assert requires it to be at most 32 because plane sets are `u32` bit masks | read from source | `crates/composition-core/src/limits.rs:11`, `:26` |
| `Capabilities.planes` is `FixedVec<PlaneCaps, MAX_PLANES>`; every `PlaneCaps` holds `FixedVec<FormatModifier, MAX_FORMATS>` inline, so plane count and format count multiply | read from source | `crates/composition-core/src/caps.rs:75-84`, `:167` |
| The planner keeps a per-layer by per-plane reject table of `[[RejectReasons; MAX_PLANES]; MAX_LAYERS]` (`RejectReasons` is a `u32`), so 16 x 16 x 4 = 1024 bytes now and 2048 bytes at 32 planes | read from source for the shape; arithmetic is inferred | `crates/composition-core/src/planner.rs:34`, `:359`, `:668` |
| `MAX_LAYERS` is also 16, so one frame never assigns more than 16 planes, whatever `MAX_PLANES` is | read from source | `limits.rs:13`, `planner.rs:345` |
| The C header repeats the constant (`CE_MAX_PLANES 16`), sizes `ce_capabilities.planes[CE_MAX_PLANES]` and the `reasons[CE_MAX_PLANES]` out-parameter of `ce_explain_layer`; `ce_abi_check` compares `sizeof(ce_capabilities)` and the engine storage size | read from source | `crates/composition-ffi/include/composition_engine.h:27`, `:200`, `:300`, `:464` |
| Engine storage is a fixed `CE_ENGINE_SIZE` of 28672 bytes, asserted at build time to be at least the engine size, and a test fails if the engine is less than half of it | read from source | `crates/composition-ffi/src/lib.rs:89`, `:118`, `:1355-1365`; header `:34` |
| The engine holds two copies of the capabilities: the core `Capabilities` and the FFI `ce_capabilities` mirror | read from source | `crates/composition-ffi/src/lib.rs:347` |
| The DRM backend cuts to `MAX_PLANES` in `keep_planes`: reachable planes first, then primaries, cursors, overlays, truncate, then re-sort | read from source | `crates/composition-drm/src/lib.rs:1407-1433` |
| Several host tests pin the cut (16 kept, cursor last, overlays `MAX_PLANES - 2`) on the recorded BCM2711 and BCM2712 reach | read from source | `crates/composition-drm/tests/reach_cut_vc4.rs`, `plane_select.rs`, `generic_vc4.rs` |

The plane count times format count cost named in the second row is worked through per `MAX_FORMATS` value in section 4 of the [MAX_FORMATS brief](format-modifier-set-option.md#4-option-2-raise-the-cap).

### Measured size of the engine against MAX_PLANES

Observed 2026-11-29 (host UTC), x86_64 Linux host, by temporarily printing
`size_of` in the existing FFI test with `MAX_PLANES` set to 16, 24 and 32 and
then restoring the tree (nothing was committed):

| `MAX_PLANES` | `ce_plane_caps` | `ce_capabilities` | `ce_engine` | fits `CE_ENGINE_SIZE` 28672 |
|---|---|---|---|---|
| 16 | 560 B | 9104 B | 25976 B | yes |
| 24 | 560 B | 13584 B | 35064 B | no |
| 32 | 560 B | 18064 B | 44152 B | no |

Per extra plane that is 560 B in the FFI mirror and about 1136 B in the engine
(two capability copies plus planner tables), arithmetic on the three rows
above (inferred). The thumbv7em target was not measured: it has 32-bit
pointers, so the engine is probably a little smaller there, while
`ce_plane_caps` is dominated by `u32`/`u64` fields and should keep its size
(inferred).

## 2. Recorded plane counts

### Per SoC and CRTC

| SoC | Planes in total | CRTCs | Reach of the connected output | Tag |
|---|---|---|---|---|
| RK3588 VOP2 (NanoPC-T6) | 8, one window each; two Primary (Cluster0, Cluster1), six Overlay, no cursor | 2 registered (`video_port0` active, `video_port1` disabled) | All 8 planes can sit on the active port, including Cluster1 (see the open question below) | observed 2026-11-28 ([docs/platform-capabilities.md (RK3588 section)](platform-capabilities.md#rockchip-rk3588-vop2-nanopc-t6)) |
| BCM2711 HVS5 (reTerminal CM4) | 60 | 6 (a writeback CRTC plus 5 pixelvalves); one connected (DSI) | 18 = own primary + 16 shared overlays + own cursor | 60 planes, 6 CRTCs, one connected: observed 2026-11-28 ([docs/platform-capabilities.md (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal)); the 18 and the 6 + 16 + 32 + 6 split: read from source ([hvs-backend-design.md](hvs-backend-design.md)) |
| BCM2712 HVS6 (Raspberry Pi 5) | 56 | 4 | Active CRTC: its primary, 16 shared overlays, one extra plane = 18 | 56 planes, 4 CRTCs, 16 shared overlays, one extra plane per CRTC 1 to 3: observed 2026-11-28 ([docs/platform-capabilities.md (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5)); the extra plane being a cursor: read from source ([bcm2712-plane-count-source.md](bcm2712-plane-count-source.md)), not typed on the board |
| BCM2712, CRTC 0 | 34 planes reach only this CRTC (32 writeback overlays, primary, cursor) | | Not a display CRTC for the connected output | observed 2026-11-28 for 34 planes on CRTC 0 only; the 32 + 1 + 1 split read from source (same doc) |

RK3588 open point: the probe showed Cluster1 (plane 39) with an output mask of
`0b0` only because the probe lists connected outputs alone; whether it can
reach `video_port1` is stated as inferred in
[docs/platform-capabilities.md (RK3588 section)](platform-capabilities.md#rockchip-rk3588-vop2-nanopc-t6). The mainline
source read in [rk-hvs-caps-finding.md](rk-hvs-caps-finding.md) gives 7 usable
planes per port (own Cluster primary plus the six movable planes). Either way
RK3588 is below 16.

### Which planes are dropped today

| SoC | Kept after the cut | Dropped | Tag |
|---|---|---|---|
| RK3588 | 8 of 8 | none | inferred from 8 < 16 |
| BCM2711, one connected CRTC | 16 of 60 | 44 in total; of the 18 reachable planes, 2 overlays | arithmetic on observed 60 and read-from-source 18: inferred. The 2026-11-28 recording shows 6 primaries plus 10 overlays kept, so it shows 5 primaries of unconnected CRTCs taking slots: observed 2026-11-28. That recording looks older than the reachable-first ranking now in `keep_planes` (inferred: the ranking would have put all 18 reachable planes first); the host tests pin the ranking |
| BCM2712, one connected CRTC | 16 of 56 | 40 in total; of the 18 reachable planes, 2 overlays (primary, cursor and 14 overlays kept) | 16 of 56 kept: observed 2026-11-28; 2 reachable overlays lost: inferred from `keep_planes` and 18 > 16, and pinned by `reach_cut_vc4.rs` (read from source) |
| BCM2712, both HDMI connected | 16 of 20 reachable | at least 4 reachable planes (two primaries, two cursors, 16 shared overlays = 20) | inferred; not recorded on a board with two outputs |

What this means for a frame: with 16 layers per frame at most, an output on
HVS5/HVS6 could in principle use 16 of its 18 planes; today it is offered 16
including the cursor, so 15 non-cursor planes (inferred). The loss is two
overlays per connected CRTC, not a structural gap. It is silent: the planner
never sees a dropped plane (read from source, `lib.rs:1407-1433`; the
backend design docs say the same).

Not measured: how many planes the hardware can actually composite per frame
(dlist and line-buffer limits). The design docs list 64 LBM handles and a
dlist whose size was not resolved ([bcm2712-plane-count-source.md](bcm2712-plane-count-source.md),
read from source). Until that is measured, 18 reachable planes does not mean
18 usable ones (inferred).

## 3. Options

### A. Keep 16 and filter per CRTC in the backend

`keep_planes` already ranks planes that reach a probed output first. The
option extends that to a per-CRTC budget: when several outputs compete, split
the 16 slots by output (each output gets its primary, its cursor, then a fair
share of overlays) and prefer to drop shared overlays that no output asked
for.

| Cost | Value | Tag |
|---|---|---|
| RAM, thumbv7em | none; the core is untouched | inferred |
| RAM, Linux | none | inferred |
| FFI / ABI | none; `CE_MAX_PLANES`, struct sizes and `CE_ENGINE_SIZE` unchanged | read from source (nothing in them depends on the backend's choice) |
| Code | `composition-drm` only (`keep_planes` and its tests) | inferred |
| What it leaves unfixed | A single HVS CRTC still loses 2 reachable overlays (18 > 16); with two connected outputs on BCM2712 the 20 reachable planes lose 4. RK3588 is unaffected | inferred |

### B. Raise the constant

Two sub-cases.

**B1. 32.** No type change: the assert at `limits.rs:26` already allows it and
the masks stay `u32`. Covers the 18 reachable planes of one HVS CRTC and the 20
of two BCM2712 outputs. Does not cover all 56 or 60 planes, and does not
need to: the 32 writeback overlays reach only the writeback CRTC (read from
source, see section 2).

| Cost | Value | Tag |
|---|---|---|
| RAM, Linux and thumbv7em | engine 25976 B to 44152 B: +18176 B (+70 %) per engine; `ce_capabilities` 9104 B to 18064 B | observed 2026-11-29 on an x86_64 host; thumbv7em not measured, the same order is expected |
| Planner stack | reject table 1024 B to 2048 B | inferred |
| Planner search time | grows with planes: the per-layer by per-plane table is scanned per layer | read from source (`planner.rs` tables); the factor is not measured |
| FFI / ABI | `CE_MAX_PLANES` 32 in the header; `sizeof(ce_capabilities)` changes, so every C consumer must be recompiled and `ce_abi_check` rejects a stale header; `CE_ENGINE_SIZE` must grow past 44152 B (the existing test also demands it stay under twice the engine), and C code that statically allocates engine storage grows by the same amount | read from source (header and checks); sizes observed 2026-11-29 |
| MCU impact | Firmware that has no use for 32 planes (the recorded MCU candidates have far fewer) pays +17.75 KiB of engine RAM for nothing | inferred |

**B2. 60 or more.** `u32` masks become `u64` (or a wider set type) in
`PlaneCaps`/`ResourceGroup`/planner candidates and in the header
(`ce_resource_group.planes`), and the assert is replaced. At 60 planes the
FFI mirror alone is about 60 x 560 = 33.6 KB and the engine about 76 KB
(linear extrapolation of the three measured rows: inferred). It also breaks
the `<= 32` plane-index assumption in the FFI. Not recommended: the extra
planes are unreachable for the connected CRTC and the frame cannot use more
than 16 anyway (`MAX_LAYERS`).

### C. Const generic or per-target value

**C1. Const generic.** `Capabilities<const P: usize>` threaded through
`PlaneCaps`, the planner, the engine and the backend trait. The C ABI cannot
be generic, so the FFI would still fix one `P` at build time and the header
would carry that `P`. Cost: every public type and every test changes; code
is monomorphised per value that is used (inferred). RAM equals option B for
each chosen `P`. It buys little over C2 because only the Rust-side consumers
can use more than one `P` at once, and the repository has none today
(inferred).

**C2. Per-target value by build configuration** (a cargo feature or a `cfg`
that sets the constant: 16 for thumbv7em and firmware, 32 for Linux hosts).
No dependency, no heap, no type change.

| Cost | Value | Tag |
|---|---|---|
| RAM, thumbv7em | unchanged at 25976 B engine | observed 2026-11-29 for the host value; the thumbv7em number is inferred |
| RAM, Linux | as B1: 44152 B engine, 18064 B capabilities | observed 2026-11-29 |
| FFI / ABI | two header values: `CE_MAX_PLANES`, `CE_ENGINE_SIZE` must be generated or kept in two variants; `ce_abi_check` still catches a mismatch, but a stale header on Linux is now possible alongside a correct one on the MCU | read from source (header is hand written and checked by `ce_abi_check`); the two-variant consequence is inferred |
| Build | The tests and `check-ffi-header.sh` must run for each value. A Cargo feature is additive across a workspace: building the Linux crates and the thumbv7em crates in one `cargo` invocation can unify the feature on and give the MCU build 32 planes. The two required thumbv7em commands build single packages, so they are safe as written, but it needs a guard | inferred |

## 4. Comparison

| | A: filter, keep 16 | B1: 32 everywhere | B2: 60+ | C1: const generic | C2: per-target 16 / 32 |
|---|---|---|---|---|---|
| Fixes the 2 lost reachable overlays per HVS CRTC | no | yes | yes | yes where chosen | yes on Linux |
| Engine RAM on thumbv7em | +0 | +18176 B | about +50 KB | +0 if `P` = 16 | +0 |
| Engine RAM on Linux | +0 | +18176 B | about +50 KB | as chosen | +18176 B |
| FFI / ABI break | none | yes | yes, plus mask width | yes | yes, two variants |
| Code touched | `composition-drm` | `limits.rs`, header, FFI size, tests | core masks, FFI, header | all core types | `limits.rs`, build files, header, tests |
| Needed by a measured limit today | | no | no | no | no |

The RAM columns come from the section 1 measurement (taken 2026-11-29 on
the host); the extrapolated values are inferred.

## 5. Recommendation

Take **A now and decide on a raise only when a measurement asks for it.**

1. Keep `MAX_PLANES` at 16 and make the backend's cut per CRTC (option A).
   It costs no RAM and no ABI change on either target, and it is the only
   option that does not touch the thumbv7em budget or the C header. Add a
   record in the probe output of which reachable planes were dropped (the
   probe already prints the dropped reachable planes, read from source:
   `crates/composition-drm/examples/probe.rs:125`).
2. Do not raise the constant for the HVS yet. The frame is capped at 16
   layers, the loss is two overlays per CRTC, and the number of planes the
   HVS can actually composite per frame is **not measured**
   (the dlist and line-buffer limits are only read from source). Raising
   `MAX_PLANES` alone would give planes the engine may never be able to use
   at once.
3. If a later measurement (a TEST_ONLY sweep that shows more than 16 usable
   windows on one CRTC, or a second connected output on the Pi 5) shows the
   16 cut costs real scenes, take **C2 at 32**: the first step that does
   not make the MCU builds pay, with the feature-unification guard from
   section 3. Do not take B2.
4. Raising `MAX_LAYERS` is a separate decision and would have to move with
   `MAX_PLANES`; this brief did not cost it.

The owner can reject this by choosing B1 if one engine size for all targets
is worth more than 17.75 KiB on the MCU, which is a budget the repository
does not state (not measured, not known).

## 6. What was not done

- No thumbv7em size measurement; the numbers above are from the host build.
- No board was used; the plane counts are the recorded ones.
- No change to `limits.rs`, the header or any test.
