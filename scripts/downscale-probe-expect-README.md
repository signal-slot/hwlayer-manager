# downscale-probe-expect

Judges a saved log of the `downscale_probe` example
(`crates/composition-drm/examples/downscale_probe.rs`): one verdict line per
plane and a final `DOWNSCALE PASS` or `DOWNSCALE FAIL`. Python 3, standard
library only, same style as `zpos-probe-expect.py`.

```
python3 -I scripts/downscale-probe-expect.py [LOG|-]
bash scripts/downscale-probe-expect.test.sh
```

Exit status 0 = PASS, 1 = FAIL, 2 = usage error or unreadable file.

**This script judges log text only. It runs nothing, touches no board and
makes no hardware claim.** What a log says about a plane is only as good as
the run that produced it.

## Input

The lines `downscale_probe` prints (*read from source*; one `SHRINK` line per
TEST_ONLY check, axis `h`, `v` or `both`):

```
SHRINK plane=107 axis=both src=1920x1080 dst=240x135 ratio=8.0000 test_only=accepted errno=0
RESULT plane=107 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
VERDICT downscale_probe: OK 1 plane(s) probed at src 1920x1080, resolution 256/65536
```

Other lines (`DATE`, `MODE`, `PLANE`, `NOTE`, `SKIP`) are ignored.

## Output

```
PLANE 107 h pass=1.0000..8.0000 first_refused=12.0000; v pass=... ; both pass=...
DOWNSCALE PASS
```

`pass=` is the smallest and the largest accepted ratio of that axis,
`first_refused=` the smallest refused ratio, or `none`. The order of the lines
does not matter, because the binary search revisits ratios.

## FAIL

- the log is malformed: a bad `SHRINK`, `RESULT` or `VERDICT` line, an
  accepted line with `errno` other than 0 or a rejected one with `errno=0`, a
  `RESULT` maximum that disagrees with the `SHRINK` lines, a plane without a
  `RESULT` or without all three axes, no `SHRINK` line, no final `VERDICT`
  line (truncated log), or a `VERDICT FAIL` other than the baseline refusal;
- a ratio passes although a smaller ratio was refused on the same plane and
  axis (`NON_MONOTONIC` in the plane line).

A plane that refuses ratio 1 is not a FAIL here: it prints
`pass=none first_refused=1.0000`.
