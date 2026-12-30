# vkms: live run of `--frame-records`, the one-frame bench paths and the DRM backend tests, observed 2026-12-30

**This is a virtual device. This page is not a hardware result.** Everything here ran on the kernel's `vkms` driver
inside a throwaway QEMU VM, with the CPU emulated in software. **No timing on this page or in its logs describes any
SoC**: the time values show only that the tools print and parse them.

A CPU blend is not hardware composition. This is a non-milestone check of tools; it never counts toward M1, M2 or M3.

Plan #504, item `vkms-live`. Tags: **observed 2026-12-30** (seen in this session), **read from source**, **inferred**,
**not measured**.

## Result in short

| Run | Command | Exit | Verdict |
| --- | --- | --- | --- |
| 1 | `sh scripts/vkms-vm-test.sh` | 0 | `VERDICT twoplane: PASS`, `VERDICT-COMPOSE vkms_compose: PASS`, three `VERDICT-EXAMPLE ... PASS`, `VM_TEST_RESULT=0` (observed 2026-12-30) |
| 2a | `drm-harness --source kernel-lease --planes= --precompose --frame-records --frames 60 rotate` | 0 | `VERDICT rotate PASS`, 60 of 60 frames composed (observed 2026-12-30) |
| 2b | the same without `--frame-records` | 0 | `VERDICT rotate PASS`, 60 of 60 frames composed (observed 2026-12-30) |
| 3 | `drm-harness precompose-bench --soc vkms-qemu-tcg --iterations 5 --paths shadow-frame,shadow-frame-heapsrc,map,direct,direct-heapsrc` | 0 | `BENCH-END cases=140`; the pixel checks did not refuse any case; the summary script accepts the log (observed 2026-12-30) |

- `--frame-records` adds one `frame_times` record per frame and nothing else. What else differs between 2a and 2b is
  the echoed command line, time values, one count derived from time, and the process's memory size (see
  [the comparison](#with-and-without---frame-records)).
- No defect of the harness or of a script was found in these runs.

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `1a5d439456c7`, the tip of `main` and of the available copy of `origin/main` | observed 2026-12-30 |
| VM kernel | Ubuntu `6.8.0-149-generic` with its own `vkms.ko`, from `scripts/ci-vkms-kernel.sh DIR` (all three pinned sha256 sums OK); `bzImage` sha256 `c2b4577c780c2cbd15dda13b6c890bf655fb4d1e1434a801e6e79e88e8c9a2e1` | observed 2026-12-30 |
| QEMU | 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). It was not installed: the Ubuntu 24.04 packages were fetched with `apt-get download` and unpacked with `dpkg-deb -x`, without root, and started through a wrapper that sets the library, module and firmware directories | observed 2026-12-30 |
| Acceleration | none: `/dev/kvm` was not writable, so the scripts used software emulation | observed 2026-12-30 |
| Harness | static `x86_64-unknown-linux-musl` release build made by the script; sha256 `59508d648260165ec6a43dfb4091a44d66de7a6aa73ce6a66cde00b3e2a72e84` | observed 2026-12-30 |
| Module parameters | `enable_overlay=1 enable_cursor=1`, inside the VM only | observed 2026-12-30 |
| Output | `Virtual-1`, 1024x768, `refresh_mhz=60003` | observed 2026-12-30 |
| Machine | no module loaded, no DRM, udev or seat setting touched, no root used | observed 2026-12-30 |

`VKMS_KERNEL` and `VKMS_MODULES` were set to the two values that `ci-vkms-kernel.sh` prints. Run 1 was one VM; runs
2a, 2b and 3 were another, started at the same time, with

```sh
sh scripts/vkms-harness-test.sh commands.list
```

and [`commands.list`](vkms-precompose-frame-2026-12-30/commands.list). That script exited 0 with `VM_TEST_RESULT=0`
(observed 2026-12-30).

## Run 1: `scripts/vkms-vm-test.sh`, observed 2026-12-30

Exit 0, empty stderr. All 11 commands in the VM exited 0 (observed 2026-12-30). Log:
[`vkms-vm-test.log`](vkms-precompose-frame-2026-12-30/vkms-vm-test.log).

| Command | Result (observed 2026-12-30) |
| --- | --- |
| `vkms` | 13 passed, 0 failed |
| `vkms_fence` | 4 passed, 0 failed. Two of its verdicts are not a PASS: `signalled: SKIP no sync_file source` and `engine token: PARTIAL no sync_file source` (syncobj not supported by vkms), so those two cases are not covered |
| `vkms_outfence` | 2 passed, 0 failed |
| `vkms_implicit_sync` | 1 passed, 0 failed; `hold: PASS`, `override: PASS` |
| `vkms_errored_fence` | 2 passed, 0 failed; `blocking: PASS`, `nonblocking: PASS` |
| `latch_two_events` | 3 passed, 0 failed; `VERDICT latch_two_events: (c) A's flip (vblank 1499) reported as Latched for B; B's flip ignored; A never reported` |
| `vkms_compose` | 2 passed, 0 failed; `COMPOSE DmaBuf: PASS`, `COMPOSE Dumb: PASS`: the composed frame has the CRC of the flat picture, `0xb760ba75` |
| `twoplane --frames 60 --unsupported` | `VERDICT twoplane: PASS 60 frames on two planes, 60 latched, 118 released, 7 late` |
| `probe`, `props`, `kms_sweep` | `VERDICT-EXAMPLE ...: PASS (exit 0)` each |

## Run 2: `rotate` with and without `--frame-records`

`--source kernel-lease --planes=` leases the primary plane only (`lease_check leased_planes=31`), so the planner has
one plane for two layers and must compose (observed 2026-12-30). Logs:
[`rotate-with-records.log`](vkms-precompose-frame-2026-12-30/rotate-with-records.log),
[`rotate-without-records.log`](vkms-precompose-frame-2026-12-30/rotate-without-records.log).

```text
2a: VERDICT rotate PASS 60 frames, 3 buffers per plane, 119 releases in order, 0 dropped, 61 missed vblanks; composed 60 (layer 1 into layer 0, 11796480 pixels)
2b: VERDICT rotate PASS 60 frames, 3 buffers per plane, 119 releases in order, 0 dropped, 44 missed vblanks; composed 60 (layer 1 into layer 0, 11796480 pixels)
```

### With and without `--frame-records`

Made with [`rotate-compare.py`](vkms-precompose-frame-2026-12-30/rotate-compare.py), which removes the `frame_times`
lines from 2a and compares the rest with 2b line by line and field by field; its output is
[`rotate-compare.txt`](vkms-precompose-frame-2026-12-30/rotate-compare.txt). All observed 2026-12-30.

| | with (2a) | without (2b) |
| --- | --- | --- |
| Lines | 132 | 72 |
| `frame_times` records | 60, each directly after its frame's `compose` record | 0 |
| Lines without `frame_times` | 72 | 72 |

The 72 remaining lines are the same records in the same order with the same fields. Eight are byte-identical. In the
other 64 only these values differ:

| Record | Differing fields | Kind |
| --- | --- | --- |
| `harness` | `args` | the echoed command line |
| `compose` (60) | `blend_us` | time |
| `rotate_result` | all `latency_*_us`, `interval_*_us`, `validate_*_us`, `commit_*_us` | time |
| `rotate_result`, `VERDICT` | missed vblanks, 61 and 44 | a count computed from the frame intervals (read from source) |
| `resources` | `wall_ms`, `cpu_user_ms`, `cpu_sys_ms`, `cpu_pct` | time |
| `resources` | `rss_kib`, `peak_rss_kib`: 1868 and 2028 | **not a time value**: the process's memory size |

To see whether the last two kinds depend on the flag, a control VM ran the same two commands in the reverse order, twice
([`control.list`](vkms-precompose-frame-2026-12-30/control.list),
[`rotate-control.log`](vkms-precompose-frame-2026-12-30/rotate-control.log); exit 0, four times `VERDICT rotate PASS`):

| Value (observed 2026-12-30) | with the flag (2a, control) | without (2b, control) |
| --- | --- | --- |
| Missed vblanks | 61, 106, 136 | 44, 130, 82 |
| `rss_kib` | 1868, 2032, 1940 | 2028, 1956, 1864 |

The ranges overlap, so the differences are run-to-run variation (inferred, from three runs each).

### `compose-latch-metrics.py` on the log with records, observed 2026-12-30

```sh
python3 -I scripts/compose-latch-metrics.py --refresh-us 16665 rotate-with-records.log
```

Exit 0; output in [`compose-latch-metrics.txt`](vkms-precompose-frame-2026-12-30/compose-latch-metrics.txt)
(observed 2026-12-30):

- `COUNT composed=60`, `latched=60`, `compose_failed=0`. `dropped`, `timed_out` and `not_composed` are `n/a`, because no
  trace was given.
- All 60 records have `flip_clock=monotonic` and a flip time, so `commit_to_flip_us` exists for 60 of 60 frames.
- vkms has a vertical blank counter: `flip_seq_diff` exists for 59 of 60 frames (the first has no predecessor), with
  values 1 to 3.
- In 5 frames, the first (modeset) one among them, the flip time is before the commit call returned
  (`commit_to_flip_us` below `commit_us`). In none is `commit_to_flip_us` above `latched_us`.

The script also accepts the log without records (exit 0). It then gives `blend_us` only and says `n/a` with a reason for
the rest (observed 2026-12-30).

The `STAT` lines are timings of an emulated CPU and are not repeated here.

## Run 3: `precompose-bench`

Log: [`precompose-bench.log`](vkms-precompose-frame-2026-12-30/precompose-bench.log), 140 `BENCH` lines
(observed 2026-12-30):

| Lines | Count |
| --- | --- |
| `shadow-frame-refresh`, `-blend`, `-copy`, `shadow-frame` | 12 each |
| `shadow-frame-heapsrc-refresh`, `-blend`, `-copy`, `shadow-frame-heapsrc` | 12 each |
| `map-unmap`, `map-touch`, `map` | 12 each |
| `direct`, `direct-heapsrc` | 4 each: `opaque` only, as documented |

**Pixel checks: passed.** The bench prints no line for a passed check. A mismatch in a one-frame or direct case ends the
run with `the target differs from one blend over the base colour` or `the refresh source no longer holds the base colour`
(read from source, `check_frame` and `check_one_blend` in `tools/drm-harness/src/precompose.rs`). The run exited 0,
printed no such message and wrote `BENCH-END cases=140` (observed 2026-12-30). The `map` path blends nothing and has no
blended pixels to check.

```sh
python3 -I scripts/precompose-bench-summary.py precompose-bench.log
```

Exit 0 (observed 2026-12-30), output in
[`precompose-bench-summary.md`](vkms-precompose-frame-2026-12-30/precompose-bench-summary.md):

```text
Verdict: OK, 140 cases parsed from a well-formed v1 log; timings only, not a display result.
```

The output is 1024x768, so the larger sizes were clipped to it. Five iterations are enough for the checks and not for a
timing.

## Not covered

- Any hardware: not measured.
- `--frame-records` with a frame that is dropped or not latched, without `--precompose`, or with `--trace`: not measured.
- A driver that reports sequence 0 for every flip: not measured, vkms counts.

## Raw files

[`vkms-harness-test.log`](vkms-precompose-frame-2026-12-30/vkms-harness-test.log) is the whole output of
`vkms-harness-test.sh`. The two `rotate` logs and the bench log are the parts of it between the `--- command:` and
`--- exit` lines, unchanged.
