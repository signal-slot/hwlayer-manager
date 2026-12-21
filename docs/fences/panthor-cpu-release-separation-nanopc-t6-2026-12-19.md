# panthor `cpu-release`: board runs that separate H1 to H4 (NanoPC-T6, 2026-12-19)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #469, item `t6-cpu-release-separation`. On 2026-12-19 the first NanoPC-T6 ran the
measurements of [`panthor-cpu-release-investigation-2026-12-19.md`](panthor-cpu-release-investigation-2026-12-19.md)
§5, over ssh only. No display, KVM, console or power was used. It ran the `panthor-probe`
options added at commit `befc090c` (`--late-write-ms`, `--settle-ms`, `value_end=`, `rpm_before=`
and `rpm_after=`). The hypotheses H1 to H4 and their decision rules come from
[`panthor-cpu-release-source.md`](panthor-cpu-release-source.md) §4 and the investigation §5.

This is portability evidence only. It makes no M1, M2 or M3 claim.

Tags: `observed 2026-12-19` means a line from the raw files of this run. `read from source`
means a statement taken from the source page, which read the driver at `v6.18.55`. `inferred`
means a conclusion drawn here.

## 1. Setup

| Item | Value | Tag |
|---|---|---|
| Kernel | `6.18.55-current-rockchip64`, aarch64, `panthor` on `renderD128`, `gpu_id=0xa8670005`, `csf_id=0x40a0412` | observed 2026-12-19 |
| Harness | `drm-harness` at `befc090c`, built with `scripts/cross-aarch64.sh` (static musl), copied to a scratch directory on the board and removed afterwards | observed 2026-12-19 |
| Runs | 60 `panthor-probe` processes, one at a time with 1 s between them, 5 per option set. Before each process the GPU was `suspended` (60 of 60) | observed 2026-12-19 |
| GPU device-tree node | `dma-coherent` **absent**; `power/autosuspend_delay_ms` 50, `power/control` `auto` (read-only reads through the device's `of_node` link and sysfs) | observed 2026-12-19 |
| dmesg in the session | 5 `job timeout` lines, one per `cached-all` process (`timeout-hold`, as expected). Nothing else | observed 2026-12-19 |

Raw outputs: `panthor-cpu-release-separation-nanopc-t6-2026-12-19/`.
That directory has one file per process, named `<set>-<n>.txt`. It also holds `run-commands.sh.txt`
(the exact commands), `dt-dma-coherent.txt`, `environment.txt` and `dmesg-during.txt`. Every
`PANTHOR-PROBE` line of every check was `PASS` (observed 2026-12-19). In a `signalled=no` run,
the later GPU release still ended the wait.

"After GPU write" means that `hold` and `gpu-release` ran before `cpu-release` in the same
process, so the GPU had written 2 to the sync word. `cached-all` runs every check (`--checks
all`), as the earlier runs did. The `*-gpuwrite*` sets use `--checks hold,gpu-release,cpu-release`.
"First check" means `--checks cpu-release`.

## 2. Every `cpu-release` line, classified

All rows are observed 2026-12-19. `value` is the read right after the CPU write. `value_end` is
the read at the end of the 2000 ms window, through the same CPU mapping. That mapping is
write-combined, so the read comes from memory (read from source, source page §3.6). The
`rpm` columns give the GPU device's `power/runtime_status` just before the write and after the
window.

| Set (files) | Mapping | Prior GPU write | Option | Result | `value` / `value_end` | `rpm_before` → `rpm_after` | Time |
|---|---|---|---|---|---|---|---|
| `cached-all-1..5` | cached | yes | none (full probe) | **5 of 5 `no`** | 3 / 3 | active → suspended | `then_gpu_signal_ms` 1.383 to 2.232 |
| `cached-gpuwrite-1..5` | cached | yes | none | **5 of 5 `no`** | 3 / 3 | active → suspended | `then_gpu_signal_ms` 0.938 to 1.703 |
| `cached-first-1..5` | cached | no | none | **5 of 5 `yes`** | 1 / 1 | resuming → active | `signal_ms` 1.384 to 1.737 |
| `uncached-gpuwrite-1..5` | uncached | yes | none | **5 of 5 `yes`** | 3 / 3 | active → active | `signal_ms` 1.244 to 1.725 |
| `uncached-gpuwrite-late20-1..5` | uncached | yes | `--late-write-ms 20` | **5 of 5 `no`** | 3 / 3 | active → suspended | `then_gpu_signal_ms` 1.677 to 2.145 |
| `uncached-gpuwrite-late200-1..5` | uncached | yes | `--late-write-ms 200` | **5 of 5 `no`** | 3 / 3 | suspended → suspended | `then_gpu_signal_ms` 1.662 to 2.245 |
| `uncached-first-late200-1..5` | uncached | no | `--late-write-ms 200` | **5 of 5 `no`** | 1 / 1 | suspended → suspended | `then_gpu_signal_ms` 1.791 to 2.171 |
| `cached-gpuwrite-late20-1..5` | cached | yes | `--late-write-ms 20` | **5 of 5 `no`** | 3 / 3 | active → suspended | `then_gpu_signal_ms` 1.317 to 1.769 |
| `cached-gpuwrite-late200-1..5` | cached | yes | `--late-write-ms 200` | **5 of 5 `no`** | 3 / 3 | suspended → suspended | `then_gpu_signal_ms` 1.617 to 2.346 |
| `cached-gpuwrite-settle20-1..5` | cached | yes | `--settle-ms 20` | **5 of 5 `no`** | 3 / 3 | active → suspended | `then_gpu_signal_ms` 1.394 to 1.995 |
| `cached-gpuwrite-settle500-1..5` | cached | yes | `--settle-ms 500` | **5 of 5 `yes`** | 3 / 3 | resuming → active | `signal_ms` 1.328 to 1.793 |
| `cached-gpuwrite-settle2000-1..5` | cached | yes | `--settle-ms 2000` | **5 of 5 `yes`** | 3 / 3 | resuming → active | `signal_ms` 1.019 to 1.870 |

Totals (observed 2026-12-19): 40 `no` and 20 `yes` in 60 runs. Every set was the same in all 5
of its runs. `gpu-release` `signal_ms` was 0.228 to 0.795. `value_end` equalled `value` in 60 of
60 runs, and in no run was it below the point written.

Two patterns in the table (observed 2026-12-19):

- Every `yes` run has the write landing before the queue could have blocked on its wait. In 15
  of those runs the GPU was `resuming` at the write. In the other 5 (uncached, immediate) the
  write came right after the submit. Every run that wrote 20 ms or later after the submit gave
  `no`, in either mapping.
- In all 40 `no` runs the GPU was `suspended` at the end of the window while the fence was still
  pending. Only the `yes` runs ended `active`.

## 3. Decision rules applied

The rules are numbered as in the investigation §5. Their confirm and refute columns come from
the source page §4.

| Rule | Measurement | Result | Reading | Tag |
|---|---|---|---|---|
| 1 | `value_end` in a cached `no` run | `3` in 10 of 10 cached immediate-write `no` runs, and in all 40 `no` runs | Rule: "`3` with the wait still pending means a stale GPU copy or H2". The word was not put back to 2 in memory, so it was not overwritten (against H1b and H4) | observed 2026-12-19; reading inferred |
| 2 | Uncached, write at 20 ms and at 200 ms | 20 ms: 5 of 5 `no`. 200 ms: 5 of 5 `no` | Rule: "`no` at 20 ms confirms H2". `yes` at 20 ms with `no` at 200 ms (the H3 pattern) did not occur | observed 2026-12-19; reading per the rule |
| 3 | Cached, `--settle-ms` before `cpu-release` | 20 ms: 5 of 5 `no`. 500 ms and 2000 ms: 10 of 10 `yes` | Rule: "if `no` disappears, H4 (or H1b)". It disappears only once the GPU has runtime-suspended between the checks (`rpm_before=resuming`). It persists at 20 ms, when the cleanup release (a GPU job that ends in under 1 ms) is complete. Rule 1 also excludes an overwrite. The disappearance therefore follows the suspend, not the cleanup timing | observed 2026-12-19; reading inferred |
| 4 | `runtime_status` during the window | `suspended` at the end of the window in 40 of 40 `no` runs. `active` before the write in the 20 ms runs that still gave `no` | The suspend path of H3 happens. It is not the cause on its own: `no` also occurs when the group was resident at the write | observed 2026-12-19; reading inferred |
| 5 | `dma-coherent` on the GPU node | absent | The H1 premise holds on this board: the GPU does not snoop, and the CPU mapping is write-combined | observed 2026-12-19; consequence read from source |

## 4. Verdict per hypothesis

| Hyp. | Verdict | Why | Tag |
|---|---|---|---|
| **H2** (nothing wakes a blocked queue) | **Confirmed** | A CPU write made after the queue blocked never ended the wait: 25 of 25 runs with `--late-write-ms` (20 and 200 ms, both mappings, with and without a prior GPU write). This includes 5 uncached runs where the GPU was `active` at the write. The memory held the point the whole time (`value_end` = point). The source page's refute condition, a `yes` in a delayed-write uncached run, did not occur | observed 2026-12-19; that the kernel has no CPU-write hook is read from source; that the firmware does not poll a blocked wait is inferred from these runs |
| **H1a** (stale GPU L2 copy) | **Supported, as the reason the first wait check misses the write** | With an immediate write after a GPU write, cached gave 10 of 10 `no` and uncached gave 5 of 5 `yes`. Both had `rpm_before=active` and the same check order; only the mapping differed. After a runtime suspend (`--settle-ms` 500 and 2000, and every first check) cached gave `yes`. That fits an L2 line that is dropped across the suspend. `dma-coherent` is absent | observed 2026-12-19; the cache behaviour is inferred |
| **H1b** (lost write: a dirty line written back over the CPU value) | **Refuted** | `value_end` equalled the written point in 60 of 60 runs. In every `no` run that read came after the GPU had runtime-suspended, and suspend cleans L2 (read from source, source page H3), so a dirty line with 2 would have shown as `value_end=2` | observed 2026-12-19; the flush-on-suspend step is read from source; the conclusion is inferred |
| **H3** (runtime suspend parks the group) | **Path observed; not a separate cause** | The GPU runtime-suspended with the wait still pending in 40 of 40 `no` runs. But `no` also happened with the device `active` at the write (20 ms runs), and the H3-specific pattern (`yes` at 20 ms, `no` at 200 ms) did not occur. H2 alone explains every `no`. The refute condition (`active` for the whole window of a `no` run) did not occur either | observed 2026-12-19; reading inferred |
| **H4** (the previous check's cleanup release overwrites) | **Refuted** | `value_end` was never 2, uncached immediate runs gave 5 of 5 `yes`, and cached `--settle-ms 20` (cleanup done) still gave 5 of 5 `no`. The `--settle-ms` 500/2000 `yes` runs follow the runtime suspend instead (rule 3 row above) | observed 2026-12-19; reading inferred |

## 5. Conclusion

**On this board, `signalled=no` has two parts** (inferred, from the observed 2026-12-19 runs):

1. **H2 is the mechanism that keeps the wait pending.** Once the queue has evaluated its
   `SYNC_WAIT` and blocked, a CPU write to the sync word is never noticed. This holds even when
   the word is in memory, with either mapping, and with the GPU active or suspended. Only a GPU
   job (a sync update) ends the wait.
2. **H1a decides whether the first evaluation already sees the CPU value.** With the default
   cached GPU mapping, and with the GPU still powered since its own earlier write to the word,
   the first `SYNC_WAIT` read misses the CPU's write. With `--uncached-sync`, or after a runtime
   suspend, it sees the write. That explains the earlier split: cached after a GPU write gave
   `no`, while first checks and uncached runs gave `yes`. A `yes` therefore only happens when the
   CPU write wins the race with the first wait check.

H3 is a side effect: the blocked group lets the GPU suspend. H1b and H4 are refuted by
`value_end`. The earlier record, with T6 13 of 13 `no` and T6-2 6 of 9 `no` (investigation §2),
fits this: whether the write wins the race depends on timing and on whether the GPU suspended in
between (inferred).

Consequence (inferred): a CPU write to the sync word is not a release path. The harness's fence
source releases only through GPU jobs (read from source, source page §2.4), and nothing here
changes that.

## 6. Not claimed

- Only one board (the first NanoPC-T6) and one kernel (`6.18.55`) were used, with 5 runs per set.
  The NanoPC-T6-2 (`6.18.65`) was not rerun.
- The CSF firmware was not read. That it does not poll a blocked wait is inferred from the
  behaviour above.
- That the GPU L2 drops the line across a suspend is inferred, not read.
- No code, the investigation page and `status.md` were not changed.
- This page makes no M1, M2 or M3 claim.
