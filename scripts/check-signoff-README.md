# check-signoff.sh

```
sh scripts/check-signoff.sh <rev-range>     # e.g. origin/main..HEAD
sh scripts/check-signoff.test.sh            # host test, throwaway repo under ${TMPDIR:-.}
```

For each commit in the range, the script reads the commit's trailer block
(`git interpret-trailers --parse`) and looks for a
`Signed-off-by: Name <email>` line whose name (exact) and email
(case-insensitive) equal the commit's recorded author (`%an`/`%ae`, without
`.mailmap`). The committer is not used: a sign-off from the committer alone
does not count. A `Signed-off-by:` line outside the final trailer block does
not count either.

Each commit without a matching trailer is printed as
`<short-sha> <subject>: <reason> (author Name <email>)`, where the reason is
`no Signed-off-by trailer` or `no Signed-off-by matches the author`. A summary
line goes to stderr.

Exit status: 0 every commit has a matching trailer (an empty range too),
1 at least one does not, 2 usage or git error. A single revision instead of a
range (`HEAD`) checks every ancestor. Merge commits are checked like any other
commit.

## What it does not check

The script only checks that the trailer is present and that its identity
matches the commit author. It does not judge whether a human wrote the change,
whether the signer may certify the Developer Certificate of Origin for it, or
whether the contribution is acceptable under an upstream project's rules.

Whether a sign-off must come from a human (as for Weston's DCO sign-off), and
the limits upstream projects set on AI-authored contributions, are an owner
decision outside this script (docs/wp5-proposal.md §7). A passing run is not
evidence for either.

## Scope

Not wired into CI or git hooks, and no sign-offs were added to this
repository's history for it. Run it by hand on a range if the owner decides to
use DCO sign-off.
