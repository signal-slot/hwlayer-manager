# panthor-run-summary.py

Summarises the logs of a panthor producer board run (NanoPC-T6-2) as a
markdown table plus one final `PANTHOR_RUN_VERDICT PASS|FAIL|BLOCKED <reason>`
line. Python 3, standard library only. Portability evidence only; it claims
nothing about M1, M2 or M3.

    python3 -I scripts/panthor-run-summary.py --probe probe.log --fences fences.log --implicit implicit.log

Each option is optional, at least one log is needed. Capture stdout and stderr
of each run into its file (`> x.log 2>&1`).

## Lines read

- `PANTHOR-PROBE <check> PASS|FAIL|BLOCKED <details>` for `hold`,
  `gpu-release`, `cpu-release`, `destroy-status`, `timeout-hold` (details such
  as `held_ms=`, `signal_ms=`, `status=` are shown, not interpreted). The last
  line per check wins.
- Trailing `key=value` words are kept verbatim in the details column:
  `mapping=cached|uncached` on every probe line, and on `timeout-hold` the
  diagnostic words (submitted point, value before submit, value after signal,
  `read_status`; any key=value tokens are accepted). When the probe log holds
  more than one `mapping=` value, one table is printed per mapping
  (`probe mapping=<m>`); the single verdict line is judged on `cached` (else
  the first mapping seen), the other mapping is reported only. With zero or
  one mapping the output has no such split.
- `FENCE-SOURCE <source> ...` (a non-panthor one anywhere wins, else the last).
- `VERDICT <scenario> PASS|FAIL|BLOCKED <text>`.
- Any line containing `no connected output`.

The table has a `result` column with the harness's own word and a `counted as`
column with how the verdict counts it (a FAIL carrying `no connected output`
is counted as BLOCKED; every other row is counted as it was printed).

Required scenarios (names from `tools/drm-harness/src/fences.rs`,
`implicit_sync.rs`): `fence-hold` (F1), `fence-signal` (F2), `fence-error`
(F3a), `fence-badfd` (F3b), `fence-timeout` (F4), `implicit-hold`,
`implicit-override`.

## Verdict rule (first match wins)

1. BLOCKED: the source is not `panthor` (or no `FENCE-SOURCE` line at all); a
   probe check is BLOCKED; a line says `no connected output` (the harness prints
   `FAIL no connected output`; the summary counts it as BLOCKED and says so:
   `no connected output (harness prints FAIL, counted as BLOCKED)`; later
   scenarios are then missing); a scenario is BLOCKED with
   a hold-limit reason (`--hold-ms` over 4000).
2. FAIL: a probe check or scenario is FAIL, or one is missing (`not run`,
   never PASS).
3. BLOCKED: any other BLOCKED scenario (for example no error source).
4. PASS: all 5 checks and 7 scenarios PASS on the panthor source.

Exit: 0 PASS, 1 FAIL, 3 BLOCKED, 2 usage or unreadable input.

## Test

    bash scripts/panthor-run-summary.test.sh

Uses **synthetic** fixtures in `scripts/panthor-run-summary-fixtures/` (each
starts with a SYNTHETIC line); they are not board logs. The `PANTHOR-PROBE`
and `FENCE-SOURCE panthor` line formats are as specified in the plan; adjust
the parser if the probe subcommand prints differently.
