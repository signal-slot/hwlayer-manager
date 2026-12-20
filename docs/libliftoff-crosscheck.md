# Cross-check of the planner against libliftoff: design (WP5-04)

**Status: proposal. Nothing here is implemented and nothing was measured.** No harness exists, no frame was run through libliftoff, and no board was used. Written 2026-11-28. Closes nothing in `docs/open-issues.md` by itself; it describes what would close WP5-04 ("No cross-check of the planner against libliftoff on a shared topology").

## 0. What was read, and what was not

| Source | Pin | How it was read |
| --- | --- | --- |
| libliftoff (`https://gitlab.freedesktop.org/emersion/libliftoff.git`, MIT, `meson.build` says version `0.6.0-dev`) | `c4226a79b7a52f59bb51789b1eda112658609125` (`c4226a7`), committed 2026-08-24, as pinned in `docs/wp5-gap-analysis.md` section "What was read" | **Read 2026-11-28** from the snapshot archive of that commit (`https://gitlab.freedesktop.org/emersion/libliftoff/-/archive/c4226a79b7a52f59bb51789b1eda112658609125/libliftoff-c4226a79b7a52f59bb51789b1eda112658609125.tar.gz`, unpacked in `$TMPDIR`; a `git clone` failed here with a credential-helper error, so the commit id is the one in the archive URL and was not checked against git objects). Files read in full in this session: `alloc.c`, `plane.c`, `layer.c`, `device.c`, `meson.build`, `test/meson.build`, `test/libdrm_mock.c`. Not read: `output.c`, `private.h`, `include/libliftoff.h` (read by the gap analysis, not again), `test/test_*.c`, `README.md`, `doc/`. Rows tagged **source (lo@c4226a7)** below name the file. Anything marked **recalled** was not in the files read. |
| `crates/composition-core/src/{caps,planner,types}.rs` | this repository at `107c5c9` | read 2026-11-28 |
| `crates/composition-drm/src/profile.rs` (`Imx95Dpu`) | same | read 2026-11-28 |
| the staging records of the former `docs/observed` directory (since folded into `docs/platform-capabilities.md`) | same | file list read 2026-11-28; the RK3588 topology (`rk3588-topology.md`) read in part. `docs/platform-capabilities.md` is owned by plan #454 and was not changed. |

Tags: **source (this repo)**, **source (lo@c4226a7)** (via the gap analysis), **recalled** (prior knowledge, unchecked), **proposal**, **inferred**. A "dated observation" appears only for what the observed documents record, and they say so themselves.

## 1. Purpose and non-purpose

Purpose: find disagreements between two planners on the same hardware description and the same frames, as leads for a planner bug, a missing constraint, or a documented difference of contract. It supports SoW §4.1's claim that this engine is not a duplicate of libliftoff (WP5-06), but it does **not** measure speed and does not prove either planner correct: both are judged against a model of the kernel (section 6), not the kernel.

Non-purpose: no hardware claim, no M1/M2/M3 evidence, no CI gate, no benchmark.

## 2. What libliftoff needs from KMS

From `docs/wp5-gap-analysis.md` section 4 (source (lo@c4226a7)):

- A DRM fd that it owns, with `DRM_CLIENT_CAP_ATOMIC` on; universal planes and atomic are required (`README.md`).
- Output: a CRTC id. Planes: registered individually or `liftoff_device_register_all_planes`.
- Per layer: arbitrary KMS plane properties by name through `liftoff_layer_set_property`, except `CRTC_ID`; `FB_ID` zero disables the layer.
- Validation: an atomic `TEST_ONLY` commit made at every search node; `EINVAL`, `ERANGE`, `ENOSPC` mean "try another", any other error aborts.
- Before the search it disables all managed planes in the request; it keeps a per-plane FB check (`plane_check_layer_fb`) before each test commit.

Read in this session (source (lo@c4226a7), file in brackets):

- Device creation: `dup` of the fd, `drmModeGetResources` (copies the CRTC id list; a plane's `possible_crtcs` bit is tested against the CRTC's index in that list), `drmModeGetPlaneResources` (plane count) [`device.c`].
- Plane creation: `drmModeGetPlane` (only `plane_id` and `possible_crtcs` are used), `drmModeObjectGetProperties`, and `drmModeGetProperty` for every property. By name it keeps `type` (value), `zpos` (**the current value**, as a number), and `IN_FORMATS` (`drmModeGetPropertyBlob`); the core properties `FB_ID`, `CRTC_ID`, `CRTC_X/Y/W/H`, `SRC_X/Y/W/H`, `zpos`, `alpha`, `rotation` are indexed. A plane without `type` is refused. A plane without `zpos` gets a guess: primary 0, cursor 2, overlay 1 (or -1 if its id is lower than the first listed plane's) [`plane.c`, `device.c`].
- Plane order: primary planes first; the others sorted by plane zpos, higher zpos first (equal zpos: later registered goes first) [`plane.c`]. The search walks planes in this order.
- Layer properties: any name, any value; the core ones are indexed [`layer.c`]. **libliftoff never programs a `zpos` into the request**: `plane_apply` skips a layer's `zpos` ("We don't yet support setting the zpos property. We only use it (read-only) during plane allocation") and uses it only to decide which layer may go on which plane in the order above [`plane.c`, `alloc.c`].
- Checks libliftoff does itself before the test commit [`plane.c`, `alloc.c`]: an immutable property cannot be set (`-EINVAL`); range, enum, bitmask and signed-range values are checked against the property definition (`values[]`, `enums[]`), which is how `alpha`, `pixel blend mode` and `rotation` ranges are enforced if the property is exposed; a layer property the plane lacks fails the plane, except `alpha == 0xFFFF`, `rotation == ROTATE_0`, `SCALING_FILTER == 0`, `pixel blend mode == 0`, `FB_DAMAGE_CLIPS` (any), which are skipped; `plane_check_layer_fb` tests format and modifier against the `IN_FORMATS` blob, but **only** if the framebuffer was read with `DRM_MODE_FB_MODIFIERS` and the blob exists (otherwise "not enough information to reject"); `possible_crtcs`; `force_composition`.
- Layer visibility: alpha 0 or `FB_ID` 0 makes a layer invisible: it is ignored by the search and `liftoff_layer_needs_composition` is false for it [`layer.c`].
- Framebuffer information: `drmModeGetFB2` (width, height, pixel format, modifier, flags) for each layer's `FB_ID`, handles closed again [`layer.c`]. It is only used for the format check and for deciding whether a previous allocation can be reused.
- Test commit: `drmModeAtomicCommit` with `DRM_MODE_ATOMIC_TEST_ONLY`, retried on `EINTR`/`EAGAIN`; `-EINVAL`, `-ERANGE`, `-ENOSPC` mean "this does not work" [`device.c`].
- It knows **nothing** about scaling limits, source or destination size limits, rotation support beyond the property bitmask, or units shared between planes. All of that must come from the fake's test commit.

libliftoff's own tests replace libdrm with a mock shared library, `test/libdrm_mock.c`, linked in place of libdrm [`test/meson.build`, `test/libdrm_mock.c`]. The mock is small and **not sufficient** for the cross-check as it stands: one CRTC only (`drmModeGetResources` returns a single CRTC) and `possible_crtcs` fixed to bit 0; property definitions registered without flags, values or enums (`/* TODO: fill flags */`), so range, immutability and enum checks cannot be exercised; its test commit checks only that every enabled plane's framebuffer belongs to a layer the test declared compatible with the plane (plus an optional "primary must be enabled" rule); global static state for one device per process (plane table `MAX_PLANES` 64, `MAX_LAYERS` 512). A harness mock needs the same function set (`drmModeGetResources`, `drmModeGetPlaneResources`, `drmModeGetPlane`, `drmModeObjectGetProperties`, `drmModeGetProperty`, `drmModeGetPropertyBlob`, `drmModeGetFB2`, `drmCloseBufferHandle`, the `drmModeAtomic*` calls, `drmModeAtomicCommit`) with those gaps filled. That function list is the interface the fake must provide.

Consequence (inferred): to run libliftoff without a GPU, the harness must present a fake libdrm. The only KMS knowledge libliftoff has of a plane is what the fake exposes, and the only hardware limits it can learn are the ones the fake's test commit enforces.

## 3. What the capability dumps contain

`docs/platform-capabilities.md` holds topology documents for RK3588, BCM2711, BCM2712 and STM32MP257 (and source notes). **It holds no i.MX95 topology yet** (the M1 WP0 capture belongs to plan #453). The RK3588 document is the model: per-plane id, DRM type, `possible_crtcs` as the probe's `outputs` mask, zpos range, alpha flag, blend list, formats with modifiers, and the raw `probe` output. Facts that matter for the harness:

- The `probe` prints at most 32 formats per plane, and `composition-core` stores at most `MAX_FORMATS = 32` per plane (source (this repo): `limits.rs`). Dumps of planes with more format/modifier pairs are **truncated** (observed 2026-11-28, per `rk3588-topology.md`: the Cluster planes' lists end mid-modifier-group). Any cross-check over a truncated dump compares against a plane that accepts fewer formats than the real one.
- The probe reports scaling as "not claimed" for DRM planes; KMS has no scaling-limit property. Scaling limits come only from a `DriverProfile`.
- Rotation: the dump says the rotation bitmask itself was not read for RK3588. The core capability `transforms` is therefore absent from some dumps.
- Until a real i.MX95 dump exists, the i.MX95 input is **synthetic**: the six-plane stream of the `profile.rs` unit test (ids 40..45, primary plus five overlays, zpos 0..=5, ARGB8888 and NV12 linear) plus `DriverProfile::Imx95Dpu`. Synthetic input must be labelled so (section 5), and a finding on it is a finding about that description, not about the board.

## 4. Field mapping

`PlaneCaps` and friends from `crates/composition-core/src/caps.rs`; the KMS side is what the fake libdrm would expose.

| Core field | libliftoff / KMS side | Maps? |
| --- | --- | --- |
| `PlaneCaps::id` | plane object id | direct |
| `kind` Primary / Overlay | `type` property (primary 1, overlay 0) | direct |
| `kind` Cursor | `type` = cursor (2); libliftoff gives it no special case in `alloc.c` beyond the zpos guess (2) when the property is absent and the plane order | direct in the dump; core's handling of cursor planes was not compared; keep cursor planes out of the first version |
| `outputs` (mask over output indices) | `possible_crtcs` bit per CRTC | direct; core's bits index `Capabilities::outputs`, KMS bits index CRTCs in device order. The dump must carry both consistently |
| `formats` (format + modifier) | `IN_FORMATS` blob | direct. Truncation caveat of section 3 |
| `zpos` Range{min,max} | `zpos` property; libliftoff reads only its **current value**, never its range, and never writes a zpos | **does not map**: core may assign any zpos in the range; libliftoff treats the plane's current value as fixed and orders planes by it. The dump needs the current value (`zpos_now`, section 5) and the difference is expected (section 7) |
| `zpos` Fixed(n) | `zpos` property with value n (immutable flag ignored for ordering) | direct |
| `plane_alpha`, `blend_modes`, `transforms` | properties `alpha`, `pixel blend mode`, `rotation` on the plane | **indirect**: libliftoff checks the layer's value against the property definition (range, enum, bitmask, immutable) if the fake exposes it with flags, values and enums, and fails the plane when the property is absent unless the value is the default listed in section 2 (alpha 0xFFFF, rotation 0, blend 0). The fake test commit enforces the rest |
| `scaling` ScaleLimits (16.16) | no KMS property | **does not map**: only the fake test commit can refuse; libliftoff has no model |
| `max_source` | no KMS property (kernel `-ERANGE`/`EINVAL` at commit) | **does not map**, same |
| `full_output_only` | no property | **does not map**, same |
| `ResourceGroup` (consumers, planes, capacity) | none | **does not map**: shared scalers and fetch-unit pools exist only inside a kernel's atomic check. libliftoff finds them by test commits that fail |
| `replace_pending` | none (a commit/flip concern) | out of scope for planning; ignore |
| `OutputCaps` size, refresh | CRTC mode | direct for size; refresh unused by either planner for assignment |
| `Layer::buffer` → `BufferInfo` size/format/modifier | `FB_ID` plus the framebuffer's format and modifier | direct; the fake needs a framebuffer table (id → size, format, modifier) |
| `Layer::source` (whole pixels) | `SRC_X/Y/W/H` in 16.16 | direct (shift by 16) |
| `Layer::destination` | `CRTC_X/Y/W/H` (signed x/y, unsigned w/h) | direct |
| `Layer::z_order` (ties: later in frame on top) | layer `zpos` property (read-only input to the search) | direct after a rule: harness sets the layer zpos to the rank of the stable sort, so ties resolve the way core resolves them (equal layer zpos would mean "no constraint" for libliftoff). Assumption of the harness (**proposal**) |
| `Layer::alpha` (0..=0xFFFF) | `alpha` | direct; alpha 0 makes the layer invisible to libliftoff (ignored, not counted). How core treats alpha 0 was not checked |
| `Layer::blend` Opaque / Premultiplied / Coverage | `pixel blend mode` enum `None` / `Pre-multiplied` / `Coverage` | direct for the three modes; the enum values are those of the fake's property. A note in `plane.c` says a *missing* property with value 0 is skipped as "pre-multiplied"; DRM's own `None` is value 0 (recalled), so the harness must always expose the property when blend modes are listed, to avoid that quirk |
| `Layer::transform` (rot90..270, flips) | `rotation` bitmask | direct (DRM bits) |
| Composition layer | `liftoff_layer_set_composition_layer` | not mapped; not set (section 6) |

Where core is richer than KMS (resource groups, scaling, source limit, full-output rule), the fake test commit must be given the same knowledge or the comparison measures "libliftoff does not know" rather than anything about the planners (section 6).

## 5. Input format: `xcheck` v1 (proposal)

One text file describes a topology and any number of frames. Line based, `#` comments, whitespace separated, `key=value` fields; no external parser is needed on either side (core stays dependency free, and the C side stays a few dozen lines of `sscanf`). Ids are decimal; masks and modifiers are `0x` hex; formats are DRM fourcc strings. Rectangles are `x,y,w,h`.

```
xcheck 1
origin <observed|source|synthetic> <YYYY-MM-DD> <free text, no addresses or hostnames>
profile <generic|imx95dpu|imx8mp>          # which DriverProfile the core side applies
output <id> <w> <h> <refresh_mhz>          # repeated; order = core output index
plane <id> kind=<primary|overlay|cursor> outputs=<mask over output lines>
      zpos=<fixed:N|N..M> alpha=<0|1> blend=<opaque,premul,coverage|->
      transforms=<normal,rot90,rot180,rot270,flip_h,flip_v|->
      scaling=<none|up:<hex16.16>/down:<hex16.16>> max_source=<WxH|none> full_output=<0|1>
  format <fourcc> <modifier>               # one per accepted pair, in dump order
                                           # zpos=N..M planes also carry zpos_now=<i32>, the plane's
                                           # current zpos (libliftoff orders planes by it)
group consumers=<any,scaled_h,scaled_v,yuv>[,...] planes=<plane id>[,...] capacity=<n>
buffer <id> <w> <h> <fourcc> <modifier>
frame <name> output=<id>
  layer buffer=<id> src=<x,y,w,h> dst=<x,y,w,h> z=<i32> alpha=<0..65535>
        blend=<opaque|premul|coverage> transform=<normal|rot90|...>
end
```

(The `plane` and `layer` records are one line each in a file; they are wrapped above for reading.)

Rules:

- `origin` is mandatory. An `observed` file (observed 2026-11-28 per the doc's own date) names the observed document it was derived from and that document's date; a `synthetic` file says what it imitates. The harness copies `origin` to every report line, so a result cannot lose its basis.
- A plane with a `N..M` zpos must carry `zpos_now=`; the default for the converter is the reset order recorded in the dump (the plane index for RK3588, from `rk3588-topology.md`), or the file is refused. Without it libliftoff's plane order, and so its result, would be invented.
- Groups name planes by id; the core side converts them to index masks. The Rust reader refuses a file the engine's limits cannot hold (more than `MAX_PLANES`, `MAX_FORMATS`, `MAX_LAYERS` ...) instead of truncating silently.
- `profile generic` applies nothing; the constraints come only from the plane lines.
- `profile imx95dpu` means: the core side calls `DriverProfile::Imx95Dpu.apply`. The file may also carry explicit `scaling`, `max_source` and `group` lines; the harness refuses a file that does both, so the constraints have one origin.
- `profile imx8mp` (i.MX8M Plus LCDIFv3, imx-drm, Armadillo-X2) means: the core side calls `DriverProfile::Imx8mpLcdifv3.apply`, which sets scaling none and full-output-only on every non-cursor plane, so the plane lines carry neither field. Like `imx95dpu` it is refused together with explicit `scaling`, `max_source` or `group` lines. In `real` mode the profile reaches the backend as `DriverProfile::Imx8mpLcdifv3` through `drm_options`; the per-plane scaling and `full_output` wrapper changes nothing, and the header prints scaling as `profile`, as for `imx95dpu`.
- The test-commit model (section 6) is a function of this same file. No hidden state.
- A converter from the `probe` text output to `xcheck` (without `scaling`, `group`, `max_source`) is the way real dumps enter; the constraints are then added by hand with their source named in `origin`.
- Frames are plain data; large sweeps are generated by the harness from axes (layer count, formats, scaled or not, overlapping or not, z permutation) and written back out as `xcheck` so any finding is replayable from a file.

Not part of the file: file locations of any device node, hostnames, credentials, board addresses (`docs/imx95-board.md` rules). Plane and connector ids are fine; they are in the observed documents already.

## 6. The comparison

For every frame in a file:

1. **Core side:** build `Capabilities` from the file; run `composition_core::planner::plan` with a backend check that accepts (so the result is the planner's own static verdict), and again with the test-commit model as the backend check (so `TEST_ONLY` is modelled the same way). Record `Ok(plan)` with assignments, or the `PlanError`, with `RejectReasons` for `NoPlane`.
2. **libliftoff side:** a **fresh** device, output and layer set per frame on the fake libdrm built from the same file (fresh, because `liftoff_output_apply` first tries `reuse_previous_alloc` and its layer priority depends on earlier calls), one output, one layer per frame layer with the properties of section 4, no composition layer, `timeout_ns` raised so the 1 ms default deadline is not reached (and the harness records whether the deadline was reached). Run `liftoff_output_apply`; call `liftoff_layer_needs_composition` per layer and `liftoff_layer_get_plane`. (read from source)
3. **Accepted** means: core returns `Ok`; libliftoff leaves **every** layer on a plane. A partial libliftoff allocation counts as "rejected" for this comparison, because the two contracts differ (gap analysis section 4: "best partial allocation" against "all layers on planes, or an error"). The number of layers libliftoff did place is kept as extra data.
4. **Assignment validity, not equality.** Several assignments can be legal. Each side's assignment is replayed through the test-commit model and must pass. Equal assignments are not required and not reported as differences.

**The test-commit model** is the fake kernel: a pure function of the file that accepts a set of plane states or refuses it. It checks, from the file only: the plane can reach the output; the framebuffer's format and modifier are in the plane's list; zpos is within range or equal to the fixed value, and zpos values in use are unique; alpha, blend mode and rotation are among those the plane lists; scaling and source size are within limits; `full_output` planes cover the output; every group's capacity holds. Its rules must be written **independently of the planner's code** (a separate small module in the harness, not calls into `planner.rs`), otherwise agreement is circular. Two model settings:

- `model=structural`: everything above except groups, scaling, source limit, full-output (what generic KMS properties can express).
- `model=full`: everything, including the constraints from `profile` or explicit lines.

Core is run with `profile generic` against `structural` and with the file's profile (`generic`, `imx95dpu` or `imx8mp`) against `full`. That separates "a planner difference" from "libliftoff cannot know what the properties do not say".

Outcome classes per frame: `both-accept`, `both-reject`, `core-only`, `liftoff-only`, `invalid-assignment(core|liftoff)`, `core-error(<PlanError>)`, `skipped(<reason>)`. Frames core refuses before planning for reasons that are not about planes (`UnknownBuffer`, `InvalidSource`, `InvalidDestination`, `CannotClip`) are `skipped`: the comparison starts from a frame core accepts as well formed.

## 7. Expected kinds of difference

All **inferred**; each is a prediction from the gap analysis and the sources named, to be confirmed or refuted by a run.

| Kind | Direction | Why |
| --- | --- | --- |
| Contract | libliftoff places some layers, core errors | Partial allocation against all-or-nothing (gap analysis section 4). Handled by the "every layer on a plane" rule; reported, not a bug |
| zpos and intersection | `liftoff-only` | libliftoff preserves relative zpos only between layers that intersect (`layer_intersects`, source (lo@c4226a7) `alloc.c`/`layer.c`); core's `Z_ORDER` constraint covers all layers placed. Frames of non-overlapping layers that need out-of-order planes are accepted by libliftoff and refused by core. Possible improvement for core, not verified against `planner.rs` beyond its reject-reason names |
| Programmable zpos | `core-only` | Core may assign any zpos in a plane's range; libliftoff only orders planes by their current zpos and never writes a zpos (`plane_apply`). On a topology whose planes can be restacked (RK3588 range 0..=7) core accepts frames whose layer order does not match the planes' current order |
| Invisible layers | either | libliftoff drops alpha-0 and `FB_ID`-0 layers from the search (`layer_is_visible`); core's handling of alpha 0 is not checked. Frames with alpha 0 layers are compared with those layers removed, as a separate class |
| Format check skipped | `liftoff-only` | `plane_check_layer_fb` rejects only if the FB was read with `DRM_MODE_FB_MODIFIERS` and an `IN_FORMATS` blob exists; the harness must set both or libliftoff will defer the format check to the test commit |
| Value checks before the test commit | either | libliftoff rejects out-of-range alpha, unknown blend enum, unsupported rotation bits itself when the fake defines them; if the fake omits flags/enums those checks are silently off |
| Search effort | `liftoff-only` or `core-error(LimitExceeded / BackendRejected)` | Core is bounded by `SearchLimits` (20 000 steps, 32 backend checks); libliftoff by a deadline. Rare on 6 or 8 planes; shows up with many layers on many planes |
| Search determinism | libliftoff flips between runs | 1 ms wall-clock deadline (`DEFAULT_ALLOC_TIMEOUT_NSEC`). Mitigated by a long timeout; any remaining flip is reported as `unstable` (read from source) |
| Truncated format list | `core-only` or `both-reject` | Dumps cut at 32 formats per plane (section 3); applies equally to both sides but makes the dump differ from the hardware |
| Knowledge gap, scaling/groups | `core-only` rejects, libliftoff accepts, under `model=structural` | Core with `profile` knows limits libliftoff cannot learn from properties. Expected: under `model=full` both should refuse, and a remaining difference is a lead |
| Knowledge gap, other direction | `liftoff-only` under `model=full` | If libliftoff refuses what core accepts, the fake test commit refused it: the model has a rule core lacks (or the planner has a missing constraint). A lead |
| Clipping | core accepts, libliftoff sees different coordinates | Core clips a layer reaching beyond the output and programs the visible part (`Assignment::source/destination`); libliftoff is given the original coordinates unless the harness feeds it the clipped ones. The harness should feed libliftoff the *unclipped* layer and let the model clip, or restrict first versions to frames inside the output (**proposal**: restrict) |
| zpos tie rule | either | Core: equal `z_order` stacks in frame order. Harness maps to distinct zpos ranks; if the mapping were wrong the differences would be artefacts. A first sanity test on tie frames |
| Cursor planes | undefined | Not exercised in v1 |
| Composition layer | n/a | Not used; libliftoff's central concept is excluded by design |
| Format/modifier absent from dump | both reject | Same input, same result |
| Planes visible per output | either | One output per run in v1; both planners see all planes whose mask includes it |

Differences found are triaged as *expected* (a row above), *artefact* (harness bug, fixed), or *lead* (written up with the frame file, never summarised without it).

## 8. Where the harness would live (proposal; nothing is changed now)

Constraints: `composition-core` stays dependency free and `#![forbid(unsafe_code)]`; CI (`docs/ci.md`: fmt, clippy, tests, the two `thumbv7em-none-eabihf` builds, the aarch64 cross-build) stays as it is; this note changes no `Cargo.toml`.

- **A new directory outside the workspace**, `tools/liftoff-crosscheck/`, with its own `Cargo.toml` that carries an empty `[workspace]` table (so Cargo does not look for the root manifest) and a path dependency on `composition-core`. The root `Cargo.toml` lists its members explicitly, so `cargo fmt --all`, `cargo clippy --workspace`, `cargo test --workspace`, and the cross-builds never see the new package, and `Cargo.lock` does not change. (When the project later wants it inside the workspace, that is one line in the root manifest and a decision for that day.)
- **Rust part:** the `xcheck` reader, the core-side run, the test-commit model, the comparison and the report. Safe Rust only; it needs no FFI. It runs the C part as a child process and reads its output.
- **C part:** a small program, one `.c` file plus a fake-libdrm file, that reads the same `xcheck` file, builds the libdrm function set listed in section 2 on top of the file's data (the pattern of libliftoff's `test/libdrm_mock.c`, written new here, because that mock is too small and copying it would carry its MIT notice; section 2 lists its gaps) (with `drmModeAtomicCommit` answering `TEST_ONLY` from the model), links libliftoff and prints one result line per frame. The model must be the same rules as the Rust model; the cleanest is for the Rust side to answer the test commits, over a pipe, from its own model, so the rules exist once. **Open design choice**; the alternative is writing the model twice and cross-testing the two copies, which costs more and gives a second, independent check.
- **libliftoff source:** not vendored and not a submodule. The harness's script takes the path of a checkout at the pinned commit (`c4226a7`) and builds it with `cc`/`meson` into the scratch directory; it refuses another commit unless told. This avoids shipping MIT source in this Apache-2.0 repository (if ever vendored, `NOTICE` and the MIT text would be needed; see WP5-05). libdrm is needed for headers only if the fake provides the symbols itself (source (lo@c4226a7) `meson.build`: `dependency('libdrm', version: '>= 2.4.108')`; the tests link a mock shared library named `drm` in its place).
- **Not in CI.** The harness runs by hand or by a script (`scripts/` entry later), needs a C compiler and a libliftoff checkout, and prints its report as text that may be committed under `docs/` with a date. Its rules about hardware claims are those of the repository: output is labelled with the `origin` of its input, and a synthetic topology produces no hardware statement.
- **Repository rules honoured:** no board address, hostname or credential in input files or reports; the harness never touches a device.

## 9. Work that follows, and what remains unread

Not read for this note, to be read first by whoever implements the harness: `output.c` (how an output maps a CRTC id to the CRTC index used against `possible_crtcs`; the composition-layer setter), `private.h` (the struct layouts and the core property enum), `test/test_alloc.c` and `test/test_prop.c` (how the mock is used: they are a ready source of calibration frames, e.g. the `zpos-*` and `simple-*` scenarios of `test/meson.build`), `README.md` and `doc/` (the README text is already in the gap analysis).

Checks left: whether the "pixel blend mode" skip rule (`plane.c`, value 0 read as pre-multiplied) matches the DRM enum values; how `liftoff_output_apply` behaves when `timeout_ns` is huge and the search is exhaustive (the deadline test sits only inside the layer loop of `output_choose_layers`, so after it passes the remaining planes are still visited with "skip"; this is how the code reads, not a run).

Order of work (proposal): (a) `xcheck` reader and converter from probe text, with unit tests against the committed observed documents; (b) the model and the core side alone, with its own tests; (c) the fake libdrm and the C part; (d) a sweep on the synthetic i.MX95 stream and on the RK3588 topology; (e) the report, with each difference triaged as in section 7; (f) when the M1 WP0 i.MX95 dump lands, a run with `origin observed`.

Open decisions for the project owner: whether the Rust side answers the test commits (one model) or the model is written twice; whether a harness may later join the workspace; whether libliftoff may ever be vendored.

Non-claims: no result of this design is known. Whether the two planners agree, how often, and on which frames is **not measured**.

## 10. `real`: AFBC frame-layer buffers (opt-in, added 2026-12-20)

Host-only addition; **not run on a board** when written. Source: `tools/liftoff-crosscheck/src/real.rs` (`buffer_path`, `afbc_layout`, `Device::add_afbc_buffer`, `Device::offered`, `PerPlane`), wired in `src/main.rs`.

`liftoff-crosscheck real` makes one framebuffer per `buffer` line for its `TEST_ONLY` checks. By default these are linear dumb buffers (two-plane YUV as one dumb buffer imported again as a DMA-BUF), and a buffer with any other modifier is not made: its frames are `skipped=buffer-<id>-not-made`. That is unchanged unless the frame file asks for AFBC.

**How to request an AFBC buffer.** Put the C real driver's directive in the frame file, after `origin`/`profile` and before the first `frame` (the reader refuses it elsewhere, once only), and give the `buffer` line the Arm AFBC modifier the scene names:

```
liftoff-afbc-layers on
buffer 1 1920 1080 XR24 0x0800000000000051
```

`0x0800000000000051` is AFBC 16x16 with YTR and SPARSE, what Mesa gives EGL clients on RK3588 (`docs/rk3588-mesa-modifier-source.md`); the trial scene `rk3588-fullscreen-afbc` names `0x0800000000000001` (16x16 alone). The frame file is the only switch, for this leg and for `c/real/driver_real.c` (`c/real/PROTOCOL-real.md`, "AFBC frame-layer opt-in"), so one file gives both legs the same buffers. There is no command-line flag. With `off` or without the line, `real` makes exactly the buffers it made before and its result file has no new header line.

With the line on, a buffer is made as AFBC when its modifier is Arm AFBC (vendor `0x08`, type AFBC), the block size is 16x16 or 32x8, `TILED` is not set, and the format is a single-plane 32 bpp RGB one (XR24 AR24 XB24 AB24 RX24 RA24 BX24 BA24 XR30 AR30 XB30 AB30). Other flag bits (YTR, SPARSE, SPLIT, CBR, ...) are passed to the kernel as given. Linear buffers stay linear. An Arm AFBC buffer outside those rules is not made, with the note `no AFBC layout for ...`; any other non-linear modifier is refused as before.

**Buffer size.** The same arithmetic as the C driver's `afbc_layout` and the kernel's `drm_gem_afbc_min_size` (`docs/liftoff-afbc-composition-buffer-design.md` section 6.2), with 4 bytes per pixel: width and height aligned up to the block size; one superblock per 256 pixels; a header of 16 bytes per superblock, 64-byte aligned as a whole; then a 1024-byte payload per superblock. The framebuffer is one dumb buffer `aligned_w` pixels wide (pitch `aligned_w * 4`) and as many rows high as hold header plus payload; for 1920x1080 16x16 that is 1920x1088 aligned, 8160 superblocks, 8 486 400 bytes, a 1920x1105 dumb buffer with pitch 7680. The dumb buffer is exported and imported again with the modifier (`DRM_IOCTL_MODE_ADDFB2` with `DRM_MODE_FB_MODIFIERS`, through `composition-drm`'s `import_dmabuf`); a pitch other than the layout's refuses the buffer. The content is the kernel's zero fill and is never written: `TEST_ONLY` reads no pixel. The unit tests in `real.rs` pin these sizes and the modifier selection.

**Modifiers the kernel does not offer.** For every non-linear buffer that was made, `real` reads each plane's `IN_FORMATS` blob from the kernel. A plane that does not list the buffer's format/modifier pair is reported in the header as

```
# not-offered: plane=<id> format=<fourcc> modifier=0x<16 hex> buffers=<ids>: not offered by the kernel (IN_FORMATS); not a refusal, not sent in a check
```

and a candidate that puts the buffer on such a plane is answered "try another" without a check: it never reaches the kernel, so it is never in `advise_refusals` or `engine_refusals`. When that happened in a frame, a `# note: frame <name>: <n> checks ... were not sent` line says how often (over all iterations of both planners). A plane whose `IN_FORMATS` cannot be read is not judged. With the line on, the header also carries `# afbc-layers: on; ...`.

Caveats: the planners see the device's capability data, which `composition-drm` caps at 32 format/modifier pairs per plane (section 3), so a pair the kernel offers past the 32nd is still not planned onto that plane. Nothing here makes the C driver's AFBC buffers different; the two legs make the same layout independently.
