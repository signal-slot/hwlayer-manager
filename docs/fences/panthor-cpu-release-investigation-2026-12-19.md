# panthor `cpu-release`: why `signalled=no` happens (investigation, 2026-12-19)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #469, item `cpu-release-investigation`, written 2026-12-19. Host-only: no board access and
no code change for this page. It counts the `cpu-release` outcomes in the recorded board runs,
checks each hypothesis of the source reading against them, and gives a conclusion.

This is portability evidence only. It makes no M1, M2 or M3 claim.

Inputs:

- Source reading and ranked hypotheses H1 to H6:
  [`panthor-cpu-release-source.md`](panthor-cpu-release-source.md) (tag `read from source`).
- First NanoPC-T6 run, 2026-12-19, kernel `6.18.55-current-rockchip64`, with its raw logs in
  `panthor-producer-run-nanopc-t6-2026-12-19/`:
  [`panthor-producer-run-nanopc-t6-2026-12-19.md`](panthor-producer-run-nanopc-t6-2026-12-19.md).
- NanoPC-T6-2, 2026-12-15, kernel `6.18.65-current-rockchip64`:
  [`panthor-producer-run-nanopc-t6-2-2026-12-15.md`](panthor-producer-run-nanopc-t6-2-2026-12-15.md),
  [`panthor-probe-rerun-nanopc-t6-2-2026-12-15.md`](panthor-probe-rerun-nanopc-t6-2-2026-12-15.md).
- T6 preflight, 2026-12-15 (source reading and probe of the device; it has no `cpu-release`
  line): [`panthor-producer-nanopc-t6-2026-12-15.md`](panthor-producer-nanopc-t6-2026-12-15.md).

Tags: `observed <date>` is a line quoted from the run of that date. `read from source` is a
statement taken from the source page above (which read the driver at `v6.18.55`). `inferred` is
a conclusion drawn here from several records, or about hardware or firmware behaviour that no
source line shows.

## 1. Answer

- **Most likely cause: H1, the GPU's L2 cache hides the CPU write** (inferred). With the default
  mapping the GPU caches the sync word write-back and does not snoop the CPU (read from source),
  so after the GPU itself wrote the word, a CPU write through the write-combined mapping can be
  missed (stale copy) or overwritten (dirty line written back).
- **It is not confirmed.** The record never separates H1 from H2 (nothing wakes a blocked queue),
  H3 (runtime suspend) or H4 (the previous check's cleanup release). Conclusion tag: inferred.
- **Pattern that holds on both boards (observed 2026-12-15 and 2026-12-19):** `no` occurs only
  with the cached mapping after a GPU write to the word in the same process. It never occurs as
  the first check of a process (5 of 5 `yes`), and never with `--uncached-sync` (5 of 5 `yes`,
  T6-2 only).
- **Measurement that would settle it:** see section 5.

## 2. Counts per board and per run

All lines come from `panthor-probe`. "After GPU write" means `hold` and `gpu-release` ran
earlier in the same process (the full probe, `--checks all`). "First check" means
`--checks cpu-release` or `--checks cpu-release,timeout-hold`.

### 2.1 First NanoPC-T6, kernel 6.18.55, observed 2026-12-19, all `mapping=cached`

| Run | Kind | Result | Tag |
|---|---|---|---|
| script step 3 (`panthor-probe.txt`) | full probe, after GPU write | `no`, `value=3`, `then_gpu_signal_ms=2.136` | observed 2026-12-19 |
| `probe-extra/panthor-probe-01` to `-12` | full probe, after GPU write | 12 of 12 `no`, `value=3`, `then_gpu_signal_ms` 1.321 to 2.162 | observed 2026-12-19 |
| `probe-extra/cpu-release-alone-1` to `-3` | first check | 3 of 3 `yes`, `signal_ms` 0.663 to 0.960, `value=1` | observed 2026-12-19 |

Total: **13 `no` in 13 full probes; 3 `yes` in 3 first-check runs.** No uncached run was made
on this board (observed 2026-12-19: every line says `mapping=cached`).

### 2.2 NanoPC-T6-2, kernel 6.18.65, observed 2026-12-15

| Runs | Kind | Mapping | Result | Tag |
|---|---|---|---|---|
| 4 full probes (attempt 1, attempt 2, final, display run) | after GPU write | cached | 2 `no`, 2 `yes` (attempt 1's `yes` has `value=2`: the GPU's own value had already met the wait, so it is not a CPU release) | observed 2026-12-15; the reading of attempt 1 is inferred |
| 2 first-check runs | first check | cached | 2 of 2 `yes` (1.006 and 0.164 ms) | observed 2026-12-15 |
| rerun `probe-cached-1` to `-5` | after GPU write | cached | 4 `no`, 1 `yes` (0.278 ms) | observed 2026-12-15 |
| rerun `probe-uncached-1` to `-5` | after GPU write | uncached | 5 of 5 `yes` (0.054 to 0.536 ms) | observed 2026-12-15 |

The plan's "2 of 6" is the first six lines of this board (rows 1 to 6 of the source page's
section 5: 2 `no`, 4 `yes`). With the rerun included, the T6-2 total is 6 `no` in 9 cached
full probes.

### 2.3 Both boards together

| Group | `no` / runs | Tag |
|---|---|---|
| Cached, after GPU write | 19 / 22 (T6 13 of 13; T6-2 6 of 9) | observed 2026-12-15 and 2026-12-19 |
| Cached, first check | 0 / 5 | observed 2026-12-15 and 2026-12-19 |
| Uncached, after GPU write | 0 / 5 | observed 2026-12-15 |

The T6 run page quotes "15 `no` in 22 probe runs"; that counts the first six T6-2 lines only,
and the rerun's cached runs were not added. The figures above include them. The `no` rate rose
from 6 of 9 (T6-2) to 13 of 13 (T6). That difference is not explained: the kernels differ
(6.18.65 against 6.18.55), the probe build differs (earlier T6-2 lines predate commit
`4c765bd5`), and the sample is small (inferred). In every `no` run the `cpu-release` check
still passed, because the later GPU release ended the wait (observed 2026-12-15 and 2026-12-19).

## 3. Each hypothesis against the record

| Hyp. | Statement (from the source page) | What the record says | Verdict | Tag |
|---|---|---|---|---|
| H1 | L2 hides the CPU write: stale copy (a) or lost write (b) | `no` only for cached after a GPU write (19 of 22); `yes` for first check (5 of 5) and uncached (5 of 5). The T6 repeats that on 6.18.55 (13 of 13 against 3 of 3). The cached mapping and the non-coherent GPU are read from source for 6.18.55 and 6.18.65 | Fits everything; not isolated. Not refuted by any line | cache behaviour inferred; mapping read from source |
| H2 | Nothing wakes a blocked queue | Every `yes` came within 0.054 to 1.006 ms of the write, within the job's submit-to-run time, so none shows the firmware noticing a write made after the queue blocked. No run wrote late. The uncached `yes` runs show only that a write made right after submit works | Undecided | read from source (kernel); inferred (firmware) |
| H3 | Runtime suspend parks the group (50 ms autosuspend) | `then_gpu_signal_ms` 1.321 to 2.162 (T6) and 1.492 to 2.163 (T6-2) against `gpu-release` `signal_ms` 0.236 to 0.713 (T6): consistent with a resume before the release ran. No `runtime_status` sample exists. It cannot explain the cached/uncached split, since the uncached `yes` runs ended in under 1 ms | Possible as an addition; not the primary cause | inferred |
| H4 | The previous check's cleanup release overwrites the CPU value | The uncached runs had the same check order and gave `yes` 5 of 5, while H4 does not depend on the mapping. Not excluded for cached runs, where it looks the same as H1b | Argued against; not excluded | inferred |
| H5 | The group timed out or died | `then_gpu_status=1` after every `no`. The T6 session `dmesg` has one `job timeout` line per full probe (13) and the `cpu-release` window of 2000 ms is under the 5000 ms job timer | Refuted | observed 2026-12-19; timer read from source |
| H6 | The harness sampled too early | The wait polls for the whole 2000 ms. `then_gpu_signal_ms` was 1.3 to 2.2 ms after the late release, so the fence was still pending at 2000 ms | Refuted | read from source; observed 2026-12-19 |

Two new details from the T6 run:

- `value=3` was printed in all 13 `no` runs (observed 2026-12-19). It is read right after the
  write, so it shows only that the CPU's load returned its own store; it does not show what
  memory or the GPU holds at the end of the window (read from source, source page §2.3).
- The first-check runs printed `value=1`, not 3 (observed 2026-12-19). This is the CPU's
  read of the point before the write (the point is the highest value used + 1, source page
  §2.2). It is not new evidence for the cause (inferred).

## 4. What the T6 run adds

- It repeats the 2026-12-15 split on a second board with a different kernel
  (observed 2026-12-19): cached after a GPU write `no`, first check `yes`.
- It gives no run that could contradict H1. A contradiction would be a `no` with
  `--uncached-sync` or a `no` as the first check of a process; the T6 run made neither kind.
- It adds no data on H2 or H3. The `probe-extra/` runs only repeat the same checks.
- Reading of the T6 `dmesg` capture: script step 9 wrote an empty file because the "before" list
  was empty (observed 2026-12-19, T6 run page). The session capture was read by hand and holds
  only `job timeout` lines from `timeout-hold`.

## 5. Conclusion and what would settle it

**Conclusion (inferred): H1 is the most likely cause. The cause is not determined.** The record
shows which runs give `no` (cached, after a GPU write) but cannot tell a stale GPU cache copy,
a written-back older value, or a missing wake of the blocked queue apart.

Board measurements that would settle it (each needs a probe change, not made here):

1. Print `read_value()` at the end of the 2000 ms window, in a cached `no` run. `2` means the
   word was overwritten in memory (H1b or H4); `3` with the wait still pending means a stale GPU
   copy or H2.
2. Uncached runs that write the value only after the queue has blocked, at about 20 ms
   (group resident) and about 200 ms (past the 50 ms autosuspend). `no` at 20 ms confirms H2;
   `yes` at 20 ms and `no` at 200 ms confirms H3.
3. Cached runs where the probe waits for the previous cleanup release, or sleeps a few ms, before
   `cpu-release`. If `no` disappears, H4 (or H1b) is the cause.
4. A read-only sample of the GPU's `power/runtime_status` in sysfs during the window (H3).
5. A read-only check that the board's GPU device-tree node has no `dma-coherent` property
   (H1 premise; the source page used the upstream tree).

Until one of these is done, a CPU write to the sync word is not a release path that a scenario can
rely on. The harness's fence source already releases only through GPU jobs (read from source,
source page §2.4).

## 6. Not claimed

- No new board run, no timing and no code change. Every count is from the dated pages named
  above; the source reading is from `panthor-cpu-release-source.md`.
- The firmware behaviour of Mali CSF (whether it polls a blocked `SYNC_WAIT`) was not read.
- This page makes no M1, M2 or M3 claim.
