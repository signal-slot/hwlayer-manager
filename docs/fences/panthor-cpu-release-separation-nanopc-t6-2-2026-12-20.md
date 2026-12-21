# panthor `cpu-release`: H1 to H4 separation rerun on the NanoPC-T6-2 (6.18.65, 2026-12-20)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #476, item `t6-2-cpu-release-separation`. On 2026-12-20 the NanoPC-T6-2 reran, over ssh
only, the same separation measurements that
[`panthor-cpu-release-separation-nanopc-t6-2026-12-19.md`](panthor-cpu-release-separation-nanopc-t6-2026-12-19.md)
ran on the first NanoPC-T6 (`6.18.55`). The commands and their order are those of
[`investigation §5`](panthor-cpu-release-investigation-2026-12-19.md). They are kept unchanged in
this page's `run-commands.sh.txt`. No display, KVM, console or power was used, and the board has
no HDMI sink. The hypotheses H1 to H4 and their decision rules come from
[`panthor-cpu-release-source.md`](panthor-cpu-release-source.md) §4 and the investigation §5.

This is portability evidence only. It makes no M1, M2 or M3 claim.

Tags: `observed 2026-12-20` means a line from the raw files of this run. `read from source` means
a statement taken from the source page, which read the driver at `v6.18.55`. That page did not
read `v6.18.65`, so its statements are not checked against this board's kernel (not measured).
`inferred` means a conclusion drawn here.

## 1. Setup

| Item | Value | Tag |
|---|---|---|
| Kernel | `6.18.65-current-rockchip64`, aarch64, `panthor` on `renderD128`, `gpu_id=0xa8670005`, `csf_id=0x40a0412` (the same GPU and firmware IDs as the 6.18.55 run) | observed 2026-12-20 |
| Harness | `drm-harness` at `f2f5f4c5` (the integration tip), built with `scripts/cross-aarch64.sh` (static musl, `aarch64-unknown-linux-musl`), copied to a scratch directory on the board and removed afterwards. Since `befc090c` the `panthor-probe` code paths used here have not changed. The later harness commits touch the v3d source and the F2 judge | observed 2026-12-20; "unchanged" read from `git log` |
| Runs | 60 `panthor-probe` processes, one at a time with 1 s between them, 5 per option set, in the order of `run-commands.sh.txt`. Before each process the GPU was `suspended` (60 of 60). Every process exited 0 | observed 2026-12-20 |
| GPU device-tree node | `/gpu@fb000000`, `compatible` `rockchip,rk3588-mali arm,mali-valhall-csf`, `status` `okay`. `dma-coherent` **absent**. `power/autosuspend_delay_ms` 50, `power/control` `auto` (read-only reads through the device's `of_node` link and sysfs) | observed 2026-12-20 |
| dmesg in the session | 5 `job timeout` lines, one per `cached-all` process (`timeout-hold`, as expected). Nothing else | observed 2026-12-20 |
| Session | 2026-12-20, 19:30 to 19:33 UTC (board clock). The GPU was `suspended` before and after the session | observed 2026-12-20 |

Raw outputs: `panthor-cpu-release-separation-nanopc-t6-2-2026-12-20/`.
That directory has one file per process, named `<set>-<n>.txt`, passed through
`scripts/redact-board-log.sh`. It also holds `run-commands.sh.txt` (the exact commands, the same
file as the 6.18.55 run), `dt-dma-coherent.txt`, `environment.txt`, `dmesg-lines-before.txt` and
`dmesg-during.txt`. Every `PANTHOR-PROBE` line of every check was `PASS` (observed 2026-12-20):
60 `cpu-release`, 50 `hold`, 50 `gpu-release`, 5 `destroy-status` and 5 `timeout-hold`. In a
`signalled=no` run, the later GPU release still ended the wait.

"After GPU write" means that `hold` and `gpu-release` ran before `cpu-release` in the same
process, so the GPU had written 2 to the sync word. `cached-all` runs every check (`--checks
all`). The `*-gpuwrite*` sets use `--checks hold,gpu-release,cpu-release`. "First check" means
`--checks cpu-release`.

## 2. Every `cpu-release` line, classified

All rows are observed 2026-12-20. `value` is the read right after the CPU write. `value_end` is
the read at the end of the 2000 ms window, through the same CPU mapping. The `rpm` columns give
the GPU device's `power/runtime_status` just before the write and after the window. The last
column gives the 6.18.55 result of the same set from the 2026-12-19 page.

| Set (files) | Mapping | Prior GPU write | Option | Result | `value` / `value_end` | `rpm_before` → `rpm_after` | Time | 6.18.55 (2026-12-19) |
|---|---|---|---|---|---|---|---|---|
| `cached-all-1..5` | cached | yes | none (full probe) | **5 of 5 `no`** | 3 / 3 | active → suspended | `then_gpu_signal_ms` 1.331 to 1.994 | 5 of 5 `no` |
| `cached-gpuwrite-1..5` | cached | yes | none | **5 of 5 `no`** | 3 / 3 | active → suspended | `then_gpu_signal_ms` 1.338 to 2.294 | 5 of 5 `no` |
| `cached-first-1..5` | cached | no | none | **5 of 5 `yes`** | 1 / 1 | resuming → active | `signal_ms` 1.124 to 1.803 | 5 of 5 `yes` |
| `uncached-gpuwrite-1..5` | uncached | yes | none | **5 of 5 `yes`** | 3 / 3 | active → active | `signal_ms` 1.047 to 1.499 | 5 of 5 `yes` |
| `uncached-gpuwrite-late20-1..5` | uncached | yes | `--late-write-ms 20` | **5 of 5 `no`** | 3 / 3 | active → suspended | `then_gpu_signal_ms` 1.455 to 1.727 | 5 of 5 `no` |
| `uncached-gpuwrite-late200-1..5` | uncached | yes | `--late-write-ms 200` | **5 of 5 `no`** | 3 / 3 | suspended → suspended | `then_gpu_signal_ms` 1.417 to 2.160 | 5 of 5 `no` |
| `cached-gpuwrite-late20-1..5` | cached | yes | `--late-write-ms 20` | **5 of 5 `no`** | 3 / 3 | active → suspended | `then_gpu_signal_ms` 1.267 to 2.132 | 5 of 5 `no` |
| `cached-gpuwrite-late200-1..5` | cached | yes | `--late-write-ms 200` | **5 of 5 `no`** | 3 / 3 | suspended → suspended | `then_gpu_signal_ms` 0.937 to 2.182 | 5 of 5 `no` |
| `cached-gpuwrite-settle20-1..5` | cached | yes | `--settle-ms 20` | **5 of 5 `no`** | 3 / 3 | active → suspended | `then_gpu_signal_ms` 1.046 to 2.200 | 5 of 5 `no` |
| `cached-gpuwrite-settle500-1..5` | cached | yes | `--settle-ms 500` | **5 of 5 `yes`** | 3 / 3 | resuming → active (4 runs); suspended → active (run 2) | `signal_ms` 1.163 to 1.902 | 5 of 5 `yes` (all resuming → active) |
| `cached-gpuwrite-settle2000-1..5` | cached | yes | `--settle-ms 2000` | **5 of 5 `yes`** | 3 / 3 | resuming → active | `signal_ms` 1.364 to 1.539 | 5 of 5 `yes` |
| `uncached-first-late200-1..5` | uncached | no | `--late-write-ms 200` | **5 of 5 `no`** | 1 / 1 | suspended → suspended | `then_gpu_signal_ms` 1.649 to 1.779 | 5 of 5 `no` |

Totals (observed 2026-12-20): 40 `no` and 20 `yes` in 60 runs. Every set was the same in all 5
of its runs, and every set gave the same result as on 6.18.55. `gpu-release` `signal_ms` was
0.141 to 0.789 (50 runs). `value_end` equalled `value` in 60 of 60 runs, and in no run was it
below the point written.

The only difference from the 6.18.55 table (observed 2026-12-20): `cached-gpuwrite-settle500-2`
read `rpm_before=suspended` instead of `resuming`. That run still gave `yes`. On both readings
the GPU had runtime-suspended in the 500 ms pause, so it falls in the same class (the write lands
on a GPU that has been through a suspend). That the sysfs read simply came before the resume
started is inferred.

The two patterns of the 6.18.55 page hold here too (observed 2026-12-20):

- Every `yes` run has the write landing before the queue could have blocked on its wait. In 15
  of those runs the GPU had suspended before the write (14 `resuming`, 1 `suspended`). In the
  other 5 (uncached, immediate) the write came right after the submit. Every run that wrote
  20 ms or later after the submit gave `no`, in either mapping.
- In all 40 `no` runs the GPU was `suspended` at the end of the window while the fence was still
  pending. Only the `yes` runs ended `active`.

## 3. Decision rules applied

The rules are numbered as in the investigation §5. Their confirm and refute columns come from
the source page §4.

| Rule | Measurement | Result | Reading | Tag |
|---|---|---|---|---|
| 1 | `value_end` in a cached `no` run | `3` in 10 of 10 cached immediate-write `no` runs, and in all 40 `no` runs | The word was not put back to 2 in memory, so it was not overwritten (against H1b and H4). Same as 6.18.55 | observed 2026-12-20; reading inferred |
| 2 | Uncached, write at 20 ms and at 200 ms | 20 ms: 5 of 5 `no`. 200 ms: 5 of 5 `no` | Rule: "`no` at 20 ms confirms H2". The H3 pattern (`yes` at 20 ms, `no` at 200 ms) did not occur | observed 2026-12-20; reading per the rule |
| 3 | Cached, `--settle-ms` before `cpu-release` | 20 ms: 5 of 5 `no`. 500 ms and 2000 ms: 10 of 10 `yes` | `no` disappears only once the GPU has runtime-suspended between the checks (`rpm_before` `resuming` or `suspended`). It persists at 20 ms, when the cleanup release (a GPU job that ends in under 1 ms) is complete. With rule 1 excluding an overwrite, the disappearance follows the suspend, not the cleanup timing | observed 2026-12-20; reading inferred |
| 4 | `runtime_status` during the window | `suspended` at the end of the window in 40 of 40 `no` runs. `active` before the write in the 20 ms runs and the immediate cached runs that still gave `no` | The suspend path of H3 happens. It is not the cause on its own: `no` also occurs when the group was resident at the write | observed 2026-12-20; reading inferred |
| 5 | `dma-coherent` on the GPU node | absent | The H1 premise holds on this board too: the GPU does not snoop, and the CPU mapping is write-combined | observed 2026-12-20; consequence read from source |

## 4. Verdict per hypothesis

| Hyp. | Verdict | Why | Tag |
|---|---|---|---|
| **H2** (nothing wakes a blocked queue) | **Confirmed, as on 6.18.55** | A CPU write made after the queue blocked never ended the wait: 25 of 25 runs with `--late-write-ms` (20 and 200 ms, both mappings, with and without a prior GPU write), including 5 uncached runs with the GPU `active` at the write. `value_end` = point throughout. The refute condition, a `yes` in a delayed-write uncached run, did not occur | observed 2026-12-20; that the kernel has no CPU-write hook is read from source (v6.18.55, not re-read for v6.18.65); that the firmware does not poll a blocked wait is inferred |
| **H1a** (stale GPU L2 copy) | **Supported, as the reason the first wait check misses the write; as on 6.18.55** | With an immediate write after a GPU write, cached gave 10 of 10 `no` and uncached gave 5 of 5 `yes`, both with `rpm_before=active` and the same check order; only the mapping differed. After a runtime suspend (`--settle-ms` 500 and 2000, and every first check) cached gave `yes`. `dma-coherent` is absent | observed 2026-12-20; the cache behaviour is inferred |
| **H1b** (lost write: a dirty line written back over the CPU value) | **Refuted, as on 6.18.55** | `value_end` equalled the written point in 60 of 60 runs, read after the GPU had runtime-suspended in every `no` run. Suspend cleans L2 (read from source), so a dirty line with 2 would have shown as `value_end=2` | observed 2026-12-20; flush-on-suspend read from source; conclusion inferred |
| **H3** (runtime suspend parks the group) | **Path observed; not a separate cause; as on 6.18.55** | The GPU runtime-suspended with the wait still pending in 40 of 40 `no` runs. `no` also happened with the device `active` at the write, and the H3-specific pattern did not occur. H2 alone explains every `no` | observed 2026-12-20; reading inferred |
| **H4** (the previous check's cleanup release overwrites) | **Refuted, as on 6.18.55** | `value_end` was never 2, uncached immediate runs gave 5 of 5 `yes`, and cached `--settle-ms 20` still gave 5 of 5 `no` | observed 2026-12-20; reading inferred |

## 5. Conclusion and comparison with 6.18.55

**The 6.18.65 kernel on the NanoPC-T6-2 gives the same separation as the 6.18.55 kernel on the
first NanoPC-T6** (observed 2026-12-20 against the observed 2026-12-19 page): the same 40 `no` /
20 `yes`, set by set, 5 of 5 in every set, with the same `value` / `value_end` and the same
runtime-PM pattern. The one difference is a single `rpm_before=suspended` in place of `resuming`
in a `yes` run, which does not change any class.

So the two-part reading of the 2026-12-19 page carries over to this board and kernel (inferred):

1. **H2 keeps the wait pending.** Once the queue has evaluated its `SYNC_WAIT` and blocked, a CPU
   write to the sync word is never noticed. Only a GPU job (a sync update) ends the wait.
2. **H1a decides whether the first evaluation already sees the CPU value.** With the default
   cached GPU mapping and the GPU still powered since its own earlier write, the first
   `SYNC_WAIT` read misses the CPU write. With `--uncached-sync`, or after a runtime suspend, it
   sees it.

H3 is a side effect; H1b and H4 are refuted. The earlier split on this board (6 of 9 `no` in the
investigation §2) fits the same race (inferred). A CPU write to the sync word is not a release
path on either kernel (inferred). The harness's fence source releases only through GPU jobs
(read from source, source page §2.4).

## 6. Not claimed

- One board (the NanoPC-T6-2) and one kernel (`6.18.65`), 5 runs per set. The two kernels ran
  on two different boards, so a board difference and a kernel difference are not separated
  (not measured).
- The driver at `v6.18.65` and the CSF firmware were not read. The source statements above come
  from the `v6.18.55` reading.
- That the GPU L2 drops the line across a suspend is inferred, not read.
- No code and no existing page were changed. The 2026-12-19 page is linked, not edited.
- This page makes no M1, M2 or M3 claim.

## End state (ssh check, 2026-12-20)

This check was taken by a later session over ssh on 2026-12-20, about three hours after the run
(`session_utc` 19:30 to 19:33 in `environment.txt`; the check read 22:31 UTC on the board's clock).
It is not the run's own closing check, which may sit in a handoff note this repository does not
hold. It was read-only: nothing was rebooted, installed, loaded or started, and the boot
configuration was not touched. Host name, address and serial number are left out.

Quoted as printed (observed 2026-12-20):

```
$ uname -r
6.18.65-current-rockchip64
$ uptime
 07:31:22 up 10 days, 20:00,  1 user,  load average: 0.18, 0.17, 0.13
$ cat /proc/sys/kernel/random/boot_id
c09922c8-4043-4c4b-bfd9-3c3042e22ff3
$ systemctl is-system-running
running
$ display-guard.sh detect      (exit 0, printed nothing)
```

| Item | Reading | Tag |
|---|---|---|
| Kernel | `6.18.65-current-rockchip64`, the same as `kernel=` in `environment.txt` | observed 2026-12-20 |
| Uptime | 10 days 20:00 at the check, so the boot was about 10 days before the check and well before the run. That is consistent with no reboot between the run and the check. The run's own boot id was not recorded, so a reboot is not excluded by a boot id comparison | uptime observed 2026-12-20; no reboot inferred |
| Boot id | recorded above for a later comparison | observed 2026-12-20 |
| System state | `running` | observed 2026-12-20 |
| display-guard | `detect` printed nothing (exit 0): no display unit active, so nothing for the guard to stop or restore. The board has no HDMI sink; its DRM connectors read `disconnected` (two of them) in sysfs | observed 2026-12-20 |

The board was left as found by this check (inferred from the read-only commands used).
