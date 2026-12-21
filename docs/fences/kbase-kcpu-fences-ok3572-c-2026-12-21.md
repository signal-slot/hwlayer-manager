# kbase-kcpu fence board run on OK3572-C (RK3572, VOP2, Mali-G310), observed 2026-12-21

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #477, item `kbase-board`. Three `drm-harness` sessions with
`--fence-source kbase-kcpu` on the Forlinx OK3572-C (factory Buildroot image,
Forlinx vendor kernel 6.12.58): the in-fence scenarios F1 to F4 (plus F3b) as
`fences` with `--hold-ms 5000`, the implicit-sync group `implicit`
(`implicit-hold` and `implicit-override`) with `--hold-ms 5000`, and one
`fence-hold` with `--hold-ms 8000 --hold-after-signal-ms 8000` for KVM pictures.
All results are observed 2026-12-21 (board `date -u`, first run started
07:33:23Z) unless tagged otherwise. This is portability evidence only: it never
counts toward M1, M2 or M3.

**What the fence is.** The fence under test is **a kernel `dma_fence` that the
Arm kbase driver's KCPU queue creates for a `FENCE_SIGNAL` command, wrapped in a
`sync_file`, and held pending by a `FENCE_WAIT` command in front of it on a
gate fence that the harness controls (a `sw_sync` timeline). It is not a GPU job
fence**: no GPU work, no command stream and no firmware take part in it, and the
GPU never signals it; the kernel's KCPU queue code does, from its work queue,
after the gate signals (read from source, [`kbase-kcpu-fence-design.md`](kbase-kcpu-fence-design.md)
§0 and §3). The harness still signals the gate, so this is **not a producer**
test either: a pass says how this kernel's VOP2 commit path treats a pending
`sync_file` from a foreign driver (the Mali kbase driver), nothing about GPU
rendering or Mali job completion (inferred from the design).

**Short result (observed 2026-12-21).** The source opened on the board
(`FENCE-SOURCE kbase-kcpu reason=opened`, API 1.38, `release_ms` 0.026 to 0.032
ms in the self-test). F1 PASS (no latch for 5000 ms, and 8000 ms in the screen
run), F2 PASS (20 repetitions, signal to presented 15.680 to 16.110 ms, median
16.1 ms, 0 violations), F3a BLOCKED (`kbase-kcpu` cannot signal an error, as
expected), F3b PASS, F4 PASS, `implicit-hold` PASS (B latched 15.751 ms after
the signal), `implicit-override` PASS. The kernel logged one `fence has not yet
signalled in 3000ms` warning pair per hold of 5000 ms or more (5 in all), not a
FAIL (design §4). The KVM showed frame A, then frame B, in the screen run, and
weston's desktop before and after. The board was left as found (ssh check at
07:35:51Z).

Evidence directory: `kbase-kcpu-fences-ok3572-c-2026-12-21/`.

| File | What |
| --- | --- |
| `source-facts.txt` | read-only facts: `/dev/mali0` and `sw_sync` node modes, kbase debugfs `fence_signal_timeout_ms`/`_enable`, kernel config symbols, GPU id, `lsmod` |
| `fence-caps.txt` | `drm-harness fence-caps` output and exit code |
| `run-output-fences.txt`, `harness-fences.log`, `trace-fences.log`, `dmesg-fences.txt` | run 1, `fences` (F1 to F4): ssh output, harness log with display-guard lines, `--trace` file, new kernel log lines |
| `run-output-implicit.txt`, `harness-implicit.log`, `trace-implicit.log`, `dmesg-implicit.txt` | run 2, `implicit` |
| `run-output-screen.txt`, `harness-screen.log`, `trace-screen.log`, `dmesg-screen.txt` | run 3, `fence-hold` 8000 ms with KVM stills |
| `trace-check.txt` | `drm-harness trace-check` on the board, one block per trace |
| `check-fence-order.txt` | `scripts/check-fence-order.sh harness-fences.log trace-fences.log` (host) and exit code |
| `kvm-0-before.jpg` … `kvm-6-after-restore-073554.jpg` | KVM stills (HDMI), see "Screen" |
| `board-tmp-before.txt`, `board-tmp-after.txt`, `end-state.txt` | `/tmp` before and after, and the end-state check |

The work directory name under `/tmp` is replaced by `<dir>` in the files.

## Build and board

- Commit: `c57a45d687f1abdb3bae3c0a5de3ce89c9cdf0db` (tip of `main`, which
  holds the `kbase-kcpu` source of item `kbase-impl`), built with
  `scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness`
  (`toolchain: rustup`, rustc 1.100.1, static `aarch64-unknown-linux-musl`,
  linker rust-lld; 2222872 bytes, sha256
  `be84f030effd9a0c2bcecac7677ea75c63fbe85a0b6c24ba41194e366a779df6`, the same
  sha256 on the board after the copy). Observed 2026-12-21.
- Board: Forlinx OK3572-C, factory Buildroot 2025.02.7, kernel `6.12.58`, no
  systemd; weston started by `/etc/init.d/S49weston`. User: root over ssh.
- GPU: `gpuinfo` `Mali-G310 1 cores r1p0`; kbase DDK string from the harness
  `K:g29p1-11eac0(GPL)`. Kernel config: `CONFIG_SYNC_FILE=y`, `CONFIG_SW_SYNC=y`,
  `CONFIG_MALI_VALHALL_FENCE_DEBUG=y`, `# CONFIG_MALI_DMA_FENCE is not set`
  (`source-facts.txt`). Observed 2026-12-21.
- `/dev/mali0` is `crw-rw---- root video`; the `sw_sync` debugfs node is
  `-rw-r--r-- root`. Both opened as root. Whether they open as a non-root user
  in group `video` was not measured.
- kbase debugfs: `fence_signal_timeout_ms` = `10000`,
  `fence_signal_timeout_enable` = `1` (read with `cat`, nothing written), the
  same values as the 2026-12-19 survey
  ([`gpu-driver-ok3572-c-2026-12-19.md`](gpu-driver-ok3572-c-2026-12-19.md) §2.5).
- Card `/dev/dri/card0`, driver `rockchip`, `master=yes`. Output: connector
  `HDMI-A-1`, CRTC 94, 1920x1080, `refresh_mhz=60000`, `clock_khz=148500`.
  Every frame used planes 59 (primary) and 149 (overlay). `fence-caps` exit 0:
  all eight planes `IN_FENCE_FD yes`, CRTCs 94 and 141 `OUT_FENCE_PTR yes`, as on
  2026-12-12 ([`in-fence-ok3572-c-2026-12-12.md`](in-fence-ok3572-c-2026-12-12.md)).

## Fence source

The harness lines of run 1, verbatim (runs 2 and 3 print the same, with
`release_ms=0.026` and `release_ms=0.030`):

```
FENCE-SOURCE kbase-kcpu reason=opened
KBASE-SOURCE api=1.38 ddk=K:g29p1-11eac0(GPL) signal_timeout_ms=10000 gate=sw_sync release_ms=0.032
fence_source source=kbase-kcpu hold_limit_ms=9000
```

Observed 2026-12-21, answering the board checks the `kbase-impl` item left open:

- `/dev/mali0` and the `sw_sync` node opened as root.
- `KBASE_IOCTL_KCPU_QUEUE_CREATE` worked after only the version check (1.38
  returned, so the kernel's minor is 38 or higher) and `SET_FLAGS` 0: the source
  opened and its self-test passed, which needs a queue and both enqueues.
- The self-test's gate-to-signalled time (`release_ms`) was 0.026 to 0.032 ms
  in the three runs.
- debugfs was readable (`signal_timeout_ms=10000`, not `default`), so the hold
  limit came from the kernel's value: `hold_limit_ms=9000`.
- The preflight `cargo test -p composition-fd -- --ignored` was not run on the
  board; the harness self-test covers the same open/hold/release path, and
  the test itself is not measured.

## Commands

On the board, in one `mktemp -d` work directory `<dir>` under `/tmp`, as root.
`drm-harness` and `scripts/display-guard.sh` were copied with `scp`; both were
`chmod +x` afterwards (here the copy kept the mode, observed 2026-12-21, but the
chmod was done anyway). Each run had its own absolute state file under `/tmp`.

```
./display-guard.sh run --drm-master <dir>/guard-fences.state -- \
  ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --fence-source kbase-kcpu --hold-ms 5000 --trace <dir>/trace-fences.log fences

./display-guard.sh run --drm-master <dir>/guard-implicit.state -- \
  ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --fence-source kbase-kcpu --hold-ms 5000 --trace <dir>/trace-implicit.log implicit

./display-guard.sh run --drm-master <dir>/guard-screen.state -- \
  ./drm-harness --device /dev/dri/card0 --connector HDMI-A-1 --profile generic \
  --fence-source kbase-kcpu --hold-ms 8000 --hold-after-signal-ms 8000 \
  --trace <dir>/trace-screen.log fence-hold
```

Exit codes (observed 2026-12-21): run 1 `display-guard exit 3` (the harness's
status: none failed, one BLOCKED), run 2 exit 0, run 3 exit 0. The hold
lengths follow the 2026-12-12 sw_sync pages (5000 ms, F4 latch timeouts of hold/2
= 2500 ms and hold*2 = 10000 ms, read from source in `tools/drm-harness/README.md`).
Every hold (5000 and 8000 ms) is under the source's 9000 ms limit and the
kernel's 10000 ms `fence_signal_timeout_ms`, so no fence could be force-signalled
with `ETIMEDOUT` (inferred from design §3 and the timeout value above).

## Verdicts

Run 1 (`fences`), every VERDICT and SUMMARY line verbatim from `harness-fences.log`:

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal PASS presented after signal n=20 median_ms=16.1 max_ms=16.1 violations=0
VERDICT fence-error BLOCKED no fence source that can signal an error
VERDICT fence-badfd PASS refused before commit, frame A stayed: negative=errno 22; closed=errno 22; not-sync-file=errno 22
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=4 failed=0 blocked=1
```

Run 2 (`implicit`), verbatim from `harness-implicit.log`:

```
VERDICT implicit-hold PASS no latch for 5000 ms with an unsignalled implicit write fence, frame A kept on its planes; B latched 15.751 ms after the signal
VERDICT implicit-override PASS frame B latched 16.125 ms after the commit with a signalled IN_FENCE_FD while the implicit write fence was unsignalled: the explicit fence overrides it
SUMMARY passed=2 failed=0 blocked=0
```

Run 3 (`fence-hold`, 8000 ms, screen run), its one VERDICT line verbatim from
`harness-screen.log` (quoted inline so that run 1 keeps the page's only F1 line
at a line start): run 3 printed `VERDICT fence-hold PASS no latch for 8000 ms, frame A kept on its planes`.

Details (all observed 2026-12-21, from the logs and traces):

- **F1 (fence-hold).** `fence_hold hold_ms=5000 b_latched_in_hold=false
  a_released_in_hold=false b_dropped=false b_presented_after_signal=true`.
  Signal `t_ns=4628288207677`, `latched sub=2` at `t=4628303924842`: 15.7 ms
  later. Run 3: hold 8000 ms, same fields false/false/false/true, latched 15.9 ms
  after the signal.
- **F2 (fence-signal).** `fence-signal n=20 min_ms=15.7 median_ms=16.1
  max_ms=16.1`; all 20 records `early=false flip_from=vblank order=ok`. Values
  (ms): 15.891, 15.680, 15.811, 16.051, 16.085, 16.081, 16.110, 16.067, 16.071,
  16.106, 16.091, 16.023, 16.098, 16.067, 15.846, 15.893, 16.098, 15.938,
  16.103, 16.105. With `sw_sync` on 2026-12-12 they were 16.0 to 16.2 ms, median
  16.2 ms (observed 2026-12-12). The kernel work-queue hop that a `kbase-kcpu`
  fence adds (design §3.2) does not show as extra latency at this resolution:
  both are about one refresh period at 60 Hz (16.7 ms, inferred from the mode),
  so the flip is bound to vblank and the hop is hidden in it (inferred). The
  hop's own size is not measured beyond the self-test's 0.026 to 0.032 ms.
- **F3a (fence-error).** BLOCKED: `kbase-kcpu` cannot end a fence with an
  error on purpose (design §4: the only error a KCPU fence can carry is the
  force-signal `ETIMEDOUT`, which the harness avoids). Not a failure; F3a still
  needs a source that can signal an error.
- **F3b (fence-badfd)**, verbatim; it needs no fence source:

  ```
  fence_badfd case=negative value=-2 path=test-only refused=true result=EINVAL
  fence_badfd case=closed value=34 path=test-only refused=true result=EINVAL
  fence_badfd_engine error=Backend(Platform(22))
  fence_badfd case=not-sync-file value=34 path=engine refused=true result=EINVAL
  fence_badfd_result a_stayed=true b_usable=yes
  ```

- **F4 (fence-timeout)**, verbatim:

  ```
  fence_timeout rep=1 latch_timeout_ms=2500 hold_ms=5000 timeout_reported=true stayed_pending=true b_latched_in_hold=false latched_after_signal=true second_timeout=false
  fence_timeout rep=2 latch_timeout_ms=10000 hold_ms=5000 timeout_reported=false stayed_pending=true b_latched_in_hold=false latched_after_signal=true second_timeout=false
  ```

  Rep 1: hold start (`fence-timeout-1-start`) at `t_ns=4631121125525`, `latch_timeout sub=46` at
  `t=4633626943167` (2506 ms later), latched 16.0 ms after its signal. Rep 2:
  latched 16.1 ms after its signal. The same as with `sw_sync` on 2026-12-12.
- **implicit-hold.** `implicit_hold hold_ms=5000 b_latched_in_hold=false
  a_released_in_hold=false b_dropped=false signal_to_latch_ms=15.751`;
  `implicit_fence scenario=implicit-hold point=1 access=write dmabufs=2`: the
  KCPU `sync_file` was imported as a write fence into both of frame B's
  dma-bufs and the commit (`fenced=no implicit=write`) waited for it.
  2026-12-12 with `sw_sync`: 15.937 ms (observed 2026-12-12).
- **Cleanup records:** `fence_cleanup signalled_to=24 result=ok` (run 1),
  `signalled_to=3 result=ok` (run 2); every fence was signalled before exit.
- **Traces** (`trace-check.txt`, board): run 1 290 lines, `commit 48`,
  `commit_ok 48`, `commit_err 0`, `latched 48`, `released 94`, `dropped 0`,
  `latch_timeout 1`, `device_lost 0`; run 2 23 lines, `latched 4`, `dropped 0`,
  `latch_timeout 0`; run 3 11 lines, `latched 2`, `dropped 0`; every
  `trace-check` exit 0.
- **check-fence-order** (host): `FENCE-ORDER total=23 violations=0`, exit 0.

## Kernel log (dmesg diff)

New kernel lines per run, taken as `dmesg | tail -n +<lines before + 1>`
(observed 2026-12-21). Per run: VOP2/HDMI mode-set lines when weston stopped
and the harness took the CRTC, and VOP2/DSI lines when weston came back (22, 19
and 18 lines). The Mali lines, verbatim:

```
run 1 (fences)
[ 4628.615803] mali 2d000000.gpu: fence has not yet signalled in 3000ms
[ 4628.615870] mali 2d000000.gpu: ctx:1622_1 kcpu queue:0 still waiting for fence[00000000e63ee165] context#seqno:25#2
[ 4636.551761] mali 2d000000.gpu: fence has not yet signalled in 3000ms
[ 4636.551811] mali 2d000000.gpu: ctx:1622_1 kcpu queue:0 still waiting for fence[000000000eac742a] context#seqno:25#24
[ 4641.415738] mali 2d000000.gpu: fence has not yet signalled in 3000ms
[ 4641.415807] mali 2d000000.gpu: ctx:1622_1 kcpu queue:0 still waiting for fence[000000008d5fc433] context#seqno:25#25
run 2 (implicit)
[ 4658.055650] mali 2d000000.gpu: fence has not yet signalled in 3000ms
[ 4658.055716] mali 2d000000.gpu: ctx:1679_3 kcpu queue:0 still waiting for fence[00000000034a5e21] context#seqno:55#2
[ 4660.069243] mali 2d000000.gpu: kbase_ipa_ctrl_rate_change_worker: GPU frequency cannot change while GPU is off
run 3 (fence-hold 8000 ms)
[ 4702.599418] mali 2d000000.gpu: fence has not yet signalled in 3000ms
[ 4702.599485] mali 2d000000.gpu: ctx:1743_5 kcpu queue:0 still waiting for fence[0000000039f33d3c] context#seqno:64#2
```

- **Count:** 5 `FENCE_WAIT` warning pairs, one for each hold of 5000 ms or more
  (F1, F4 rep 1, F4 rep 2, implicit-hold, run 3's F1); none for the 20 F2 holds
  of 100 ms nor for implicit-override. Expected with
  `CONFIG_MALI_VALHALL_FENCE_DEBUG=y` (design §4), not a FAIL. No WARNING, BUG,
  Oops or error line appeared in any run (observed 2026-12-21).
- **Timing, observed 2026-12-21:** the kernel clock of these lines matches the
  harness's `CLOCK_MONOTONIC` `t_ns` (checked against `/proc/timer_list`
  `now at` and `/proc/uptime`). Each warning came 5.26 to 5.43 s after its
  hold started, not at 3.0 s: for the 5000 ms holds that is 0.26 to 0.43 s
  **after** the gate was signalled and after frame B had latched (F1: signal
  4628.288, latch 4628.304, warning 4628.616), and for the 8000 ms hold it was
  2.6 s before the signal. So the warning text "still waiting" was printed for
  a wait whose gate had already signalled. Why the 3000 ms debug timer fires
  about 2.3 s late was not determined; the source (`V/csf/mali_kbase_csf_kcpu.c`
  `:1445-1501`, design §1 pin) was not re-read for it. It did not delay the
  display: every latch came about one refresh after its signal. Recorded for
  the planner; no code was changed.
- The `kbase_ipa_ctrl_rate_change_worker … GPU is off` line in run 2 is a
  power-management message (inferred: the GPU's power domain was off because no
  GPU job ran, which fits a fence with no GPU work behind it).
- The `ctx:<pid>_<n>` field names the harness's kbase context; the
  `context#seqno` pair names the gate fence's `sw_sync` timeline and point
  (inferred from the design: one gate point per held fence; seqno 2 is the
  first scenario point after the self-test's point 1, inferred).

## Screen (KVM, HDMI)

Stills from the KVM's own MCP picture tool, times are the host's arrival time
of each still (UTC, observed 2026-12-21). Board clock to monotonic mapping: run
3's hold ran 07:34:38.8 to 07:34:46.8, frame B was shown 07:34:46.8 to 07:34:54.8
(from `t_ns` and the board's `date -u` against `/proc/uptime`, inferred to
about 10 ms).

| Still | Time | What it shows |
| --- | --- | --- |
| `kvm-0-before.jpg` | 07:32:53.8 (before any run) | weston's grey patterned desktop background |
| `kvm-1-screen-run-073444.jpg` | 07:34:44.2 | weston background (stale) |
| `kvm-2-screen-run-073451.jpg` | 07:34:51.2 | weston background (stale) |
| `kvm-3-screen-run-073453-frame-a.jpg` | 07:34:53.4 | frame A: red rectangle over green, full screen |
| `kvm-4-screen-run-073456-frame-b.jpg` | 07:34:56.6 | frame B: blue rectangle over yellow, full screen |
| `kvm-5-screen-run-073458-frame-b.jpg` | 07:34:58.4 | frame B |
| `kvm-6-after-restore-073554.jpg` | 07:35:54.9 | weston background again |

- The KVM showed frame A, then frame B, never A after B (observed 2026-12-21):
  the order the held fence demands. The stills lag the HDMI signal by a varying
  amount (stills 1 and 2 show weston although the harness held the screen from
  07:34:38; stills 4 and 5 show B after the harness had already ended at about
  07:34:55), the same stale-frame effect as on 2026-12-13
  ([`in-fence-screen-ok3572-c-2026-12-13.md`](in-fence-screen-ok3572-c-2026-12-13.md)).
  So no still can be placed inside the hold or after the signal by its time,
  and no picture verdict is claimed for "A during the hold" beyond the order;
  the F1 verdict comes from the log and trace.
- Runs 1 and 2 were not photographed.

## Leaving the board as found

Observed 2026-12-21, `end-state.txt`, at 07:35:51Z:

- display-guard: each run printed `DISPLAY-GUARD stopped init.d/S49weston`
  before and `DISPLAY-GUARD restored init.d/S49weston active` after (the state
  files each held `init.d/S49weston`). Weston, `weston-keyboard` and
  `weston-desktop-shell` were running at the end; the KVM showed weston's
  desktop at 07:35:54.9, the same picture as before the runs.
- `drm-harness processes: 0`. The `sw_sync` debugfs `info` lists no timeline
  and no fence (`objs:` and `fences:` empty). The kbase debugfs `ctx/`
  directory lists one context, whose pid part is weston's new pid
  (inferred: weston's own context, not the harness's).
- `/tmp`: the work directory was removed; `ls -la /tmp` before and after list
  the same five entries (`board-tmp-before.txt`, `board-tmp-after.txt`).
- Connectors `connected` as before; `lsmod` the same five modules as before.
  Nothing mounted, no module loaded, no debugfs or sysfs file written, the
  board not rebooted and not power-cycled. The serial console and the KVM
  power were not used. Restarting weston three times rewrites
  `/var/log/weston.log` and gives weston a new pid, as at every boot.

## What this does not show

The fence is a kernel `dma_fence` from a KCPU queue, held by a `FENCE_WAIT` on
a harness-controlled `sw_sync` gate. It is not a GPU job fence and not a
producer: the result says nothing about Mali job completion or GPU-rendered
buffers reaching the display. F3a needs a source that can signal an error.
Whether the source works for a non-root user in group `video` is not measured.
Nothing here counts toward M1, M2 or M3.
