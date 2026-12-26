# STM32MP257F-DK session E: command files

Prepared, offline-tested command files for the picture cases Q-01 to Q-05 of
the STM32MP257F-DK (session E). They follow the session-C runbook, read with
`git show 3ec4792b:docs/stm32mp257-session-c-runbook.md` (not in the tree).
They are the `--cmds FILE` input of `scripts/stm32mp257-session-run.sh` (see
`scripts/stm32mp257-session-run-README.md`). Every result is portability
evidence only, never M1, M2 or M3. No address or credential belongs in a file
here; `BOARD_SSH` and the KVM variables come from the lease, in the shell.

| File | Case | Commands |
|---|---|---|
| `q01-twoplane.cmds` | Q-01 | `twoplane` default; `--frames 1200 --swap-z` (both phases); `--frames 1200 --plane-alpha 32768` |
| `q02-plane34.cmds` | Q-02 | `plane_commit` on plane 34, `pattern=quadrants`, `rotation=180` and `rotation=reflect-x` |
| `q03-planes42-49.cmds` | Q-03 | quadrants on 34 + 42, then + 49: `reflect-x`, `reflect-y`, `reflect-x+reflect-y` on the top layer |
| `q04-nv12.cmds` | Q-04 | `props` (COLOR_ENCODING, COLOR_RANGE of plane 42), then NV12 on plane 42 at 1:1 (bars and quadrants) |
| `q05-upscale.cmds` | Q-05 | plane 34 alone, `src=960x540` and `src=1280x720` to `dst=0,0,1920x1080` |

Layer specs are the runbook's: `P` = `plane=34,format=XR24,src=1920x1080,dst=0,0,1920x1080`,
`O` = `plane=42,format=XR24,src=640x480,dst=640,300,640x480`, `N` = the same
as NV12, `S` = `plane=49,format=XR24,src=320x240,dst=800,420,320x240`. Never
use rotation 90 or 270. Each `plane_commit` run is preceded by a
`--test-only-only` line where the case could be refused; a `TEST_ONLY EINVAL`
is an answer, not a failure.

## Hold and stills

Each picture command holds 20 s (`--hold-ms 20000`; twoplane `--frames 1200`
is 20 s at 60 Hz, the swap at frame 600 is at 10 s). The runner runs the
commands one after the other and does not take stills, so the host takes them
in parallel against the host UTC time of each `NN-cmd.txt`. The first NanoKVM
shot after a change can be stale (see `scripts/kvm-snapshot-README.md`):
discard the first still, take the next at about 4 s and 10 s, and for the swap
case also about 14 s. If two stills disagree, say so; do not call it stable.
For the twoplane default run (10 s) take stills at about 3 s and 7 s.

## Host pipeline per case

```sh
# 1. build (once)
scripts/cross-aarch64.sh --locked -p composition-drm --example twoplane --example plane_commit --example props
EX=target/aarch64-unknown-linux-musl/release/examples      # as the script prints

# 2. run (BOARD_SSH from the lease; stops Weston only for the run, check RESTORE: OK)
scripts/stm32mp257-session-run.sh --out OUT/q02 --bin $EX/plane_commit \
    --cmds scripts/stm32mp257-session-e/q02-plane34.cmds
#    q01 needs --bin $EX/twoplane, q04 needs --bin $EX/props --bin $EX/plane_commit

# 3. a still while a command holds (HWL_KVM_* from the lease)
sh scripts/kvm-snapshot.sh OUT/q02/g1.jpg      # again for g2, g3

# 4. EXPECT json from the EXPECT lines in the command's output (NN-cmd.txt)
python3 -I scripts/twoplane-expect.py OUT/q02/03-cmd.txt --out OUT/q02/e03   # expect-commit.json
#    twoplane: expect-normal.json, expect-swapped.json (`--phase swapped` exits 3 if the swap did not run)

# 5. judge on the host
python3 scripts/camera-check.py OUT/q02/g2.jpg OUT/q02/e03/expect-commit.json --rotation 0 --panel full

# 6. strip photo metadata before anything is committed
python3 -I scripts/strip-photo-meta.py OUT/q02/g2.jpg
```

Caveats from the `plane_commit.rs` header: a sample is dropped when a layer
with a higher, equal or unknown `zpos` covers it (pass `zpos=N` from the
`props` output if a layer under another gets no samples); a layer with
`alpha` below 65535 gets `skipped reason=plane-alpha` and no `commit` file;
the NV12 EXPECT `rgb` is the source colour, so judge the converted colour
against BT.601 limited range with a tolerance and record the measured
distances. Q-04: write COLOR_ENCODING and COLOR_RANGE from the `props` output
in the session page; `plane_commit` sets neither. After each case, a read of
the LTDC counters is a separate step that needs a debugfs read, which this
set does not do (the runner refuses `/sys/kernel/debug/dri/*/crc/*` only; add
it by hand if wanted).

Test: `sh scripts/stm32mp257-session-e.test.sh` (offline).
