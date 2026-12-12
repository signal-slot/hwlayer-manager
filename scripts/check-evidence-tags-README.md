# check-evidence-tags.sh

Checks that the i.MX95 and M2 docs use the evidence tags and that observations
carry a date. POSIX sh and awk only. It is a text check: it cannot tell whether a
claim is true. The rule is in `CONTRIBUTING.md`, "Measurements and hardware
claims": the tags *observed*, *read from source* and *inferred* stay honest.

    scripts/check-evidence-tags.sh                  # default file set
    scripts/check-evidence-tags.sh docs/a.md b.md   # named files only

Default set: `docs/imx95-*.md`, `docs/m2-*.md`, `docs/imx95-zephyr/*.md`.

## What it reports

Each finding is `file:line: reason`.

| reason | trigger |
|---|---|
| `no evidence tag` | the file contains none of `observed`, `read from source`, `inferred` (any case). Reported at line 1 |
| `observed tag without a YYYY-MM-DD date` | a line or table row uses *observed* as a tag (`[observed]`, `(observed`, `**observed**`, `*observed*`, `` `observed` ``, `\| observed \|`, or `observed:` at line start) and has no date on the same line, and the nearest preceding heading has none either |

"Nearest preceding heading" means the last heading line only; a new heading
replaces it. Lines inside fenced code blocks are not checked as tags or
headings. A legend is not a finding: it only defines the vocabulary. A
legend is a non-table line naming all three tags (*observed*, *read from
source*, *inferred*), or a line containing "tags" whose next two lines
complete the three (a wrapped legend). Table cells and prose tags outside a
legend are still checked. A table row is one line. The word *observed* in
ordinary prose is
not a tag.

### Narrow exemptions

Not findings, because they do not claim an observation:

- a negation: `nothing`, `no` or `never` followed by at most four words and
  then the tag in emphasis or backticks (`Nothing here is **observed**`,
  `never \`observed\``). The words before may sit on the previous line (a
  wrapped sentence), but not across a sentence end. A parenthesised tag
  after a claim (`no flicker (observed)`) is still a finding;
- `observed:` at line start followed by `not used`;
- a bullet defining the tag: `- **observed (date)**` or `- **observed**:`
  followed by `only`, `means`, `a measurement`, `a dated` or `measured`.
  `- **observed**: the panel lit` is a finding;
- a line saying rows are tagged observed `with its date` or `with their date`.

## Fixing a finding honestly

Never invent a date. Use the date of the snapshot or log. If unknown, re-tag
the line *inferred* or write *not measured*. This script does not fix docs.

## Exit codes

| code | meaning |
|---|---|
| 0 | no findings |
| 1 | at least one finding (all are printed) |
| 2 | usage error: an option (`-h` included) or a named path that is not a file |

## Self-test

    sh scripts/check-evidence-tags.test.sh

Uses the fixtures in `scripts/testdata/check-evidence-tags/` (pass, missing
tag, undated observation, date in heading, legend line, wrapped legend, negations, real undated claims).
Synthetic text, not board data.
Not wired into `check-all.sh` or CI.
