# check-am62p-dss-regdump-page

`scripts/check-am62p-dss-regdump-page.sh docs/am62p-dss-regdump-<YYYY-MM-DD>.md`
checks the dated AM62P DSS register-dump page on the host (no device is
opened). Self-test: `sh scripts/check-am62p-dss-regdump-page.test.sh`.

Output: `REGDUMP-PAGE OK <file>`, or one `REGDUMP-PAGE FAIL <reason>` line per
broken rule with exit 1. Exit 2 on a usage error. Needs POSIX sh, grep, awk,
sed and the sibling `check-no-board-secrets.sh`. Checks are textual; headings
and tags match case-insensitively.

## Expected page layout

One heading (`#` line, any level) per case; the heading text must contain:

| case | heading contains |
|---|---|
| overlay-only 400x240 | `overlay-only` and `400x240` |
| overlay-only full screen | `overlay-only` and `full screen` |
| 16x upscale | `16x` |
| 40x downscale | `40x` |
| 64x downscale | `64x` |
| two-plane reference | `two-plane` |

(`400x240` does not count as `40x`; the factor must stand alone.) The case
section runs to the next heading of the same or higher level, so
sub-headings stay inside the case. Each section needs one of:

- a line with `REGDUMP` (not `REGDUMP SKIP`);
- the word `decoded` plus a fenced code block (decoded `am62p-dss-regs.py`
  output);
- `REGDUMP SKIP` followed by a reason on the same line.

## Rules

1. File name `am62p-dss-regdump-YYYY-MM-DD.md` with a valid month/day.
2. A heading for each of the six cases (table above).
3. The tags `observed`, `read from source` and `inferred` each appear.
4. Each case section has a REGDUMP line, decoded block or SKIP with reason.
5. Names appear: `DISPC_VID_ATTRIBUTES` (or `VID ATTRIBUTES`),
   `OVR_ATTRIBUTES`, `DEFAULT_COLOR`, `SYNC_LOST`, `FIRH`, `FIRV`,
   `PIXEL_INC`, `ROW_INC`.
6. A line with `TORIZON UP` (from `scripts/am62p-torizon-check.sh`).
7. A heading containing `update` or `paste` (the update blocks), and the
   page mentions both `platform-capabilities.md` and `open-issues.md`.
8. `check-no-board-secrets.sh` is clean on the page.

The checker does not check the values, dates of claims, or the M3 wording.
