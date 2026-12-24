# precompose-bench on the i.MX 8M Nano EVK Cortex-A53, observed 2026-12-24

`drm-harness precompose-bench --soc fsl,imx8mn` on the NXP i.MX 8M Nano EVK: the CPU blend time per frame and per
covered pixel of [`precomposition-design.md`](precomposition-design.md) §9, as the second Cortex-A53 data point. The
first is the i.MX 8M Plus (Armadillo-X2) of
[`board-regression-armadillo-x2-precompose-2026-12-24.md`](board-regression-armadillo-x2-precompose-2026-12-24.md)
([`bench-summary.md`](board-regression/armadillo-x2-precompose-2026-12-24/bench-summary.md)). Plan #491, item
`precompose-bench`. The LCDIF is not DMA-coherent, so the `blend+sync` path is the one to quote. Same cases as the X2
(four overlay sizes, three kinds, both paths), so the two can be compared.

Tags: **observed 2026-12-24** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, UART path, machine and boot ids) are not
written here.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `2f60b1b4e3e2` (tip of `main` this item started from) | observed 2026-12-24 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, with `CARGO_PROFILE_RELEASE_OPT_LEVEL=z`, `_LTO=true`, `_CODEGEN_UNITS=1`, `_STRIP=symbols` in the environment to shorten the transfer (no repository file changed); 1249096 bytes, sha256 `823ca178…2f27c`, equal on host and board ([`binaries.sha256`](precompose-bench-imx8m-nano-evk-2026-12-24/binaries.sha256)) | observed 2026-12-24 |
| Transfer | The board has no ssh, and 520 kB of xz did not fit through the console tool calls. The console was used to drive the board; the xz file (`h.xz`, sha256 `df681ec1…ec21`) and `display-guard.sh` (sha256 `1c56835a…e518`) were fetched by `curl` on the board through a temporary HTTPS tunnel to a web server on the build host that served only those two files, closed after the second download. sha256 equal on both sides. The bench output (26 lines) came back over the console and was rebuilt on the host, sha256 `85f621fc…059f6` equal to the board's | observed 2026-12-24 |
| Board / kernel | NXP i.MX8MNano EVK, NXP i.MX Distro with Wayland and XWayland `6.18-wrynose`, kernel `6.18.20-2.0.0-gb096ce610e95`; devicetree compatible `fsl,imx8mn-evk fsl,imx8mn`; 4 CPUs; not rebooted by this session | observed 2026-12-24 |
| Command | `./drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mn > bench.log` (defaults: output 1920x1080 from the connected connector, 100 timed iterations per case, sizes 64x64, 256x256, 1920x120, 1920x1080, both paths) | observed 2026-12-24 |
| Run | board time 23:29:07 to 23:36:24 UTC (7 min 17 s), exit 0, stderr empty | observed 2026-12-24 |
| Board `date -u` | `Thu Dec 24 23:28:59 UTC 2026` before; `23:36:45 UTC` after the restore | observed 2026-12-24 |
| Display service | `display-guard.sh stop` at about 23:29: `DISPLAY-GUARD stopped weston.service` (exit 0; `weston.socket` stayed active). Restore at about 23:36: `DISPLAY-GUARD restored weston.service active`, `restore-exit=0`, `systemctl is-active weston.service` printed `active` ([`guard-stop.txt`](precompose-bench-imx8m-nano-evk-2026-12-24/guard-stop.txt), [`guard-restore.txt`](precompose-bench-imx8m-nano-evk-2026-12-24/guard-restore.txt)). The bench needs no DRM master; weston was stopped so that it did not load the CPU during the timing | observed 2026-12-24 |
| cpufreq governor | `ondemand` (cpu0 policy; not changed); available 1200000, 1400000, 1500000 kHz | observed 2026-12-24 |
| Frequency before | 1400000 kHz (`scaling_cur_freq` and `cpuinfo_cur_freq`) | observed 2026-12-24 |
| Frequency during | cpu0 `scaling_cur_freq` sampled every 0.5 s: 860 of 860 samples at 1500000 kHz; 1500000 kHz after | observed 2026-12-24 |
| Temperature, load | not recorded | not measured |

No package installed, no module loaded, no reboot, no power cycle, no boot-chain, kernel command-line, DRM or cpufreq
setting changed. The board's `/tmp` was cleaned of every file the session put there. — observed 2026-12-24.

## Results

Table 1: blend time on the i.MX8M Nano A53 at 1.5 GHz, observed 2026-12-24 (header `date=2026-12-24T23:29:07Z`,
`soc=fsl,imx8mn`, output 1920x1080, format XR24, 100 iterations per case). Median of 100 blends; ns per covered pixel is
`ns_median / covered`. The `blend+sync` columns are the ones to quote for the LCDIF. Raw lines:
[`bench.log`](precompose-bench-imx8m-nano-evk-2026-12-24/bench.log); the full table with min-max per case, from
`python3 -I scripts/precompose-bench-summary.py bench.log` (exit 0, `Verdict: OK, 24 cases parsed`):
[`bench-summary.md`](precompose-bench-imx8m-nano-evk-2026-12-24/bench-summary.md).

| overlay | kind | covered pixels | blend+sync, median frame time (ms) | blend+sync, ns per covered pixel | blend only, median frame time (ms) | blend only, ns per covered pixel |
| --- | --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 4096 | 1.251 | 305.5 | 1.583 (see note) | 386.5 |
| 64x64 | premul100 | 4096 | 1.309 | 319.6 | 1.305 | 318.5 |
| 64x64 | premul25 | 1024 | 0.667 | 651.7 | 0.665 | 649.1 |
| 256x256 | opaque | 65536 | 19.930 | 304.1 | 19.928 | 304.1 |
| 256x256 | premul100 | 65536 | 20.811 | 317.6 | 20.799 | 317.4 |
| 256x256 | premul25 | 16384 | 10.752 | 656.2 | 10.754 | 656.4 |
| 1920x120 | opaque | 230400 | 83.853 | 363.9 | 83.836 | 363.9 |
| 1920x120 | premul100 | 230400 | 87.235 | 378.6 | 87.214 | 378.5 |
| 1920x120 | premul25 | 57600 | 41.291 | 716.9 | 41.266 | 716.4 |
| 1920x1080 | opaque | 2073600 | 755.970 | 364.6 | 755.833 | 364.5 |
| 1920x1080 | premul100 | 2073600 | 786.436 | 379.3 | 786.570 | 379.3 |
| 1920x1080 | premul25 | 518400 | 372.280 | 718.1 | 372.299 | 718.2 |

The 1920x1080 `blend+sync` line, verbatim:

```
BENCH case=1920x1080-opaque-blend+sync dst=1920x1080 src=1920x1080 covered=2073600 path=blend+sync ns_min=755073626 ns_median=755970340 ns_max=757920091
BENCH case=1920x1080-premul100-blend+sync dst=1920x1080 src=1920x1080 covered=2073600 path=blend+sync ns_min=785525972 ns_median=786435748 ns_max=788577761
BENCH case=1920x1080-premul25-blend+sync dst=1920x1080 src=1920x1080 covered=518400 path=blend+sync ns_min=371366607 ns_median=372280261 ns_max=373349866
```

What the numbers say (all observed 2026-12-24, one run):

- **About 364 ns per covered pixel for an opaque 1920-wide copy, 379 ns for a translucent blend; 304 and 318 ns for the
  64x64 and 256x256 overlays.** The per-pixel cost is flat within each group, and steps up by about 20 % between 256x256
  (65536 px) and 1920x120 (230400 px). The cause of the step is not measured (a cache-size effect is a guess, inferred).
- **The sync brackets cost nothing measurable:** `blend` and `blend+sync` differ by under 0.2 % in every case except
  one (below). The min-max spread is within about 1-2 % for the large cases.
- **Note on 64x64-opaque-blend:** this is the first case of the run; its median (1.583 ms) is 27 % above its
  `blend+sync` twin (1.251 ms) and its max is 5.68 ms, against 1.33 ms for the twin. That one cell is read as a
  warm-up artefact of the first case, not as a cost of the `blend` path (inferred; not repeated).
- **`premul25` costs about 2 times more per covered pixel** than `premul100` (718 against 379 ns), while its frame time is
  about 47 % of `premul100`'s for 25 % of the pixels: the coverage map is walked over the whole source on every blend
  (as on the X2; see its page). — observed (numbers), inferred (cause).
- **Frame budget.** One frame period of 1920x1080 at 60 Hz is 16.7 ms. At these costs a blend fits only for an overlay
  of up to about 50000 covered pixels (64x64 takes 1.3 ms; 256x256 takes 19.9 ms and does not). The full-screen blend
  takes 0.76 s. — inferred from Table 1.
- **Cycles.** 364 ns at 1.5 GHz is about 550 cycles per pixel for the opaque 1920x1080 case (computed from the table).

## Comparison with the i.MX8M Plus (X2)

Inferred comparison only: two boards, one run each, same source tree family but separate builds and sessions,
different clock (X2 1.6 GHz, sampled; this board 1.5 GHz, sampled), both `ondemand`. The X2 figures are from its
[`bench-summary.md`](board-regression/armadillo-x2-precompose-2026-12-24/bench-summary.md) (`soc fsl,imx8mp`).

| overlay | kind | Nano blend+sync ns/px | X2 blend+sync ns/px | Nano / X2 |
| --- | --- | --- | --- | --- |
| 64x64 | opaque | 305.5 | 236.6 | 1.29 |
| 64x64 | premul100 | 319.6 | 246.0 | 1.30 |
| 64x64 | premul25 | 651.7 | 568.5 | 1.15 |
| 256x256 | opaque | 304.1 | 235.7 | 1.29 |
| 256x256 | premul100 | 317.6 | 244.5 | 1.30 |
| 256x256 | premul25 | 656.2 | 565.2 | 1.16 |
| 1920x120 | opaque | 363.9 | 235.2 | 1.55 |
| 1920x120 | premul100 | 378.6 | 244.3 | 1.55 |
| 1920x120 | premul25 | 716.9 | 564.3 | 1.27 |
| 1920x1080 | opaque | 364.6 | 237.0 | 1.54 |
| 1920x1080 | premul100 | 379.3 | 246.1 | 1.54 |
| 1920x1080 | premul25 | 718.1 | 567.0 | 1.27 |

- The Nano is 1.15-1.55 times slower per covered pixel; the full-screen opaque blend takes 756 ms against 491 ms. The
  clock ratio (1.5/1.6 GHz) explains about 7 % of that. The rest, and the extra step above 256x256 that the X2 does not
  show (its cost is flat at 236 ns from 64x64 to full screen), are not explained by this run. (inferred)
- The shape is the same on both: sync costs nothing measurable, translucent costs about 4 % more than opaque, `premul25`
  costs about twice as much per covered pixel. (inferred from two runs)
- Why the Nano is slower (memory path, buffer mapping) was not investigated: no cached-buffer comparison, counter or
  memory-frequency reading was made. Not measured.
- The X2 page reads from source that its LCDIF dumb buffers are mapped non-cacheable and that therefore the sync is
  free. This board uses the same `imx-drm`/LCDIF driver family; that its mapping is the same was not read from source
  for the Nano in this session (inferred only).
- With two boards and one run each, no spread between runs is known.

## Portability evidence only

This run is SoW §5.3 / §10 portability evidence. It is a timing of a CPU blend on dumb buffers, not a display result:
nothing was committed, nothing was shown, and the bench needs no DRM master. It never counts toward M1, M2 or M3; no row
of this page satisfies an acceptance condition of those milestones.

## Open

- The page does not run A1-A6 `--precompose` or the fence rows (other items of plan #491).
- `precomposition-design.md` §9 can link this page as the second Cortex-A53 point (plan #487 owns that file).
- Not measured here: a repeat run (variance), the governor pinned at `performance`, temperature, a cached-buffer
  comparison, and the step above 256x256.

## Files

[`precompose-bench-imx8m-nano-evk-2026-12-24/`](precompose-bench-imx8m-nano-evk-2026-12-24/): `bench.log` (the raw
`PRECOMPOSE-BENCH v1` lines), `bench-summary.md`, `binaries.sha256`, `env-before.txt`, `freq-samples-count.txt`,
`guard-stop.txt`, `guard-restore.txt`.
