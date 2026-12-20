# check-coexistence-page.sh

Structural check of WP5-07 coexistence pages
(`docs/observed/<board>-coexistence-<YYYY-MM-DD>.md`: the compositor owns one
connector while drm-lease-manager leases another to this repository's
harness). POSIX sh plus awk.

    sh scripts/check-coexistence-page.sh PAGE...
    sh scripts/check-coexistence-page.test.sh

One line per missing element, `FAIL <file>: <reason>`; a clean page prints
`ok <file>`. Exit status: 0 all clean, 1 at least one missing element, 2 no
argument or missing file.

## Rules

A page must carry six elements (at most one FAIL line each):

1. **A verdict**: a heading (or a lead line) containing `verdict`.
2. **Both start orders** of the compositor-plus-harness case (`order 1` /
   `order 2`, `first (start ) order`, `second (start ) order`), or a line
   saying an order `not run` / `not executed` / `did not run` alongside
   `order` or `start`.
3. **The two-harness drm-lease-manager result**: a `drm-lease-manager` (or
   `dlm`) mention, a line pairing `harness` or `lease client` with `two ` /
   `both` / `second` / `pair of` (the scenario name `two-planes` on its own
   does not count), and a result word (`verdict`, `pass`, `fail`, `granted`,
   `refused`).
4. **The compositor-as-lease-client case**: `blocked by image`, `blocked by
   the image`, `blocked by hardware` (or a combination), or a `lease client`
   line with a result verb (`ran`, `run`, `tried`, `verdict`, `pass`, `fail`,
   `granted`, `refused`, `completed`).
5. **A `State after` section** (heading matching `state after`, to the next
   heading): it says how the compositor was left or restored (`compositor`,
   `weston`, `slint`, `launcher`, `display client` near `none running`,
   `stopped`, `restor*`, `restart`, `as found`, `as before`, `running`,
   `unchanged`) and records the confirmation over ssh.
6. **Evidence tags**: `observed` followed by a `YYYY-MM-DD` date within a few
   words, `inferred`, and — for every board except `bcm2711-cm4` —
   `read from source` and `not measured`.

Per-board differences, keyed on the board slug (the part of the file name
before `-coexistence-`, or the whole base name without `.md` when the
convention is not followed; the file name itself is not checked):

- `ok3572-c`: the `State after` section must also name the restoration path
  `S49weston` — that board (Buildroot, no systemd) restores Weston through
  `/etc/init.d/S49weston start` — and the ssh confirmation.
- `bcm2711-cm4`: documented difference for the 2026-12-08 page, which is not
  edited to fit. Its compositor (the Slint launcher) was not a service, so
  the section needs a confirmation method (`ssh`, `confirmed`, `fuser`,
  `pidof`, `pgrep`, `debugfs`, `checked`, `verified`) but not the word `ssh`
  (the page says once at the top that the whole record was measured over
  ssh); and it carries the `observed <date>` and `inferred` tags only — the
  four-tag vocabulary was not yet in use when it was written.

## Limits

- Keyword and layout matching only; it does not judge whether the content is
  true or complete (whether a lease was really granted, whether the restore
  really happened, are not checked).
- Headings inside fenced code blocks are ignored; content keywords are
  matched everywhere, fences included.
- A board not in the difference table above gets the generic rules; add a
  case to the `case $board` statement in the script (and a row here) when a
  new board's page needs a difference.
- Not part of `check-all.sh` or CI; `scripts/run-script-tests.sh` picks the
  test up by discovery.

## Fixtures

`scripts/check-coexistence-page-fixtures/` holds synthetic pages (no farm
identifiers), named `<board>-<case>-coexistence-2026-01-02.md`; the two
board-difference fixtures carry their case after the date
(`<board>-coexistence-2026-01-02-<case>.md`) so the board slug in the name
stays the board. They live outside `docs/` so `check-doc-links` does not see
them. The test also runs the checker on the real
`docs/observed/bcm2711-cm4-coexistence-2026-12-08.md` (skipped if the page
is ever moved).

Lessee-compositor fixtures (no checker change was needed):
`ok3572-c-coexistence-2026-01-02-leaseclient.md` (compositor ran as a lessee,
both start orders marked `not run`, two-harness result cited from an earlier
page; passes), `...-leaseclient-bad-restore.md` (no `S49weston`, no ssh
confirmation; fails on both) and `...-blocked.md` (lessee run `blocked by the
image`, marked not run; passes).
