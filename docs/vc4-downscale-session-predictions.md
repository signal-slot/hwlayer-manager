# vc4 HVS5 / HVS6 downscale ladder: predictions written before the sessions (HVS Q1)

Written 2026-11-29. **Nothing in this document is a measurement.** It writes down, before the reTerminal (BCM2711, HVS5) and RPi5 (BCM2712, HVS6) downscale ladder sessions run, which `TEST_ONLY` result each ratio step should give per plane class, and why. Every prediction is tagged **read from source** (the merged source docs, which cite the kernel lines) or **inferred** (arithmetic or reasoning on those rows). The "Observed" columns are empty on purpose: the sessions fill them in. Question: [`hvs-backend-design.md`](hvs-backend-design.md) §7 Q1. Steps of the sessions: [`vc4-hvs-session-steps.md`](vc4-hvs-session-steps.md) step 2.2. Like the sessions, this is portability evidence and never counts toward M1, M2 or M3.

The predictions speak of ratios (source size divided by destination size on one axis), not of any tool's log lines, so they hold whatever output format `downscale_probe` ends up with.

## 1. Sources used (merged docs only)

| Short name | Doc | What it gives here |
| --- | --- | --- |
| S-limits | [`vc4-scale-limits-source.md`](vc4-scale-limits-source.md) | 6.18 pin against 6.12 tip; the TPZ refusal and line-skip limits exist only at the 6.18 pin |
| S-scaling | [`vc4-hvs-scaling-source.md`](vc4-hvs-scaling-source.md) | mode choice, TPZ/PPF field widths, line skipping, worked maxima (§1.1 to §1.5) |
| S-lbm | [`vc4-hvs-lbm-upm-source.md`](vc4-hvs-lbm-upm-source.md) | LBM and UPM pool sizes and per-plane size formulas |
| S-load | [`vc4-hvs-load-source.md`](vc4-hvs-load-source.md) | load tracker and core clock; whether they can refuse a commit |
| S-compare | [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) | whether the boards' kernels carry the pin's scale checks (rows R1, R2, C1) |
| Session CM4 | [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md) | the only downscale ratios tried so far on HVS5: 1/2 (0.5), 0.75, 0.9 |
| Session RPi5 | [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md) | the same three ratios on HVS6 |
| Profile | `crates/composition-drm/src/profile/vc4.rs`, `apply_vc4` (reached from `profile.rs` `DriverProfile::Vc4Hvs5` / `Vc4Hvs6`; read only, not edited) | the ScaleLimits the profile claims today |

Kernels named in the session docs: the reTerminal runs `6.12.47+rpt-rpi-v8`, the RPi5 `6.18.50+rpt-rpi-2712`. Both are recorded there, not here.

## 2. What decides the answer

| # | Fact | Tag | Where |
| --- | --- | --- | --- |
| F1 | Each axis gets a scaling mode: NONE at 1:1, PPF when `3 * dst >= 2 * src` (downscale up to 1.5x, or any upscale), TPZ otherwise. Every ladder step (1/2 to 1/16) is beyond 1.5x, so every scaled axis on the ladder is **TPZ** | read from source | S-scaling §1.1 (`vc4_plane.c:329-342`) |
| F2 | The DRM helper is called with `min_scale = 1`, `max_scale = INT_MAX`: it adds no ratio limit | read from source | S-scaling §1.1 (`vc4_plane.c:593-594`) |
| F3 | The TPZ scale field is 21 bits: largest ratio 0x1FFFFF / 65536 = 31.99998x. At the 6.18 pin a TPZ axis with `src_w / crtc_w > 0x1FFFFF` (16.16) is `-EINVAL`, luma and chroma, both generations | read from source (mask, check), inferred (ratio) | S-scaling §1.2 (`vc4_plane.c:686-690`, `vc4_regs.h:1333`) |
| F4 | At the 6.12 tip there is no TPZ refusal (`vc4_write_tpz` is `void`); above 31.99998x the field is truncated and `TEST_ONLY` accepts a wrong scale | read from source | S-limits §2, §3 item 1 |
| F5 | The RPi5's `6.18.50+rpt` package predates the commit that added F3 (R1), and the commits that bound the line skip (R2); the CM4's 6.12 build has the same scale code as the 6.12 tip (C1) | read from source (history), inferred | S-compare rows R1, R2, C1 |
| F6 | Vertical TPZ above 3x skips lines (`vds`); at the pin the vertical refusal is `src_h / (vds * crtc_h) > 31.99998`, with `vds` capped at `max_pitch / pitch` for linear buffers (HVS5 65535, HVS6 131071) | read from source | S-scaling §1.4 (`vc4_plane.c:1429-1452`, `:1504-1505`, `:2087-2088`) |
| F7 | Upscale and downscale up to 1.5x never refuse on ratio (PPF field cannot overflow there) | read from source (field), inferred (bound) | S-scaling §1.3 |
| F8 | LBM: needed only when a y axis scales. HVS5 61440 words, HVS6 1024 lines, 64 handles; exhaustion fails `atomic_check`, so `TEST_ONLY`, with `-ENOSPC` expected | read from source (pools, formulas), inferred (errno) | S-lbm §1, §2, §4 |
| F9 | HVS6 UPM: every enabled plane, sized by the framebuffer pitch only, not by the ratio | read from source | S-lbm §3 |
| F10 | The load tracker computes per-plane loads on gen 5 and gen 6 but enforces its limits only on gen 4; the core clock request never fails a commit. So `TEST_ONLY` cannot refuse a downscale for bandwidth or HVS clock on either board | read from source (enforcement flag), inferred (consequence) | S-load §3, §4 |
| F11 | The cursor plane is made by the same `vc4_plane_init` as primary and overlay planes; at the 6.12 tip `vc4_plane.c` tests `DRM_PLANE_TYPE_CURSOR` only where the planes are created (lines 2876-2881 of the 6.12 tip copy S-limits used), not in the scaling or atomic-check code | read from source (6.12 tip), inferred (that 6.18 is the same) | S-limits provenance; `vc4_plane.c` 6.12 |

## 3. Assumed ladder geometry

The predictions are worked for this setup; section 5 says what changes with another one.

- One plane at a time, the others off. Linear XRGB8888 (XR24) dumb buffer.
- **Source fixed, destination shrinks.** Source = 1920x1080 (pitch 7680 bytes), the mode both earlier sessions used on the probed CRTC. Destination per axis = source / r, rounded down to whole pixels. Axes tried separately and together (h, v, both), like `scale_probe`.
- Destinations for the ladder (inferred from the source size): 1/2 960x540; 1/3 640x360; 1/4 480x270; 1/6 320x180; 1/8 240x135; 1/16 120x67 (the vertical ratio is then 1080 / 67 = 16.12).

If the tool instead grows the source with a fixed destination, read section 5 first: at 1/16 the source would be 15360x8640, which collides with field and buffer limits that have nothing to do with the ratio.

### 3.1 Per-step numbers on the pin's code (inferred from F1, F6, F8, F9)

| Step | Axis mode | Wanted `vds` (vertical, pin code) | Vertical ratio left after skip | HVS5 LBM words, v / both | HVS6 LBM lines, v / both | HVS6 UPM bytes |
| --- | --- | --- | --- | --- | --- | --- |
| 1/2 | TPZ | 1 (ratio not above 3) | 2.0 | 3840 / 1920 | 120 / 60 | 15616 |
| 1/3 | TPZ | 1 (exactly 3, the test is `> 3`) | 3.0 | 3840 / 1280 | 120 / 40 | 15616 |
| 1/4 | TPZ | 2 | 2.0 | 3840 / 960 | 120 / 30 | 15616 |
| 1/6 | TPZ | 3 | 2.0 | 3840 / 640 | 120 / 20 | 15616 |
| 1/8 | TPZ | 3 | 2.67 | 3840 / 512 | 120 / 15 | 15616 |
| 1/16 | TPZ | 6 | 2.69 | 3840 / 256 | 120 / 8 | 15616 |

Arithmetic: `vds = floor(1080 / (3 * crtc_h)) + 1`, capped at 65535 / 7680 = 8 (HVS5) or 131071 / 7680 = 17 (HVS6), never reached on the ladder. HVS5 LBM: `P * 8` (RGB, vertical TPZ), `P` = source span 1920 when x is NONE (v only) or `crtc_w` when x is TPZ (both), rounded up to 128, divided by 4, aligned to 64. HVS6 LBM: `width * 2 (TPZ) * 4 (RGB with TPZ) / 128`, `width` = `min(src_w, crtc_w)` for v only and `crtc_w` for both, rounded up to 4. h-only steps need no LBM on either generation. UPM: `(7680 + 62) / 32 = 241` words, `241 * 32 * 2 = 15424`, aligned to 256 = 15616 bytes of 262144. One ladder plane therefore uses at most 3840 of 61440 HVS5 words, 120 of 1024 HVS6 lines and 15616 of 262144 HVS6 UPM bytes: no step comes close to a pool limit (inferred). The line-skip commits (S-compare R2) may change `vds` on the RPi5's kernel; with ratios of 16 or less the ratio stays below 31.99998x even with no skip at all (inferred), so the prediction does not depend on it.

## 4. Predictions per ratio step

Notation: **accept** = the `TEST_ONLY` atomic commit returns 0 on that axis set (h, v and both, unless the row says otherwise). Predictions are for the geometry of section 3.

### 4.1 BCM2711 HVS5, reTerminal (predicted 2026-11-29)

Kernel `6.12.47+rpt-rpi-v8`: 6.12 scale code (F4, F5 row C1), so no ratio refusal at any ratio. The pin's checks (F3, F6) would only matter above 31.99998x, so the ladder predictions are the same either way.

| Step | Primary | Overlay | Cursor | Tag | Basis | Observed (primary / overlay / cursor) |
| --- | --- | --- | --- | --- | --- | --- |
| 1/2 | accept | accept | accept | inferred | F1 TPZ, 2.0 < 31.99998 (F3); no 6.12 refusal (F4); LBM row 1/2 of 3.1. Session CM4 reports 0.5 accepted on primary and overlays, cursor not tried | |
| 1/3 | accept | accept | accept | inferred | 3.0 < 31.99998; no 6.12 refusal; LBM 3840 of 61440 at most | |
| 1/4 | accept | accept | accept | inferred | 4.0 < 31.99998; vertical, if the pin's line skip were present, 2 within cap 8 | |
| 1/6 | accept | accept | accept | inferred | 6.0 < 31.99998 | |
| 1/8 | accept | accept | accept | inferred | 8.0 < 31.99998 | |
| 1/16 | accept | accept | accept | inferred | 16.12 < 31.99998; LBM 3840 / 256 words | |
| Load / clock at any step | no refusal | no refusal | no refusal | read from source | F10: gen 5 limits not enforced | |

Cursor column: inferred from F11 (same checks as the other planes); no cursor scale result exists yet, since `scale_probe` skips cursor planes (Session CM4).

### 4.2 BCM2712 HVS6, RPi5 (predicted 2026-11-29)

Kernel `6.18.50+rpt-rpi-2712`: most likely without the pin's TPZ refusal (F5 row R1). Up to 1/16 that does not change anything.

| Step | Primary | Overlay | Cursor | Tag | Basis | Observed (primary / overlay / cursor) |
| --- | --- | --- | --- | --- | --- | --- |
| 1/2 | accept | accept | accept | inferred | F1 TPZ, 2.0 < 31.99998 (F3); LBM 120 of 1024, UPM 15616 of 262144. Session RPi5 reports 0.5 accepted on primary and overlays, cursor not tried | |
| 1/3 | accept | accept | accept | inferred | 3.0 < 31.99998 | |
| 1/4 | accept | accept | accept | inferred | 4.0 < 31.99998; pin `vds` 2 within cap 17 | |
| 1/6 | accept | accept | accept | inferred | 6.0 < 31.99998 | |
| 1/8 | accept | accept | accept | inferred | 8.0 < 31.99998 | |
| 1/16 | accept | accept | accept | inferred | 16.12 < 31.99998; LBM 120 / 8 lines | |
| Load / clock at any step | no refusal | no refusal | no refusal | read from source | F10: gen 6 limits not enforced, no clock request | |

Cursor column: inferred from F11, as for HVS5.

### 4.3 Where refusal should start (beyond the ladder)

No step of the required ladder is predicted to refuse. The first ratio at which `TEST_ONLY` can refuse is outside it (inferred from F3 to F6, geometry of section 3):

| Axis | Pin code (6.18 pin) | RPi5 `6.18.50+rpt` (likely without R1) | reTerminal `6.12.47+rpt` |
| --- | --- | --- | --- |
| Horizontal | refused from 1/32: `crtc_w` 60 gives `(1920 << 16) / 60 = 2097152 > 0x1FFFFF`; `crtc_w` 61 (31.48x) accepted | no refusal expected (accepted, field truncated above 31.99998x, picture wrong) | no refusal (F4) |
| Vertical, linear pitch 7680 | HVS5: refused when `1080 / (8 * crtc_h) > 31.99998`, first at `crtc_h` 4 (ratio 270); HVS6: cap 17, first at `crtc_h` 1 (ratio 1080) | depends on which line-skip limits the build has (R2): unknown | no refusal (no line skip at 6.12) |

So if the session adds steps past 1/16, the useful ones are 1/24, 1/31 (accept everywhere), 1/32 and 1/33 (refuse only if the R1 check is present, horizontal). An acceptance at 1/32 horizontal on the RPi5 confirms S-compare's reading that its build lacks R1 (inferred). A KVM picture at 1/32 on the RPi5 would show the truncated scale; the reTerminal has no camera.

## 5. Where the prediction depends on mode, LBM size or HVS clock

| Dependence | Effect on the ladder | Tag |
| --- | --- | --- |
| Mode size | The ratio limit (31.99998x) does not depend on the mode. With source = mode, the destination at 1/16 is the mode / 16; a 720x1280 DSI mode or a 640x480 mode (both listed on the reTerminal in Session CM4) still gives ratios at or below 16. The vertical line-skip cap does depend on the source width through the pitch (HVS5 cap = 65535 / pitch): a source of 1920 gives 8, of 640 (pitch 2560) gives 25; neither binds below 1/32 | inferred from F3, F6 |
| Fixed destination, growing source | At 1/16 with a 960x540 destination the source is 15360x8640: above the 13-bit source width and height fields (8191), above the pin's HVS5 width check (8191, `-EINVAL` at the pin, none at 6.12), and a 530 MB dumb buffer that the board may not allocate. A failure there is a framebuffer or field limit, not a downscale limit; the ratio limit can only be read from steps whose source fits 8191 | read from source (field widths, S-scaling §1.5, §1.6), inferred (consequence) |
| LBM size | One ladder plane uses at most 3840 of 61440 words (HVS5) or 120 of 1024 lines (HVS6) (3.1). The LBM decides only with several vertically scaled wide planes at once, or a wide destination: a 1920-wide PPF ARGB layer needs 240 lines on HVS6, five of them overflow. Not part of the ladder. The HVS6 1024 figure is a driver constant, not read from the hardware | read from source (formulas), inferred (numbers) |
| LBM sizing on the boards' kernels | The LBM sizing code differs between the pin and both boards' builds (S-compare R9, C6); the margins of 3.1 are a factor of 8 or more, so the ladder prediction does not depend on it | inferred |
| HVS clock / memory bandwidth | Never a `TEST_ONLY` refusal on gen 5 or gen 6 (F10). A large downscale raises `membus_load` (the vertical factor `ceil(src_h / crtc_h)`), so a real commit could underrun at a high step on the RPi5 while `TEST_ONLY` accepted it; only a real commit with a KVM picture would show that | read from source (formula), inferred |
| Format | Only XR24 linear is predicted. NV12 needs LBM even at 1:1 and has a chroma axis at half the luma source width, so its chroma ratio is half the luma ratio; T-tiled on HVS6 is a modifier question, not a ratio one (S-limits §3 item 4; the board lists it anyway, S-compare R15) | read from source (S-scaling §1.1, S-limits §3 item 4), inferred |

## 6. What these predictions mean for profile-tighten

The profile claims, on every non-cursor plane of both generations, `max_upscale = 32 << 16` and `max_downscale = 2 << 16`; cursor planes keep the scaling KMS reported (read from source, `crates/composition-drm/src/profile/vc4.rs`, `apply_vc4`).

| If the session shows | Then for `ScaleLimits` | Tag |
| --- | --- | --- |
| Every step up to 1/16 accepted on primary and overlay (the prediction) | The 2x downscale claim is conservative by a factor of 8 or more. profile-tighten *may* raise `max_downscale` to the largest accepted step (16 << 16), which is a loosening, not a tightening; going above a measured step is not supported by this ladder. Above 31.99998x the boards' kernels accept wrong scales (F4, F5), so `max_downscale` must stay below 0x1FFFFF / 65536 whatever `TEST_ONLY` says | inferred |
| A refusal at some step between 1/3 and 1/16 | Contradicts F3/F4; set `max_downscale` to the last accepted step for that generation, and record the step and errno as a finding against the source docs | inferred |
| A refusal at 1/2 | Contradicts the 2026-11-28 sessions' 0.5 result; the current `2 << 16` claim would be wrong and must be lowered. Check the geometry (section 5) first | inferred |
| Primary and overlay differ | ScaleLimits per plane kind instead of one value per generation; the profile applies one value today | inferred |
| Cursor accepts scaling | The kernel would allow it, but the profile does not claim cursor scaling; adding a cursor `ScaleLimits` is a decision for profile-tighten / the owner, not implied by the measurement | inferred |
| HVS5 and HVS6 differ | Separate per-generation values (the profile already branches on `Generation`) | inferred |

Upscale is not part of this ladder; the earlier sessions already went past 32x up.

## 7. Checklist for the sessions

- Record per step and per axis set: the ratio, source and destination sizes, accept or refuse, and the errno of a refusal (`-EINVAL` for a ratio check, `-ENOSPC` for a pool; inferred from F3, F8).
- Run the cursor plane of the probed CRTC as well, if the tool allows it: it is the only class without any scale result.
- Fill in the empty Observed columns of 4.1 and 4.2 in the session doc, not here, and link back to this file.
