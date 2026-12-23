# check-fence-board-page.sh

Lints dated board pages: in-fence pages `docs/fences/in-fence-<board>-YYYY-MM-DD.md`,
out-fence pages `docs/fences/out-fence-<board>-YYYY-MM-DD.md` and implicit-sync
pages `docs/fences/implicit-sync-<board>-YYYY-MM-DD.md` and release-producer
pages `docs/fences/release-producer-<board>-YYYY-MM-DD.md`. The file name
selects the rule set; the sets are separate. Non-in-fence cpu-release
separation pages (`docs/fences/panthor-cpu-release-separation-<board>-YYYY-MM-DD.md`) have a fifth set,
see below.

    sh scripts/check-fence-board-page.sh [--cpu-release] [PAGE...]

Default: every dated in-fence, out-fence, implicit-sync, release-producer, v3d-producer-run and panthor-cpu-release-separation page; none present is exit 0
with a note. Prints `file:line: reason` per problem, `ok` otherwise.
Exit 0 ok, 1 a page failed, 2 usage error or unreadable file.

## In-fence pages

A page fails when:

- it lacks exactly one `VERDICT fence-<s> <PASS|FAIL|BLOCKED> <reason>` line
  (line start) for each s in hold, signal, error, badfd, timeout; a malformed
  or duplicate line also fails;
- it has no `FENCE-SOURCE` line;
- it lacks the phrase `portability evidence only`;
- the file-name date does not appear as `observed <date>`;
- a line claims M1, M2 or M3 as reached (same rule as
  `check-fence-claims.sh` rule (a); the `claims-ok` opt-out is not honoured);
- a PASS on fence-hold or fence-signal appears while the `FENCE-SOURCE` line
  names a harness-controlled source (sw_sync, vgem, pvr-sw or galcore) and no line
  says `not a producer`. pvr-sw and galcore are CPU-signalled vendor fences, not GPU
  job fences (docs/fences/vendor-gpu-fence-sources-design.md sections 0 and 7);
  kbase-kcpu is not in the set. The implicit-sync rule set is unchanged.

## Out-fence pages

Written for the board runs of `drm-harness out-fence-timing`
(`docs/fences/out-fence-request.md` section 7). A page fails when:

- it has no line `VERDICT out-fence-timing <PASS|FAIL|BLOCKED> <reason>`
  (line start); every such line (a page may hold one per series) must be
  well formed with a non-empty reason;
- it lacks the phrase `portability evidence only`;
- the file-name date does not appear as `observed <date>`;
- a line claims M1, M2 or M3 as reached (same rule as the in-fence pages; no
  `claims-ok` opt-out).

No raw-directory, fence-chain or FENCE-SOURCE rule applies.

## Implicit-sync pages

`docs/fences/implicit-sync-<board>-YYYY-MM-DD.md`. A page fails when:

- it lacks exactly one `VERDICT implicit-hold <PASS|FAIL|BLOCKED> <reason>`
  and exactly one `VERDICT implicit-override <PASS|FAIL|BLOCKED> <reason>`
  line (a malformed, duplicate or unknown `implicit-*` line also fails);
- it has no `FENCE-SOURCE` line;
- it lacks `portability evidence only`, or the `observed <date>` of the file
  name, or claims M1, M2 or M3 as reached;
- implicit-hold or implicit-override is PASS while the `FENCE-SOURCE` line
  names a harness-controlled source (sw_sync or vgem) and no line says `not a producer`.

## Release-producer pages

`docs/fences/release-producer-<board>-YYYY-MM-DD.md`, written by
`scripts/release-producer-page-skeleton.py`. A page fails when:

- it lacks exactly one line containing
  `RELEASE_PRODUCER_VERDICT <PASS|FAIL|BLOCKED> <reason>` (anywhere in the
  line, so a line inside a fenced block counts); a second such line fails.
  A prose mention with no reason after the status, such as
  `` `RELEASE_PRODUCER_VERDICT PASS`. `` in the short result, is not a
  verdict line and is not counted;
- it lacks the phrase `portability evidence only`;
- the file-name date does not appear as `observed <date>`;
- a line claims M1, M2 or M3 as reached (same rule as the other sets; no
  `claims-ok` opt-out).

`VERDICT out-fence-timing` and `fence-caps` lines that such a page carries
are not checked (a release-producer page needs no out-fence-timing verdict).
No other rule applies, so the set stays loose for new pages.

## cpu-release separation pages (non-in-fence)

`docs/fences/panthor-cpu-release-separation-<board>-YYYY-MM-DD.md` is in the
default glob and gets this set by file name. `--cpu-release PAGE...` applies
it to any named page (the name must still end in `-YYYY-MM-DD.md`). Such pages
have no VERDICT or FENCE-SOURCE lines, so none are required. A page fails when:

- it has no line naming the kernel and a version number (the
  kernel/environment line, e.g. a `| Kernel | 6.18.65-... |` table row);
- it lacks `portability evidence only` or `observed <file-name date>`;
- it has no other claim tag (`inferred`, `read from source` or `not measured`);
- it has no end-state line: a line naming `ssh` together with `end state`,
  `end-state`, `over ssh only` or `read-only` (a page of an ssh-only session
  that says so passes; a page that also ran an end-state check has a
  heading such as `End state (ssh check, <date>)`);
- a `PANTHOR-PROBE <check> <PASS|FAIL|BLOCKED> <reason>` line, if present,
  has an unknown check (hold, gpu-release, cpu-release, destroy-status,
  timeout-hold), a bad status or an empty reason (duplicates are fine: a
  series repeats checks; the panthor FENCE-SOURCE rules do not apply);
- a line claims M1, M2 or M3 as reached (same rule as the other sets).

## Panthor pages

For in-fence and implicit-sync pages (by file name, no new rule set). The
rules apply only when the page has a panthor `FENCE-SOURCE` line, a
`FENCE-SOURCE none reason=panthor-*` line or a `PANTHOR-PROBE` line, so
sw_sync and vgem pages are unchanged. Line formats are those of plan #460
(`tools/drm-harness`, not merged when this was written). A page fails when:

- a `FENCE-SOURCE panthor` line lacks `reason=opened`, or a
  `FENCE-SOURCE ... reason=panthor-<x>` line has an `<x>` other than
  `not-present`, `permission-denied`, `no-syncobj`, `group-unusable`,
  `lookup-failed-<kind>`, `open-failed-<kind>` or `setup-failed-<step>`
  (step: `dev-query`, `vm-create`, `bo-create`, `vm-bind`, `mmap`,
  `group-create`);
- a `PANTHOR-PROBE <check> <PASS|FAIL|BLOCKED> <details>` line (checks:
  hold, gpu-release, cpu-release, destroy-status, timeout-hold) is
  malformed, has empty details, an unknown check, or is duplicated (the same
  rules as VERDICT lines); probe lines with no panthor FENCE-SOURCE line also
  fail;
- any PASS (probe line or VERDICT fence-hold/signal/error,
  implicit-hold/override) stands next to `FENCE-SOURCE none reason=panthor-*`
  and no `FENCE-SOURCE panthor reason=opened`: nothing opened, nothing passes;
- a verdict or probe line whose text says `hold limit` (also `hold-limit`,
  `hold_limit`) is PASS, or does not name `4000` (the panthor limit in ms).
  Such a line is a BLOCKED, never a pass.

A real panthor fence is a producer, so the `not a producer` sentence is not
required for it. The checker reads the page only; it does not open the
harness log, so "cross-checked" means the page lines are checked for form and
for consistency with each other.

## v3d producer-run pages

`docs/fences/v3d-producer-run-<board>-YYYY-MM-DD.md` (board `rpi5` or `rpi4`)
is in the default glob. By file name it gets the in-fence rules (as
`panthor-producer-run-*` pages do when named explicitly) and the v3d rules
below; the v3d rules also apply to any in-fence or implicit-sync page that
names a v3d source. Formats are those of `docs/fences/v3d-producer-design.md`
section 6 (`tools/drm-harness`, not merged when this was written). A page
fails when:

- a `FENCE-SOURCE v3d` line lacks `reason=opened`, or a
  `FENCE-SOURCE ... reason=v3d-<x>` line has an `<x>` other than
  `not-tried`, `not-present`, `permission-denied`, `no-syncobj`,
  `lookup-failed-<kind>`, `open-failed-<kind>`, `unknown-gen-<n>`,
  `setup-failed-<get-param|bo-create|bo-offset|mmap|syncobj>`,
  `calibration-failed-<submit|export|timeout|status|too-fast>` or
  `self-test-failed-<hold|release|status>`;
- a `V3D-PROBE <check> <PASS|FAIL|BLOCKED> <details>` line (checks: ident,
  calibrate, hold, cpu-release, progress, runout, stall-status, after-stall)
  is malformed, has empty details, an unknown check or is duplicated; probe
  lines with no v3d FENCE-SOURCE line also fail;
- any PASS stands next to `FENCE-SOURCE none reason=v3d-*` and no
  `FENCE-SOURCE v3d reason=opened`;
- a verdict or probe line whose text says `hold limit` is PASS, or does not
  name `10000` (the v3d limit in ms).

## Readiness-latch pages

`docs/fences/readiness-latch-<board>-YYYY-MM-DD.md` is a run of the drm-harness
scenario F5 `readiness-latch` (readiness timeout against latch timeout on a
held commit). It is part of the default page set. A page fails when:

- (a) it lacks exactly one line at line start of the form
  `VERDICT readiness-latch-<case> <PASS|FAIL|BLOCKED> <reason>` for each case
  `below-latch`, `above-latch` and `above-hold`; a malformed line (unknown
  case, bad status, empty reason) or a duplicate also fails;
- (b) it has no `FENCE-SOURCE` line;
- (c) it lacks the phrase `portability evidence only`;
- (d) the date in the file name does not appear as `observed <date>`;
- (e) a line claims M1, M2 or M3 as reached (same rule as for in-fence pages);
- (f) a PASS verdict appears while a `FENCE-SOURCE` line names a
  harness-controlled source (sw_sync, vgem, pvr-sw or galcore) and no line
  says `not a producer`. kbase-kcpu, panthor and v3d are not in that set.

The other rule sets are unchanged; no panthor or v3d rules run on these pages.

## In-fence screen pages

`docs/fences/in-fence-screen-<board>-YYYY-MM-DD.md` is an in-fence run that
also took KVM stills; the raw directory is `in-fence-screen-<board>-YYYY-MM-DD/`
next to the page. The file name matches the in-fence pattern (board part
`screen-<board>`), so all in-fence rules apply unchanged. These rules come
on top, only for names starting with `in-fence-screen-`. A page fails when:

- (a) it lacks exactly one line starting with `SCREEN-HELD ` and exactly one
  starting with `SCREEN-SIGNALLED `, each in the form
  `SCREEN-<HELD|SIGNALLED> <FRAME-A|FRAME-B|NO-PICTURE|UNKNOWN|NOT-MEASURED> <reason>`
  with a non-empty reason; duplicates or malformed lines fail. Optional
  `SCREEN-F4-<label> <status> <reason>` lines may appear, any number, and are
  only checked for form;
- (b) a `SCREEN-` line contains neither `observed <file-name date>` nor
  `not measured`;
- (c) the page lacks the phrase `harness log` (the picture is judged
  together with the log; a picture alone is not proof);
- (d) it has no reference to a `.jpg` under its raw directory
  (`in-fence-screen-<board>-<date>/<name>.jpg`, link or plain path), unless
  SCREEN-HELD is NO-PICTURE or NOT-MEASURED. The file's existence is not
  checked here (see `check-doc-links.sh`).

Fixtures for the self-test are under `scripts/testdata/check-fence-board-page/`
(`good/`, `bad/`).

Not wired into CI. `sh scripts/check-fence-board-page.test.sh` is the self-test.
