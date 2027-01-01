# rt1170-bench-log-damage.test.sh

A serial console can lose, double or cut lines and drop single characters. This
test damages the committed emulator logs
`tests/board/mps2_an500_{blend,tcm,engine,producer,frame,mem,sync}_bench/qemu-run-*.txt`
and checks what the log readers make of each damaged copy.

```
sh scripts/rt1170-bench-log-damage.test.sh [--list]
```

For every line that is neither empty nor a `#` note, one damaged copy each:
the line removed, doubled, cut to its first half, and with one digit removed
(every digit position of the line gives a copy of its own). A reader passes a
copy if it refuses it (non-zero exit, a reason on stderr, nothing on stdout) or
prints what it prints for the whole log. Anything else fails the test unless it
is one of the limits below. `--list` prints every failing copy instead of the
first ten per reader. The output counts the damaged logs per reader. Host work
only; it takes one to one and a half minutes on 8 cores.

Readers: `rt1170-blend-bench-report.py` (blend-bench and tcm-bench),
`rt1170-engine-producer-report.py`, `rt1170-frame-bench-report.py`, the
`host/summary.py` of `rt1170_mem_bench` and `rt1170_sync_bench`, and
`rt1170_blend_bench/host/extract.sh` followed by
`precompose-bench-summary.py` (blend-bench and tcm-bench). For that last chain
the summary's `parse()` result is compared, which is what its table is made of.

## Known limits

No removed, doubled or cut line changes a figure. One kind of removed line
changes a label:

| reader | lost line | what changes | why accepted |
|---|---|---|---|
| engine report, frame report | `ENGINE-INFO app=`, `FRAME-INFO app=` | the board reads "not in the log" and the titles say so | no figure changes; logs without the line are accepted on purpose and named as such |

A removed digit is noticed only where the log says the value a second time.
These values are printed as the damaged line says them:

| reader | line | fields | reason: no second value in the log |
|---|---|---|---|
| blend report | `BENCH-INFO app=` | `board` | board name |
| blend report | `CACHE` | `ccr` | register value |
| blend report | `CLOCK m7_root_hz=` | `sys_clock_hw_cycles_per_sec` | only the clock that ns is made from is checked (`ns_from`); with `ns_from=sys_clock...` it is `m7_root_hz` that is unchecked |
| blend report | `DWT` | `lsr`, `ctrl`, `count_check_cycles`, `read_overhead_cycles` | read once at start |
| blend report, extract.sh chain | `PRECOMPOSE-BENCH` | `soc`, `format` | fixed names in the app |
| engine report | `ENGINE-INFO app=` | `board` | board name |
| engine report | `ENGINE-INFO at=end` | `main_stack_size`, `main_stack_unused` | read once at the end |
| producer report | `PRODUCER-BENCH` | `board`, `iterations` | the log has no second line with them |
| frame report | `FRAME-INFO app=` | `board` | board name |
| mem summary | `MEM-BENCH` | `board`, `core_hz`, `dcache_bytes`, `iterations` | header only; **a wrong `core_hz` gives wrong MB/s** |
| mem summary | `MEM case=` | `cycles_min` | cycles only, and a smaller minimum is still `<= median` |
| sync summary | `SYNC-BENCH v1` | `board`, `dcache_bytes`, `iterations` | header only |
| sync summary | `SYNC-BENCH time` | `cycles_min` | as for mem |

Where the protection is narrower than the table suggests: the sync summary
refuses `covered`, `alpha_px`, `ranges` and `range_lines` only when the value
is the overlay's figure with one digit lost, not for any other difference. The
figure-to-figure checks of the three `rt1170-*-report.py` readers are made by
their command line only; scripts that load their `parse()` and `validate()`
(budget scenarios, frame bounds, TCM compare, blend vs memory) do not get them.

Beyond what these logs reach: in the mem and sync summaries a median or a
maximum that loses a digit is noticed only because it then breaks
`min <= median <= max`; a maximum far enough above its median would not. The
test covers one damage per copy, not two at once, and not a line cut so that
it joins the next one.

The mem and sync apps print no second figure for a time, so closing those
limits needs a change to the apps (ns next to the cycles, as the other benches
print), which this test does not make.
