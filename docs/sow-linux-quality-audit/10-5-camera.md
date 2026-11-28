## 10-5 Image and camera verification

> - Optional image comparisons or camera-based verification for physical output (not just framebuffer hashes).

| ID | Requirement | Where met | Status | Tag | Gap covered by |
|---|---|---|---|---|---|
| 10-5 | Optional image comparison or camera-based verification of the physical output, beyond framebuffer hashes | `scripts/camera-check.py`, `scripts/camera-check.test.sh`, `scripts/picture-hook.sh`, `scripts/ltdc-picture-expect.py`, `scripts/check-photo-metadata.py`, `docs/m1-imx95-report.md`, `docs/observed/bcm2711-cm4-glass-2026-11-28.md` | partial | observed 2026-11-28; i.MX95 camera pictures 2026-11-27, CM4 HDMI-A-1 KVM pictures 2026-11-28 | X-05, X-02 |

### Evidence notes

**10-5.** Read in the working tree at the snapshot commit 5b8a4a2 (2026-11-29). Nothing was run, and no camera or KVM was used for this audit. The tool exists and is optional by construction: `scripts/camera-check.py` (host checker, standard library, exit 0 PASS / 1 FAIL / 2 input error, `--compare`, `--panel full`, `--rotation`, `--self-test`) with `scripts/camera-check-README.md` and `scripts/camera-check.test.sh`. The helpers around it are `scripts/picture-hook.sh` (delayed KVM picture, called from `scripts/board-scenarios.sh --hook`), `scripts/ltdc-picture-expect.py` (predicted EXPECT files for STM32MP257 LTDC; a prediction, inferred or read from source, never a result) and `scripts/check-photo-metadata.py` (EXIF and PNG metadata check for committed pictures). `docs/camera-check-boards.md` (written 2026-11-28, read from source, no picture claimed) lists the EXPECT source, rotation, panel and log half per board path, and ten gaps toward a generic regression run.

Dated checks and verdicts, per board:

- Verdin iMX95 (M1), camera: pictures of 2026-11-27, judged with `camera-check.py` after rectification, recorded in `docs/m1-imx95-report.md`. Two layers at once 3 of 3 PASS; z-order swap, 50 % plane alpha, pixel alpha and the move test measured (`docs/m1-imx95/checks/results.txt`, `ALL: PASS`). Not done there: the `--flatten` control run. The lease pictures (kernel lease and drm-lease-manager) were judged by eye, with no `camera-check.py` run. The report pairs each picture with the harness log (distinct planes, unchanged buffer on the fixed plane), because a picture alone cannot exclude a flattened buffer.
- reTerminal (CM4), NanoKVM capture of HDMI-A-1: observed 2026-11-28 in `docs/observed/bcm2711-cm4-glass-2026-11-28.md`. Z-order PASS in both orders (the swapped capture fails the unswapped expectation, distance 332.9). Alpha PASS for premultiplied and coverage. For `none`, FAIL at tolerance 40 by 0.2 and PASS at 50 (limited-range HDMI colour is the inferred cause). HDMI-A-1 only: the DSI-1 panel was never looked at.
- NanoPC-T6 (RK3588) and Raspberry Pi 5: the picture column of `docs/linux-board-scenarios-2026-11-28.md` (observed 2026-11-28) has no `camera-check` verdict for A1-A6 on either board. For the T6, two A3 holds have no valid picture and the other holds are not in the report. The picture column is not measured. KVM pictures lag the screen (0 to 56 s on the Pi 5), and the T6 rotation value was not recorded. The scenario rows are log verdicts only.
- STM32MP257F-DK: not measured. The NanoKVM capture failed (`docs/observed/stm32mp257-kvm.md`, observed 2026-11-28; `docs/stm32mp257-ltdc-session-c-2026-11-28.md`: `camera-check.py` was not run on any frame). Only the synthetic self-test ran.
- Verdin AM62P: not measured. The scenes, expectations and plan exist (`docs/m3-am62p-test-plan.md`, `scripts/am62p-scenes.py`), but no picture verdict is recorded.
- Armadillo X2 and Pi 4: no picture verdict in the files read, so not measured.

What is missing: camera-check is not generic across boards and is part of no regression run (open-issues X-05). The gaps in `docs/camera-check-boards.md` are one EXPECT interface, a recorded rotation and panel per capture path, a picture-and-log runner, a median over three pictures and a flattened-buffer control. The Zephyr path (M2) has no EXPECT source. Hardware-scenario pictures belong with X-02. Status is partial: the capability exists with dated PASS verdicts on two boards, but not on all boards and not in a repeatable run. The row overlaps plans 476, 477 and 481 only through the SoW §10 wording, so no link to their files is given.
