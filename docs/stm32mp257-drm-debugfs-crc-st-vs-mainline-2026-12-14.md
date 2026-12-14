# STM32MP257: ST `v6.6-stm32mp` copy of `drm_debugfs_crc.c` against mainline v6.6, read from source

Date of writing: 2026-12-14. Host only; no board was touched. Answers Q-15 of [`stm32mp257-open-questions.md`](stm32mp257-open-questions.md). Portability evidence only: no M1, M2 or M3 claim. Tag for every statement below: **read from source**, unless it says otherwise.

## 1. Sources

Each file was downloaded as a raw file (no kernel clone) into its own new directory of the dependency cache, on 2026-12-14.

| Source | URL | Commit / tag | Lines | sha256 |
| --- | --- | --- | --- | --- |
| ST, pinned commit (the pin of [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md)) | `https://raw.githubusercontent.com/STMicroelectronics/linux/548f960c059bc4b9165cb69895fd67551f6061ca/drivers/gpu/drm/drm_debugfs_crc.c` | `STMicroelectronics/linux` `548f960c059bc4b9165cb69895fd67551f6061ca` | 438 | `1454bf0d0d40107622d965573f3a187f773b5f6ff5e6436416dfdb7e2cdd40f7` |
| ST, head of branch `v6.6-stm32mp` | `https://raw.githubusercontent.com/STMicroelectronics/linux/v6.6-stm32mp/drivers/gpu/drm/drm_debugfs_crc.c` | branch head on 2026-12-14 (the GitHub API reports `548f960c...`, i.e. the same commit as the pin) | 438 | `1454bf0d0d40107622d965573f3a187f773b5f6ff5e6436416dfdb7e2cdd40f7` |
| Mainline v6.6 | `https://raw.githubusercontent.com/torvalds/linux/v6.6/drivers/gpu/drm/drm_debugfs_crc.c` | `torvalds/linux` tag `v6.6` (tag object `5260836abb7056beed3f3f0d0e4262c11f36f0d0`, commit `ffc253263a1375a65fa6c9f62a893e9767fbebfa`) | 438 | `1454bf0d0d40107622d965573f3a187f773b5f6ff5e6436416dfdb7e2cdd40f7` |

## 2. Diff result

`diff` of mainline v6.6 against the ST pinned commit, and of the ST pinned commit against the ST branch head: **no output, the files are byte-identical** (same sha256, same 438 lines). There are no hunks. Therefore the CRC rows of [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) section 2 (core readout path, line numbers 120-146, 195-245, 258-268, 281, 284-341, 368-372), which were read from mainline v6.6, hold unchanged for the ST tree: they are not affected.

## 3. Commit history of the file

Read through the GitHub commits API (`commits?sha=548f960c...&path=drivers/gpu/drm/drm_debugfs_crc.c`) on 2026-12-14. The newest commit touching the file in the ST history up to the pinned commit is `26594678d00f94c62f2e43162bd6d10fd0b74917` ("drm/doc: document how userspace should find out CRTC index", committed 2021-06-10), which predates v6.6 (2023). So **no commit touching this file lies between mainline v6.6 and the ST pinned commit** (consistent with the identical content). Only the first three API results were read; the full older history was not read and is not needed.

## 4. Answer to Q-15

**Q-15 (read from source, 2026-12-14): yes. The ST tree's own `drivers/gpu/drm/drm_debugfs_crc.c`, at the pinned commit `548f960c059bc4b9165cb69895fd67551f6061ca` and at the head of `v6.6-stm32mp`, is byte-identical to mainline v6.6** (sha256 `1454bf0d...40f7`). The CRC note's section 2 rows read from mainline v6.6 apply to the ST tree as they stand. Q-15 can be closed. This says nothing about the behaviour on a board; the file was read, not run.
