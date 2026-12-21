# panthor-probe rerun on nanopc-t6-2: cached vs uncached sync word (2026-12-15)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #460, item `board-t6-2-probe-rerun`, 2026-12-15. One board session on nanopc-t6-2
(NanoPC-T6 LTS, RK3588, Mali-G610 under `panthor`). It reruns `drm-harness panthor-probe --checks
all` 5 times with the sync-word buffer mapped as before (`mapping=cached`) and 5 times with
`--uncached-sync` (`mapping=uncached`), to settle the open `timeout-hold` finding of
[`panthor-timeout-hold-source.md`](panthor-timeout-hold-source.md) (H1 stale CPU read vs H2 stale
GPU copy of the stream). No display scenario ran: both HDMI connectors were `disconnected`, so F1-F4
and implicit sync were not run and no connector or EDID setting was touched. This is portability
evidence only, with no M1, M2 or M3 claim. The earlier dated pages are not changed.

Tags: `observed` (read from a log file in
`panthor-probe-rerun-nanopc-t6-2-2026-12-15/`, board
session of 2026-12-15), `read from source` (repository commit `6033f0b8`), `inferred`.

## 1. Setup

| Item | Value | Tag |
|---|---|---|
| Binary | `drm-harness` from commit `6033f0b8`, built with `scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness` (aarch64-unknown-linux-musl, static) | observed |
| Kernel | `6.18.65-current-rockchip64`; `card0` rockchip-drm, `card1` and `renderD128` panthor (`environment.txt`) | observed |
| GPU | `gpu_id=0xa8670005 csf_id=0x40a0412`, node `/dev/dri/renderD128` (the `panthor_probe` line of each log) | observed |
| Connectors | `card0-HDMI-A-1` and `card0-HDMI-A-2` `disconnected` before and after the session (`environment.txt`) | observed |
| Display guard | `display-guard.sh stop` before the first run and `restore` after the last, state file in the board's output directory: both printed `DISPLAY-GUARD none` (no display unit active), exit 0 (`display-guard.txt`, `exit-status.txt`) | observed |
| Order | All checks in the probe's fixed order: `hold`, `gpu-release`, `cpu-release`, `destroy-status`, `timeout-hold`, so `destroy-status` comes right before `timeout-hold`, where the earlier FAILs happened (`tools/drm-harness/src/panthor_probe.rs`, `CHECKS`) | read from source; the printed order is observed |
| Runs | `probe-cached-1..5` (no flag), then `probe-uncached-1..5` (`--uncached-sync`), one process each, 1 s apart, hold 1000 ms (default). Board output in an absolute `/tmp/...` directory, fetched to the host, then removed on the board | observed |
| What `--uncached-sync` maps | The one `VM_BIND` of the shared BO gets `DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED`, so the sync word **and** the stream slots are GPU-uncached; the CPU mapping is unchanged (`crates/composition-fd/src/panthor.rs`, module docs "Uncached sync word") | read from source |
| What `timeout-hold` takes as its point | The probe's own record of the highest point it submitted or released, not `read_value() + 1` (`Recorded`, `next_point`, commit `4c765bd5`). `value_before`/`value_after` are CPU reads printed as diagnostics only | read from source |
| Exit status | 0 for all 10 runs, stop and restore (`exit-status.txt`) | observed |

## 2. Runs: cached (`mapping=cached`)

Every line ended with `mapping=cached`; it is left out of the tables.

### probe-cached-1 (`probe-cached-1.txt`)

| Check | PANTHOR-PROBE line (after `<check>`) |
|---|---|
| hold | `PASS held_ms=1001.293 status=pending value=0` |
| gpu-release | `PASS signal_ms=0.474 status=1 value=2` |
| cpu-release | `PASS signalled=no within_ms=2000 value=3 then_gpu_signal_ms=1.492 status=1` |
| destroy-status | `PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.280 recreate=ok new_job=signalled` |
| timeout-hold | `PASS held_ms=5158.887 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no point=6 value_before=5 value_after=5 elapsed_ms=5158.887 fence_status=-110` |

### probe-cached-2 (`probe-cached-2.txt`)

| Check | PANTHOR-PROBE line (after `<check>`) |
|---|---|
| hold | `PASS held_ms=1001.221 status=pending value=0` |
| gpu-release | `PASS signal_ms=0.390 status=1 value=2` |
| cpu-release | `PASS signalled=no within_ms=2000 value=3 then_gpu_signal_ms=2.163 status=1` |
| destroy-status | `PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.253 recreate=ok new_job=signalled` |
| timeout-hold | `PASS held_ms=5189.182 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no point=6 value_before=5 value_after=5 elapsed_ms=5189.182 fence_status=-110` |

### probe-cached-3 (`probe-cached-3.txt`)

| Check | PANTHOR-PROBE line (after `<check>`) |
|---|---|
| hold | `PASS held_ms=1001.341 status=pending value=0` |
| gpu-release | `PASS signal_ms=0.578 status=1 value=2` |
| cpu-release | `PASS signalled=no within_ms=2000 value=3 then_gpu_signal_ms=1.693 status=1` |
| destroy-status | `PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.132 recreate=ok new_job=signalled` |
| timeout-hold | `PASS held_ms=5189.055 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no point=6 value_before=5 value_after=5 elapsed_ms=5189.055 fence_status=-110` |

### probe-cached-4 (`probe-cached-4.txt`)

| Check | PANTHOR-PROBE line (after `<check>`) |
|---|---|
| hold | `PASS held_ms=1001.326 status=pending value=0` |
| gpu-release | `PASS signal_ms=0.678 status=1 value=2` |
| cpu-release | `PASS signalled=no within_ms=2000 value=3 then_gpu_signal_ms=1.916 status=1` |
| destroy-status | `PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.433 recreate=ok new_job=signalled` |
| timeout-hold | `PASS held_ms=5191.000 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no point=6 value_before=5 value_after=5 elapsed_ms=5191.000 fence_status=-110` |

### probe-cached-5 (`probe-cached-5.txt`)

| Check | PANTHOR-PROBE line (after `<check>`) |
|---|---|
| hold | `PASS held_ms=1001.226 status=pending value=0` |
| gpu-release | `PASS signal_ms=0.473 status=1 value=2` |
| cpu-release | `PASS signalled=yes signal_ms=0.278 status=1 value=3` |
| destroy-status | `PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.370 recreate=ok new_job=signalled` |
| timeout-hold | `PASS held_ms=5147.557 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no point=6 value_before=5 value_after=5 elapsed_ms=5147.557 fence_status=-110` |

## 3. Runs: uncached (`--uncached-sync`, `mapping=uncached`)

Every line ended with `mapping=uncached`; it is left out of the tables. The uncached `VM_BIND`
ran on a board for the first time here and set up without error in all 5 runs (no
`panthor-setup-failed-*` line).

### probe-uncached-1 (`probe-uncached-1.txt`)

| Check | PANTHOR-PROBE line (after `<check>`) |
|---|---|
| hold | `PASS held_ms=1001.200 status=pending value=0` |
| gpu-release | `PASS signal_ms=0.443 status=1 value=2` |
| cpu-release | `PASS signalled=yes signal_ms=0.197 status=1 value=3` |
| destroy-status | `PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.261 recreate=ok new_job=signalled` |
| timeout-hold | `PASS held_ms=5149.757 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no point=6 value_before=5 value_after=5 elapsed_ms=5149.757 fence_status=-110` |

### probe-uncached-2 (`probe-uncached-2.txt`)

| Check | PANTHOR-PROBE line (after `<check>`) |
|---|---|
| hold | `PASS held_ms=1001.232 status=pending value=0` |
| gpu-release | `PASS signal_ms=0.460 status=1 value=2` |
| cpu-release | `PASS signalled=yes signal_ms=0.054 status=1 value=3` |
| destroy-status | `PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.190 recreate=ok new_job=signalled` |
| timeout-hold | `PASS held_ms=5153.907 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no point=6 value_before=5 value_after=5 elapsed_ms=5153.907 fence_status=-110` |

### probe-uncached-3 (`probe-uncached-3.txt`)

| Check | PANTHOR-PROBE line (after `<check>`) |
|---|---|
| hold | `PASS held_ms=1001.220 status=pending value=0` |
| gpu-release | `PASS signal_ms=0.223 status=1 value=2` |
| cpu-release | `PASS signalled=yes signal_ms=0.185 status=1 value=3` |
| destroy-status | `PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.188 recreate=ok new_job=signalled` |
| timeout-hold | `PASS held_ms=5141.632 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no point=6 value_before=5 value_after=5 elapsed_ms=5141.632 fence_status=-110` |

### probe-uncached-4 (`probe-uncached-4.txt`)

| Check | PANTHOR-PROBE line (after `<check>`) |
|---|---|
| hold | `PASS held_ms=1001.373 status=pending value=0` |
| gpu-release | `PASS signal_ms=0.537 status=1 value=2` |
| cpu-release | `PASS signalled=yes signal_ms=0.241 status=1 value=3` |
| destroy-status | `PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.340 recreate=ok new_job=signalled` |
| timeout-hold | `PASS held_ms=5147.262 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no point=6 value_before=5 value_after=5 elapsed_ms=5147.262 fence_status=-110` |

### probe-uncached-5 (`probe-uncached-5.txt`)

| Check | PANTHOR-PROBE line (after `<check>`) |
|---|---|
| hold | `PASS held_ms=1001.257 status=pending value=0` |
| gpu-release | `PASS signal_ms=0.710 status=1 value=2` |
| cpu-release | `PASS signalled=yes signal_ms=0.536 status=1 value=3` |
| destroy-status | `PASS status=-125 expected=-125 ecanceled=yes ended_ms=0.404 recreate=ok new_job=signalled` |
| timeout-hold | `PASS held_ms=5145.750 status=-110 expected_ms=5000 expected_status=-110 group_state=0x1 fatal_queues=0x0 timed_out=yes fatal=no innocent=no point=6 value_before=5 value_after=5 elapsed_ms=5145.750 fence_status=-110` |

## 4. timeout-hold per run

| Run | Mapping | Result | Measured hold (ms) | Point | Value before submit | Value after signal | Status | Tag <!-- claims-ok --> |
|---|---|---|---|---|---|---|---|---|
| probe-cached-1 | cached | PASS | 5158.887 | 6 | 5 | 5 | -110 | observed |
| probe-cached-2 | cached | PASS | 5189.182 | 6 | 5 | 5 | -110 | observed |
| probe-cached-3 | cached | PASS | 5189.055 | 6 | 5 | 5 | -110 | observed |
| probe-cached-4 | cached | PASS | 5191.000 | 6 | 5 | 5 | -110 | observed |
| probe-cached-5 | cached | PASS | 5147.557 | 6 | 5 | 5 | -110 | observed |
| probe-uncached-1 | uncached | PASS | 5149.757 | 6 | 5 | 5 | -110 | observed |
| probe-uncached-2 | uncached | PASS | 5153.907 | 6 | 5 | 5 | -110 | observed |
| probe-uncached-3 | uncached | PASS | 5141.632 | 6 | 5 | 5 | -110 | observed |
| probe-uncached-4 | uncached | PASS | 5147.262 | 6 | 5 | 5 | -110 | observed |
| probe-uncached-5 | uncached | PASS | 5145.750 | 6 | 5 | 5 | -110 | observed |

Holds: cached 5147.557 to 5191.000 ms, uncached 5141.632 to 5153.907 ms; all 10 with
`group_state=0x1 timed_out=yes`. The kernel log has exactly 10 new `job timeout ... comm=drm-harness,
seqno=2` lines for the session and no fault or reset line (`dmesg-panthor-session.txt`), one per run
(matching by count is inferred).

## 5. Comparison

| Point | Cached (5 runs) | Uncached (5 runs) | Earlier sessions (cached, old probe) | Tag |
|---|---|---|---|---|
| `timeout-hold` right after `destroy-status` | 5 PASS, 0 FAIL | 5 PASS, 0 FAIL | 2 FAIL in 5 runs after `destroy-status` ([`panthor-timeout-hold-source.md`](panthor-timeout-hold-source.md) §2) | observed |
| `gpu-release` value | `value=2` in 5/5 | `value=2` in 5/5 | `value=1` in 2 of 4 runs | observed |
| CPU read at `timeout-hold` | `value_before` = point - 1 in 5/5 | same, 5/5 | not printed by the old probe | observed |
| `cpu-release` (CPU write alone ends the wait within 2000 ms) | `signalled=no` in 4/5 (GPU release then ended it in 1.5 to 2.2 ms), `signalled=yes` in 1/5 (run 5, 0.278 ms) | `signalled=yes` in 5/5 (0.054 to 0.536 ms) | mixed: `signalled=yes` in 4 and `signalled=no` in 2 of the 6 `cpu-release` lines under `panthor-producer-run-nanopc-t6-2-*/` | observed |
| `destroy-status` | `-125` ECANCELED in 5/5 | `-125` in 5/5 | `-125` | observed |
| Setup | ok | ok (first board run of the uncached `VM_BIND`) | - | observed |

## 6. Which hypothesis the data supports

**2026-12-15, observed: 0 `timeout-hold` FAILs in 10 runs (5 cached, 5 uncached), all right after
`destroy-status`, with the probe now taking its point from its own record. The data support H1
(stale CPU read chose a point the GPU had already reached) and give no support to H2 (stale GPU
copy of the wait stream).** Reasoning (inferred):

- H2 does not depend on how the point is chosen: a wait stream fetched stale would end early
  whatever the point. In the cached runs the stream slots stay GPU-cached exactly as in the earlier
  sessions; only the point choice changed (commit `4c765bd5`). At the earlier rate of 2 in 5,
  5 clean cached runs would happen by chance about 8 % of the time (`0.6^5`), and 10 clean runs in
  this session about 0.6 % (`0.6^10`) if the uncached runs had the same rate. H2 at that rate is
  therefore unlikely.
- H1 is removed by design in this probe, so its prediction is "no FAIL" in both mappings, which is
  what was seen.
- This session did not catch a stale CPU read in the act: `value_before` equalled point - 1 and
  `gpu-release` printed `value=2` in all 10 runs, so the direct H1 symptom (the CPU reading below the
  GPU) did not occur here. The support for H1 is by elimination and by the FAIL disappearing with
  the recorded point, not by a captured stale read.
- The uncached runs map the whole BO uncached (streams too), so on their own they cannot separate
  H1 from H2 ([`panthor-uncached-source.md`](panthor-uncached-source.md) §5). They add 5 more clean
  runs.

**Uncached mapping and the CPU-write release, 2026-12-15, observed:** with `--uncached-sync` a CPU
write alone ended the blocked GPU wait in 5/5 runs (0.054 to 0.536 ms); with the cached mapping it
did so in 1/5 (the earlier sessions, also cached, had 4 of 6). That fits a GPU wait reading the sync word through the GPU cache when it is mapped
cached (inferred; [`panthor-timeout-hold-source.md`](panthor-timeout-hold-source.md) §4 H1 evidence
row). How the CSF notices the CPU write without a kernel hook is not in the source and is not
claimed here.

## 7. Raw files

In `panthor-probe-rerun-nanopc-t6-2-2026-12-15/`:

| File | Content |
|---|---|
| `probe-cached-1.txt` .. `probe-cached-5.txt` | `drm-harness panthor-probe --checks all` output (first line: the command) |
| `probe-uncached-1.txt` .. `probe-uncached-5.txt` | the same with `--uncached-sync` |
| `environment.txt` | kernel, connector status before and after, driver per DRM node |
| `display-guard.txt` | `display-guard.sh stop` and `restore` output |
| `exit-status.txt` | `<step> <exit status>` per step |
| `dmesg-panthor-before.txt` | `dmesg` lines mentioning panthor before the session (boot and earlier sessions) |
| `dmesg-panthor-session.txt` | `dmesg` lines mentioning panthor that appeared during the session |
| `summary.txt` | `scripts/panthor-run-summary.py --probe` per log, run on the host. Its `PANTHOR_RUN_VERDICT FAIL` lines only say that F1-F4 and implicit sync were `not run`, which is by design for this session; all probe rows are PASS |

## 8. Not done, not claimed

- No F1-F4, no implicit sync, no display scenario (both HDMI connectors disconnected).
- No run with only the sync word uncached and the streams cached; that would separate H1 from H2
  directly.
- No M1, M2 or M3 claim; portability evidence only.
