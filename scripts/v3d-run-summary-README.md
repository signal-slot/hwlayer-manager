# v3d-run-summary.py

Summarises the logs of a v3d producer board run (Raspberry Pi 5 / Pi 4) as a
markdown table plus one final `V3D_RUN_VERDICT PASS|FAIL|BLOCKED <reason>`
line. Python 3, standard library only. Portability evidence only; it claims
nothing about M1, M2 or M3.

    python3 -I scripts/v3d-run-summary.py --probe v3d-probe.txt --fences fences.txt --implicit implicit-sync.txt

It is a thin wrapper: it loads `panthor-run-summary.py` from the same
directory and sets the v3d profile (source `v3d`, probe lines `V3D-PROBE`,
verdict tag `V3D_RUN_VERDICT`, checks ident, calibrate, hold, cpu-release,
progress, runout, stall-status, after-stall). Everything else is as in
[panthor-run-summary-README.md](panthor-run-summary-README.md): the 5-column
table (`item | name | result | counted as | details`), the exit codes (0 PASS,
1 FAIL, 3 BLOCKED, 2 usage), the no-connected-output rule (harness prints
FAIL, counted as BLOCKED), and a hold-limit BLOCKED on a scenario makes the
verdict BLOCKED. Line formats are from `docs/fences/v3d-producer-design.md`
section 6. A probe check that is absent is a FAIL (`probe <check> not run`),
so run `v3d-probe` with all checks. `V3D-SOURCE` information lines are not
read. The 10000 ms hold limit is not checked here; the harness prints it in
the verdict reason and `check-fence-board-page.sh` checks the page.

Test: `bash scripts/v3d-run-summary.test.sh` (synthetic fixtures in
`v3d-run-summary-fixtures/`, not board logs).
