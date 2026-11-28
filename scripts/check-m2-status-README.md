# check-m2-status.sh

Checks `docs/m2-status.md` against the proposed M2 item list in
`docs/imx95-zephyr-feasibility.md`: every proposed item must have a row in
the status page, and no row may claim "observed on board" without a date.

## Usage

```
sh scripts/check-m2-status.sh [FEAS [STATUS]]
```

- `FEAS` (optional): the feasibility document. Default:
  `docs/imx95-zephyr-feasibility.md` in the repository.
- `STATUS` (optional): the status page. Default: `docs/m2-status.md` in the
  repository.
- `STATUS` can only be given together with `FEAS`. The script has no flags
  and no usage text; extra arguments are ignored.

The default paths are resolved from the script's own location, so it can be
run from any directory.

### Exit status

| code | meaning |
|---|---|
| 0 | all checks pass; prints `ok` |
| 1 | at least one problem (one line each), or an input file is unreadable |

There is no separate usage-error code: the script never exits 2.

## What it checks

1. Both files are readable. If not, it prints `cannot read <path>` and
   exits 1 at once.
2. **Item ids.** The ids come from the section of `FEAS` whose `## `
   heading contains `Proposed M2 items` (or `proposed M2 items`).
   - If that section contains `M2-NN` tokens, each distinct token is an id.
   - If it has none, the numbered items (`1. ...` at the start of a line)
     are the ids, reported as `feasibility N`.
   - If neither exists, it prints `no proposed M2 items found in <FEAS>`
     and exits 1.
3. **Row per id.** Every id needs a table row (a line starting with `|`) in
   `STATUS`. For `M2-NN` the row's first cell must start with that id (not
   followed by another digit, so `M2-1` does not match `M2-10`). For
   numbered items a row must contain `feasibility N` (either case of the
   first letter). A missing one is reported as
   `no row for <id> in <STATUS file name>`.
4. **Dated observations.** Any table row that contains `observed on board`
   (case-insensitive) must also contain a `YYYY-MM-DD` date. Otherwise:
   `'observed on board' without a YYYY-MM-DD date: <first 60 characters>`.

## Output

- Success: the single line `ok` on stdout.
- Failure: one line per problem on stdout, in the order above (missing rows
  first, then undated observations), and exit 1.

## Example

```
sh scripts/check-m2-status.sh
sh scripts/check-m2-status.sh /path/to/feasibility.md /path/to/status.md
```

## Tests

```
sh scripts/check-m2-status.test.sh
```

The test is a bash script that runs the checker on the fixtures in
`scripts/testdata/check-m2-status/` (`feas-m2.md`, `feas-num.md`,
`status-ok.md`, `status-missing.md`, `status-undated.md`). It covers: the
`M2-NN` mode passing, a missing `M2-NN` row, an undated "observed on board"
row, the numbered mode passing and failing, an unreadable file, and that ids
outside the proposed-items section are not used. It prints `pass`/`FAIL`
per case and exits 1 if any case fails.

## Limits

- It checks that a row exists, not that its content is right: status words,
  evidence links and the tags of `docs/m2-status.md` are not examined.
- Ids present in `STATUS` but not in `FEAS` are not reported.
- The date check looks only at rows with the exact phrase
  `observed on board`; it does not validate the date or whether the
  observation exists, and any date anywhere in the row satisfies it.
- Only lines starting with `|` count as rows; for `M2-NN` ids the id must
  be at the start of the first cell.
- The section is found by heading text: if the heading is renamed so it no
  longer contains `Proposed M2 items`, the script fails with
  `no proposed M2 items found`.
- It needs only `sh`, `awk`, `grep`, `sed` and `sort`; it is host-only and
  never contacts a board.
- It is not yet wired into `scripts/check-all.sh`; run it by hand.
