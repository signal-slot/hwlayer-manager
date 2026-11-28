# am62p-camera-batch

Runs `camera-check.py` on the eight AM62P scene photographs and writes the
verdict files that `am62p-photo-manifest.py` reads. POSIX sh; runs python with
`-I`; reads the photographs only (never modifies or copies them); no camera or
board access.

```
sh scripts/am62p-camera-batch.sh --photos DIR --out DIR --width W --height H [expect options]
```

- Photos: `sceneN.jpg`, `.jpeg` or `.png` (N = 1..8) in `--photos`. (Without
  Pillow, `camera-check.py` reads only PNG and PPM content.)
- Extra options (`--tolerance`, `--rotation`, `--panel`, `--corners` ...) go to
  `am62p-scenes.py expect`; `--scene` is set by the script.
- Per scene it writes `OUT/expect-N.json` and `OUT/verdicts/sceneN.txt` (stdout
  of `camera-check.py`; stderr goes to `sceneN.err`). Missing photo: no files.
- Output: `CAMERA N PASS|FAIL|MISSING` per scene, then
  `CAMERA SUMMARY pass=P fail=F missing=M of 8`.
- If `camera-check.py` fails with an input error (no `VERDICT` line) the scene
  prints FAIL, and the manifest tool counts it as missing.

Exit status: 0 all eight passed; 1 otherwise; 2 usage error (also a failing
`expect`, e.g. a bad option value).

Then:
`python3 -I scripts/am62p-photo-manifest.py --photos DIR --verdicts OUT/verdicts`.

Test: `sh scripts/am62p-camera-batch.test.sh` (synthetic pictures only).
