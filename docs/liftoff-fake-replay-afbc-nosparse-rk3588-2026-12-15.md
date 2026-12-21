# Fake replay of the NanoPC-T6 frame file with the non-SPARSE AFBC composition modifier, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Status: **host fake-model results only**. Tag for every figure on this page: **observed (host fake driver, 2026-12-15)** = a line the fake libliftoff driver (or the host build of the layout arithmetic) printed in this replay. It is the fake model's answer, not a board prediction and not a board observation. No hardware claim; nothing is claimed for M1, M2 or M3. Portability evidence only.

Raw files: `docs/liftoff-fake-replay-afbc-nosparse-rk3588-2026-12-15/` (`commands.sh` holds the exact commands; `frames/comp-nosparse.xcheck` the input copy; `comp-nosparse/` the `liftoff-crosscheck run` output; `driver-accept-all/` the driver's own output; `layout/` the layout arithmetic).

## 1. What was run

- Same procedure as `docs/liftoff-fake-replay-afbc-comp-2026-12-15.md` (the 0x…41 replay), with one change: the composition modifier is `0x0800000000000001` (Arm AFBC 16x16, **no SPARSE bit**) instead of `0x0800000000000041`.
- Input copy made by `scripts/liftoff-frame-variant.sh --comp --comp-modifier 0x0800000000000001` from `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck` (35 frames). Against the 0x…41 copy `comp-afbc.xcheck` it differs in two lines only: the modifier value and the variant comment line (`diff`, observed host 2026-12-15).
- Build (observed host 2026-12-15): tip `fb52f959`; fake driver by `tools/liftoff-crosscheck/build-liftoff.sh` (libliftoff `c4226a7`, libdrm 2.4.124 headers via `scripts/prepare-libdrm.sh`, fake libdrm); `liftoff-crosscheck` release build from the same tip. The image had no `meson`; it was installed with `pip` into a venv in the dependency cache (`$CONNECTED_DEPS_DIR/meson-venv`), the same way the 0x…41 page's `commands.sh` expects. `ninja` was present. This is a note on the image, not a failure.
- Two replays: `liftoff-crosscheck run <copy> --driver <driver>` (structural and full), and `<driver> --accept-all <copy>` (the table below comes from this; the `run` summary has no `comp=` field). Both exited 0 and gave 35 frames / 35 `result` lines (observed host fake).
- The driver path in `run.out` is replaced by a placeholder.

## 2. `run` classes (observed host fake driver, 2026-12-15)

| Copy | both-accept | both-reject | core-only | liftoff-only |
| --- | --- | --- | --- | --- |
| comp+AFBC 0x…01 (this page) | 27 | 6 | 2 | 0 |
| comp+AFBC 0x…41 (earlier page) | 27 | 6 | 2 | 0 |

Structural and full give the same counts. Apart from the input path and the driver line, `run.out` equals the 0x…41 `run.out` line for line (`diff`, observed host 2026-12-15).

## 3. Per-frame `comp=` and `placed=` (driver `--accept-all`, observed host fake driver, 2026-12-15)

`placed` = placed layers / layers; `comp=` = plane of the composition layer (`-` = on no plane). Frame numbers count from 1 in file order. The 0x…41 column is from `docs/liftoff-fake-replay-afbc-comp-2026-12-15/driver-accept-all/comp-afbc.out`.

| # | frame | placed (0x…01) | comp= (0x…01) | placed (0x…41) | comp= (0x…41) |
|---|---|---|---|---|---|
| 1 | two-planes | 2/2 | - | 2/2 | - |
| 2 | rotate | 2/2 | - | 2/2 | - |
| 3 | move-0 | 2/2 | - | 2/2 | - |
| 4 | move-900 | 2/2 | - | 2/2 | - |
| 5 | move-1800 | 2/2 | - | 2/2 | - |
| 6 | move-2700 | 2/2 | - | 2/2 | - |
| 7 | a-over-b | 2/2 | - | 2/2 | - |
| 8 | b-over-a | 2/2 | - | 2/2 | - |
| 9 | alpha-plane | 2/2 | - | 2/2 | - |
| 10 | alpha-pixel | 2/2 | - | 2/2 | - |
| 11 | combo-1-layer-full | 1/1 | - | 1/1 | - |
| 12 | combo-2-layers | 2/2 | - | 2/2 | - |
| 13 | combo-3-layers | 3/3 | - | 3/3 | - |
| 14 | combo-4-layers | 4/4 | - | 4/4 | - |
| 15 | combo-5-layers | 4/5 | 33 | 4/5 | 33 |
| 16 | combo-6-layers | 4/6 | 33 | 4/6 | 33 |
| 17 | combo-7-layers | 4/7 | 33 | 4/7 | 33 |
| 18 | combo-1-layer-partial | 1/1 | - | 1/1 | - |
| 19 | combo-plane-alpha-50 | 2/2 | - | 2/2 | - |
| 20 | combo-argb-opaque | 2/2 | - | 2/2 | - |
| 21 | combo-blend-premultiplied | 2/2 | - | 2/2 | - |
| 22 | combo-blend-coverage | 2/2 | - | 2/2 | - |
| 23 | combo-upscale-2x | 2/2 | - | 2/2 | - |
| 24 | combo-downscale-2x | 2/2 | - | 2/2 | - |
| 25 | combo-rotate-90 | 0/2 | 33 | 0/2 | 33 |
| 26 | combo-off-screen | 2/2 | - | 2/2 | - |
| 27 | combo-partly-off-screen | 2/2 | - | 2/2 | - |
| 28 | combo-nv12 | 2/2 | - | 2/2 | - |
| 29 | combo-nv12-upscale-2x | 2/2 | - | 2/2 | - |
| 30 | combo-unsupported-format-HWLX | 0/2 | 33 | 0/2 | 33 |
| 31 | zpos-distinct-3 | 3/3 | - | 3/3 | - |
| 32 | zpos-inverted-3 | 3/3 | - | 3/3 | - |
| 33 | zpos-sparse-3 | 3/3 | - | 3/3 | - |
| 34 | zpos-bg-on-top-2 | 2/2 | - | 2/2 | - |
| 35 | combo-8-layers-beyond-planes | 4/8 | 33 | 4/8 | 33 |

## 4. Reading

All of this is the fake model's answer (observed host fake driver, 2026-12-15), not a board prediction.

- The 35 `result` lines of the 0x…01 replay are identical to those of the 0x…41 replay: the two `driver-accept-all` outputs are byte-identical (`diff` empty, observed host 2026-12-15). So no frame has a different `comp=` or `placed=` between the two modifiers.
- Result for 0x…01: `comp=33` in 6 frames (15, 16, 17, 25, 30, 35), `comp=-` in the other 29. `placed` is 4/5, 4/6, 4/7, 4/8 in frames 15, 16, 17, 35 and 0/2 in frames 25 and 30. Compared with the linear `comp` copy of the earlier page, these are the same changes as for 0x…41 (linear composition buffer: `comp=-` everywhere and `placed` 0/n in frames 15-17 and 35).
- Cause of the identity, read from the topology in the input file (the `format XR24` lines of primary 33, read from source): the fixture lists XR24 on plane 33 with both `0x800000000000001` and `0x800000000000041`, and the fake model checks only `IN_FORMATS` membership of the modifier. It has no SPARSE-specific behaviour. The fixture cuts each Cluster list at 32 pairs (a note in the fixture header), so the result says nothing about the kernel's full list of nine entries.
- Not shown: whether the board's VOP2 accepts the 0x…01 buffer, the real buffer layout, or apply time. Those are board questions; this replay does not predict them.

## 5. Buffer size, `--composition-layout 1920x1080` (observed host, 2026-12-15)

The board's first mode on HDMI-A-1 is 1920x1080 (observed on the board 2026-12-14, `docs/liftoff-board-nanopc-t6-2026-12-14-b.md`; cited, not measured here). The layout arithmetic is `liftoff-real-driver --composition-layout WxH MODIFIER` from a host build (`build-liftoff-aarch64.sh --host`, gcc; no device, no file). Output in `layout/layout-1920x1080.out`:

| Modifier | aligned | n (blocks) | afbc_size (bytes) | pitch | dumb buffer |
|---|---|---|---|---|---|
| 0x0800000000000041 (SPARSE) | 1920x1088 | 8160 | 8486400 | 7680 | 1920x1105 |
| 0x0800000000000001 (no SPARSE) | 1920x1088 | 8160 | 8486400 | 7680 | 1920x1105 |

The two are identical: the buffer size does not depend on SPARSE (observed host; this matches the design page `docs/liftoff-afbc-composition-buffer-design.md`, which says SPARSE does not change `afbc_size`, read from source). Both exited 0.

## 6. `liftoff-real-compare.py`, lint and limits

- `scripts/liftoff-real-compare.py` does **not apply**: it compares two `liftoff-crosscheck real` result files from a device (liftoff vs advise plane per frame). This replay has no `real` output and no advise step. The comparison with the 0x…41 replay above is a plain `diff`.
- `scripts/liftoff-report-lint.sh` is for `docs/liftoff-board-*.md` pages; this is a fake-replay page. It also accepts this page: `scripts/liftoff-report-lint.sh` on it exits 0 (observed host 2026-12-15).
- Fake model, `--accept-all` responder; `placed=` counts are the model's. Not a board's classes. Untouched: `driver.c`, `fake_drm.c`, the scripts, the leads status page and `docs/open-issues.md`.
