# RK3588 and HVS: findings that wait on an owner decision

Written 2026-11-29 (host UTC). An index only: it decides nothing and
recommends nothing beyond what each source doc says. No board was used. Tags:
**read from source (doc in this repo)** means the statement is made by the
linked doc; **inferred** is this index's own reading.

Every row links evidence that exists on the tip. Options are quoted from the
source doc under its own names. The last column names the plan items that
wait. read from source (doc in this repo):
[rk-hvs-profile-tighten-proposal.md](rk-hvs-profile-tighten-proposal.md) §4
says `profile-tighten` must not touch `MAX_PLANES` or `MAX_FORMATS`.

## Decisions

| # | Question | Options as the source doc states them | Evidence | Waits on it |
|---|---|---|---|---|
| D1 | `MAX_PLANES` (16): raise it, or keep it and cut per CRTC? | A: keep 16 and filter per CRTC in the backend. B1: raise to 32. B2: raise further (the brief says not B2). C1: const generic. C2: per-target value, at 32 as the first step. The brief's own recommendation is A now and a raise only when a measurement asks for it; the owner can reject it by choosing B1. read from source (doc in this repo) | [max-planes-option.md](max-planes-option.md) §3, §4, §5; [rk-hvs-caps-finding.md](rk-hvs-caps-finding.md) §4; [rk-hvs-profile-deltas.md](rk-hvs-profile-deltas.md) §4 (F2); [platform-capabilities.md](platform-capabilities.md#rockchip-rk3588-vop2-nanopc-t6) | `profile-tighten` (no change to the constant); `caps-finding-refresh`; the fold into `platform-capabilities.md` (landed). inferred |
| D2 | `MAX_FORMATS` (32): hidden AFBC pairs on a Cluster plane (126 listed) and hidden tiled/SAND pairs on vc4 | Option 1: keep 32 and the order rule. Option 2: raise the cap. Option 3: a format set x modifier set per plane. Option D of the caps finding: prune in the backend (needs a producer modifier list the repository lacks). read from source (doc in this repo) | [format-modifier-set-option.md](format-modifier-set-option.md) §3 to §6; [rk-hvs-caps-finding.md](rk-hvs-caps-finding.md) §4 to §5; [rk3588-vop2-session-2026-11-28.md](rk3588-vop2-session-2026-11-28.md); [vc4-formats-source.md](vc4-formats-source.md) | RK Q1 status in [rk3588-backend-design.md](rk3588-backend-design.md); `rk3588-format-cap-finding`; `profile-tighten` (R11, H5-6, H6-7, H6-8 stay `keep`). inferred |
| D3 | Format-cap sub-questions the brief leaves to the owner | (1) a hidden AFBC/tiled/SAND pair: defect or scope limit? (2) RAM budget for `Capabilities` on Cortex-M and R5F; (3) is a public type and FFI ABI change acceptable; (4) if a table: how many formats and modifier rows, is a 64-format mask enough; (5) decide together with `MAX_PLANES`?; (6) is "linear first" still a core rule or only a workaround. read from source (doc in this repo) | [format-modifier-set-option.md](format-modifier-set-option.md) §7 | D2 and D1. inferred |
| D4 | The plane cut that keeps 16 of the 56 (BCM2712) and 60 (BCM2711) vc4 planes | The cutting docs give no separate options; the cut is the `MAX_PLANES` truncation, so it is settled through D1 (A: per-CRTC budget; B1/C2: raise). The index records that one CRTC reaches 18 planes, so 16 cannot hold one CRTC's set. read from source (doc in this repo); inferred for the link to D1 | [hvs-q-evidence-index.md](hvs-q-evidence-index.md) Q5; [bcm2712-plane-count-source.md](bcm2712-plane-count-source.md) §6; [max-planes-option.md](max-planes-option.md) §2; tests [bcm2712_hvs6.rs](../crates/composition-fake/tests/bcm2712_hvs6.rs), [bcm2711_hvs5.rs](../crates/composition-fake/tests/bcm2711_hvs5.rs) | `bcm2712-cursor-use-fake`; `hvs-design-q-status`; `profile-tighten` (H6-5 stays `keep`). inferred |
| D5 | May a cursor plane carry an ordinary layer? | The source docs state no options. They say only that the profile gives cursors no scaler, that the HVS6 design table "must not rely" on the extra per-CRTC plane being typed, and that the BCM2712 test marks "the extra planes are cursors" as inferred, not observed. The merged RPi5 scale session read four Cursor-typed planes, one per CRTC. read from source (doc in this repo) | [hvs-backend-design.md](hvs-backend-design.md) §3 and §7 Q5; [hvs-q-evidence-index.md](hvs-q-evidence-index.md) Q5; [rk-hvs-profile-tighten-proposal.md](rk-hvs-profile-tighten-proposal.md) rows H5-3, H6-2, H6-3; [vc4-hvs-session-rpi5-scale-2026-11-28.md](vc4-hvs-session-rpi5-scale-2026-11-28.md); [bcm2712_hvs6.rs](../crates/composition-fake/tests/bcm2712_hvs6.rs) | `rpi5-session-b-predictions`; `rpi5-hvs6-session` (extra plane types); `profile-tighten` (H5-3, H6-3). inferred. It is an owner question only by the plan's list, not by a source doc |
| D6 | `replace_pending` default: leave `false` (every profile today), or claim `true` where a replace is accepted? | The latch-path doc states the two paths: with `false` (the default) a second commit never reaches the kernel; with `true` the backend overwrites its one-slot `pending` with B and ignores the second event. Which a profile may claim depends on a session result. The proposal lists R17, H5-8 and H6-10 as `false by default` and `not measured yet`. read from source (doc in this repo) | [composition-drm-latch-path.md](composition-drm-latch-path.md) §2 to §6; [rk-hvs-profile-tighten-proposal.md](rk-hvs-profile-tighten-proposal.md) rows R17, H5-8, H6-10; [vc4-replace-pending-source.md](vc4-replace-pending-source.md); [drm-nonblock-commit-source.md](drm-nonblock-commit-source.md) | `rpi5-hvs6-pending-basic-session`; `cm4-hvs5-pending-basic-session`; `profile-tighten`. inferred |
| D7 | Cluster downscale limit: keep 8x or take 4x | `keep 8x` is the proposal's row; the scale source offers 4x for Cluster "as a conservative planner choice". Picture quality beyond 4x has no KVM judgement. read from source (doc in this repo) | [rk-hvs-profile-tighten-proposal.md](rk-hvs-profile-tighten-proposal.md) row R6; [rk-hvs-profile-deltas.md](rk-hvs-profile-deltas.md) row R6; [rk3588-vop2-scale-source.md](rk3588-vop2-scale-source.md) §2 | `profile-tighten` (R6). inferred; the source docs do not say who settles it |

## Not an owner question

read from source (doc in this repo): [rk-hvs-caps-finding.md](rk-hvs-caps-finding.md)
§5 says the facts that would settle the hidden-pair and per-CRTC counts are
measurements, not decisions; they come from board sessions.

## Search used

`grep -il 'owner'` over the listed doc families found, among others, the docs
cited above. D5 and D7 come from the plan's list and from proposal rows, not
from the word "owner" in a source (inferred).

Portability evidence only: none of this counts toward M1, M2 or M3.
