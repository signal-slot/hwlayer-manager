# RK3572 VOP2 `plane-alpha-50`: the 2026-12-20 numbers against the RK3588 reading

Host-only note, written 2026-12-20 from files already in the repository. No
board was used, no kernel source was fetched or read, no code was run.
Portability evidence only.

Tags: **observed 2026-12-20** (quoted from
[`ok3572-c-coexistence-2026-12-20.md`](observed/ok3572-c-coexistence-2026-12-20.md)
or its `session/` files), **read from source** (only quotations that
[`rk3588-vop2-plane-alpha-source-2026-12-14.md`](rk3588-vop2-plane-alpha-source-2026-12-14.md)
already makes, cited as such), **inferred** (arithmetic or reasoning on those
rows), **not measured**.

## 1. What was drawn and what was measured

| Fact | Where | Tag |
|---|---|---|
| Step `plane-alpha-50`, submission 3 on HDMI-A-1: layer 0 = buffer 1 on plane 149 (overlay, Cluster0 per the page), zpos 1, `alpha=0x8000`, `blend=Opaque`; layer 1 = buffer 2 on plane 59 (primary, Esmart0), zpos 0, `alpha=0xffff`, `blend=Opaque`; both 960x540, `a` at 240,135 and `b` at 720,405 | [`harness-b2-hdmi.log`](observed/ok3572-c-coexistence-2026-12-20/session/board/harness-b2-hdmi.log) lines 20-25 | observed 2026-12-20 |
| The step was held 05:01:44 to 05:03:44, and `VERDICT zorder-alpha PASS` is the harness verdict (commit accepted, buffers released), not a picture verdict | page, b2 HDMI row | observed 2026-12-20 |
| Buffer `a` is `XRGB8888` red `0xFFE01010` = (224, 16, 16); buffer `b` is `XRGB8888` green `0xFF10C010` = (16, 192, 16); the expectation is `mix(RED, BLACK, .5)` = (112, 8, 8) and `mix(RED, GREEN, .5)` = (120, 104, 16) | `tools/drm-harness/src/draw.rs:12-14`, `scripts/scenario-expect.py:114-116, 154-156` | read from source (repo) |
| Shot `10` was taken 05:08:41, 5 minutes after the step ended; the page says the scene was "drawn only 05:01:44 to 05:03:44" and that the KVM lags | page, picture table row `10` | observed 2026-12-20 |
| Judge, `za-plane-alpha-50`: `PASS a at 50% over black measured (108.0, 12.0, 23.0) expected (112.0, 8.0, 8.0) distance 16.0 tol 40.0`; `FAIL a at 50% over green measured (108.0, 12.0, 23.0) expected (120.0, 104.0, 16.0) distance 93.0`; `green b only` measured (40, 209, 32) PASS; `black outside both` measured (16, 16, 16) | [`10-b2-shot-0508.judge.txt`](observed/ok3572-c-coexistence-2026-12-20/session/pictures/10-b2-shot-0508.judge.txt) | observed 2026-12-20 |
| The page's own words: the overlap "measured (108, 12, 23), the same as over black ... In that step the green plane did not show through the 50 % plane-alpha red"; cause "not measured" | page, "`plane-alpha-50` picture (`10`)" paragraph and "What remains" | observed 2026-12-20 |
| The same picture judged against the other steps also reads (108, 12, 23) for "red a only", "overlap is red", "overlap is green", "left half opaque red" | same judge file | observed 2026-12-20 |
| KVM scale from other pictures of the session: black (16, 16, 16); opaque red (196, 10, 31) in shot `09` against (224, 16, 16); green (40, 209, 32) against (16, 192, 16) | page, shot `09` verdict lines | observed 2026-12-20 |
| The session pages state no gamma for the KVM/camera path, and no `pixel blend mode` was recorded for planes 59 and 149 during the step (the harness log shows `blend=Opaque`; both planes advertise `blend_mask=7`) | grep of the page and `session/`; harness log | not measured |

## 2. Arithmetic

Reference levels on this KVM, from shot `09` (observed 2026-12-20): black
floor 16; opaque red R channel 196 (not 224). A fitted red-channel scale is
`(196 - 16) / (224 - 16)` = 0.87 and the lift is 16 (inferred; one picture,
one channel, a different shot from `10`).

Red channel over black, source 224, destination 0, alpha 0x8000 = 0.5 (inferred):

| Model | Weight on red | Ideal R | R through the KVM fit (16 + 0.87 x ideal) |
|---|---|---|---|
| Straight 50%, DRM `None` on an opaque format: `0.5 Cs + 0.5 Cd` | 0.50 | 112 | 114 |
| Alpha squared: `0.25 Cs + 0.5 Cd` (the RK3588 reading) | 0.25 | 56 | 65 |
| Measured | | | **108** (observed 2026-12-20) |

Normalised on the opaque red of shot `09`, `(108 - 16) / (196 - 16)` = 0.51.
That is a half, not a quarter (inferred). Straight 50% is off by about 6
levels; alpha squared is off by about 43, more than the judge's own
distance for the PASS row (16.0) and outside every other tolerance in the
file (40).

G and B over black: expected (8, 8) ideal, (23, 12) measured. The floor of 16
explains most of it (inferred); the blue 23 against green 12 is not
explained and is not claimed.

Gamma: not stated by any session page, so not applied. If the capture were
gamma 2.2 on top of a linear blend, a linear half would read about 0.73 of
full scale, not 0.51; the red fit above leaves no room for that (inferred,
conditional on shot `09` being on the same path).

**Over green.** The expected R is 120, G 104 (ideal). Measured R 108 is the
same as over black and G is 12, with no green at all (observed
2026-12-20). A weight on the source of 0.5 with a destination weight of 0
gives (112, 8, 8) for any background; that fits the numbers (inferred). A
destination weight of 0.5 (both the straight blend and alpha squared use
`1 - Ag`) does not: G would be about 96 ideal, about 100 on the KVM (inferred).

## 3. Which explanation fits (inferred)

| Candidate | Fits R over black | Fits no green in the overlap | Verdict |
|---|---|---|---|
| Straight 50% blend, destination weight 0.5 | yes | no | does not fit by itself |
| Alpha squared on the source (RK3588, `Ag^2 Cs + (1 - Ag) Cd`) | no (65 against 108) | no (destination weight 0.5) | does not fit |
| Source weight 0.5, destination weight 0 | yes | yes | fits both rows |
| A frame in which the overlap region holds no green plane (KVM lag of minutes, wrong step, or region geometry) | possible | yes | not ruled out; the judge file gives the same (108, 12, 23) for four different expectations, so the whole red area may be one uniform colour |

The honest reading: the red level is a straight half. The missing green is
either a destination weight of 0 on this stack or a picture that does not
show the overlap at all. One picture through a lagging KVM cannot separate
the two (inferred; the page says the same: "one picture through the lagging
KVM").

## 4. Comparison with the RK3588 reading

[`rk3588-vop2-plane-alpha-source-2026-12-14.md`](rk3588-vop2-plane-alpha-source-2026-12-14.md)
reports for the mainline `v6.18` driver (read from source, quoted from that
page, not re-read here): `ALPHA_GLOBAL` with `ALPHA_SRC_NO_PRE_MUL` and
`SRC_FAC_ALPHA_SRC_GLOBAL` for a plane without pixel alpha and `None`, so
`Ag^2 Cs + (1 - Ag) Cd`, about 0.25 red plus 0.5 background at 0x8000. Its
RK3588 measurements: red over black 52 (expected 112), over green 66, 107,
15, with green showing at its normal 107 (observed 2026-12-14, quoted from
that page).

| | RK3588, 2026-12-14 | RK3572, 2026-12-20 |
|---|---|---|
| Red over black | 52 (about 0.23 of 224) | 108 (about 0.5) |
| Green in the overlap | present, 107 (destination weight 0.5) | absent, 12 |
| Fits `Ag^2 Cs + (1 - Ag) Cd` | yes | no |

The numbers differ in both columns. The RK3588 explanation does not carry
over to this result (inferred). The RK3572 runs a Rockchip vendor kernel, not
mainline, so even a matching mainline reading would carry over only as
inferred; the vendor source is not read here. Reading the vendor alpha path
is left to a follow-up section of this note (not measured).

## 5. Proposed rerun (a proposal, not a claim; later board session)

Uses the existing harness and judge; HDMI-A-1 only; leave the camera
unchanged.

1. Reproduce once, then take the shot within a few seconds of the step
   change (the KVM lag was the page's open problem), plus a second shot a
   minute later. Judge both.
2. Run `plane-alpha-50` at plane alpha 0x4000 (25%) and 0xC000 (75%). Expected
   red over black with a straight blend: 56 and 168 ideal. Alpha squared would
   give 14 and 126. A fixed destination weight of 0 gives 56 and 168 over
   green as well, which tells it from a straight blend (green in the
   overlap).
3. Black-only background: drop the bottom plane (`b` absent), so any
   difference over green cannot be a picture problem.
4. Record the planes' `pixel blend mode` and `alpha` properties before and
   after (read only), and judge the opaque red in the same picture as the
   reference for the KVM scale instead of using shot `09`.
5. Expected outcome tags: all three are inferred until run.
