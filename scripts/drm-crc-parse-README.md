# drm-crc-parse

Host helper that parses and compares captures of the DRM debugfs file
`/sys/kernel/debug/dri/N/crtc-M/crc/data` (see
`docs/stm32mp257-ltdc-crc-source.md`). Python 3, standard library only, no
network, no board access.

**No hardware claims.** The tool only reads text you give it. CRC values depend
on the hardware, the CRC source and the picture; this tool never predicts them,
and the test fixtures use invented numbers. Any "expected" tuple must come from
an earlier capture on the same board and CRC source (an observation), never
from the host.

## Input

One line per frame: a frame counter, then one or more hexadecimal CRC words
(`0x` prefix optional). Skipped, and counted in the report: lines whose counter
is unknown (`XXXXXXXX`) and malformed lines (no CRC word, non-hex word).

## Use

```
drm-crc-parse.py show CAPTURE [--settle N] [--json]
drm-crc-parse.py compare CAPTURE_A CAPTURE_B [--settle N] [--json]
drm-crc-parse.py compare CAPTURE --expect EXPECT.json [--settle N] [--json]
```

The first `N` valid frames (`--settle`, default 2) are dropped. The rest must
all carry one tuple: that is the stable tuple. If it changes, the capture is
`UNSTABLE`. No frame left after settling is an input error.

`EXPECT.json`: a list of words, `{"crc": [...]}`, `{"tuples": [[...], ...]}`
or a list of lists. Words are hex strings or integers. The capture matches if
its stable tuple equals any listed tuple (a different word count differs).

## Verdicts and exit status

| Output | Exit |
|---|---|
| `CRC: MATCH` | 0 |
| `CRC: DIFFER` | 1 |
| input or usage error | 2 |
| `CRC: UNSTABLE` (either side) | 3 |

`show` prints `TUPLE: ...` and exits 0, or prints `TUPLE: UNSTABLE` and exits 3.

## Test

`bash scripts/drm-crc-parse.test.sh` writes synthetic fixtures to a directory
under `$TMPDIR` and runs offline.
