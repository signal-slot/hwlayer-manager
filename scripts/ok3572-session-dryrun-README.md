# ok3572-session-dryrun

`sh scripts/ok3572-session-dryrun.test.sh` runs, on fixtures only and with no board, the three judging tools the
OK3572-C lessee session uses. Each tool's README was read first (read from source); the asserted strings and
exit codes are the ones observed 2026-12-20 on the host, and they match the READMEs.

Session order: (1) `python3 -I scripts/coexistence-summary.py --case ... --client weston=... --client harness=...`
-> `CASE`/`OVERALL` lines; (2) `python3 -I scripts/lease-bypass-judge.py --role drm-lease-manager=lessor
--role weston=lessee --role drm-harness=lessee <clients dumps>` -> `SNAPSHOT`/`BYPASS` lines; (3)
`sh scripts/check-coexistence-page.sh docs/observed/<page>.md` on the finished page (`ok` expected).
The `CASE`, `OVERALL` and `BYPASS` lines go into the observed page; the `BYPASS` verdict is inferred, not a kernel test.

| Check | Fixture | Expected (exit) |
|---|---|---|
| summary | `lessee-weston.log`, `lessee-weston-agl.log` + `order2-hdmi.log` | `COEXIST-OK` (0) |
| summary | lone `lessee-weston.log`; `lease-failed-weston.log` + harness | `COEXIST-INCOMPLETE` (3) |
| bypass judge | `dlm-weston-lessee-harness-lessee.clients` (synthetic) | `BYPASS NOT-NEEDED reason=all-labelled-clients-master` (0) |
| page check | `...-2026-01-02-leaseclient.md` | `ok <path>` (0) |
| page check | `...-leaseclient-bad-restore.md` | `FAIL` for missing ssh confirmation and `S49weston` (1) |

The fixtures are synthetic, so a pass shows the pipeline works, not that the board behaves so.

## Known mismatches

None (observed 2026-12-20 on the host: every tool's output agreed with its README).
