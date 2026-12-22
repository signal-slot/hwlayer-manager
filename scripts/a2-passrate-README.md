# a2-passrate

`scripts/a2-passrate.sh` judges a directory of A2 (`rotate`) shots twice: under
the old judge, camera-check.py's region mean (the EXPECT with every `"stat"`
key removed), and under the new one, the EXPECT as `scenario-expect.py` writes
it for `rotate` (`"stat": "median"`: the per-channel median of the same 16 x 16
sample grid, same regions, same tolerance). It prints both verdicts per shot and
the pass rate of each judge. It is the tool of the A2 pass-rate board sessions:
take many KVM shots across one A2 hold (`board-scenarios.sh --rows A2`), put
them in one directory and run it. Why the median: `camera-check-README.md`,
"Region statistic", and `scenario-expect-README.md`, "The bar and the median".

POSIX sh; the judging is one `python3 -I` process that loads `camera-check.py`,
so pictures are decoded as camera-check decodes them (Pillow when installed,
else `jpeg_decode.py` for baseline JPEG, and 8-bit PNG and P6 PPM). Each shot
is decoded once and judged twice. Nothing on a board is touched.

## Usage

```
sh scripts/a2-passrate.sh DIR [--expect FILE] [--width W] [--height H]
    [--capture kvm|camera] [--corners x,y,x,y,x,y,x,y] [--palette harness|camera]
sh scripts/a2-passrate.sh --help
```

| argument | meaning |
|---|---|
| `DIR` | the shots: every `*.jpg`, `*.jpeg`, `*.png`, `*.ppm` (also upper case) directly in it, in `LC_ALL=C` name order; other files are ignored |
| `--expect FILE` | the A2 EXPECT to judge with. Without it one is generated the way the wrapper does: `board-regression.sh expect TMP --capture CAPTURE --width W --height H [--corners C] [--palette P]`, file `A2.json` |
| `--width`, `--height` | the mode of the run, default 1920 x 1080 (they set the tolerance through `bar_tolerance()`) |
| `--capture` | `kvm` (default: rotation 0, whole picture) or `camera` (rotation 180, needs `--corners`) |
| `--corners` | the camera's panel corners, as for `board-regression.sh expect` |
| `--palette` | the scene palette of the run, default `harness` (the run's `OUT/palette`) |

An EXPECT given with `--expect` that has no `"stat"` key anywhere (for example
one written before the change) is judged by the mean as the old judge and, as
the new judge, with `"stat": "median"` added to every region; a `note:` line
says so. An EXPECT whose `match` block names a rule other than `distance`
(`--match nearest`) is refused: this tool judges camera-check.py's distance
rule only.

## Output

```
1-record.jpg old 58.1,32.1 FAIL new 21.1,32.2 PASS
2-rerun-1.jpg old 58.6,36.7 FAIL new 21.1,32.2 PASS
3-rerun-2.jpg old 39.3,36.7 PASS new 21.1,32.2 PASS
OLD PASS 1/3
NEW PASS 3/3
```

One line per shot: the file name, then for each judge the RGB distances of the
EXPECT's regions in EXPECT order (for A2: blue bottom plane, red top plane), one
decimal, joined by commas, and its verdict. The example is the three committed
Pi 5 A2 pictures of 2026-12-21 (run of record and `rerun-A2/`, observed
2026-12-21) with the wrapper's kvm 1920 x 1080 EXPECT; `a2-passrate.test.sh`
checks exactly these lines. A shot that cannot be judged prints
`FILE old - ERROR new - ERROR`, its error goes to stderr, and it counts in N but
not as a pass.

| exit | meaning |
|---|---|
| 0 | every shot was judged (whatever the verdicts) |
| 1 | at least one shot could not be judged |
| 2 | usage error, no shot in `DIR`, no or unreadable EXPECT, `board-regression.sh expect` failed |

Scratch files go under `${TMPDIR:-.}` and are removed on exit.

## Test

`sh scripts/a2-passrate.test.sh` (also run by
`sh scripts/run-script-tests.sh a2`): the three Pi 5 pictures with the generated
EXPECT and with `--expect`, an EXPECT without the stat key, a broken shot, and
the usage errors.
