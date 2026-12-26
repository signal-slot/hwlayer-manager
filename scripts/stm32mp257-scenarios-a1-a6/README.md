# STM32MP257F-DK scenarios A1-A6 (command files)

Prepared command files for the board item that runs rows A1-A6 of
`docs/board-scenarios.md` on the STM32MP257F-DK, with a picture hook per
scenario (Q-10) and `dmesg` reads before and after A5 (Q-08). Nothing here
touches a board by itself; `run-scenario.sh --dry-run` prints the plan.
Portability evidence only, never M1, M2 or M3.

| File | Use |
| --- | --- |
| `a1-startup.steps` .. `a6-display-recovery.steps` | one board command per scenario, run by `scripts/stm32mp257-session-run.sh --cmds`; `# PICTURE-HOOK ROW= PHASE= AT= [LABEL=]` lines are the picture markers |
| `run-scenario.sh` | host driver: one scenario, the session runner in the background, a still at each marker offset, for A5 the two dmesg reads |
| `picture-still.sh` | one KVM still: `$PICTURE_CAPTURE`, then `scripts/camera-check.py` against `$PICTURE_EXPECT_DIR/ROW.json`, then `scripts/strip-photo-meta.py` |
| `dmesg-a5.sh` | `before` / `after` read, saved as `dmesg-a5-before.txt` and `dmesg-a5-after.txt`, the two inputs of `scripts/dmesg-ltdc-diff.py` (when it is on the branch) |

## Environment (every value comes from here, never from a file)

`BOARD_SSH` (ssh target), `BOARD_SUDO` (optional prefix), `PICTURE_CAPTURE`
(command called as `CMD OUTFILE`, the KVM still), `PICTURE_DIR`,
`PICTURE_EXPECT_DIR`, `HARNESS_BIN` (aarch64 drm-harness), `DMESG_SETTLE`,
`CONSOLE_CMD` (how the operator reaches the board console, for Recovery).

## Run

    BOARD_SSH=... PICTURE_CAPTURE=... HARNESS_BIN=... \
        scripts/stm32mp257-scenarios-a1-a6/run-scenario.sh A5 --out OUT

Hold offsets (`AT=`) are chosen values, not measured. The hook only judges a
picture when `PICTURE_EXPECT_DIR/ROW.json` exists; otherwise the still is
"not judged" but still stripped. Each still is committed only after
`strip-photo-meta.py` ran on it.

## Recovery

The session runner starts `seatd-weston` and `weston-graphical-session` again
on every exit and prints `RESTORE: OK` or `RESTORE: FAIL`. If weston does not
take DRM master back (`RESTORE: FAIL`, or a black screen after a run), restart
it from the console (the board console, reached with `$CONSOLE_CMD`):

    systemctl restart seatd-weston weston-graphical-session
    systemctl is-active seatd-weston weston-graphical-session   # active twice

If it still fails, check `systemctl status weston-graphical-session` for a
process holding the master and stop that process. No reboot or boot-chain
change belongs to this recovery.
