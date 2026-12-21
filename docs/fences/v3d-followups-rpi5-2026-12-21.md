# v3d follow-ups on Raspberry Pi 5: readiness-timeout run, `--ignored` composition-fd test, back-to-back probe, observed 2026-12-21

This is plan #477, item `rpi5-v3d-followups`. It closes the three items that
[`v3d-producer-run-rpi5-2026-12-20.md`](v3d-producer-run-rpi5-2026-12-20.md) lists as "still not done on
this board": a back-to-back repeat of the probe, the `--ignored` composition-fd test and a readiness-timeout
run. The design is [`v3d-producer-design.md`](v3d-producer-design.md). Every result below was observed
2026-12-21 (board uptime counter 67460 s to 67560 s) unless it is tagged otherwise. This page is portability
evidence only. It makes no M1, M2 or M3 claim and counts toward none of them. No code was changed.

Evidence directory: [`v3d-followups-rpi5-2026-12-21/`](v3d-followups-rpi5-2026-12-21/) (raw outputs, redacted
with `scripts/redact-board-log.sh`; the dmesg diff shows the v3d device as `<dev>`).

| File | What |
| --- | --- |
| `environment.txt` | kernel, uptime counter, boot id at the start |
| `probe-b2b-1.txt`, `-2.txt`, `-3.txt` | three `v3d-probe` runs, one after the other |
| `ignored-list.txt`, `ignored-all.txt`, `ignored-v3d.txt` | the ignored composition-fd tests: list, all five, the v3d one alone |
| `replaced-gate.txt` | `replaced-gate` (the readiness-timeout scenario) |
| `fence-hold.txt` | `fence-hold --fence-source v3d --hold-ms 5000`, for comparison with the readiness timeout |
| `dmesg-diff.txt` | kernel log lines new since the start of the session |
| `exit-status.txt` | exit status of each step |

## Build and board

- Commit built: `c57a45d687f1abdb3bae3c0a5de3ce89c9cdf0db` (tip of `main` when this item started; it has
  `2048e55a`). `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` worked in the
  task image (aarch64 musl, static); sha256 of `drm-harness`
  `be84f030effd9a0c2bcecac7677ea75c63fbe85a0b6c24ba41194e366a779df6`, the same on the board after the copy
  (observed 2026-12-21).
- The composition-fd test binary was built with `cargo test --locked --release --target
  aarch64-unknown-linux-musl -p composition-fd --lib --no-run`, using the same musl target and `rust-lld`
  linker settings that `scripts/cross-aarch64.sh` exports. The script itself only runs `cargo build`, so it
  cannot build a test binary; the settings were exported by hand in the shell, nothing in the repository was
  changed. sha256 `6128142376980e4264103aeeaddaef3f530608ea4b2d3f993a8786920a6d1894`, same on the board. It is a
  release-profile test binary (the doc comment of the test names no profile) (observed 2026-12-21).
- Board kernel `6.18.50+rpt-rpi-2712`, boot id unchanged since the 2026-12-20 pages: **no reboot** between
  that page and this one (uptime 18:43 at the start). `card0`/`renderD128` are `v3d`, `card1` is `vc4`;
  output `HDMI-A-1` 1920x1080 at 60 Hz (observed 2026-12-21, `replaced-gate.txt`).
- Harness ran as root through `sudo -n` from a `mktemp -d` directory under `/tmp`. Display: `display-guard.sh
  run --drm-master <absolute state file under /tmp> -- <harness ...>` printed `DISPLAY-GUARD none` (no display
  unit to stop); the script was `chmod +x`'d after `scp`. No KVM picture was taken (not measured; this item
  is not asked for one).

## (c) Back-to-back probe repeat

Three `drm-harness v3d-probe --render-node <v3d render node> --hold-ms 5000` runs, started one right after the
other from one shell command, no pause beyond the exit of the previous one. All three exited 0
(`exit-status.txt`). All 8 checks PASS in all three (observed 2026-12-21):

| check | run 1 | run 2 | run 3 |
| --- | --- | --- | --- |
| `ident` `reset_counter` at start | 3 | 4 | 5 |
| `calibrate` `segments` | 1665709 | 1664122 | 1664532 |
| `hold` `held_ms` | 5000 | 5000 | 5000 |
| `cpu-release` `signal_ms` | 1.148 | 1.136 | 1.145 |
| `progress` `held_ms`, `resets` | 5000, 0 | 5000, 0 | 5000, 0 |
| `runout` `runout_ms` (expected 15000) | 14950 | 14936 | 14939 |
| `stall-status` `error_ms`, `resets` | 976, 1 | 976, 1 | 970, 1 |
| `after-stall` `signal_ms` | 1.145 | 1.148 | 1.134 |

Verbatim, run 1 (`probe-b2b-1.txt`):

```
V3D-PROBE ident PASS gen=71 csd=1 cpu_queue=1 multisync=1 reset_counter=3
V3D-PROBE calibrate PASS block_bytes=4096 segment_us=9.0 segments=1665709 runout_ms_expected=15000
V3D-PROBE hold PASS held_ms=5000 status=0
V3D-PROBE cpu-release PASS signal_ms=1.148 status=1
V3D-PROBE progress PASS held_ms=5000 resets=0
V3D-PROBE runout PASS runout_ms=14950 expected_ms=15000 floor_ms=12000 status=1 resets=0
V3D-PROBE stall-status PASS error_ms=976 status=-125 resets=1
V3D-PROBE after-stall PASS signal_ms=1.145 status=1
```

Runs 2 and 3 are in the evidence directory with the same eight lines.

- **The GPU reset counter is cumulative.** `reset_counter` at the start of each run is the previous run's
  value plus one: each run's own `stall-status` causes exactly one reset (`resets=1` inside the run), and
  none of the other checks causes one (`resets=0` in `progress` and `runout`). `dmesg-diff.txt` shows three
  `Resetting GPU for hang.` lines, one per run, about 26 s apart, each followed by `V3D_ERR_STAT:
  0x00001000` (observed 2026-12-21). Nothing in the 2026-12-20 pages needs revising: there the probe started
  at `reset_counter=0` after a reboot; here the board had not rebooted and the counter carried on.
- **Calibration is stable.** `segment_us=9.0` in all three; `segments` varies by 0.1 %; `runout_ms` 14936
  to 14950 against 14976 on 2026-12-20 and 14965 on 2026-12-19, all above the 12000 ms floor (observed
  2026-12-21). A job from one run does not disturb the next: no run needed a recalibration beyond its own
  and none saw a spurious hold end (`held_ms=5000` each time).
- Verdict for (c): the back-to-back repeat passes. What it does not show: more than three consecutive runs,
  or a run that overlaps a display scenario (not measured).

## (b) `--ignored` composition-fd tests

`composition-fd` has five `#[ignore]`d kernel round trips (`ignored-list.txt`): `kbase`, `panthor`,
`sw_sync`, `v3d` and `vgem`. The task named the v3d one; all five were run once with `--ignored
--test-threads=1` as root, to show what the ignored set does on this board (`ignored-all.txt`, exit 101,
the Rust test runner's failure status), then the v3d one alone.

All five, result lines verbatim except that the `0 measured` count of the summary line is left out (it is in `ignored-all.txt`) (observed 2026-12-21):

```
test kbase::tests::a_kcpu_fence_signals_when_its_gate_does ... FAILED
test panthor::tests::panthor_a_wait_job_holds_until_released ... FAILED
test sw_sync::tests::a_fence_signals_when_the_timeline_reaches_it ... FAILED
test v3d::tests::v3d_a_hold_job_stays_pending_until_released ... ok
test vgem::tests::a_vgem_fence_signals_when_signalled ... FAILED
test result: FAILED. 1 passed; 4 failed; 0 ignored; 88 filtered out; finished in 0.64s
```

The v3d test alone (`ignored-v3d.txt`):

```
running 1 test
test v3d::tests::v3d_a_hold_job_stays_pending_until_released ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 92 filtered out; finished in 0.63s
```

- **v3d: PASS** (observed 2026-12-21). The test submits an empty chain that completes, then three hold
  jobs one after the other, each released by the CPU, and checks each holds (read from source,
  `crates/composition-fd/src/v3d.rs`). So the "three hold jobs follow each other" case that the test's
  doc comment calls out passes on the Pi 5 with kernel `6.18.50+rpt-rpi-2712`.
- **The other four FAIL because their hardware is not on this board, not because of a defect found in them.**
  The panics are `open kbase: ... NotFound` (no Mali device node), `panthor render node` (no panthor render
  node), `open sw_sync: ... NotFound` and `vgem card node` (vgem not loaded). Checked on the board:
  no kbase device node and no vgem module; the sw_sync open failed at the node (debugfs is mounted, but no
  sw_sync node under it) (observed 2026-12-21). These four tests need a Mali (kbase or panthor) board, a
  kernel with `CONFIG_SW_SYNC`, and vgem, and were not expected to run here. They are **not measured** on a
  suitable board by this page.
- The 93 tests of the binary other than the five ignored ones were not run here (the host runs them).

## (a) Readiness-timeout run

**What the harness offers.** The only scenario that exercises `Engine::set_readiness_timeout` is
`replaced-gate` (read from source, `tools/drm-harness/src/scenarios.rs`, `replaced_gate`). It is opt-in and
never part of `all`. Its readiness timeout is the constant `GATE_TIMEOUT_MS = 100` (`replaced_gate.rs`), in
the session's ticks (milliseconds); no command-line option sets it. The gated frame waits on a **harness
readiness token**, not on a kernel fence: the record says `token=harness`, and `replaced_gate.rs` says no
kernel fence backs it. So `replaced-gate` cannot be combined with `--fence-source v3d`, and the readiness
timeout of the engine's own imported-fence path (`composition-drm/src/fence.rs`, which the doc comment says
is to be set for a fence that may never signal) is **not exercised against a real v3d fence by any harness
scenario**. That combination is **not done**: it needs a new option or scenario, which this item does not add
(no code changes).

**What was run** (`replaced-gate.txt`, exit 0, harness master on the display through `display-guard.sh run`):

```
replaced_gate route=timeout outcome=dropped_replaced token=harness sub=2 buffer=2 reached_drm=no late_error=-
replaced_gate route=failed outcome=dropped_replaced token=harness sub=3 buffer=2 reached_drm=no late_error=-
VERDICT replaced-gate PASS timeout and failure each dropped the gated frame (reason=replaced); the next frame latched
```

- The readiness timeout (100 ms) dropped the gated frame with `dropped_replaced` and the frame never reached
  DRM (`reached_drm=no`); the client-declared failure did the same; the next frame latched (observed
  2026-12-21).
- **Comparison with the hold.** A `fence-hold --fence-source v3d --hold-ms 5000` in the same guarded
  session (`fence-hold.txt`, exit 0) printed `FENCE-SOURCE v3d reason=opened`, `fence_hold hold_ms=5000
  b_latched_in_hold=false a_released_in_hold=false b_dropped=false b_presented_after_signal=true` and
  `VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes` (observed 2026-12-21). The
  two paths differ as follows: with the vc4 in-fence the frame is **committed** to DRM, vc4 holds it for the
  whole 5000 ms and it latches after the signal, and nothing times it out unless the engine's *latch* timeout
  is shorter (F4); with the readiness gate the frame is **held back by the engine** and withdrawn at 100
  ms, before any commit. The timeout (100 ms) is 1/50 of the hold (5000 ms) and so is independent of it:
  a readiness timeout shorter than a hold withdraws the frame before the GPU job could have signalled
  (inferred from the two runs; the gate's token is not a v3d fence, so how a real v3d job's signal would
  race the timeout is not measured).
- Not measured: a readiness timeout longer than the hold with a real fence; the timeout values other than
  100 ms (no option); the display (no KVM picture taken).

## Kernel log

`dmesg-diff.txt` (observed 2026-12-21): six lines, all from the three probes' `stall-status` resets
(`Resetting GPU for hang.` and `V3D_ERR_STAT: 0x00001000`, three times at uptime 67487 s, 67513 s and 67539
s). The ignored v3d test, `replaced-gate` and `fence-hold` caused no new v3d or vc4 line (the hold was
released normally).

## End state (ssh check, 2026-12-21, after cleanup)

Board `date -u` `Mon 21 Dec 07:35:05 UTC 2026` (observed 2026-12-21):

```
$ uname -r
6.18.50+rpt-rpi-2712
$ uptime
 16:35:05 up 18:46,  1 user,  load average: 0.13, 0.04, 0.06
$ cat /proc/sys/kernel/random/boot_id
c8112521-c672-4b39-801d-0ddce62afe21
$ systemctl is-system-running
running
$ systemctl is-active getty@tty1
active
```

- The work directory was removed from the board's `/tmp`; only two `systemd-private-*` entries remain, which
  were there before. `fuser` on `card0`, `card1` and `renderD128` found no holder, and no `drm-harness` or
  test process is running.
- No display unit was stopped (`DISPLAY-GUARD none`), so nothing needed restoring; the boot id and kernel are
  those found at the start. No reboot, package, boot-config or module change. The board is as found.

## For the planner

- No harness or script bug found. Gaps noted, not fixed: (1) `scripts/cross-aarch64.sh` cannot build a test
  binary (no `cargo test --no-run` mode); (2) no option sets the `replaced-gate` timeout, and nothing
  combines a readiness timeout with a real v3d (or panthor, kbase) fence.
- Still not done on this board after this page: a readiness timeout against a real v3d fence, the four
  non-v3d ignored tests (no hardware here), KVM pictures for this session.
- No M1 to M3 claim.
