# vkms: `--frame-records` with `--trace` and without `--precompose`, observed 2026-12-30

**This is a virtual device. This page is not a hardware result.** Everything here ran on the kernel's `vkms` driver
inside a throwaway QEMU VM, with the CPU emulated in software. **No time on this page or in its logs describes any
SoC or board.** A CPU blend is not hardware composition. This is a non-milestone check of tools; it never counts
toward M1, M2 or M3.

Plan #504, item `vkms-records-cases`. It runs live two cases of
[`scripts/compose-latch-metrics.py`](../../scripts/compose-latch-metrics-README.md) that
[the earlier vkms page](vkms-precompose-frame-2026-12-30.md) lists as not measured. Tags: **observed 2026-12-30**
(seen in this session), **read from source**, **inferred**, **not measured**.

## Result in short

All observed 2026-12-30. Every run of the harness ended with `VERDICT rotate PASS`, and every run of the script exited 0.

| Case | Harness options before `--frames 60 rotate` | Script exit | What the script reports | Matches the script's README |
| --- | --- | --- | --- | --- |
| A: records, trace, composed | `--source kernel-lease --planes= --precompose --frame-records --trace /dev/console` | 0 | 60 `FRAME` lines, `composed=60`, `latched=60`, `dropped=0`, `timed_out=0`, `not_composed=0` | yes |
| B: records, not composed | `--frame-records` | 0 | no `FRAME` line, `composed=0`; `dropped`, `timed_out`, `not_composed` are `n/a` | yes |
| C: B with a trace (extra) | `--frame-records --trace /dev/console` | 0 | no `FRAME` line, `composed=0`, `dropped=0`, `timed_out=0`, `not_composed=60` | yes |

No defect of the harness or of the script was found.

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `5bae63f30835` | observed 2026-12-30 |
| VM kernel | Ubuntu `6.8.0-149-generic` with its own `vkms.ko`, from `scripts/ci-vkms-kernel.sh "$CONNECTED_DEPS_DIR/vkms-kernel"`; `bzImage` sha256 `c2b4577c780c2cbd15dda13b6c890bf655fb4d1e1434a801e6e79e88e8c9a2e1` (the same as on the earlier page) | observed 2026-12-30 |
| QEMU | 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`), not installed: Ubuntu 24.04 packages fetched with `apt-get download`, unpacked with `dpkg-deb -x` without root into `$CONNECTED_DEPS_DIR/qemu-noble`, started through a wrapper that sets the library, module and firmware directories | observed 2026-12-30 |
| Acceleration | none: `/dev/kvm` was not writable, so the script used software emulation | observed 2026-12-30 |
| Harness | static `x86_64-unknown-linux-musl` release build made by the script; sha256 `c1123cb1e483197f9a28c66a6cf7963b13c98d3baec38065698f3885f837b893` | observed 2026-12-30 |
| Module parameters | `enable_overlay=1 enable_cursor=1`, inside the VM only | read from source, `scripts/vkms-harness-test.sh` |
| Output | `Virtual-1`, 1024x768, `refresh_mhz=60003` | observed 2026-12-30 |
| Machine | no module loaded, no DRM, udev or seat setting touched, no root used | observed 2026-12-30 |

## Commands

One VM ran the three cases from [`commands.list`](vkms-frame-records-cases-2026-12-30/commands.list):

```sh
export PATH="$CONNECTED_DEPS_DIR/qemu-noble/bin:$PATH"
export VKMS_KERNEL="$CONNECTED_DEPS_DIR/vkms-kernel/bzImage"
export VKMS_MODULES="$CONNECTED_DEPS_DIR/vkms-kernel/modules/6.8.0-149-generic"
D=docs/observed/vkms-frame-records-cases-2026-12-30
sh scripts/vkms-harness-test.sh $D/commands.list > $D/vkms-harness-test.log
```

It exited 0 with `VM_TEST_RESULT=0` and empty stderr (observed 2026-12-30). The three case logs are the parts of
[`vkms-harness-test.log`](vkms-frame-records-cases-2026-12-30/vkms-harness-test.log) between the `--- command:` and
`--- exit` lines, unchanged. For each log:

```sh
python3 -I scripts/compose-latch-metrics.py --refresh-us 16665 $D/NAME.log > $D/NAME.metrics.txt
```

`--trace /dev/console` puts the trace lines between the records, on the same stream. The script's README allows this.
No trace line started in the middle of another line (observed 2026-12-30).

| Case | Log | Tool output |
| --- | --- | --- |
| A | [`rotate-precompose-trace.log`](vkms-frame-records-cases-2026-12-30/rotate-precompose-trace.log) | [`rotate-precompose-trace.metrics.txt`](vkms-frame-records-cases-2026-12-30/rotate-precompose-trace.metrics.txt) |
| B | [`rotate-no-precompose.log`](vkms-frame-records-cases-2026-12-30/rotate-no-precompose.log) | [`rotate-no-precompose.metrics.txt`](vkms-frame-records-cases-2026-12-30/rotate-no-precompose.metrics.txt) |
| C | [`rotate-no-precompose-trace.log`](vkms-frame-records-cases-2026-12-30/rotate-no-precompose-trace.log) | [`rotate-no-precompose-trace.metrics.txt`](vkms-frame-records-cases-2026-12-30/rotate-no-precompose-trace.metrics.txt) |

## Case A: records and trace, composed

The lease holds the primary plane only, so the planner composes. Script exit 0, output (the `FRAME` and `STAT` lines
are left to the file; their times are those of an emulated CPU), observed 2026-12-30:

```text
COUNT composed=60
COUNT latched=60
COUNT dropped=0
COUNT timed_out=0
COUNT not_composed=0
COUNT compose_failed=0
NA metric=flip_seq_diff frames=1 reason="no flip_sequence of the previous submission in this run"
```

Against the README (observed 2026-12-30):

- With trace lines, `dropped`, `timed_out` and `not_composed` are numbers. Each is 0.
- The one `NA` line is the documented case of a first submission.
- The script's checks of the trace against the records passed: it exits 1 on a `seq` gap, on `pixels` that differ and
  on a composed record missing from the trace.
- `drm-harness trace-check` on the log exits 0 (`lines 420`; `compose 60`, `commit 60`, `latched 60`, `dropped 0`,
  `latch_timeout 0`). The README asks for it as the stricter check.
- The other documented input form, all records first and the trace lines after them, was made from this log with
  `grep`. The script exits 0 and its output is byte-identical.
- A one-off recomputation from the raw `compose` and `frame_times` records, not kept in the repository, agrees with
  all 60 `FRAME` lines (seven values each) and with the seven `STAT` lines (inferred).
- In 13 of 60 frames `commit_to_flip_us` is below `commit_us`: the flip time is before the commit call returned. In
  none is it above `latched_us`. `flip_seq_diff` is 2 or 3 (inferred, from the `FRAME` lines).

## Case B: records without `--precompose`

The default source gives the planner enough planes (`assigned=2 planes=31,34`). The log has 60 `frame_times` records,
no `compose` and no `commit` record. Every record has `flip_clock=monotonic`, a flip time, a sequence number and a
latency. Script exit 0, observed 2026-12-30:

```text
COUNT composed=0
COUNT latched=0
COUNT dropped=n/a
COUNT timed_out=n/a
COUNT not_composed=n/a
COUNT compose_failed=0
NA metric=dropped frames=0 reason="no trace lines: the harness's records name no dropped or timed-out frame"
NA metric=timed_out frames=0 reason="no trace lines: the harness's records name no dropped or timed-out frame"
NA metric=not_composed frames=60 reason="no trace lines: not every commit prints a record (60 `commit` or `frame_times` records without a compose record were excluded)"
```

All seven `STAT` lines read `n=0 of=0 median=n/a p95=n/a max=n/a`, and there is no `FRAME` line. This is what the
README states for a run without `--precompose` that has `frame_times` records. `latched=0` counts composed frames only,
so it does not say that the 60 commits were not latched: the harness reports `presented=60 dropped=0`.

## Case C: without `--precompose`, with a trace

Not asked for by the two cases alone; it is both together. Script exit 0, observed 2026-12-30:

```text
COUNT composed=0
COUNT latched=0
COUNT dropped=0
COUNT timed_out=0
COUNT not_composed=60
COUNT compose_failed=0
```

The `STAT` lines are as in case B, with no `FRAME` and no `NA` line. This matches the README: with trace lines the
three counts are numbers, and `not_composed` counts the frames without composition. `drm-harness trace-check` exits 0
(`lines 359`; `compose 0`, `commit 60`, `latched 60`). The records-first form of this log gives byte-identical output.

## Not covered

- Any hardware: not measured.
- A frame that is dropped or not latched, with `--frame-records`: not measured. No frame was in these runs.
- A driver that reports sequence 0 for every flip: not measured, vkms counts.
- `flip_clock=other` or `unknown`: not measured.
- A scenario that reopens the engine (`modeset`, `recovery`), where the script counts a new `run`: not measured here.
  `--frame-records` is `rotate` only.
- A log with neither `--precompose`, `--frame-records` nor a trace (documented exit 1): not run here.
