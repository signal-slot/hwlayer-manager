# readiness-latch (F5) on the OK3572-C (RK3572, VOP2) with kbase-kcpu, observed 2026-12-23

Plan #482, item `rl-ok3572-c`. One `drm-harness readiness-latch` session (F5,
[readiness-latch-design.md](readiness-latch-design.md)) with `--fence-source kbase-kcpu` on the
Forlinx OK3572-C (factory Buildroot image, Forlinx vendor kernel 6.12.58), plus one `fence-timeout`
(F4) reference run with the same H and L. All results are observed 2026-12-23 (board `date -u`, F5
run from 03:39:44Z) unless tagged otherwise. This is **portability evidence only**: nothing here is
M1, M2 or M3, and nothing here counts toward them. Whether `LatchTimeout` should be suspended while a
frame waits on an acquire fence (open question Q4) stays the owner's decision; this page does not
recommend either way.

**What the fence is.** As on 2026-12-21
([kbase-kcpu-fences-ok3572-c-2026-12-21.md](kbase-kcpu-fences-ok3572-c-2026-12-21.md)): a kernel
`dma_fence` of an Arm kbase KCPU queue `FENCE_SIGNAL`, held pending by a `FENCE_WAIT` on a `sw_sync`
gate that the harness signals. It is not a GPU job fence and no GPU work takes part
([kbase-kcpu-fence-design.md](kbase-kcpu-fence-design.md) §0, read from source). A result shows how
this kernel's VOP2 commit path and the engine treat a pending foreign `sync_file`, nothing about Mali
job completion (inferred).

**Short result (observed 2026-12-23).** All three cases PASS, that is, the board did what the design
note reads from source (a PASS is not a judgement that the behaviour is right, note §8):

- `below-latch` (R=1500 < L=2500 < H=5000): B dropped 1502.6 ms after `t_fwp`, no `LatchTimeout`,
  no `Presented{B}`; after the signal the kernel flipped the dropped commit (page-flip 15.8 ms after
  the signal) and the engine returned `UnexpectedLatch{B}`.
- `above-latch` (L=2500 < R=4000 < H=5000): one `LatchTimeout{B}` 2506.0 ms after the commit, then
  the drop 4012.3 ms after `t_fwp` (1505.9 ms after the report); after the signal the kernel flipped
  the dropped commit and the engine returned `UnexpectedLatch{B}`.
- `above-hold` (L=2500 < H=5000 < R=7000): one `LatchTimeout{B}` 2506.0 ms after the commit while B
  was held, no drop, `Presented{B}` 16.0 ms after the signal.

So on this board the engine and the screen **disagree** after the signal in both drop cases (the
screen gets B, the engine says A is current and has released B's buffers), as the note predicts
(note §2, S10 to S16). The F4 reference run gave the same `fence-timeout` PASS as on 2026-12-21.
Weston was stopped and restored by display-guard for both runs (`DISPLAY-GUARD restored
init.d/S49weston active`), and the board was left as found.

Evidence directory: [`readiness-latch-ok3572-c-2026-12-23/`](readiness-latch-ok3572-c-2026-12-23/).
The board's work directory under `/tmp` is replaced by `<dir>` in every file.

| File | What |
| --- | --- |
| `harness-rl.log`, `trace-rl.log`, `dmesg-rl.txt`, `trace-check.txt`, `guard-rl.state` | F5 run: harness output with the display-guard lines and exit, `--trace` file, new kernel lines, `drm-harness trace-check` on the board, display-guard state file |
| `harness-ft.log`, `trace-ft.log`, `dmesg-ft.txt`, `trace-check-ft.txt`, `guard-ft.state` | F4 reference run (`fence-timeout`), same files |
| `kvm-0-before.jpg` … `kvm-6-034005-after.jpg` | KVM stills (HDMI), see "Screen" |
| `board-tmp-before.txt`, `end-state.txt` | `/tmp` before (after the `mktemp -d`), and the end-state check after the work directory was removed |

## Build and board

- Commit `28a6ad92d4ec7931b482af2ef6162c82bbf4dc9a` (tip of `main`, with the F5 scenario of item
  `rl-harness`), built with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin
  drm-harness` (`toolchain: active`, rustc 1.100.1, static `aarch64-unknown-linux-musl`, linker
  rust-lld; 2352792 bytes, sha256
  `59f845762891a87be987af5224564af03e94a013549b50e4924bfd754ea2fdd0`, the same sha256 on the board
  after the `scp`). Observed 2026-12-23.
- Board: Forlinx OK3572-C, factory Buildroot, kernel `6.12.58`, no systemd; weston started by
  `/etc/init.d/S49weston`. User root over ssh.
- kbase debugfs, read only (`cat`, nothing written), before and after the runs:
  `fence_signal_timeout_ms` = `10000`, `fence_signal_timeout_enable` = `1`. The harness's
  `KBASE-SOURCE` line reads the same timeout (below), so the hold limit is 9000 ms, and H, L and every
  R that could fire before the signal (1500, 2500, 4000, 5000) are below it. R=7000 of `above-hold`
  is also below it; it never fired because B latched first.
- Card `/dev/dri/card0`, driver `rockchip`, `master=yes`. Output connector `HDMI-A-1`, CRTC 94,
  1920x1080, `refresh_mhz=60000`, `clock_khz=148500`. Every frame used planes 59 (primary) and 149
  (overlay).

## Commands

On the board as root, in one `mktemp -d` work directory `<dir>` under `/tmp`. `drm-harness` and
`scripts/display-guard.sh` were copied with `scp` and made executable with `chmod +x`.

```
./display-guard.sh run --drm-master <dir>/guard-rl.state -- \
  ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --fence-source kbase-kcpu --hold-ms 5000 --latch-timeout-ms 2500 \
  --readiness-timeout-ms 1500,4000,7000 --trace <dir>/trace-rl.log readiness-latch

./display-guard.sh run --drm-master <dir>/guard-ft.state -- \
  ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --fence-source kbase-kcpu --hold-ms 5000 --latch-timeout-ms 2500 \
  --trace <dir>/trace-ft.log fence-timeout
```

H=5000 and L=2500 as the item asked; R=1500, 4000 and 7000 are the note's proposed OK3572-C values
(note §7), which are also the harness's defaults for this H and L. Both runs ended with
`display-guard exit 0` (observed 2026-12-23).

## Fence source and parameters

Verbatim from `harness-rl.log`:

```
FENCE-SOURCE kbase-kcpu reason=opened
KBASE-SOURCE api=1.38 ddk=K:g29p1-11eac0(GPL) signal_timeout_ms=10000 gate=sw_sync release_ms=0.032
fence_source source=kbase-kcpu hold_limit_ms=9000
readiness_latch_params source=kbase-kcpu hold_ms=5000 latch_timeout_ms=2500 readiness_timeout_ms=1500,4000,7000 above_hold_default=false hold_limit_ms=9000 margin_ms=500 drop_tolerance_ms=100 report_tolerance_ms=100
```

Live kbase values from the `KBASE-SOURCE` line: `signal_timeout_ms=10000` (the harness's read of
`fence_signal_timeout_ms`); `fence_signal_timeout_enable` is not printed by the harness and read `1`
with `cat` (above).

## Verdicts

The three F5 lines, verbatim from `harness-rl.log`:

```
VERDICT readiness-latch-below-latch PASS H=5000 L=2500 R=1500: Dropped{B} at t_fwp+R+3ms (buffers TimedOut), no LatchTimeout{B}, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +16ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-latch PASS H=5000 L=2500 R=4000: Dropped{B} at t_fwp+R+12ms (buffers TimedOut), one LatchTimeout{B} at t_submit+L+7ms before the drop, no Presented{B}; after the signal the kernel flipped the dropped commit: UnexpectedLatch{B} +16ms (engine and screen disagree, as the note reads)
VERDICT readiness-latch-above-hold PASS H=5000 L=2500 R=7000: one LatchTimeout{B} at t_submit+L+6ms while held, no drop up to t_fwp+R+100ms, Presented{B} +16ms after the signal (engine and screen agree)
```

The F4 reference run, quoted inline (verbatim from `harness-ft.log`): `VERDICT fence-timeout PASS
below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms:
timeout_reported=no latched_after_signal=yes second_timeout=no`. Its two `fence_timeout` records
are the same as on 2026-12-21 (rep 1 `timeout_reported=true stayed_pending=true
latched_after_signal=true`, rep 2 `timeout_reported=false`).

The per-case records (`readiness_latch case=...`) are in `harness-rl.log`. Times below are computed
from their monotonic `*_ns` fields (observed 2026-12-23):

| | `below-latch` | `above-latch` | `above-hold` |
|---|---|---|---|
| `fwp_tick` / `submit_tick` (gap `d`) | 45 / 46 (1 ms) | 5095 / 5095 (0) | 10145 / 10146 (1 ms) |
| commit returned after `t_fwp` | 0.32 ms | 0.29 ms | 0.28 ms |
| `LatchTimeout{B}` after the commit | none (`latch_timeouts=0`) | 2506.0 ms (`latch_timeouts=1`) | 2506.0 ms (`latch_timeouts=1`) |
| `Dropped{B}` after `t_fwp` | 1502.6 ms, `drop_reason=replaced`, `readiness_after=TimedOut` | 4012.3 ms, `replaced`, `TimedOut`; 1505.9 ms after the report | none |
| `fence_state_before_signal` | `pending` | `pending` | `pending` |
| signal after the commit | 5000.2 ms | 5000.2 ms | 5000.2 ms |
| engine after the signal | `UnexpectedLatch{B}` +15.8 ms, `presented_ns=none` | `UnexpectedLatch{B}` +15.9 ms, `presented_ns=none` | `Presented{B}` +16.0 ms |
| kernel page-flip of B (`flip_sequence`, `flip_timestamp_ns` after the signal) | 1306, +15.8 ms | 1609, +15.9 ms | 1912, +15.9 ms |
| `readiness_signalled_after` | 0 | 0 | 0 |
| `backend_latch_timeout_logged` (S15, backend log, not a `DisplayEvent`) | true | true | true |
| `screen` field of the record | `unobserved` | `unobserved` | `unobserved` |

## Comparison with the design note (§4.4, §8)

| Case | Point | Note expects | Board, observed 2026-12-23 | Match |
|---|---|---|---|---|
| `below-latch` | drop reason | `Dropped{B}` at `t_fwp + R`, trace `Replaced`, buffers `TimedOut` | at `t_fwp + R + 2.6 ms`, trace `dropped ... reason=replaced`, `readiness_after=TimedOut` | yes |
| | `LatchTimeout` reported | no | no (`latch_timeouts=0`; trace has no `latch_timeout` for sub 2) | yes |
| | latched after the signal, engine | no `Presented{B}`; `Err(UnexpectedLatch{B})`, A stays current | no `Presented{B}`; `UnexpectedLatch{B}` 15.8 ms after the signal; the trace has no `latched` for sub 2 | yes |
| | latched after the signal, kernel | B flips after the signal | page-flip event for B, sequence 1306, 15.8 ms after the signal (`kernel_flip=true`) | yes |
| `above-latch` | drop reason | `Dropped{B}` at `t_fwp + R`, after the report | at `t_fwp + R + 12.3 ms`, `replaced`, `TimedOut`, after the report | yes |
| | `LatchTimeout` reported | once, at `t_submit + L`, before the drop | once, 2506.0 ms after the commit (`t_submit + L + 7 ms` in ticks), 1505.9 ms before the drop | yes |
| | latched after the signal, engine | no `Presented{B}`; `UnexpectedLatch{B}` | no `Presented{B}`; `UnexpectedLatch{B}` 15.9 ms after the signal | yes |
| | latched after the signal, kernel | B flips | page-flip of B, sequence 1609, 15.9 ms after the signal | yes |
| `above-hold` | drop reason | none | none, watched up to tick 17265 (`t_fwp + R + 100 ms` = 17245) | yes |
| | `LatchTimeout` reported | once, at `t_submit + L`, before the signal | once, 2506.0 ms after the commit, about 2494 ms before the signal | yes |
| | latched after the signal, engine | `Presented{B}` | `Presented{B}` 16.0 ms after the signal | yes |
| | latched after the signal, kernel | B flips | page-flip of B, sequence 1912, 15.9 ms after the signal | yes |

Further points (observed 2026-12-23 unless tagged):

- **The source's own limit did not fire.** `fence_state_before_signal=pending` in every case, and
  every hold was 5000 ms against the 10000 ms `fence_signal_timeout_ms` (9000 ms harness limit).
- **No `-EBUSY` seen, not probed.** After each drop case the harness's next commit (the next case's
  frame A, 27 ms after B's flip) returned ok: the dropped commit had already flipped by then. The
  optional `ebusy_before_flip` probe (note §9) is not implemented, so whether a commit between the
  drop and the flip returns `-EBUSY` (S17) is not measured.
- **Trace** (`trace-check.txt`, board, exit 0): 37 lines, `commit 6`, `commit_ok 6`, `commit_err 0`,
  `latched 4` (three frames A and the `above-hold` B), `released 10`, `dropped 2`
  (`dropped_replaced 2`), `latch_timeout 2`, `device_lost 0`. The two flips of dropped commits do
  not appear in the trace as `latched`. F4 reference trace: 24 lines, `trace-check` exit 0.
- **Cleanup:** `fence_cleanup signalled_to=3 result=ok`; `trace lines=37 failed=0`.

## Kernel log (dmesg diff)

New kernel lines per run (`dmesg-rl.txt` 22 lines, `dmesg-ft.txt` 18 lines): VOP2/HDMI mode-set lines
when weston stopped and the harness took the CRTC, VOP2/DSI lines when weston came back, and the
Mali lines, verbatim:

```
F5 run (readiness-latch)
[23488.199877] mali 2d000000.gpu: fence has not yet signalled in 3000ms
[23488.199924] mali 2d000000.gpu: ctx:2791_1 kcpu queue:0 still waiting for fence[0000000032ab95dc] context#seqno:25#2
[23493.319854] mali 2d000000.gpu: fence has not yet signalled in 3000ms
[23493.319915] mali 2d000000.gpu: ctx:2791_1 kcpu queue:0 still waiting for fence[000000007927717f] context#seqno:25#3
[23498.183828] mali 2d000000.gpu: fence has not yet signalled in 3000ms
[23498.183886] mali 2d000000.gpu: ctx:2791_1 kcpu queue:0 still waiting for fence[00000000e69ebd4a] context#seqno:25#4
F4 reference run (fence-timeout)
[23530.695657] mali 2d000000.gpu: fence has not yet signalled in 3000ms
[23530.695708] mali 2d000000.gpu: ctx:2855_3 kcpu queue:0 still waiting for fence[000000007d76d485] context#seqno:34#2
[23535.559628] mali 2d000000.gpu: fence has not yet signalled in 3000ms
[23535.559680] mali 2d000000.gpu: ctx:2855_3 kcpu queue:0 still waiting for fence[000000006084e051] context#seqno:34#3
```

- One KCPU `FENCE_WAIT` warning pair per 5000 ms hold (3 in F5, 2 in F4), expected with
  `CONFIG_MALI_VALHALL_FENCE_DEBUG=y` (kbase design §4), not a FAIL. No WARNING, BUG, Oops or error
  line appeared.
- In F5 the warnings came 4.52 to 4.70 s after each hold started, that is 0.30 to 0.48 s **before**
  the signal (taking the printk time as the harness's `CLOCK_MONOTONIC`, which the 2026-12-21 page
  checked on this board; not re-checked here). On 2026-12-21 they came 5.26 to 5.43 s after the hold
  start. The 3000 ms debug timer again fires late; why was not determined.
- The VOP2 mode-set lines carry printk times about 0.5 to 1.5 s after the harness's first latch of
  each run (for example `vop2_crtc_atomic_enable ... 1920x1080p60` at 23485.064 while frame A of
  `below-latch` latched at `t=23483566191906`). Why was not determined; it does not touch the
  verdicts, which come from the harness's own clock.

## Screen (KVM, HDMI)

Stills from the KVM's own MCP picture tool. Times are the host's arrival time of each still (UTC,
host clock; its offset from the board clock was not measured). Board times of the events, from
`t_ns` mapped with the board's `date -u` against `/proc/uptime` at the end of the run (to about 10
ms, inferred): `below-latch` hold 03:39:44.15 to 03:39:49.15, B flipped 03:39:49.16; `above-latch`
hold 03:39:49.20 to 03:39:54.20, B flipped 03:39:54.21; `above-hold` hold 03:39:54.25 to
03:39:59.25, B presented 03:39:59.26 and kept until the harness ended (about 03:40:01.4); weston
restored by 03:40:02.5.

| Still | Time | What it shows |
| --- | --- | --- |
| `kvm-0-before.jpg` | 03:39:23 (before the run) | weston's grey patterned desktop |
| `kvm-1-033943.jpg` | 03:39:44.0 | weston desktop |
| `kvm-2-033950-frame-a.jpg` | 03:39:50.1 | frame A: red rectangle over green |
| `kvm-3-033956-frame-a.jpg` | 03:39:56.6 | frame A |
| `kvm-4-034002-frame-a.jpg` | 03:40:02.5 | frame A (stale: B was on screen from 03:39:59.26) |
| `kvm-5-034003-frame-b.jpg` | 03:40:03.8 | frame B: blue rectangle over yellow |
| `kvm-6-034005-after.jpg` | 03:40:05.2 | weston desktop again |

Five more stills at 03:39:45.5, 03:39:51.4, 03:39:52.9, 03:39:54.2 and 03:40:01.4 showed frame A
and were not kept. Screen observations per case (observed 2026-12-23, screen observation):

- `below-latch`: **B not seen on screen.** By the kernel's flip events B was on screen for about 33
  ms (flip of B at `flip_timestamp_ns` 23488582744000 to the next case's frame A latched at
  `t=23488616150143`), two refreshes, far below the KVM's still rate and lag. The flip itself is
  shown by the kernel's page-flip event, not by a picture.
- `above-latch`: **B not seen on screen**, for the same reason (about 33 ms between B's flip and the
  next frame A).
- `above-hold`: **B seen after the signal** (`kvm-5`), after frame A during the hold; never A after
  B. As on 2026-12-13 and 2026-12-21 the stills lag the HDMI picture by a few seconds (`kvm-4` still
  showed A 3.2 s after B was presented), so no still is placed inside the hold by its time.

So the disagreement of the two drop cases (screen B, engine A) is shown on this board by the kernel's
page-flip events for the dropped commits, not by a KVM picture. A screen confirmation would need the
harness to keep B on screen after the drop case's flip (for example a pause before the next case);
that is a harness change and was not made here.

## Leaving the board as found

Observed 2026-12-23 (`end-state.txt`, at 03:40:49Z):

- display-guard, both runs: `DISPLAY-GUARD stopped init.d/S49weston` before and `DISPLAY-GUARD
  restored init.d/S49weston active` after (each state file held `init.d/S49weston`). Weston,
  `weston-keyboard` and `weston-desktop-shell` were running at the end (`pidof`: three pids); the KVM
  showed weston's desktop at 03:40:05.2, the same picture as before the run.
- `drm-harness` processes: 0. `sw_sync` debugfs `info`: no timeline, no fence. kbase debugfs `ctx/`
  lists one context, whose pid part is weston's new pid (inferred: weston's own context).
- `/tmp`: the work directory was removed; `ls -la /tmp` after lists the same five entries as before
  apart from `<dir>`.
- Connectors `connected` as before; `lsmod` the same five modules as on 2026-12-21. No debugfs or
  sysfs file written, no module loaded, nothing installed, the board not rebooted and not
  power-cycled. The serial console was not used; the KVM was only used for pictures (no keys, no
  mouse).

## What this does not show

The fence is a KCPU `dma_fence` held on a harness-controlled `sw_sync` gate, not a GPU job fence,
so the result says nothing about Mali job completion.
`-EBUSY` between the drop and the flip is not measured. The disagreement of the drop cases is not confirmed on screen (the window was about 33 ms).
Whether `LatchTimeout` should be suspended, and what the backend should do with a commit the engine
dropped, are the owner's decisions (Q4; [timeout-policy.md](timeout-policy.md) (d) 2). Nothing here is
M1, M2 or M3.
