# Link-probe session dry-run fixtures

`run-1.log` to `run-5.log` are SYNTHETIC console logs for the host rehearsal
`scripts/am62p-r5f-linkprobe-session-dryrun.test.sh`. They are not board
results. The SCENE 9, 11, 12, BURST and RESULT lines are copied from
`docs/am62p-r5f-link-probe-run-report-2026-12-12.md`; the SWEEP lines are from
`scripts/testdata/am62p-sweep-summary/report-2026-12-12.log`, edited so that
scene 10 mid-write is planted: none in runs 1, 3, 5; one frame at 15950 us in
run 2; two frames (15930 and 15950 us) in run 4. The SCENE 10 totals match
the SWEEP lines.
