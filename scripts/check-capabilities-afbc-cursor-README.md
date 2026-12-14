# check-capabilities-afbc-cursor.sh

Checks the AFBC / cursor / 5-plane rows of `docs/platform-capabilities.md`
(or the file given as the only argument). Not wired into `check-all.sh`; it is
expected to fail until the capabilities-afbc-cursor item lands.

    scripts/check-capabilities-afbc-cursor.sh [path/to/platform-capabilities.md]

Sections are found by a `## ` heading containing `RK3588` or `RK3572`; table
rows (lines starting with `|`) up to the next `## ` heading are searched.

Required rows (matched by phrase, case-insensitive):

| Section | Row mentions |
|---|---|
| RK3588, RK3572 | `real AFBC scanout`, `two Clusters`, `5-plane` |
| RK3572 only | `cursor position`, `cursor scaling` |

An item passes if at least one matching row satisfies all of:

- it cites `rk3588-vop2-afbc-cursor-<date>.md` / `rk3572-vop2-afbc-cursor-<date>.md`
  (matching the section) and that file exists in the same directory as the
  capabilities file;
- it carries a tag: `observed (board, date)` with a YYYY-MM-DD date,
  `read from source`, `inferred`, or `not measured` followed by a reason;
- (RK3572 two-Cluster row) it says the quirk warning was `present` or `absent`.

Output: one `FAIL ...` line per missing item, exit 1; otherwise `PASS`, exit 0.
Exit 2 if the file is missing. Test: `bash scripts/check-capabilities-afbc-cursor.test.sh`.
