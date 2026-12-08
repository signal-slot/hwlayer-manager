# Armadillo-X2 (i.MX8M Plus): pitch, formats and alpha picture, 2026-11-30

Raw dumps from item x2-measure of plan 478 (SoW §5.3, evidence only; counts
toward none of M1, M2 or M3). Written up in the "Pitch, formats and alpha
picture (2026-11-30)" section of
[`../../imx8mp-x2-board.md`](../../imx8mp-x2-board.md).

- Date: 2026-11-30, 03:08-03:18 UTC (host clock; the times in
  `lcdif-alpha-90s.txt` are host UTC when each line arrived). Every file below
  is observed 2026-11-30.
- Board: Atmark Techno Armadillo-X2, kernel `uname -r` `6.12.105-0-at` (also
  in `display-state-*.txt`). The board was not rebooted during the session
  (same boot id before and after).
- Binary: `scripts/cross-aarch64.sh -p composition-drm --example lcdif_probe
  --example probe --example props` at commit 52dbfb7
  (aarch64-unknown-linux-musl, static). Only `lcdif_probe` was copied to the
  board, with `scripts/x2-display-state.sh` and `scripts/drm-card-select.sh`,
  into one directory under `/tmp`. `probe` and `props` were built but not
  needed and not copied. The probe was not changed.
- Card: selected as `--by-path platform-display-subsystem-card`;
  `drm-card-select.sh` gave the same node for `--by-path
  platform-display-subsystem-card` and for `--driver imx-drm`. The probe
  printed `CARD driver=imx-drm select=by-path`.
- Output: connector 41 (HDMI-A-1), CRTC 37 (LCDIF3), primary plane 35,
  running mode 1920x1080@60, so no run needed a modeset to start.
- Each run was one `lcdif_probe` invocation as root over ssh. All exited 0
  after `VERDICT lcdif_probe: DONE`. Afterwards every deployed file was removed
  with `scripts/x2-board-cleanup.sh` (5 removed, 0 missing) and the directory
  with `rmdir`. Only the two boot-time `.ICE-unix` and `.X11-unix` directories
  were left in `/tmp`, as before.
- Every text file went through `scripts/scrub-kms-dump.py --hostname <board
  name>` (0 replacements in each). The pictures went through
  `scripts/check-photo-metadata.py strip`, and `check` reports them clean.
- `services-before.txt` was cut down to its useful lines: the raw record had a
  `ps` grep that only matched three kernel threads (`rcu_exp_*`,
  `kworker/R-ext4-`). That section was dropped, and the after record does not
  have it.

| File | Command or source | What it shows |
| --- | --- | --- |
| [`lcdif-testonly-formats.txt`](lcdif-testonly-formats.txt) | `lcdif_probe --by-path platform-display-subsystem-card testonly-formats` | TEST_ONLY (with ALLOW_MODESET) of a full-screen buffer in each of the seven formats, ADDFB2 without the modifier flag |
| [`lcdif-pitch.txt`](lcdif-pitch.txt) | `lcdif_probe ... pitch` (default `--pad-pixels 64`) | base pitch 7680, wide pitch 7936: TEST_ONLY and real, each with and without ALLOW_MODESET |
| [`lcdif-alpha-40s.txt`](lcdif-alpha-40s.txt) | `lcdif_probe ... alpha --seconds 40` | the first alpha run. Its KVM frames are not kept (see below) |
| [`lcdif-alpha-90s.txt`](lcdif-alpha-90s.txt) | `lcdif_probe ... alpha --seconds 90`, each line prefixed with the host UTC time | the alpha run that the pictures belong to |
| [`alpha-xr24.jpg`](alpha-xr24.jpg), [`alpha-ar24.jpg`](alpha-ar24.jpg), [`alpha-ab24.jpg`](alpha-ab24.jpg) | NanoKVM HDMI frames taken about 45-65 s into the XR24, AR24 and AB24 holds of the 90 s run | the picture of each phase |
| [`alpha-ignored.json`](alpha-ignored.json), [`alpha-vs-black.json`](alpha-vs-black.json) | written for this session, before the frames were judged | hypothesis A: alpha ignored, all quadrants #ff8000. Hypothesis B: blended over black, quadrants = alpha/255 × #ff8000 |
| `alpha-<fmt>-verdict-<hypothesis>.txt` (6 files) | `python3 scripts/camera-check.py alpha-<fmt>.jpg alpha-<hypothesis>.json` | per-quadrant colour, distance and VERDICT |
| [`display-state-before.txt`](display-state-before.txt), [`display-state-after.txt`](display-state-after.txt), [`display-state-compare.txt`](display-state-compare.txt) | `x2-display-state.sh snapshot` before the first run and after the last, then `compare` | `SAME` |
| [`services-before.txt`](services-before.txt), [`services-after.txt`](services-after.txt) | a read-only shell loop: processes with a `/dev/dri/*` fd, `rc-status default`, `podman ps -a`, connector status | no DRI holder, the same 10 services, both containers `Exited`, HDMI-A-1 connected, LVDS-1 disconnected. The only difference is the supervise time of `armadillo-twin-agentd` (its uptime; restart count `(0)` in both) |

## KVM capture caveat

The NanoKVM MCP screenshot returned the frame from the previous request, not
the current one. In the 40 s run, the first screenshot in the XR24 hold still
showed the console. After `RESTORE ok`, the first call still showed the
pattern and the next call showed the console. 60 s into the XR24 hold of the
90 s run, one call showed the console and the call right after it showed the
pattern. In the 40 s run only one call was made per AB24 phase, after one
call in the AR24 phase, so the frame taken as "AB24" was really the AR24
picture. For the 90 s run, two screenshots
were taken back to back late in each hold, and the second one was kept. This
is why only the 90 s frames are here (observed 2026-11-30). The 40 s run
printed the same `RESULT` lines.
