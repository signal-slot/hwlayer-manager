# IN_FENCE_FD and OUT_FENCE_PTR in the recorded probes

Which recorded probes list the plane property `IN_FENCE_FD` and the CRTC
property `OUT_FENCE_PTR`. This is evidence for the driver-side detection in
[`../sync-fences.md`](../sync-fences.md) §3.2. It covers only what the
recorded files say about the kernel and board named in each row. Every row is
host-side reading of a recorded probe; none of it is a hardware milestone
claim (M1 to M3 are not claimed from probe files), and nothing is extrapolated
to other kernels, other boards of the same SoC or later driver versions.

The `Planes` column reads `N/M: ids`: N of the M plane sections in the file
list `IN_FENCE_FD`, and `ids` are those plane ids. The `CRTCs` column reads the
same for `OUT_FENCE_PTR`. A property listed here means the property exists on
the object; the recorded value is the default (`-1` for `IN_FENCE_FD`, `0` for
`OUT_FENCE_PTR`). In the rows dated before 2026-12-12 no fence was ever attached
or signalled, so they say nothing about whether the driver honours a fence.
The two rows dated 2026-12-12 come from the `fence-caps` output of the first
in-fence board runs ([`in-fence-nanopc-t6-2-2026-12-12.md`](in-fence-nanopc-t6-2-2026-12-12.md),
`3ec4792b:docs/fences/in-fence-rpi4-2026-12-12.md`). Those runs also
took no fence in an atomic commit: both kernels lack `sw_sync`
(`# CONFIG_SW_SYNC is not set`), so F1, F2, F3a and F4 were BLOCKED
`no fence source`. The only `IN_FENCE_FD` use is the Pi 4 F3b run, where a
negative, a closed and a non-`sync_file` descriptor were each set as
`IN_FENCE_FD` and refused with `EINVAL` (observed 2026-12-12, portability
evidence only). Whether either driver honours a valid fence is still not
observed on a board.
The OK3572-C (RK3572) row from
[`in-fence-ok3572-c-2026-12-12.md`](in-fence-ok3572-c-2026-12-12.md) is the
first where a fence was attached: its vendor kernel has `sw_sync`, and F1, F2,
F3b and F4 PASSED (observed 2026-12-12; a software timeline, not a producer;
portability evidence only).
The Verdin AM62P row (`tidss`, Torizon, observed 2026-12-13) is not a run with
an attached fence: its kernel has no `sw_sync`, so F1, F2, F3a and F4 were
BLOCKED `no fence source`; only F3b (bad descriptors, refused `EINVAL`) was
tried ([`in-fence-verdin-am62p-2026-12-13.md`](in-fence-verdin-am62p-2026-12-13.md)).
The Armadillo X2 and STM32MP257F-DK rows of 2026-12-12 likewise record no
attached fence.

`scripts/check-fence-presence.sh` (it also scans `docs/fences/in-fence-*/fence-caps.txt`, whose lines read `plane ID: IN_FENCE_FD yes|no`) reads the files named in the table and fails
if a row's counts, ids or date disagree with the data, or if a recorded file
that lists planes or CRTCs has no row. Run it as
`sh scripts/check-fence-presence.sh`; its self-test is
`sh scripts/check-fence-presence.test.sh`.

## Presence per recorded topology

| SoC | Board, kernel, card | File | Date | Planes (IN_FENCE_FD) | CRTCs (OUT_FENCE_PTR) | Tag |
|---|---|---|---|---|---|---|
| BCM2711 (vc4, HVS5) | Raspberry Pi CM4 on Seeed reTerminal, kernel 6.12.47+rpt-rpi-v8, card0 | `crates/composition-drm/tests/data/bcm2711/probe-raw-2026-11-27.txt` | 2026-11-27 | 60/60: 48 67 79 91 103 115 127 138 149 160 171 182 193 204 215 226 237 248 259 270 281 292 303 314 325 336 347 358 369 380 391 402 413 424 435 446 457 468 479 490 501 512 523 534 545 556 567 578 589 600 611 622 633 644 655 666 677 688 699 710 | 6/6: 59 78 90 102 114 126 | observed 2026-11-27 (recorded probe) |
| BCM2711 (vc4, HVS5) | Raspberry Pi CM4 on Seeed reTerminal, kernel 6.12.47+rpt-rpi-v8, card0 | `crates/composition-drm/tests/data/bcm2711/props-2026-11-27.txt` | 2026-11-27 | 60/60: 48 67 79 91 103 115 127 138 149 160 171 182 193 204 215 226 237 248 259 270 281 292 303 314 325 336 347 358 369 380 391 402 413 424 435 446 457 468 479 490 501 512 523 534 545 556 567 578 589 600 611 622 633 644 655 666 677 688 699 710 | 6/6: 59 78 90 102 114 126 | observed 2026-11-27 (recorded probe) |
| BCM2711 (vc4, HVS5) | Raspberry Pi CM4 on Seeed reTerminal, kernel 6.12.47+rpt-rpi-v8, card0 | `docs/platform-capabilities.md` (BCM2711 section) | 2026-11-28 | 0/3 | 0/0 | observed 2026-11-28 (recorded probe; an `IN_FORMATS`-centric dump: three plane sections, and the properties it lists per plane do not include `IN_FENCE_FD`, so it neither shows nor excludes the property) |
| BCM2712 (vc4, HVS6) | Raspberry Pi 5, kernel 6.18.50+rpt-rpi-2712, card1 | `crates/composition-drm/tests/data/bcm2712/probe-raw-2026-11-27.txt` | 2026-11-27 | 56/56: 48 67 83 95 107 118 129 140 151 162 173 184 195 206 217 228 239 250 261 272 283 294 305 316 327 338 349 360 371 382 393 404 415 426 437 448 459 470 481 492 503 514 525 536 547 558 569 580 591 602 613 624 635 646 657 668 | 4/4: 59 78 94 106 | observed 2026-11-27 (recorded probe) |
| BCM2712 (vc4, HVS6) | Raspberry Pi 5, kernel 6.18.50+rpt-rpi-2712, card1 | `crates/composition-drm/tests/data/bcm2712/props-2026-11-27.txt` | 2026-11-27 | 56/56: 48 67 83 95 107 118 129 140 151 162 173 184 195 206 217 228 239 250 261 272 283 294 305 316 327 338 349 360 371 382 393 404 415 426 437 448 459 470 481 492 503 514 525 536 547 558 569 580 591 602 613 624 635 646 657 668 | 4/4: 59 78 94 106 | observed 2026-11-27 (recorded probe) |
| RK3588 (rockchip VOP2) | NanoPC-T6, kernel 6.18.55-current-rockchip64, card0 | `crates/composition-drm/tests/data/rk3588/probe-raw-2026-11-27.txt` | 2026-11-27 | 8/8: 33 39 45 51 57 63 69 75 | 2/2: 81 82 | observed 2026-11-27 (recorded probe) |
| RK3588 (rockchip VOP2) | NanoPC-T6, kernel 6.18.55-current-rockchip64, card0 | `crates/composition-drm/tests/data/rk3588/props-2026-11-27.txt` | 2026-11-27 | 8/8: 33 39 45 51 57 63 69 75 | 2/2: 81 82 | observed 2026-11-27 (recorded probe) |
| RK3588 (rockchip VOP2) | NanoPC-T6, kernel 6.18.55-current-rockchip64, card0 | `crates/composition-drm/tests/data/rk3588/verify-probe-2026-11-28.txt` | 2026-11-28 | 8/8: 33 39 45 51 57 63 69 75 | 2/2: 81 82 | observed 2026-11-28 (recorded probe) |
| i.MX95 (imx95-dpu) | Verdin iMX95, kernel 6.6.157-7.8.0, card0 | `docs/imx95-probe-2026-11-28.txt` | 2026-11-28 | 7/7: 31 42 51 59 67 75 83 | 2/2: 39 50 | observed 2026-11-28 (recorded probe) |
| i.MX8M Plus (imx-drm, LCDIF) | Armadillo-X2, kernel 6.12.105-0-at, card1 | `docs/observed/imx8mp-x2-2026-11-28/probe-card1.txt` | 2026-11-28 | 2/2: 32 35 | 2/2: 34 37 | observed 2026-11-28 (recorded probe) |
| i.MX8M Plus (imx-drm, LCDIF) | Armadillo-X2, kernel 6.12.105-0-at, card1 | `docs/observed/imx8mp-x2-2026-11-28/props-card1.txt` | 2026-11-28 | 2/2: 32 35 | 2/2: 34 37 | observed 2026-11-28 (recorded probe) |
| i.MX8M Plus (imx-drm, LCDIF) | Armadillo-X2, kernel 6.12.105-0-at, card1 | `crates/composition-drm/tests/data/imx8mp-x2/probe-raw-2026-11-28.txt` | 2026-11-28 | 2/2: 32 35 | 2/2: 34 37 | observed 2026-11-28 (recorded probe) |
| i.MX8M Plus (imx-drm, LCDIF) | Armadillo-X2, kernel 6.12.105-0-at, card1 | `crates/composition-drm/tests/data/imx8mp-x2/props-2026-11-28.txt` | 2026-11-28 | 2/2: 32 35 | 2/2: 34 37 | observed 2026-11-28 (recorded probe) |
| RK3588 (rockchip VOP2) | NanoPC-T6-2 (second NanoPC-T6), kernel 6.18.65-current-rockchip64, card0 | `docs/fences/in-fence-nanopc-t6-2-2026-12-12/fence-caps.txt` | 2026-12-12 | 8/8: 33 39 45 51 57 63 69 75 | 2/2: 81 82 | observed 2026-12-12 (`fence-caps`; a fence was not attached: no fence source on this kernel; portability evidence only) |
| BCM2711 (vc4, HVS5) | Raspberry Pi 4 Model B Rev 1.4, kernel 6.12.62+rpt-rpi-v8, card1 | `docs/fences/in-fence-rpi4-2026-12-12/fence-caps.txt` | 2026-12-12 | 60/60: 46 65 77 89 101 113 125 136 147 158 169 180 191 202 213 224 235 246 257 268 279 290 301 312 323 334 345 356 367 378 389 400 411 422 433 444 455 466 477 488 499 510 521 532 543 554 565 576 587 598 609 620 631 642 653 664 675 686 697 708 | 6/6: 57 76 88 100 112 124 | observed 2026-12-12 (`fence-caps`; no valid fence attached: no fence source on this kernel; F3b set bad descriptors, refused `EINVAL`; portability evidence only) |
| RK3572 (rockchip VOP2) | Forlinx OK3572-C, vendor kernel 6.12.58, card0 | `docs/observed/ok3572-c-2026-12-12/fence-caps.txt` | 2026-12-12 | 8/8: 59 77 106 124 149 167 184 203 | 2/2: 94 141 | observed 2026-12-12 (`fence-caps`, exit 0; first session, read-only: no fence attached; `sw_sync` is present on this kernel; portability evidence only) |
| RK3572 (rockchip VOP2) | Forlinx OK3572-C, vendor kernel 6.12.58, card0 | `docs/fences/in-fence-ok3572-c-2026-12-12/fence-caps.txt` | 2026-12-12 | 8/8: 59 77 106 124 149 167 184 203 | 2/2: 94 141 | observed 2026-12-12 (`fence-caps`, exit 0; in-fence run with `sw_sync`: F1, F2, F3b and F4 PASS, a fence was attached and honoured; software timeline, not a producer; portability evidence only) |
| STM32MP257 (stm LTDC) | STM32MP257F-DK Discovery Board, kernel 6.6.129, card0 | `docs/fences/out-fence-stm32mp257f-dk-2026-12-12/fence-caps.txt` | 2026-12-12 | 3/3: 34 42 49 | 1/1: 41 | observed 2026-12-12 (`fence-caps`, exit 0; the `out-fence-timing` and `fence_chain` runs PASSed on this board; portability evidence only) |
| BCM2711 (vc4, HVS5) | Raspberry Pi CM4 on Seeed reTerminal, kernel 6.12.47+rpt-rpi-v8, card0 | `docs/fences/in-fence-reterminal-2026-12-12/fence-caps.txt` | 2026-12-12 | 60/60: 48 67 79 91 103 115 127 138 149 160 171 182 193 204 215 226 237 248 259 270 281 292 303 314 325 336 347 358 369 380 391 402 413 424 435 446 457 468 479 490 501 512 523 534 545 556 567 578 589 600 611 622 633 644 655 666 677 688 699 710 | 6/6: 59 78 90 102 114 126 | observed 2026-12-12 (`fence-caps`; no fence attached: no `sw_sync` on this kernel; portability evidence only) |
| BCM2712 (vc4, HVS6) | Raspberry Pi 5 Model B Rev 1.1, kernel 6.18.50+rpt-rpi-2712, card0 | `docs/fences/in-fence-rpi5-2026-12-12/fence-caps.txt` | 2026-12-12 | 56/56: 48 67 83 95 107 118 129 140 151 162 173 184 195 206 217 228 239 250 261 272 283 294 305 316 327 338 349 360 371 382 393 404 415 426 437 448 459 470 481 492 503 514 525 536 547 558 569 580 591 602 613 624 635 646 657 668 | 4/4: 59 78 94 106 | observed 2026-12-12 (`fence-caps`; no fence attached: no `sw_sync` on this kernel; portability evidence only) |
| i.MX8M Plus (imx-drm LCDIF) | Armadillo X2 (Armadillo Base OS), kernel 6.12.105-0-at, card1 | `docs/fences/in-fence-armadillo-x2-2026-12-12/fence-caps.txt` | 2026-12-12 | 2/2: 32 35 | 2/2: 34 37 | observed 2026-12-12 (`fence-caps`; no fence attached: no fence source on this kernel (debugfs not built); the F3b run had no connected output; portability evidence only) |
| STM32MP257 (stm LTDC) | STM32MP257F-DK Discovery Board, kernel 6.6.129, card0 | `docs/fences/in-fence-stm32mp257f-dk-2026-12-12/fence-caps.txt` | 2026-12-12 | 3/3: 34 42 49 | 1/1: 41 | observed 2026-12-12 (`fence-caps`; no fence attached: no fence source on this kernel; F3b bad descriptors refused `EINVAL`; portability evidence only) |
| AM62P (tidss) | Verdin AM62P (Torizon OS 7.6.1), kernel 6.6.138-7.6.1, card0 | `docs/fences/in-fence-verdin-am62p-2026-12-13/fence-caps.txt` | 2026-12-13 | 2/2: 31 41 | 1/1: 38 | observed 2026-12-13 (`fence-caps`; no valid fence attached: no fence source on this kernel (`CONFIG_SW_SYNC` not set); F3b set bad descriptors, refused `EINVAL`; portability evidence only) |
| i.MX8M Plus (imx-drm LCDIF) | Armadillo X2 (Armadillo Base OS), kernel 6.12.105-0-at, card1 | `docs/fences/in-fence-armadillo-x2-2026-12-22/fence-caps.txt` | 2026-12-22 | 2/2: 32 35 | 2/2: 34 37 | observed 2026-12-22 (`fence-caps`, exit 0; `galcore` fence source: F1, F2, F3b and F4 FAIL in two-layer frame planning before any fence was attached, F3a BLOCKED; [`in-fence-armadillo-x2-2026-12-22.md`](in-fence-armadillo-x2-2026-12-22.md); portability evidence only) |
| i.MX8M Plus (imx-drm LCDIF) | Armadillo X2 (Armadillo Base OS), kernel 6.12.105-0-at, card1 | `docs/fences/in-fence-armadillo-x2-2026-12-23/fence-caps.txt` | 2026-12-23 | 2/2: 32 35 | 2/2: 34 37 | observed 2026-12-23 (`fence-caps`, exit 0; `galcore` fence source in one-layer frame mode: F1, F2 and F4 PASS, F3a BLOCKED, F3b FAIL in two-layer planning; [`in-fence-armadillo-x2-2026-12-23.md`](in-fence-armadillo-x2-2026-12-23.md); portability evidence only) |
| STM32MP257 (stm LTDC) | STM32MP257F-DK Discovery Board, kernel 6.6.129, card0 | `docs/fences/in-fence-stm32mp257f-dk-2026-12-23/fence-caps.txt` | 2026-12-23 | 3/3: 34 42 49 | 1/1: 41 | observed 2026-12-23 (`fence-caps`, exit 0; `galcore` fence source: F1, F2, F3b and F4 PASS as CPU-signalled results, F3a BLOCKED; [`in-fence-stm32mp257f-dk-2026-12-23.md`](in-fence-stm32mp257f-dk-2026-12-23.md); portability evidence only) |
| AM62P (tidss) | Verdin AM62P (Torizon OS 7.6.1), kernel 6.6.138-7.6.1, card0 | `docs/fences/in-fence-verdin-am62p-2026-12-23/fence-caps.txt` | 2026-12-23 | 2/2: 31 41 | 1/1: 38 | observed 2026-12-23 (`fence-caps`, exit 0; `pvr-sw` fence source: F1, F2, F3b and F4 PASS as software-timeline results, not GPU completion, F3a BLOCKED; [`in-fence-verdin-am62p-2026-12-23.md`](in-fence-verdin-am62p-2026-12-23.md); portability evidence only) |
| i.MX8M Nano (imx-drm LCDIF) | i.MX 8M Nano EVK, NXP vendor kernel 6.18.20-2.0.0-gb096ce610e95, card1 | `docs/observed/imx8mn-probe-2026-12-24/probe-raw.txt` | 2026-12-24 | 1/1: 33 | 1/1: 35 | observed 2026-12-24 (recorded probe, `probe --raw`; [`imx8mn-probe-2026-12-24.md`](../observed/imx8mn-probe-2026-12-24.md)) |
| i.MX8M Nano (imx-drm LCDIF) | i.MX 8M Nano EVK, NXP vendor kernel 6.18.20-2.0.0-gb096ce610e95, card1 | `docs/observed/imx8mn-probe-2026-12-24/fence-caps.txt` | 2026-12-24 | 1/1: 33 | 1/1: 35 | observed 2026-12-24 (`fence-caps`, exit 0; read-only, no fence attached; [`imx8mn-probe-2026-12-24.md`](../observed/imx8mn-probe-2026-12-24.md)) |
| i.MX8M Nano (imx-drm LCDIF) | i.MX 8M Nano EVK, NXP vendor kernel 6.18.20-2.0.0-gb096ce610e95, card1 | `docs/fences/in-fence-imx8m-nano-evk-2026-12-25/fence-caps.txt` | 2026-12-25 | 1/1: 33 | 1/1: 35 | observed 2026-12-25 (`fence-caps`, exit 0; `galcore` fence source in one-layer frame mode; results in [`in-fence-imx8m-nano-evk-2026-12-25.md`](in-fence-imx8m-nano-evk-2026-12-25.md); portability evidence only) |


## Fence-caps observations in the release-producer runs

Each release-producer run of 2026-12-13 (plan #426) also ran `fence-caps`. The lines below are read from the `fence-caps` file in each raw directory. They are not table rows: `scripts/check-fence-presence.sh` reads only `in-fence-*/fence-caps.txt`. Observed 2026-12-13, portability evidence only; presence of a property says nothing about whether the driver honours a fence, and no M1, M2 or M3 claim is made.

- Raspberry Pi 5 (BCM2712, vc4), kernel 6.18.50+rpt-rpi-2712, card1: `OUT_FENCE_PTR` on 4/4 CRTCs (59 78 94 106); `IN_FENCE_FD` on 56/56 planes. Observed 2026-12-13 ([`release-producer-rpi5-2026-12-13.md`](release-producer-rpi5-2026-12-13.md)).
- Raspberry Pi CM4 on reTerminal (BCM2711, vc4), kernel 6.12.47+rpt-rpi-v8, card0: `OUT_FENCE_PTR` on 6/6 CRTCs (59 78 90 102 114 126); `IN_FENCE_FD` on 60/60 planes. Observed 2026-12-13 ([`release-producer-reterminal-2026-12-13.md`](release-producer-reterminal-2026-12-13.md)).
- NanoPC-T6 (RK3588, VOP2), kernel 6.18.55-current-rockchip64, card0: `OUT_FENCE_PTR` on 2/2 CRTCs (81 82); `IN_FENCE_FD` on 8/8 planes (33 39 45 51 57 63 69 75). Observed 2026-12-13 ([`release-producer-nanopc-t6-2026-12-13.md`](release-producer-nanopc-t6-2026-12-13.md)).
- OK3572-C (RK3572, VOP2), vendor kernel 6.12.58, card0: `OUT_FENCE_PTR` on 2/2 CRTCs (94 141); `IN_FENCE_FD` on 8/8 planes (59 77 106 124 149 167 184 203). Observed 2026-12-13 ([`release-producer-ok3572-c-2026-12-13.md`](release-producer-ok3572-c-2026-12-13.md)).
- Verdin AM62P (TI `tidss`, A53 Linux under Torizon), Toradex vendor kernel 6.6.138-7.6.1, card0: `OUT_FENCE_PTR` on 1/1 CRTC (38); `IN_FENCE_FD` on 2/2 planes (31 41). Observed 2026-12-13 ([`release-producer-verdin-am62p-2026-12-13.md`](release-producer-verdin-am62p-2026-12-13.md)). This is the first recorded probe of `tidss` fence properties; before it, `tidss` was only read from source ([`am62p-tidss-source.md`](am62p-tidss-source.md)). Only the properties were listed: `IN_FENCE_FD` was not used on this board.
- Armadillo X2 (i.MX8M Plus, imx-drm), kernel 6.12.105-0-at, card1: `OUT_FENCE_PTR` on 2/2 CRTCs (34 37); `IN_FENCE_FD` on 2/2 planes (32 35); raw file `docs/fences/release-producer-armadillo-x2-2026-12-13/fence-caps.txt`. No fence was attached: the run was blocked by no connected output. Observed 2026-12-13 ([`release-producer-armadillo-x2-2026-12-13.md`](release-producer-armadillo-x2-2026-12-13.md)).
- NanoPC-T6-2 (RK3588, VOP2), kernel 6.18.65-current-rockchip64, card0: `OUT_FENCE_PTR` on 2/2 CRTCs (81 82); `IN_FENCE_FD` on 8/8 planes (33 39 45 51 57 63 69 75); raw files `docs/fences/release-producer-nanopc-t6-2-2026-12-13/fence-caps.txt` and `fence-caps-card0.txt`. No fence was attached: the run was blocked by no connected output. Observed 2026-12-13 ([`release-producer-nanopc-t6-2-2026-12-13.md`](release-producer-nanopc-t6-2-2026-12-13.md)).
- Verdin AM62P `tidss`, card0: the in-fence run of the same day has its table row above (`docs/fences/in-fence-verdin-am62p-2026-12-13/fence-caps.txt`; the implicit-sync and out-fence runs list the same planes 31 41 and CRTC 38). Observed 2026-12-13.
- Verdin AM62P `tidss` (Linux on the A53 cores under Torizon), card0: the implicit-sync run ([`implicit-sync-verdin-am62p-2026-12-13.md`](implicit-sync-verdin-am62p-2026-12-13.md), raw file `docs/fences/implicit-sync-verdin-am62p-2026-12-13/fence-caps.txt`) and the out-fence run ([`out-fence-verdin-am62p-2026-12-13.md`](out-fence-verdin-am62p-2026-12-13.md), raw file `docs/fences/out-fence-verdin-am62p-2026-12-13/fence-caps.txt`) each list `IN_FENCE_FD` on 2/2 planes (31 41) and `OUT_FENCE_PTR` on 1/1 CRTC (38). Both match the in-fence run of the same day and confirm it. Observed 2026-12-13; portability evidence only.

## Recorded files that list no plane or CRTC properties

These files are recorded probes of the same boards but carry no per-plane or
per-CRTC property listing, so they say nothing about the fence properties.
They have no row above and the check does not require one.

- `crates/composition-drm/tests/data/bcm2711/verify-probe-2026-11-28.txt` and
  `crates/composition-drm/tests/data/bcm2712/verify-probe-2026-11-28.txt`
  (observed 2026-11-28 (recorded probe)): the summary form of `probe` (plane
  type, zpos, formats), without the `--raw` property sections. The properties
  of those boards are in the 2026-11-27 rows above.
- `docs/observed/imx8mp-x2-2026-11-28/props-card0.txt`
  (observed 2026-11-28 (recorded probe)): `card0` of the Armadillo-X2 answered
  "Not supported (os error 95)" to the probe and to `props`, so no plane or
  CRTC of `card0` was listed.

## SoCs with no recorded probe of the fence properties

- AM62P (tidss): none of the files tabulated above or under `crates/composition-drm/tests/data/**`, `docs/platform-capabilities.md` or `docs/*probe*` lists plane or CRTC properties of its DRM device. The only observation is the `fence-caps` run of 2026-12-13 in the section above (portability evidence only). No claim beyond it.
- Every other SoC (RA8P1, RT1170, STM32H7 and any not named in the table):
  no recorded probe, no claim.
- vkms and any QEMU or host DRM device: no file under the paths above
  records one. `scripts/testdata/probe-table/vkms-sample.txt` is a test input
  of `scripts/probe-table.py`, not a recorded probe, and is not used here.

The session documents (`docs/*-session-*.md`, `docs/linux-board-scenarios-*.md`)
were searched too. The only fence-property text in them is prose in
`docs/rk3588-vop2-session-2026-11-28.md` and `docs/platform-capabilities.md` (RK3588 section)
(the RK3588 rows above); both agree with the recorded files. No session
document embeds another probe output that lists these properties.

## What the rows do not show

- Kernel versions: a row holds for the kernel in that row only. The same SoC
  on another kernel, or the same driver on another SoC (for example vc4 on
  BCM2711 and BCM2712 are separate rows), is not covered.
- Behaviour: presence of `IN_FENCE_FD` says the plane accepts the property in
  an atomic commit; whether the driver waits on the fence, and when
  `OUT_FENCE_PTR` signals, is not in these files.
- Hardware milestones: M1 to M3 are not claimed from these rows.
