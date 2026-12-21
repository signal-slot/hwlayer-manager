# libliftoff board timing: Forlinx OK3572-C (RK3572), `liftoff-modeset on`, 2026-12-18

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is the OK3572-C session of [`liftoff-board-timing-method.md`](liftoff-board-timing-method.md). It gives the first repeated libliftoff `apply` timing for the RK3572 (earlier pages had one `apply_ns` sample per frame): the per-frame median and spread over 50 repeated applies (`liftoff-apply-repeat 50`, `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md` "Apply-repeat opt-in"), beside the Rust `advise` and `Engine::plan+validate` medians over 100 iterations. There were 5 runs with the governor as found (block A, `schedutil`) and 5 runs pinned to `performance` (block B). All of them were in one boot and one Weston stop window.

**All of these are TEST_ONLY modeset applies, not applies on an active CRTC.** Weston was stopped for the runs, so both CRTCs were off. On every answered frame (34 of 35, in all 10 runs), `driver_real` built a `TEST_ONLY | ALLOW_MODESET` request with the `liftoff-modeset on` CRTC/mode/ACTIVE properties for CRTC 94 (HDMI-A-1, 1920x1080). Each first apply and each repeat therefore includes the modeset properties. No frame in this session was applied on an active CRTC. Nothing was committed to the display.

The page describes one device, one kernel and one boot. It is portability evidence only, outside milestones M1-M3, and makes no M1, M2 or M3 claim. **No cross-board speed claim and no advantage claim are made**: libliftoff `apply` and the Rust medians are different quantities (method §1). They are shown side by side and never turned into a ratio, and no figure is set against another board.

Raw files: `liftoff-board-timing-ok3572-c-2026-12-18/`. Tags: **observed (ok3572-c, 2026-12-18)** means seen on the board in this session (board `date -u` or the runner's host UTC, 19:37Z to 19:42Z). **read from source** means taken from a repository file. **inferred** marks a conclusion. **not measured** is used as written.

## 1. Setup (observed (ok3572-c, 2026-12-18))

| Item | Value |
| --- | --- |
| Board | Forlinx OK3572-C (FET3572-C SoM, Rockchip RK3572), factory Buildroot image (no systemd), the same unit as the 2026-12-13/14/15 pages |
| Kernel | `Linux 6.12.58 aarch64`; DRM `rockchip` 4.0.0 on `/dev/dri/card0`; blend enum `opaque=2 premul=0 coverage=1` (`driver.err`) |
| Boot | uptime 219148.52 s at the start and 219310.07 s after the runs, so one boot (`conditions-before.txt`, `conditions-after.txt`; `boot_id` the same in both) |
| Binaries | built from repository commit `f709465a9b10` (it contains `liftoff-apply-repeat` and `liftoff-modeset`). `driver_real` from `tools/liftoff-crosscheck/build-liftoff-aarch64.sh` (cross, static aarch64, libliftoff `c4226a7`, libdrm `2.4.123`, clang 18.1.3). `liftoff-crosscheck` from `scripts/cross-aarch64.sh` (musl, release, static). sha256 and toolchain in `binaries.sha256.txt` |
| Frame file | `frames/ok3572-c-rk3572-modeset-repeat50.xcheck`, made with `scripts/liftoff-frame-variant.sh --modeset --apply-repeat 50` from `tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck` (35 frames, `origin observed 2026-12-13`, unchanged). `diff` against the committed file: only the comment line and the two directive lines after `origin` |
| Runner | `scripts/liftoff-board-run.sh --device /dev/dri/card0 --iterations 100`, root login, no `BOARD_SUDO`, no `--display-unit`, default `--timeout-ns`. Weston was stopped and restored around all 10 runs with `scripts/display-guard.sh`, as in the runbook §2. The dry run printed `dry-run exit 0` (`dry-run.txt`) |
| `real` header | the same `options:` scaling line, `device-outputs: 94,141` and `device-planes: 59,106,149,167,184,203,77,124` as on 2026-12-15 (every `result.txt`) |
| Runs | block A: `A-01` to `A-05` (19:37:51Z-19:39:04Z); block B: `B-01` to `B-05` (19:39:10Z-19:40:18Z), host UTC (`session-log.txt`) |

## 2. Weston and CRTC state (observed (ok3572-c, 2026-12-18))

- **Weston as found: running.** It was not started at boot. The probe (19:32Z) and `conditions-before.txt` (19:37:45Z) show `/usr/bin/weston` (ppid 1) with `tee /var/log/weston.log`, `weston-keyboard` and `weston-desktop-shell`. Weston's start offset is 11453081 ticks after boot, about 114531 s (**inferred**: `CLK_TCK` 100, as `getconf` is absent). Uptime at the start was 219148 s, so Weston was restarted about 31.8 h after boot, which matches an earlier `S49weston start`. CRTC 94 (`video_port0`) and CRTC 141 (`video_port1`) were `enable=1 active=1`. `DSI-1` 1024x600 and `HDMI-A-1` 1920x1080 were connected and enabled. `Writeback-1` was connected and disabled.
- **Stop** (`display-stop.txt`): `detect` printed `init.d/S49weston`, then `DISPLAY-GUARD stopped init.d/S49weston` (19:37:47Z) and `weston: not running`. With Weston stopped, both CRTCs were `enable=0 active=0` and all connectors were `disabled` (`drm-state-while-stopped.txt`). They were still off after block A (`drm-state-after-block-a.txt`) and after block B (`drm-state-after-runs.txt`, 19:40:22Z), so the `TEST_ONLY` modeset applies (34 frames x 51 applies per run) changed no state.
- **Which frames went through the modeset.** Each of the 10 runs has 34 stderr lines `frame N: TEST_ONLY modeset of CRTC 94 to connector 230 mode 1920x1080 (1920x1080)`, for frames 0-28 and 30-34 (`<run>/driver.err`). Frame 29 is `skipped:unsupported-format` before the CRTC check, as on 2026-12-13/14/15. No `apply repeat ... of 50` failure line appears in any `driver.err`, and `apply_n=50` holds on all 34 frames of every run.
- **Weston after: running again, restored.** `DISPLAY-GUARD restored init.d/S49weston active` (19:40:22Z, `restore exit 0`, new `pidof weston` 17317, ppid 1, with `tee`, `weston-keyboard` and `weston-desktop-shell`; `display-restore.txt`, `conditions-after.txt`). CRTCs 94 and 141 are `enable=1 active=1` again and the connectors are connected and enabled as before. The KVM showed Weston's desktop background on HDMI after the restore. Weston was started by the same `S49weston start` path as in the found state (ppid 1, `tee` pipeline). Only the process ids and the start time differ, which a restart always changes. Weston ended as found: running.
- `diff conditions-before.txt conditions-after.txt` shows only date, uptime, load, one `cur` frequency, Weston's process ids and start ticks, the framebuffer id on planes 59 and 106 (Weston's new buffers), the dmesg count, and the guard directory, which existed during the session and was removed after it (`guard dirs in /tmp: 0`; `/tmp` holds the same 5 entries as before). `lsmod` is unchanged.
- Kernel log: the ring buffer wrapped during the session (2339 lines before, 2240 after; the first line after is at 219270.9 s). So the per-run kernel lines cannot be counted the way they were on 2026-12-15. `dmesg-session.txt` holds the message counts of the ring after the runs: 1918 `Invalid source: WxH. max input: 256x256 at Cursor0`, 156 `Cursor0 is invisible`, 153 `Esmart0-win0 is invisible`, and the 13 lines of the Weston restart. These are the L-c lines of 2026-12-15, now repeated by the 50 applies per frame.

## 3. CPU governor (observed (ok3572-c, 2026-12-18))

Three cpufreq policies: policy0 (cpus 0-3), policy4 (cpus 4-5), policy6 (cpus 6-7). Sources: `governor-before.txt` and `governor-after.txt` (`scripts/cpu-governor-pin.sh record`), `clock-*.txt` and `<run>/clock-after-run.txt` (`scripts/cpu-clock-context.sh`), `pin-run-start.txt`, `pin-run.txt`, `gov.state.txt`.

- **Governor before (as found):** `schedutil` on all three; min/max policy0 408000/2112000 kHz, policy4 1608000/2112000 kHz, policy6 408000/2208000 kHz. `cur_freq` before block A: 2112000, 1608000, 1200000 kHz.
- **Block A:** not changed; `schedutil` in every `clock-after-run.txt`.
- **Pinned (block B):** `sh cpu-governor-pin.sh run --governor performance --state <dir>/gov.state -- <wait loop>`, started on the board in the background before block B and ended after it. It printed `PIN ok policy0=performance`, `PIN ok policy4=performance` and `PIN ok policy6=performance`. `cur_freq` was 2112000, 2112000, 2208000 kHz at the start, after every B run, and at the end.
- **Governor after (restored):** `schedutil` on all three, with min/max equal to the found values (`governor-after.txt`, `governor-after-fix.txt`).
- **The RESTORE line was not `RESTORE ok`.** The pin run printed `RESTORE FAIL policy4 min_freq` (19:40:21Z, `pin-run.txt`). The governor and every max frequency were restored. The failure is in policy4's `scaling_min_freq`, which this board changes on its own: before any write it read 1608000 at 19:32Z and 19:37Z, 1416000 at 19:39:05Z when `pin` saved the state (`gov.state.txt`: `policy4|schedutil|1416000|2112000`), and after the session it alternated between 1608000 and 1416000 every few seconds (`governor-policy4-min-fix.txt`). `restore` read 1608000, which differs from the saved 1416000, so it wrote 1416000 and read back the other value. No init script on the image writes `scaling_min_freq` (grep of `/etc` and the binary directories). policy4's `time_in_state` since boot shows almost no time below 1416000 kHz. So another kernel constraint holds the effective minimum (**inferred**: a Rockchip driver frequency constraint; the source was not identified).
- **Correction made by hand (observed (ok3572-c, 2026-12-18), 19:42:26Z):** `restore` had left a user request of 1416000 kHz on policy4's minimum, which this session put there. It was reset to 408000 (`cpuinfo_min_freq`, the kernel default; no script on the image sets it). Afterwards the effective minimum alternated between 1608000 and 1416000 again, with `schedutil` and `cur_freq` 1608000 (`governor-policy4-min-fix.txt`), the same behaviour as before the session. The final `record` (`governor-after-fix.txt`) gives `schedutil` on all three policies and the found min/max values. Board left as found for the governor, with this one caveat: the exact earlier user request value on policy4 could not be read back; the kernel default is **inferred** from the absence of any writer.

## 4. libliftoff apply medians beside the Rust medians, per frame, observed (ok3572-c, 2026-12-18)

Built on the host from the 10 run directories. The libliftoff columns are the median of the 5 per-run apply medians (each over `n = 50` repeats), followed by the range of those 5 medians. They are the across-run tables of `scripts/liftoff-apply-timing.py`. The Rust columns are the median of the 5 per-run `advise_median_ns` and `engine_median_ns` values, each over 100 iterations, from `result.txt`, using the same rule (median of an odd count). Units: libliftoff in ms, Rust in µs. The two kinds of quantity are not comparable as speeds (see the introduction and method §1). Frame 29 is skipped by both sides. Every answered row is a TEST_ONLY modeset apply on the inactive CRTC 94 (§2).

| frame | name | layers | A apply med of run medians ms (range) | B apply med of run medians ms (range) | A advise µs | B advise µs | A plan+validate µs | B plan+validate µs |
|---|---|---|---|---|---|---|---|---|
| 0 | two-planes | 2 | 0.195 (0.194 - 0.196) | 0.175 (0.169 - 0.195) | 43.2 | 43.1 | 44.5 | 44.6 |
| 1 | rotate | 2 | 0.158 (0.157 - 0.161) | 0.158 (0.158 - 0.159) | 57.9 | 53.2 | 34.6 | 34.5 |
| 2 | move-0 | 2 | 0.157 (0.157 - 0.160) | 0.159 (0.158 - 0.159) | 33.2 | 33.2 | 34.1 | 34.1 |
| 3 | move-900 | 2 | 0.158 (0.157 - 0.161) | 0.158 (0.157 - 0.159) | 33.2 | 33.3 | 34.1 | 34.2 |
| 4 | move-1800 | 2 | 0.161 (0.160 - 0.162) | 0.162 (0.160 - 0.162) | 33.2 | 33.4 | 34.1 | 34.2 |
| 5 | move-2700 | 2 | 0.158 (0.158 - 0.160) | 0.159 (0.158 - 0.163) | 33.2 | 33.3 | 34.2 | 34.2 |
| 6 | a-over-b | 2 | 0.158 (0.158 - 0.160) | 0.159 (0.158 - 0.160) | 33.5 | 33.5 | 34.4 | 34.4 |
| 7 | b-over-a | 2 | 0.158 (0.158 - 0.161) | 0.159 (0.158 - 0.163) | 33.4 | 33.4 | 34.3 | 34.4 |
| 8 | alpha-plane | 2 | 0.158 (0.157 - 0.160) | 0.158 (0.158 - 0.160) | 33.2 | 33.2 | 34.0 | 34.1 |
| 9 | alpha-pixel | 2 | 0.160 (0.158 - 0.162) | 0.159 (0.158 - 0.160) | 33.3 | 33.4 | 34.5 | 34.6 |
| 10 | combo-1-layer-full | 1 | 0.041 (0.041 - 0.042) | 0.041 (0.041 - 0.043) | 26.7 | 26.8 | 27.3 | 27.4 |
| 11 | combo-2-layers | 2 | 0.111 (0.111 - 0.111) | 0.111 (0.111 - 0.114) | 33.6 | 33.7 | 34.5 | 34.5 |
| 12 | combo-3-layers | 3 | 0.284 (0.283 - 0.285) | 0.284 (0.284 - 0.285) | 39.3 | 39.4 | 40.6 | 40.8 |
| 13 | combo-4-layers | 4 | 0.725 (0.724 - 0.727) | 0.724 (0.723 - 0.729) | 63.9 | 63.8 | 45.8 | 45.9 |
| 14 | combo-5-layers | 5 | 1.398 (1.396 - 1.405) | 1.396 (1.394 - 1.397) | 70.1 | 70.0 | 90.7 | 90.5 |
| 15 | combo-6-layers | 6 | 1.399 (1.393 - 1.402) | 1.396 (1.393 - 1.400) | 76.4 | 76.3 | 6.5 | 6.5 |
| 16 | combo-7-layers | 7 | 1.407 (1.403 - 1.410) | 1.408 (1.404 - 1.409) | 98.0 | 98.0 | 7.2 | 7.2 |
| 17 | combo-1-layer-partial | 1 | 0.042 (0.042 - 0.042) | 0.042 (0.042 - 0.043) | 26.6 | 26.7 | 27.2 | 27.3 |
| 18 | combo-plane-alpha-50 | 2 | 0.110 (0.110 - 0.111) | 0.111 (0.110 - 0.111) | 32.8 | 32.9 | 33.8 | 33.8 |
| 19 | combo-argb-opaque | 2 | 0.110 (0.110 - 0.111) | 0.110 (0.110 - 0.110) | 33.1 | 33.2 | 34.0 | 34.1 |
| 20 | combo-blend-premultiplied | 2 | 0.110 (0.110 - 0.111) | 0.110 (0.110 - 0.112) | 33.1 | 33.2 | 34.0 | 34.0 |
| 21 | combo-blend-coverage | 2 | 0.110 (0.110 - 0.111) | 0.110 (0.110 - 0.111) | 33.1 | 33.2 | 34.1 | 34.1 |
| 22 | combo-upscale-2x | 2 | 0.144 (0.143 - 0.146) | 0.144 (0.144 - 0.146) | 33.3 | 33.4 | 34.4 | 34.4 |
| 23 | combo-downscale-2x | 2 | 0.144 (0.144 - 0.145) | 0.145 (0.144 - 0.145) | 33.7 | 33.7 | 34.8 | 34.9 |
| 24 | combo-rotate-90 | 2 | 0.061 (0.061 - 0.062) | 0.061 (0.061 - 0.063) | 54.1 | 53.9 | 3.9 | 4.0 |
| 25 | combo-off-screen | 2 | 0.139 (0.138 - 0.139) | 0.139 (0.138 - 0.141) | 27.8 | 27.8 | 28.1 | 28.1 |
| 26 | combo-partly-off-screen | 2 | 0.111 (0.110 - 0.111) | 0.111 (0.110 - 0.112) | 33.8 | 33.8 | 34.2 | 34.3 |
| 27 | combo-nv12 | 2 | 0.114 (0.113 - 0.114) | 0.114 (0.113 - 0.114) | 33.9 | 33.9 | 35.1 | 35.2 |
| 28 | combo-nv12-upscale-2x | 2 | 0.114 (0.113 - 0.115) | 0.114 (0.113 - 0.114) | 50.8 | 50.8 | 35.4 | 35.3 |
| 29 | combo-unsupported-format-HWLX | 2 | - | - | - | - | - | - |
| 30 | zpos-distinct-3 | 3 | 0.289 (0.289 - 0.290) | 0.289 (0.289 - 0.290) | 38.3 | 38.5 | 39.7 | 39.8 |
| 31 | zpos-inverted-3 | 3 | 0.348 (0.347 - 0.351) | 0.349 (0.347 - 0.351) | 38.4 | 38.5 | 39.8 | 39.9 |
| 32 | zpos-sparse-3 | 3 | 0.285 (0.285 - 0.286) | 0.285 (0.284 - 0.286) | 38.3 | 38.4 | 39.7 | 39.8 |
| 33 | zpos-bg-on-top-2 | 2 | 0.159 (0.158 - 0.161) | 0.160 (0.159 - 0.161) | 50.5 | 50.5 | 34.4 | 34.4 |
| 34 | combo-8-layers-beyond-planes | 8 | 0.776 (0.773 - 0.777) | 0.777 (0.772 - 0.778) | 127.9 | 128.0 | 8.0 | 8.0 |

The per-run tables (apply median, p10, p90, min, max, `n`, with the Rust medians) are `tables-block-a.md` and `tables-block-b.md`, as printed by `python3 -I scripts/liftoff-apply-timing.py --board ok3572-c --date 2026-12-18 <run dirs>`. `combined-a-b.md` is the table above.

### Reading of the table, observed (ok3572-c, 2026-12-18)

- The apply medians group by layer count and placement: about 0.04 ms for 1 layer, 0.11-0.20 ms for 2, 0.28-0.35 ms for 3, 0.72 ms for 4, about 1.40 ms for frames 14-16 (5 planes placed out of 5, 6 and 7 layers), and 0.78 ms for frame 34 (8 layers, 5 placed).
- Run-to-run spread is small. The largest range of run medians in block A is 0.009 ms (frames 14 and 15). Block B has one wider row: frame 0 ranges from 0.169 to 0.195 ms, the first frame of each run. The per-run p10-p90 spread is in the per-run tables.
- The block A and block B ranges of run medians overlap on every answered frame. On frames 0, 2 and 14, one block's median falls just outside the other block's range. This is a statement about this board's two governor states only. No claim is drawn from it.
- The first (non-repeated) `apply_ns` of each frame stays in `liftoff.out`. It is a single sample and is above the repeat median on every frame shown (for example, A-01 frame 14 first apply 1.498 ms against the repeat median 1.398 ms). The tables use the repeats only, per the protocol.
- Frames 14-16 on this board: all three place 5 planes and have nearly the same apply median, about 1.40 ms. The RK3588 frames 14-16 question belongs to the NanoPC-T6 page; nothing here is set against it.

## 5. Answers and consistency (observed (ok3572-c, 2026-12-18))

| Run | exit | `classes:` | libliftoff verdicts | Verdict lines |
| --- | --- | --- | --- | --- |
| A-01 to A-05 | 0 each | `liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=30` each | 34 `accept`, 0 `reject`, 1 `skipped:unsupported-format` (frame 29) each | `restore: ok` / `run: ok` each |
| B-01 to B-05 | 0 each | the same | the same | `restore: ok` / `run: ok` each |

- **Frames answered vs skipped:** 34 answered (all `accept`), 1 skipped (frame 29, `skipped:unsupported-format`), in each of the 10 runs. `liftoff-more-planes` on frames 15, 16, 25 and 34, as on 2026-12-15.
- With the timing and repeat fields removed, every `liftoff.out` line (verdicts, placed counts, plane assignments, composed sets) is identical across the 10 runs and identical to `docs/liftoff-board-ok3572-c-2026-12-15/modeset-1/liftoff.out`. With the timing fields and `*_stable` removed, every `result.txt` frame line is identical across the 10 runs and identical to 2026-12-15 modeset-1. `*_stable=1` on 680 of 680 Rust timing lines. Adding `liftoff-apply-repeat 50` changed no answer.

## 6. Limits

- One board, one boot, one kernel, one Weston stop window, and 5 + 5 runs, at least 5 runs per governor state as the method requires. All applies are TEST_ONLY modeset applies on an inactive CRTC. **Applies on an active CRTC were not measured**: on this board that needs Weston stopped while the CRTCs stay on, the state of lead L-f, which was not available.
- Not measured: compositor workload (Weston was stopped), CPU load beyond the `loadavg` lines, memory, power, per-repeat kernel time. Governor and clock lines are run context, not metrics.
- The block B pin ended with `RESTORE FAIL policy4 min_freq` instead of `RESTORE ok`, for the reason and with the correction in §3. The cause of the moving policy4 minimum is **not measured**.
- The kernel log ring wrapped, so per-run kernel line counts are not available (§2).
- No figure here is compared with another board. No cross-board speed claim and no advantage claim are made.

## 7. Method (commands as run, destination written as `<board>`)

Following [`liftoff-board-timing-method.md`](liftoff-board-timing-method.md) §2 and the runbook [`liftoff-board-ok3572-c-modeset-runbook.md`](liftoff-board-ok3572-c-modeset-runbook.md) §2 and §5:

```sh
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh            # -> BIN/driver_real
bash scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> BIN/liftoff-crosscheck
bash scripts/liftoff-frame-variant.sh --modeset --apply-repeat 50 \
    tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck FRAMES/ok3572-c-rk3572-modeset-repeat50.xcheck
# board: W=$(mktemp -d /tmp/lg.XXXXXX) with display-guard.sh, cpu-governor-pin.sh, cpu-clock-context.sh
ssh <board> -- sh -s < conditions.sh                  # conditions-before.txt (read only)
ssh <board> -- sh $W/cpu-governor-pin.sh record       # governor-before.txt
ssh <board> -- sh $W/cpu-clock-context.sh             # clock-before.txt
ssh <board> -- sh $W/display-guard.sh detect; ssh <board> -- sh $W/display-guard.sh stop $W/guard.state
for i in 1 2 3 4 5; do  # block A, then block B the same way with B-0$i
  BOARD_SSH=<board> bash scripts/liftoff-board-run.sh --bin-dir BIN --frames FRAMES/ok3572-c-rk3572-modeset-repeat50.xcheck \
      --device /dev/dri/card0 --out RAW/A-0$i --iterations 100
  ssh <board> -- sh $W/cpu-clock-context.sh          # RAW/A-0$i/clock-after-run.txt
done
# block B wrapper, started before B-01, ended by touching $W/done after B-05:
ssh <board> -- "nohup sh $W/cpu-governor-pin.sh run --governor performance --state $W/gov.state -- \
    sh -c 'n=0; while [ ! -e $W/done ] && [ \$n -lt 3600 ]; do sleep 1; n=\$((n+1)); done' > $W/pin-run.txt 2>&1 &"
ssh <board> -- sh $W/display-guard.sh restore $W/guard.state; ssh <board> -- sh $W/cpu-governor-pin.sh record
ssh <board> -- rm -rf $W; ssh <board> -- sh -s < conditions.sh   # conditions-after.txt
ssh <board> -- 'echo 408000 > /sys/devices/system/cpu/cpufreq/policy4/scaling_min_freq'   # §3 correction
python3 -I scripts/liftoff-apply-timing.py --board ok3572-c --date 2026-12-18 RAW/A-0{1,2,3,4,5}   # tables-block-a.md
python3 -I scripts/liftoff-apply-timing.py --board ok3572-c --date 2026-12-18 RAW/B-0{1,2,3,4,5}   # tables-block-b.md
```

The host session wrapper ran the Weston restore, the end of the pin run and the `after` reads on every exit path (an EXIT trap). The runner redacted what it fetched. All other raw files went through `scripts/redact-board-log.sh`, which made no change. Host paths in `dry-run.txt` were replaced by `BIN`, `FRAMES` and `RAW`. `scripts/check-no-board-secrets.sh` and `scripts/check-liftoff-timing-page.sh` were run on this page and the raw directory before the commit.

## Board state after the session — observed (ok3572-c, 2026-12-18)

A read-only check over ssh after the session, followed by one write, against the as-found record in §2 and §3. Sources: the kernel's `scaling_governor`, `scaling_min_freq`, `scaling_max_freq`, `cpuinfo_min_freq` and `cpuinfo_max_freq` files for each cpufreq policy, and `pgrep -a weston`. All values in kHz.

| Policy | governor | scaling min | scaling max | cpuinfo min / max |
|---|---|---|---|---|
| policy0 (before the write) | schedutil | 408000 | 2112000 | 408000 / 2112000 |
| policy4 (before the write) | schedutil | 1800000, then 1416000 on later reads | 2112000 | 408000 / 2112000 |
| policy6 (before the write) | schedutil | 408000 | 2208000 | 408000 / 2208000 |
| policy0 (after) | schedutil | 408000 | 2112000 | 408000 / 2112000 |
| policy4 (after) | schedutil | 1416000, 1608000 or 1008000, varying by read | 2112000 | 408000 / 2112000 |
| policy6 (after) | schedutil | 408000 | 2208000 | 408000 / 2208000 |

- **Governor:** `schedutil` on all three policies, as found. Nothing to set back.
- **Max limits:** equal to `cpuinfo_max_freq` on all three policies, as found.
- **Min limits:** policy0 and policy6 are at `cpuinfo_min_freq`. policy4's `scaling_min_freq` is not stable: in about 40 s of reads it showed 1800000, 1416000, 1608000 and 1008000. It also varied before the session (§3: 1608000 and 1416000), so the kernel moves it. This confirms the §3 finding: the `RESTORE FAIL policy4 min_freq` was a **false alarm**. `restore` compared against a value that the kernel changes by itself. The explanation is the one of plan item governor-restore-fix. I did not read that item's change, so the wording here is the page's own §3 reading.
- **What was changed:** one write, `408000` to policy4's `scaling_min_freq` (`cpuinfo_min_freq`; the as-found user request is not recorded). Its purpose was to make sure no user request of the session (§3 saved 1416000) remains. The write is the same one §3 made at 19:42Z, so the visible min values did not change because of it (**inferred**; a user request cannot be read separately from the kernel's effective value). No governor, max limit or other policy was written.
- **Weston:** running, `/usr/bin/weston` with `weston-keyboard` and `weston-desktop-shell`, the same process ids as after the restore in §2. It was not restarted.
- Not checked in this section: connector and CRTC state.
