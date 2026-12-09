# check-am62p-m3-03-params.sh

Host check of M3-03 scenes 9 to 12 under non-default `M3_*` constants.
`check-am62p-m3-03-c.sh` builds only the defaults and takes no extra flags,
so this script reproduces its compile line (unchanged: cargo builds the
engine static library, then `$CC -std=c11 -Wall -Wextra -Werror -pedantic`)
and adds `-D` overrides per set.

    sh scripts/check-am62p-m3-03-params.sh [OUT_DIR]   # default target/am62p-m3-03-params

Sets: defaults; short and long sweeps; bursts of 2, 3 and 8 with valid
`M3_BURST_FLIP_AT`; `M3_LATCH_TIMEOUT_MS`/`M3_STOP_C_MS` one apart; and
`fail-*` sets that violate a `_Static_assert` (stop equal to latch timeout,
flip index equal to N, burst of 1, fine step 0). A `fail-*` set passes only
if compilation fails with a static-assertion message.

Output: `PARAMS <set>: PASS|FAIL` per set, then `PARAMS PASS|FAIL`; exit 1 on
any failure. `PARAMS_SETS="default sweep-long"` runs only those sets. Compiler
output and console of each set stay in OUT_DIR. Host only, not a board result;
prints `skipped` and exits 0 without `$CC` or cargo.

`check-am62p-m3-03-params.test.sh` is the self-test (default set plus one
must-fail set, and the empty-selection failure).

If the constants or `_Static_assert`s in `m3_03_scenes.c` change, update the
matrix in the script.
