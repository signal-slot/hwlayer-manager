# check-signoff

Reports each commit in a revision range whose message has no
`Signed-off-by: Name <email>` trailer matching the commit author. It is a
helper for the owner's DCO decision listed in `docs/wp5-proposal.md` §7
(Weston/freedesktop require a Developer Certificate of Origin sign-off).
Report-only: it changes no commit, configuration or hook. POSIX sh plus git
(2.22 or later for `%(trailers:...)`); no other dependencies.

    sh scripts/check-signoff.sh <rev-range>
    sh scripts/check-signoff.test.sh

`<rev-range>` is anything `git rev-list` accepts as one argument, for example
`origin/main..HEAD`. Run it inside the repository whose commits you check.

## What it checks, and what it does not

The script only checks that the trailer is present and that its identity
matches the commit author. It does not, and cannot, judge whether a human
wrote the change, whether the person named actually certified the DCO, or
whether the commit was AI-assisted.

Whether a human sign-off is required, who may give it, and how Weston's and
other upstreams' limits on AI-authored contributions apply are owner decisions
outside this script (see `docs/wp5-proposal.md` §7 and
`docs/wp5-owner-checklist.md`). A pass from this script is not an answer to
those questions.

## Matching rule

- Trailers are read with git's own trailer parser
  (`%(trailers:key=Signed-off-by,valueonly,unfold)`), so only lines in the
  final trailer block of the message count. A `Signed-off-by:` line in the
  middle of the body is not a trailer.
- A trailer matches when its name equals the author name exactly (trailing
  spaces before `<` ignored) and its email equals the author email ignoring
  case. Any one matching trailer among several is enough.
- Every commit `git rev-list` returns is checked, merge commits included.
- The committer is not checked.

## Output and exit status

One line per finding, newest commit first:

    missing sign-off: <short-hash> <subject> (author Name <email>)
    no matching sign-off: <short-hash> <subject> (author Name <email>)

`missing` means the commit has no `Signed-off-by` trailer; `no matching` means
it has one or more, but none names the author (another person, another email,
or no `<email>` at all).

Exit 0 when every commit in the range matches (an empty range passes), 1 when
there are findings, 2 on a usage error or a range git cannot resolve (message
on stderr).

## Test

`check-signoff.test.sh` builds a throwaway git repository under `$TMPDIR`
(required; it removes the repository on exit) with commits that have a good
sign-off, a different email case, two trailers, no trailer, another person's
trailer, the author's name with another email, a sign-off line that is not a
trailer, and a trailer without an email. It ignores the user's git
configuration. It does not touch this repository's history.

Not wired into CI or git hooks.
