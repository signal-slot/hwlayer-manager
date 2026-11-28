# WP5: DCO and human sign-off workflow for AI-assisted upstream commits

**Draft for the owner, 2026-11-28.** Nothing here is decided, was run or was
sent. It is not legal advice and adds no legal conclusion to what the sources
say. **No upstream acceptance is promised**: upstream maintainers accept or
reject through their own review.

Sources used, and only these: [`upstream-contribution-policy-read.md`](upstream-contribution-policy-read.md)
(called "policy read" below; Weston `c8d00e2`, libliftoff `c4226a7`, AGL web
pages, all read 2026-11-28), [`../CONTRIBUTING.md`](../CONTRIBUTING.md) and
[`wp5-proposal.md`](wp5-proposal.md) §3 and §7. A planned `docs/agl-contribution-policy-read.md` is not on
the tip, so the AGL part rests on the policy read's AGL section. A rule
quoted below is tagged `read from source (2026-11-28)` with its source doc, or is
marked **unknown**. Steps that combine rules are tagged *inferred*.

## 1. Rules per upstream

### 1.1 Weston (freedesktop GitLab)

| Rule | Tag and source |
| --- | --- |
| Commit messages must include a `Signed-off-by` line with the person's name (or pseudonym) and an email address that is theirs personally, agreeing to the Developer's Certificate of Origin 1.1. "Agreeing to DCO 1.1 is mandatory"; patches without it cannot be accepted | read from source (2026-11-28), Weston `CONTRIBUTING.md` at `c8d00e2`, via policy read, Weston table |
| If you are not the original author, gather a `Signed-off-by` from them too | read from source (2026-11-28), same file and doc |
| The route is a GitLab merge request; patches by email are not accepted | read from source (2026-11-28), same file and doc |
| "AI agents MUST NOT add Signed-off-by tags. Only humans can legally certify the Developer Certificate of Origin." The human reviews all AI-generated material, ensures licensing compliance and adds their own sign-off | read from source (2026-11-28), `LLM-USAGE.md` at `c8d00e2`, via policy read |
| AI agents must not use API, CLI or web UI automation to create, edit or close issues, comment on merge requests, issues or commits, or open or update merge requests | read from source (2026-11-28), `LLM-USAGE.md`, via policy read |
| AI-written prose is forwarded upstream only if concise and fully reviewed and copyedited by a human | read from source (2026-11-28), `LLM-USAGE.md`, via policy read |
| The human is "solely responsible" for the code; "AI suggested it" is no justification; the human must understand and validate logic, side effects and security; normal peer review applies; add or update tests | read from source (2026-11-28), `LLM-USAGE.md`, via policy read |
| Agents do not write commit messages, merge-request text or code comments for the human except as a rough draft on request; the human writes the final commit message and the comments to keep | read from source (2026-11-28), `AGENTS.md` at `c8d00e2`, via policy read |
| New files carry MIT Expat boilerplate; review checks the code licence matches | read from source (2026-11-28), `CONTRIBUTING.md`, via policy read |
| The same files at tag `16.0.2` or stable branches; a freedesktop.org-wide AI policy | **unknown**: not checked (policy read, Weston table and "Not done") |

### 1.2 libliftoff (freedesktop GitLab)

| Rule | Tag and source |
| --- | --- |
| README: "We use the Wayland/Weston style and contribution guidelines" and links Weston's `CONTRIBUTING.md` | read from source (2026-11-28), libliftoff `README.md` at `c4226a7`, via policy read |
| libliftoff has no `CONTRIBUTING.md`, DCO text, CLA or AI policy of its own | read from source (2026-11-28): none found, via policy read |
| That Weston's DCO and `LLM-USAGE.md` therefore apply | inferred in the policy read and in `wp5-proposal.md` §3.2: the README does not say whether `LLM-USAGE.md` is meant. **Unknown** whether the maintainers read it that way. Ask-first or assume-stricter is a human decision |
| Licence is MIT | read from source (2026-11-28), `README.md` and `LICENSE`, via policy read |

### 1.3 AGL Gerrit (`meta-agl-drm-lease`, `drm-lease-manager`)

| Rule | Tag and source |
| --- | --- |
| The AGL wiki contributing page asks to sign the commit before submitting (`git commit --signoff`), "otherwise it will not be accepted by gerrit"; an identity.linuxfoundation.org account is needed; merging to master needs a +2 and no -2, and only AGL-Mergers can give +2 | read from source (2026-11-28), AGL wiki page, via policy read. The page does not use the words "Signed-off-by" or "DCO". Quoted through a fetch agent, not opened directly |
| The wiki "will be shut down on December 31, 2026" | read from source (2026-11-28), AGL wiki start page, via policy read. Re-read the rule after that date |
| What the sign-off means for AGL (DCO or something else), whether a CLA exists, any AI-authorship rule | **unknown**: not found in the pages read (policy read, AGL table) |
| Licence of the `meta-agl-drm-lease` recipes and patches | **unknown**: layer not read in the policy read |

## 2. Workflow for a human owner

Roles: the **owner** (or a person they name) is the human author and
submitter. An **AI agent** may help draft. The steps below combine the rules
above and are *inferred*; they bind no upstream.

1. **Decide the policy first.** `CONTRIBUTING.md` has no sign-off policy yet
   and calls it an open owner decision (W5-07; `wp5-proposal.md` §7, D3). Name
   the human who will be author and signer, and which email they use (their
   own; Weston asks for a personal one).
2. **Re-read the upstream rules at the then-current head.** The reads are of
   2026-11-28 and AGL's wiki is due to close. Re-read Weston `CONTRIBUTING.md`,
   `LLM-USAGE.md` and `AGENTS.md`, libliftoff's README, and AGL's current
   contribution page.
3. **Draft, with or without AI help, in a branch of this repository.** Agent
   commits here carry the repository's AI co-author trailer and no
   `Signed-off-by` for a person. They are internal drafts, not upstream commits.
4. **The human takes over the change.** They read every line, understand the
   logic, side effects and security implications, run the upstream's own build
   and tests, and add or update tests. They rewrite what they cannot defend.
   "The AI wrote it" is not a defence under Weston's rules.
5. **The human writes the final commit message and comments.** Under
   `AGENTS.md` an agent's text is at most a rough draft. Prose that stays must
   be concise and copyedited by the human.
6. **Check licence and origin.** Upstream code goes under the upstream's licence
   (MIT for Weston and libliftoff). Whether the owner holds the right to
   offer the code under MIT is decision D1/D2 (`wp5-proposal.md` §7); do not
   sign off before it is settled. Material from third parties needs its own
   sign-offs (Weston) and licence check.
7. **The human signs off.** They add `Signed-off-by` with their own name and
   own email, by `git commit --signoff` run as themselves (the AGL page names
   this command). They read the DCO text first (Weston links `DCO-1.1.txt`;
   whether AGL means the same text is unknown).
8. **Check the result before sending.** Every upstream commit has exactly the
   human sign-offs required, none made by an agent, and a human-written
   message. The author line is the human's, or the original author's with
   their sign-off too.
9. **The human sends it.** Weston and libliftoff: a merge request on
   freedesktop GitLab (libliftoff by assumption, see 1.2), opened and later
   updated by the human in their own session. AGL: a Gerrit change by the human
   with their LF account. Replies to reviewers are the human's.
10. **Record it in this repository** as a dated note: what was sent, when, by
    whom, and the outcome as the upstream states it. Do not record an
    acceptance that has not happened.

## 3. What an AI agent must never do

Each point is a Weston rule (read from source, section 1.1) unless marked;
applying it to libliftoff and AGL is *inferred* and is the safe default.

- **Never sign off.** No `Signed-off-by` for any person or for itself, in a
  commit, a trailer or a message. (Weston `LLM-USAGE.md`, `AGENTS.md`.)
- **Never push or send.** No push to an upstream remote or a fork for an
  upstream merge request, no Gerrit upload, no email. Pushing is also disabled
  in agent workspaces of this repository.
- **Never open, edit, close or comment** on upstream issues, merge requests,
  Gerrit changes or commits, by API, CLI or web automation.
- **Never finalise upstream text**: commit message, merge-request text or code
  comments for the human to keep.
- **Never claim** acceptance, agreement of a maintainer, or that the human has
  reviewed something they have not.
- **Never put** emails, hosts or credentials of people or boards in files or
  commits (`CONTRIBUTING.md`, "Board access and secrets").

## 4. Open points for the owner

| Point | State |
| --- | --- |
| Adopt a DCO policy in `CONTRIBUTING.md` | open (D3); this doc changes no policy |
| Whether libliftoff wants Weston's `LLM-USAGE.md` applied | unknown |
| AGL: DCO or CLA, AI-authorship rule, layer licence | unknown |
| `scripts/check-signoff.sh` | not on the tip when this was written, so it is not described; mention it only when it exists |
| Disclosure of AI assistance in a merge request | not covered by the sources read; owner decision |
| Legal effect of the sign-off for AI-assisted work | not covered here; the sources say only that humans certify |
