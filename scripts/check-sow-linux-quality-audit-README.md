# check-sow-linux-quality-audit.sh

Format check for the SoW section 4 / section 10 coverage audit,
`docs/sow-linux-quality-audit.md`. POSIX `sh` and `awk`, no other
dependencies. It checks the shape of the table and the evidence markers, not
whether a row's claim is true. The vocabulary for status and tag follows
`docs/platform-capabilities.md` and the rule in `CONTRIBUTING.md`, section
"Measurements and hardware claims".

    scripts/check-sow-linux-quality-audit.sh                  # docs/sow-linux-quality-audit.md
    scripts/check-sow-linux-quality-audit.sh FILE             # one named document
    scripts/check-sow-linux-quality-audit.sh --parts DIR      # *.md of DIR as one document

`--parts DIR` reads the `*.md` files of DIR in name order and treats them as
one document: row IDs are counted across all of them, each part brings its own
table header, and findings name the part file and its line. The heading check
is skipped in this mode. Findings about missing IDs are expected until every
part is present.

## The rows

Each row of the audit is a table row whose first cell is a row ID, under this
header, verbatim (the table's first line):

    | ID | Requirement | Where met | Status | Tag | Gap covered by |

Required IDs, each exactly once: `4.1-1 4.1-2 4.1-3 4.1-4 4.1-5a`..`4.1-5f`
`4.1-6 4.1-I1 4.1-I2 4.2-1 4.2-2 4.2-3 10-1a`..`10-1f 10-2a 10-2b`
`10-3a`..`10-3f 10-4a`..`10-4f 10-5 10-6a`..`10-6h 10-CI`.
A row is any table line whose first cell looks like `4.N-xxx` or `10-xxx`.
A `\|` inside a cell does not split it.

- Status: exactly `met on host`, `met on board`, `partial`, `not met`,
  `out of scope by design`.
- Tag: begins with `observed YYYY-MM-DD`, `read from source`, `inferred` or
  `not measured`.
- `met on board` needs Tag `observed YYYY-MM-DD` and a backticked `docs/...`
  path in Where met (the doc that holds the observation).
- `partial` and `not met` need the Gap cell to hold an ID like `X-06` or
  `WP5-01` (`[A-Z][A-Z0-9]*-[0-9][0-9]`), `plan N`, or `proposed:`.
- Where met: every backticked token containing `/` is a repo-relative path.
  A trailing `::name` or `:line` / `:line-line` is stripped; the path must
  exist relative to the repository root (found from the script's location).
  For a `.rs` file with `::name`, the text `fn name` must occur in the file
  (for `a::b`, the last component is used; a trailing `()` is dropped). Tokens
  starting `http://` or `https://` are not paths and are skipped.
- Full-document mode: the heading `## Proposed edits (not made)` must exist.

## What it reports

Each finding is printed as `file:line: reason`. Missing-ID and heading
findings are reported at line 1 of the first file checked.

| reason | what triggers it |
|---|---|
| `missing row ID X` | a required ID has no row |
| `duplicate row ID X (first at F:N)` | an ID occurs in more than one row |
| `unknown row ID X` | a row ID that is not in the required list |
| `row X not under the required table header` | the table's first line is not the verbatim header |
| `row X has N cells, want 6` | the row does not have six cells |
| `row X status not one of: ...` | Status outside the five values |
| `row X tag does not begin with ...` | Tag outside the four forms, or a malformed date |
| `row X met on board needs Tag observed YYYY-MM-DD` | `met on board` with another tag |
| `row X met on board needs a backticked docs/ path in Where met` | `met on board` with no `docs/` token |
| `row X partial needs Gap covered by: ...` | likewise for `not met`; Gap has no ID, `plan N` or `proposed:` |
| `Where met path does not exist: P` | a path token that is absent from the repository |
| `Where met path is not repo-relative: P` | an absolute path, or one containing `'` |
| `Where met token with space is not a path: T` | a token with `/` and whitespace |
| `Where met: fn N not found in P` | a `P::N` token on a `.rs` file without `fn N` in it |
| `missing heading ## Proposed edits (not made)` | full-document mode only |

Never write a path, test name, date or tag to silence a finding; fix the row
(an unsupported claim is `inferred` or `not measured`).

## Exit codes

| code | meaning |
|---|---|
| 0 | no findings |
| 1 | at least one finding (all are printed) |
| 2 | usage error: unknown option (`-h` included), `--parts` without exactly one directory, a directory that does not exist or holds no `*.md`, a file that does not exist, more than one file |

## Self-test

    sh scripts/check-sow-linux-quality-audit.test.sh

Runs the valid fixture `scripts/testdata/sow-linux-quality-audit/valid.md`
(all IDs, citing `SoW.md` and a Rust file), the two small parts under
`.../parts/`, and one document per check derived from the valid one with `sed`
under `$TMPDIR` (removed afterwards). Each failing case asserts exit 1 and its
reason; usage errors assert exit 2. The fixtures are synthetic text, not
audit content or board data.
