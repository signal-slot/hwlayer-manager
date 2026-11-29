# STM32MP257 LTDC: mainline versus ST tree, ltdc.c and ltdc.h (not fetched)

Date: 2026-11-29. Status: **not fetched**. No difference table exists, and no
"read from source" row has been produced.

Evidence type: none yet. Nothing in this file is observed on the board, read
from source or inferred. Do not cite this file for any LTDC claim.

## Pins that the diff was to use

| Side | Pin |
|---|---|
| Mainline | tag v6.18 of the stable tree, <https://git.kernel.org/pub/scm/linux/kernel/git/stable/linux.git> (tag v6.18); github mirror <https://github.com/torvalds/linux> at tag v6.18 |
| ST | <https://github.com/STMicroelectronics/linux> at commit 548f960c059bc4b9165cb69895fd67551f6061ca (branch v6.6-stm32mp) |

Both sides were to be limited to `drivers/gpu/drm/stm`, files `ltdc.c` and
`ltdc.h`.

## What was tried

Earlier items delivered nothing: curl was refused, and a plain
`git fetch --depth 1 --filter=blob:none` of a torvalds/linux commit did not
finish in 30 minutes. This item tried the sparse, blobless route:

1. Looked for existing trees in the dependency cache. The cached trees
   `linux`, `linux-v6.18`, `linux-v6.6-src`, `ltdc-src` and `ltdc-v6.6` hold
   no `ltdc.c` or `ltdc.h` (`find -name 'ltdc.*'` printed nothing for the
   first four; `ltdc-v6.6` and `st-linux-v6.18` were empty directories).
2. `git clone --depth 1 --filter=blob:none --sparse --branch v6.18
   https://git.kernel.org/pub/scm/linux/kernel/git/stable/linux.git
   <deps>/linux-stm-sparse-mainline`: the command was **refused for approval**
   and never started.
3. The same clone from the github mirror (tag v6.18) into a directory under
   the workspace's `.git`: **refused for approval**, never started.
4. For the ST tree, `git init` of `<deps>/linux-stm-sparse-st` worked, but
   `git remote add origin` and `git sparse-checkout set` in it were refused
   for approval, so the fetch of commit 548f960c059b was never started.

No network transfer ran, so no wait of 60 minutes applied. The empty
directory `linux-stm-sparse-st` (an initialised repository without remote)
was left in the dependency cache and can be reused or removed.

## What is needed to finish

The clone and fetch commands above, run by a session that is allowed to
write to the dependency cache and reach git.kernel.org and github.com. After
that, `git diff --no-index` of the two `ltdc.c` and the two `ltdc.h`, tabled
by planes, formats, zpos, rotation, YUV, scaling, CRC and recovery, each row
tagged "read from source" with the two pins.
