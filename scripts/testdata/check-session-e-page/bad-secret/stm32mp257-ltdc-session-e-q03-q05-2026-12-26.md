# Session E part 2, test board, observed 2026-12-26

Commit: 0123abcd4567 (tree clean). Host UTC: start 2026-12-26T09:00:00Z, end 09:40:00Z.
Portability evidence only. Board at 192.168.7.23.

## Q-03 reflections

Still: [reflect-x](stm32mp257-ltdc-session-e-q03-q05-2026-12-26/q03-x.png)
camera-check: VERDICT: PASS, observed 2026-12-26

## Q-04 NV12 colours

[nv12](stm32mp257-ltdc-session-e-q03-q05-2026-12-26/q04.png)
COLOR_ENCODING = BT.601 YCbCr, COLOR_RANGE = YCbCr limited range
camera-check VERDICT: PASS, observed 2026-12-26

## Q-05 upscale

[up](stm32mp257-ltdc-session-e-q03-q05-2026-12-26/q05.png)
camera-check VERDICT: FAIL (edge band), observed 2026-12-26

## End state

weston active (display-manager active), observed 2026-12-26.
