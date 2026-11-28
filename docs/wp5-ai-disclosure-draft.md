# WP5 draft: AI-assistance disclosure for upstream submissions (UNSENT)

**Status: UNSENT.** Draft dated 2026-11-28 for the owner to use or drop. Nothing
here was sent, posted or filed anywhere. The owner decides whether to submit
anything upstream at all, and in what form.

## Basis and gaps

Rules come from `docs/upstream-contribution-policy-read.md` (written and read
2026-11-28; Weston `main` at `c8d00e2`, libliftoff `master` at `c4226a7`, AGL web
pages with no commit). `docs/agl-contribution-policy-read.md` is not on the tip
of this branch, so for AGL only the AGL section of the first note is used.
Rules in this draft are only those recorded there; read from source
(2026-11-28), not re-read for this draft.

Placeholders: `<owner>` is the human who submits. `<what>` is the change.
`<date>` and `<tested>` are filled in by `<owner>` from what `<owner>` ran.
Nothing in the paragraphs may name a board, host, address or person.

Rules that bind the process, not the paragraph (read from source, 2026-11-28):

- Weston `LLM-USAGE.md`: agents must not open or update merge requests or post
  comments; AI-written prose is forwarded only if concise and fully reviewed and
  copyedited by a human. `AGENTS.md`: the human writes the final commit message
  and comments. So `<owner>` must rewrite and own each paragraph below; it is a
  starting point, not final text.
- Weston `LLM-USAGE.md`: AI agents must not add `Signed-off-by`; only the human
  adds it. No agent-made commit of this repository carries one for `<owner>`.

## 1. Weston merge request

Rules cited: Weston `CONTRIBUTING.md` (DCO 1.1 sign-off mandatory) and
`LLM-USAGE.md` (human solely responsible; AI output treated as human-written;
tests added or updated), both read from source (2026-11-28). Whether these files
exist at release tag `16.0.2` is not checked (not found in source).

Whether Weston requires or even wants a disclosure line: not found in source.
`LLM-USAGE.md` was read for the rules above; no disclosure format was recorded.
Treat the paragraph as optional courtesy, unless `<owner>` re-reads the file and
finds a requirement.

> Disclosure: parts of this change were drafted with the help of an AI coding
> assistant, namely `<what>` (for example the first version of the code and the
> test scaffolding). I, `<owner>`, reviewed every line, I understand its logic,
> side effects and security implications, and I take full responsibility for it.
> I wrote this text and the commit message myself. The Signed-off-by is mine
> alone. Evidence status: host-only: builds and unit tests run on a development
> host on `<date>` (`<tested>`). No hardware test has been run for this change
> unless stated here: `<owner>` adds the date and result of any board
> observation, or says "not measured".

## 2. libliftoff merge request

Rules cited: libliftoff's README "Contributing" points to Weston's contribution
guidelines (read from source, 2026-11-28, `c4226a7`). So the Weston rules above
probably apply; that is inferred, not stated by libliftoff. libliftoff has no
`CONTRIBUTING.md`, DCO text, CLA or AI policy of its own: not found in source.
Licence of the project is MIT (read from source).

Whether a disclosure is wanted: unknown. Ask in the project's own channel before
relying on the paragraph.

> Disclosure: an AI coding assistant helped draft `<what>`. I, `<owner>`, have
> read and understood the change, reviewed and tested it as described below, and
> certify it under the Developer Certificate of Origin by my own Signed-off-by,
> following Weston's guidelines, which the README links. I wrote this
> description myself. Evidence status: host-only (`<date>`, `<tested>`), against
> the libliftoff commit `<pin>`. Results of any comparison with libliftoff's own
> plane allocation on hardware: not measured, unless `<owner>` adds a dated
> observation. I offer the change under the project's MIT licence only if I hold
> the right to do so (a decision `<owner>` still has to make).

## 3. AGL Gerrit change

Rule cited: the AGL wiki contributing page asks for a signed-off commit
(`git commit --signoff`), "otherwise it will not be accepted by gerrit"; web
page, read 2026-11-28, quoted through a fetch agent, last modified 2024/09/06.
The wiki says it will be shut down on 2026-12-31, so the rule may move; re-read
it first.

Unknown (not found in source): whether the sign-off means the DCO, whether a CLA
exists, any rule on AI authorship or disclosure in AGL Gerrit, and the licence
of the `meta-agl-drm-lease` layer. The paragraph below therefore makes no
claim about AGL policy.

> Note on authorship: an AI coding assistant helped draft `<what>`. I,
> `<owner>`, reviewed it and I submit it in my own name with my own sign-off.
> I do not know of an AGL rule on AI assistance and have disclosed it in case
> one applies. Evidence status: host-only (`<date>`, `<tested>`); a build in an
> AGL image has not been run, and behaviour on target hardware is not measured,
> unless `<owner>` adds a dated observation.

## Before using any paragraph (owner)

1. Replace every placeholder with what was actually done; delete any claim not
   backed by a run you made. A claim of "board observed" needs a date and a
   record in this repository.
2. Re-read the upstream's current files first; the rules above are a
   2026-11-28 snapshot (inferred to change over time).
3. Nothing in this draft promises that any upstream accepts the change.
