# check-sow-risks

Checks the format of the SoW risk audit: `docs/sow-risks.md`, or the part
files that are merged into it. POSIX `sh` and `awk`, no other dependencies.

```
sh scripts/check-sow-risks.sh [--full] [--root DIR] FILE...
```

The default root is the repository holding the script. With no `FILE` it
checks `<root>/docs/sow-risks.md`.

## Format

A file holds one or more sections. A section starts with a level-2 heading
`## R-NN <title>` (NN 01..11, the rows of SoW §11) or `## D-NN <title>`
(NN 01..08, the bullets of SoW §13). Then:

- a blockquote. R sections have exactly one `> Risk: <text>` line and one
  `> Mitigation: <text>` line (blank `>` lines are allowed). D sections have
  exactly one `> <text>` line;
- `### Materialised`, whose first non-empty line is `Status: materialised`,
  `Status: partly materialised`, `Status: not materialised` or
  `Status: not known`;
- `### Mitigation in the repository`, whose first non-empty line is
  `Status: exists`, `Status: partial` or `Status: missing`;
- `### Closing the gap`, with at least one `- ` bullet.

## Checks

1. Every quote text occurs verbatim in `<root>/SoW.md` (`grep -F`). For R
   sections it is the table cell without the pipes and spaces, for D sections
   the bullet without the leading `- `.
2. The three headings and the Status lines are present, in order, with allowed
   values. The id is within range.
3. Every `- ` bullet under Materialised and under Mitigation (a bullet may
   continue on indented lines) has at least one backticked repository path (a
   backticked token with a `/`, or ending in `.md` `.rs` `.sh` `.py` `.toml`
   `.yml` `.h` `.c` `.txt`) and at least one tag: `observed YYYY-MM-DD`,
   `read from source`, `inferred`, `not measured` or `host only`
   (case-insensitive).
4. Every such backticked path exists under the root, as a file or directory,
   after a trailing `:NN` or `:NN-MM` and a trailing `#anchor` are stripped.
   Tokens with a space, `*`, `<` or `$` are ignored. Only those two groups of
   bullets are checked; paths in the quote or in Closing the gap are not.
5. `Closing the gap` has at least one bullet.
6. With `--full`: a `YYYY-MM-DD` date in the first 10 lines, and all of
   R-01..R-11 then D-01..D-08, each exactly once and in that order.
7. A final `## Follow-ups` section (free text, after D-08) is accepted with
   `--full` and is not checked, except by rule 8. Its subsections and bullets
   need no Status line, path or tag.
8. No line holds an IPv4 address (four dot-separated numbers).

Output is one line per failure, `<file>:<line>: <reason>`, then exit 1;
otherwise `ok` and exit 0. A missing file, root or `<root>/SoW.md`, or a bad
option, is a usage error: message on standard error, exit 2.

The tag and path checks show that evidence is cited, not that it supports the
claim. They do not replace review. The dates after `observed` are not
cross-checked; `scripts/check-doc-tags.sh` does that.

The script is not part of `scripts/check-all.sh` or CI.

## Test

```
sh scripts/check-sow-risks.test.sh
```

Builds fake roots with a small `SoW.md` under a `mktemp` directory (in
`$TMPDIR`) and covers passing R, D and `--full` files, each failure kind and
the exit-2 cases.
