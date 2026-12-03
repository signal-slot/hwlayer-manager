# BCM2711 (Raspberry Pi 4, HVS5): mode test, zpos and two outputs

Answers the HVS5 part of [`design/hvs-backend.md`](../design/hvs-backend.md) §11 Q5 (two
overlays with swapped zpos) and Q7 (two active outputs), and records a TEST_ONLY modeset of
every listed HDMI mode. Topology and setup: [`bcm2711-rpi4-topology.md`](bcm2711-rpi4-topology.md).

Tags: **observed 2026-11-28** = measured on the board on 2026-11-28 (host UTC); **read from
source** = from the named file; **inferred** = concluded here. These runs are portability
evidence for SoW §5.4 and §10. They never count toward M1, M2 or M3. Every request on this
page was `TEST_ONLY`; nothing was committed. **Picture not measured: no camera or KVM.**

## Setup, observed 2026-11-28

| Item | Value |
|---|---|
| Board, kernel | Raspberry Pi 4 (BCM2711, HVS5), `6.12.62+rpt-rpi-v8`, KMS on `/dev/dri/card1` |
| Commit | `d2738c9`, built with `scripts/cross-aarch64.sh` (see the topology page) |
| How run | from a directory under the board's `/tmp`, as an unprivileged `video`-group user; each tool took DRM master itself (no lease, nothing else held the card). The directory was removed afterwards |
| Host UTC times | `mode_test` and `zpos_probe` 10:10:52Z; `plane_commit --test-only-only` 10:11:28Z |
| Display before and after | no display manager or compositor active; `props` dumps before and after byte-identical (see the topology page) |
| Raw logs (scrubbed) | [`mode_test.log`](bcm2711-rpi4-2026-11-28/mode_test.log), [`zpos_probe.log`](bcm2711-rpi4-2026-11-28/zpos_probe.log), [`plane_commit-swapz.log`](bcm2711-rpi4-2026-11-28/plane_commit-swapz.log), judge output in [`judges.log`](bcm2711-rpi4-2026-11-28/judges.log) |

## Listed HDMI modes: `mode_test`, observed 2026-11-28

Command: `mode_test /dev/dri/card1` (every connected connector, every mode). The sink's EDID
lists **one mode**:

```
CONNECTOR 33 crtc 100 modes 1
LISTED 1080x1080 clock=85500 htotal=1280 vtotal=1112 vrefresh=60 flags=0x5 preferred
mode 1080x1080@60 clock=85500 test=ok
mode_test: tested=1 ok=1 highest_ok_clock=85500
```

Judge, `python3 -I scripts/mode-test-expect.py mode_test.log --expect-min-clock 85500` (exit 0):

```
MODE name=1080x1080@60 clock=85500 result=ok
MODE highest_ok_clock=85500
MODE refused=0
EXPECT ok
```

- The one listed mode passed the TEST_ONLY modeset on CRTC 100 (observed 2026-11-28).
  85500 kHz / (1280 x 1112) = 60.069 Hz, which matches the refresh `probe` prints (inferred,
  arithmetic).
- `--expect-min-clock 85500` is the listed mode's own clock. So `EXPECT ok` only says that
  the one listed mode passed. It says nothing about the BCM2711 HDMI clock limit (inferred).
  The sink offers no higher mode, so that limit stays open on this board.
- Connector 42 (HDMI-A-2) is disconnected with 0 modes, so `mode_test` did not test it
  (observed 2026-11-28).

## zpos: `zpos_probe`, observed 2026-11-28

Command: `zpos_probe /dev/dri/card1`. One CRTC was used (CRTC 100, index 0 in the tool's
list). The tool's candidate planes are the 16 shared overlays 125 to 290 (`crtcs 0`,
`zpos 1..17`).

```
CRTC index 0 id 100 connector 33 mode 1080x1080@60Hz
ZPOS case=distinct planes=125,136 zpos=1,2 result=ok
ZPOS case=equal planes=125,136 zpos=1,1 result=ok
VERDICT zpos_probe: DONE
```

- **Equal zpos on one CRTC is accepted.** Two overlays with zpos 1 and 1 passed TEST_ONLY
  (observed 2026-11-28). The kernel normalises zpos and does not refuse ties on vc4 (inferred
  from the answer; the tie order is then up to the kernel's normalisation and was not read).
- **Cross-CRTC zpos: not measured: one sink.** The tool builds the `cross_equal` case only
  when two connected outputs exist (read from source,
  `crates/composition-drm/examples/zpos_probe.rs`, `plan_cases`). With one sink it prints no
  line for that case, not even a `skipped` line (observed 2026-11-28).
- **The primary was on in these requests** (read from source, `zpos_probe.rs`): the tool
  keeps only planes with a mutable `zpos` (lines 468-501), and the request switches off only
  the planes in that list (lines 569-574). So primary 89 (immutable zpos) and cursor 686
  stayed as they were, with primary 89 on its fbcon framebuffer. See "Tool defects".

## Q5: two overlays with swapped zpos

The §11 Q5 case is "a CRTC with its primary disabled and two overlays with swapped zpos".
**No example on main can switch the primary off in a request while placing overlays:**

- `zpos_probe` leaves the fixed-zpos primary untouched (above).
- `plane_commit` sets only the planes named by `--layer`; "planes that are not named are left
  as they are", and a `--layer` always needs a format, size and position, so it cannot name
  a plane as off (read from source, `crates/composition-drm/examples/plane_commit.rs` header).
- `kms_sweep combos` always includes the primary, and `scale_probe` puts the primary under
  every overlay (read from source, the headers of both).

So the primary-off variant is **not measured** here. On 2026-11-28 the nearest case was run
with `plane_commit --test-only-only`: primary 89 left on (fbcon), overlays 125 and 136 each
full-screen AR24 1080x1080, once with ascending and once with swapped zpos (observed
2026-11-28):

```
LAYER plane=125 format=AR24 src=1080x1080 dst=0,0,1080x1080 zpos=1 rotation=none alpha=none
LAYER plane=136 format=AR24 src=1080x1080 dst=0,0,1080x1080 zpos=2 rotation=none alpha=none
TEST_ONLY ok
LAYER plane=125 format=AR24 src=1080x1080 dst=0,0,1080x1080 zpos=2 rotation=none alpha=none
LAYER plane=136 format=AR24 src=1080x1080 dst=0,0,1080x1080 zpos=1 rotation=none alpha=none
TEST_ONLY ok
```

Both runs ended with `CRTC active=1` and `VERDICT plane_commit: DONE`, exit 0.

Answer to §11 Q5 for HVS5, as far as measured: on one CRTC the kernel accepts two overlays in
either zpos order, and with equal zpos, all with the primary on (observed 2026-11-28). With the
primary off: not measured. Inferred, not shown: nothing in these answers suggests that vc4
needs the primary for the swap. Because the overlays accept any order above a fixed-0 primary,
a planner can do the swap with two overlays and leave the background on the primary. That
would make `twoplane --swap-z` possible without disabling the primary. This would need a
change to the planner or harness, which is outside this item.

## Q7: two active outputs

**Not measured: one sink.** Connector 42 (HDMI-A-2) was disconnected, with 0 modes and no EDID,
before and after the run (observed 2026-11-28, `props` and sysfs `status`). Only connector 33
had a sink. Overlay sharing between two CRTCs, channel pinning and the dlist budget with two
outputs stay open for the Raspberry Pi 4.

## Differences from the CM4

CM4 values come from [`bcm2711-cm4.md`](bcm2711-cm4.md),
[`bcm2711-cm4-coexistence-2026-11-28.md`](bcm2711-cm4-coexistence-2026-11-28.md) and the CM4
dumps README
[`crates/composition-drm/tests/data/bcm2711/README.md`](../../crates/composition-drm/tests/data/bcm2711/README.md).

| Item | RPi4 (6.12.62), observed 2026-11-28 | CM4 (6.12.47), as recorded | Verdict |
|---|---|---|---|
| Listed modes on the connected connector | HDMI-A-1: 1 mode, 1080x1080@60, 85500 kHz | DSI-1: 1 mode, 720x1280@60, 62712 kHz; HDMI-A-1 (KVM sink, coexistence trial): 20 modes | differs: other sinks |
| TEST_ONLY modeset of each listed mode | 1 of 1 accepted, `highest_ok_clock=85500` | not run (`mode_test` was not used on the CM4) | CM4 not measured |
| Equal zpos, one CRTC | accepted (overlays 125, 136, zpos 1, 1) | not run | CM4 not measured |
| Distinct zpos, one CRTC | accepted | accepted in practice: the two-plane harness ran overlay 127 at zpos 1 over primary 79 at zpos 0 (600 frames, PASS) | same (different method) |
| Two overlays, swapped zpos, primary on | accepted in both orders (TEST_ONLY) | not run; `twoplane --swap-z` was skipped (`SWAPZ skipped: a plane of the plan has a fixed zpos`) | CM4 not measured |
| Two overlays, swapped zpos, primary off | not measured (no example can express it) | not measured | same: open on both |
| Cross-CRTC zpos | not measured: one sink | not run with `zpos_probe` | CM4 not measured |
| Two active outputs (Q7) | not measured: one sink | measured in the coexistence trial: HDMI-A-1 and DSI-1 both active at once, each on its own lease with disjoint overlay sets, both harnesses ran (observed 2026-11-28 there) | differs: the CM4 had a second sink, the Pi 4 does not |

## Tool defects

Described here, not fixed (this item does not change examples).

1. **`zpos_probe` does not switch off fixed-zpos planes.** The header says "Every plane that
   is not in the case is switched off in the request". The code only switches off planes from
   its own list, and that list skips planes without a mutable `zpos`, cursor planes and planes
   that cannot reach a used CRTC (read from source, `zpos_probe.rs` lines 496-501 and
   569-574). On vc4 the primary keeps its current framebuffer in every case. The answers are
   still valid for "two overlays above the primary", but not for "two overlays alone". Fix
   options: correct the header, or also switch off the remaining planes of the used CRTCs.
2. **`zpos_probe` is silent about the cross-CRTC case with one output.** With one CRTC it
   prints neither a `cross_equal` line nor a `skipped` line (observed 2026-11-28). A
   `ZPOS case=cross_equal result=skipped reason=one CRTC` line would make the log
   self-describing.
3. **No merged example can disable the primary while placing overlays**, so §11 Q5 cannot be
   answered as written. A `plane_commit` option such as `--layer plane=ID,off` would cover
   it.

## Fold-in proposals

For plan #467. Exact lines to add. This item edits none of these files.

`docs/design/hvs-backend.md` §11, after item 5:

```
   HVS5 (observed 2026-11-28, Raspberry Pi 4, 6.12.62, docs/observed/bcm2711-rpi4-mode-zpos.md):
   TEST_ONLY accepts two full-screen overlays in either zpos order and with equal zpos, with
   the primary on. Primary off: not measured, because no merged example can switch the
   primary off (zpos_probe leaves fixed-zpos planes untouched; plane_commit cannot name a
   plane as off).
```

`docs/design/hvs-backend.md` §11, after item 7:

```
   Raspberry Pi 4 (2026-11-28): not measured: one sink (HDMI-A-2 disconnected). The CM4
   coexistence trial did drive HDMI-A-1 and DSI-1 at once on two leases
   (docs/observed/bcm2711-cm4-coexistence-2026-11-28.md).
```

`crates/composition-drm/src/profile/vc4.rs`, module doc, a new item before "Not modelled":

```
//! - zpos, HVS5: TEST_ONLY accepts equal zpos and either order of two
//!   overlays above the fixed-0 primary (observed 2026-11-28, Raspberry Pi 4,
//!   kernel `6.12.62+rpt-rpi-v8`), so the profile needs no zpos rule beyond
//!   what KMS reports.
```

`docs/vc4-plane-reach.md`, section "RPi4 (BCM2711)", at the end:

```
Swapped zpos without the primary (observed 2026-11-28, docs/observed/bcm2711-rpi4-mode-zpos.md):
overlays 125 and 136 pass TEST_ONLY in both zpos orders above primary 89, so a swap-z test
can use two overlays and leave the background on the primary.
```

`docs/platform-capabilities.md`, in the proposed "Broadcom BCM2711 (VC4 HVS, Raspberry Pi 4)"
table (see the topology page):

```
| Listed modes | HDMI-A-1 lists 1 mode, 1080x1080@60 (85500 kHz); TEST_ONLY modeset accepted. The HDMI clock limit is not reached by this sink | observed 2026-11-28 |
| zpos | equal zpos and either order of two overlays accepted by TEST_ONLY, primary on; primary off not measured | observed 2026-11-28 |
| Two active outputs | not measured: one sink | observed 2026-11-28 |
```
