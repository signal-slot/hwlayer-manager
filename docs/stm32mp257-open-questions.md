# STM32MP257F-DK portability: open questions, 2026-11-29

Date: 2026-11-29. This is a list built from docs already on the branch tip, found by searching them for the markers "not run", "open", "to re-read", "inferred" and "not measured". **It holds no new result and claims no hardware result.** Nothing was read from a kernel tree, the web or the board for it. All of it is portability evidence and never counts toward M1, M2 or M3.

Status words: **open** (asked, no answer), **not run** (the run was planned and did not happen), **read from source only** (a source reading exists, no board result), **inferred** (a conclusion, neither seen nor stated). Each row's evidence path is the doc that holds the evidence, not a proof that the row is closed.

## Questions

| id | question | current status | evidence path | what would close it |
| --- | --- | --- | --- | --- |
| **Pictures (wait on the KVM capture)** | | | | |
| Q-01 | Q1: do `twoplane` default, both `--swap-z` phases and `--plane-alpha 32768` show the expected colours? | not run (no picture; straight alpha predicted from the CRC, inferred) | [session C](stm32mp257-ltdc-session-c-2026-11-28.md) | board run with picture |
| Q-02 | Q6 on plane 34: do rotate-180 and reflect-x look right, and is the unstable CRC visible as a defect? | not run | [session C](stm32mp257-ltdc-session-c-2026-11-28.md), [transform source](stm32mp257-ltdc-transform-source.md) | board run with picture |
| Q-03 | Q6 on planes 42 and 49: do reflect-x, reflect-y and both look right? | not run (applied or refused was seen by TEST_ONLY in session B, direction was not) | [session C](stm32mp257-ltdc-session-c-2026-11-28.md), [sessions A and B](stm32mp257-ltdc-session-2026-11-28.md) | board run with picture |
| Q-04 | NV12 colours on plane 42 at 1:1, with `COLOR_ENCODING` and `COLOR_RANGE` recorded | not run | [session C](stm32mp257-ltdc-session-c-2026-11-28.md), [YUV source](stm32mp257-ltdc-yuv-source.md) | board run with picture |
| Q-05 | Plane 34 scaling: does a smaller source upscaled to the mode look right? | not run (a scaling measurement and a source reading exist) | [session C](stm32mp257-ltdc-session-c-2026-11-28.md), [sessions A and B](stm32mp257-ltdc-session-2026-11-28.md) | board run with picture |
| Q-06 | Does the KVM capture work at all? The relay returned HTTP 404 in every session so far | open (the newest recorded rehearsal says capture fails; see the file for its date) | [KVM record](observed/stm32mp257-kvm.md) | manual read of a new rehearsal, then a board run with picture |
| **A5 and A6 scenarios, trace counts** | | | | |
| Q-07 | A6 display recovery FAILs in both `--loss` modes. Is it an engine defect (buffers 5 and 6 stay `Scanning` after a refused commit) or a too strict scenario check? | inferred (host analysis says most likely a too strict check, already changed in the harness; no board re-run is recorded) | [A6 analysis](stm32mp257-a6-recovery-analysis.md), [A1-A6 `--trace` run](stm32mp257-board-scenarios-2026-11-28-trace.md) | board re-run of A6 with the current harness |
| Q-08 | A5 modeset: does the hold show an underrun or transfer error? A5 cannot detect one through KMS | read from source only | [recovery source](stm32mp257-ltdc-recovery-source.md), [A1-A6 `--trace` run](stm32mp257-board-scenarios-2026-11-28-trace.md) | board run with picture (or a `dmesg` read before and after) |
| Q-09 | X-03 on non-NXP hardware: are the trace counts of one run enough, or are more runs needed? | open (one run with `trace-check` counts is recorded, and the A6 counts are those of a failed run) | [A1-A6 `--trace` run](stm32mp257-board-scenarios-2026-11-28-trace.md), [open-issues.md](open-issues.md) (X-03) | manual read of repeated board runs |
| Q-10 | Do the A1-A6 rows get a picture verdict from the hooks? Every row says "not observed" | not run | [A1-A6 `--trace` run](stm32mp257-board-scenarios-2026-11-28-trace.md), [first scenario run](stm32mp257-board-scenarios.md) | board run with picture |
| **Q4 and Q8 follow-ups** | | | | |
| Q-11 | Q4: does any LTDC variant differ in its scaler layers? The driver and device tree show no difference | read from source only | [session C outputs](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) | manual read of the reference manual |
| Q-12 | Does another boot chain deny `l3` (plane 49) and with it the CRC capability? | inferred | [CRC source](stm32mp257-ltdc-crc-source.md), [session C outputs](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) | board run on that boot chain (outside this board's device rules) |
| Q-13 | Is the board kernel the same tree as the 6.6 source read for the plane path? The exact commit was not read from the board | inferred | [6.6 source diff](stm32mp257-ltdc-source-diff-6.6.md), [design §7](design/stm32mp257-backend.md) | source read of the kernel recipe commit |
| **WP5-07 two-output** | | | | |
| Q-14 | Can DSI and LVDS run at once as two outputs? Source says one CRTC, so no. With both routes only one is active, and a switch is a modeset | inferred (the LVDS route is in the device tree but disabled, as seen in Q8) | [two-output source](stm32mp257-two-output-source.md), [session C outputs](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) | board run with picture, which needs the owner to enable LVDS (a device-tree change) |
| **CRC** | | | | |
| Q-15 | Is the ST tree's own copy of `drm_debugfs_crc.c` the same as mainline v6.6, which the CRC note read? The driver hooks `ltdc_crtc_set_crc_source` and `ltdc_crtc_verify_crc_source` are already read from source at the pinned commit | read from source only (the ST copy of `drm_debugfs_crc.c` was not read) | [CRC source](stm32mp257-ltdc-crc-source.md) | source read |
| Q-16 | Does the `crc/control` and `crc/data` sequence work on the board, and is the value stable enough for a reference comparison? Session A saw a changing CRC for some cases | inferred (the debugfs sequence is from the DRM core, and the board use was a throwaway probe) | [CRC source](stm32mp257-ltdc-crc-source.md), [sessions A and B](stm32mp257-ltdc-session-2026-11-28.md) | CRC check on the board |
| Q-17 | What polynomial, seed and byte order does `LTDC_CCRCR` use, so a CRC can be predicted on the host? | open (the reference manual holds it, not `ltdc.c`) | [CRC source](stm32mp257-ltdc-crc-source.md) | manual read |

## Not yet covered

- `docs/platform-capabilities.md` (the 'STM32MP257 (LTDC)' section) and the X-02, X-05 and X-07 rows of `docs/open-issues.md` were only searched for the status words, not read through, so no row here is taken from them beyond X-03. Another item is changing X-07.
- `docs/observed/stm32mp257.md`, `docs/observed/stm32mp257-source.md`, `docs/stm32mp257-profile-evidence.md`, `docs/stm32mp257-ltdc-blend-source.md`, `docs/stm32mp257-ltdc-sync-source.md` and `docs/stm32mp257-ltdc-source-full.md` were not mined for open items.
- The remaining `docs/design/stm32mp257-backend.md` §7 items, apart from the source-diff item, are not listed.
- Docs merged after this branch's tip are not covered.
