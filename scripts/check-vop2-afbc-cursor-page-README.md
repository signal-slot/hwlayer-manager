# check-vop2-afbc-cursor-page.sh

Checks dated VOP2 AFBC/cursor session pages
`docs/rk3588-vop2-afbc-cursor-<YYYY-MM-DD>.md` and
`docs/rk3572-vop2-afbc-cursor-<YYYY-MM-DD>.md` and their raw directories.

```
sh scripts/check-vop2-afbc-cursor-page.sh [PAGE...]
sh scripts/check-vop2-afbc-cursor-page.test.sh   # self-test
```

With no argument it checks every matching page under `docs/` and passes when
there are none yet. Output is one `CHECK <rule> <page>: ok|FAIL <detail>` line
per rule, then `VERDICT PASS|FAIL`. Exit 0 pass, 1 fail, 2 usage or
unreadable file. POSIX sh, grep, sed, awk.

## Rules

- `name`: file name matches the pattern above.
- `raw-dir`: `docs/<page name without .md>/` exists, or the page carries the
  note, under its title, that its raw files were removed from the repository
  (`> Note, YYYY-MM-DD: the raw logs, captures and pictures ... were removed
  from the repository`; the raw directories of the pages up to 2026-12-21 were
  removed then and stay in the git history). With that note the `dmesg` rule
  does not apply.
- `images-exist`: every `](path.jpg|png)` link (relative to the page) exists.
- `image-logs`: each linked image lives in the raw directory and has, by
  naming convention, a camera-check output containing a `VERDICT: ` line and
  at least one tool log next to it. A picture never stands alone. Logs are
  named after the run (step), while a judged still may carry a shot suffix
  (`NAME-2.jpg`, `NAME-1.jpg`, `NAME-before.jpg`, `NAME-after-1-stale.jpg`)
  and a run's log may carry its own suffix (`NAME-commit.txt`,
  `NAME-commit-camera-check.txt`), so a file matches on the *step base*: the
  image stem with trailing shot tokens (a number, `before`, `after`, `stale`)
  stripped, the camera-check or tool log base equal to it or starting with it
  plus a dash. When a step has no tool log of its own (several stills of one
  state judged in a single output, e.g. `weston-camera-check.txt`), the
  camera-check output must name the picture itself (`--- NAME.jpg`).
- `row-tags`: every table row, except each table's header and separator,
  carries `observed`, `read from source`, `inferred` or `not measured`
  (case-insensitive; fenced code ignored).
- `sections`: headings `Board state afterwards`, `Not measured, with
  reasons`, `Rows for platform-capabilities`. A heading may carry a section
  number (`## 7. Board state afterwards`) or text after the name
  (`## Rows for platform-capabilities (RK3572)`).
- `dmesg`: the raw directory keeps the kernel log around the session: a file
  with `dmesg` and `before` in its name and one with `dmesg` and `after` or
  `new` (the session's own captures). A directory with no such named file
  keeps the per-run captures instead: any `*dmesg*` file (each
  `*-dmesg.txt` records the log's line count before the run, its last line
  and every new line after it).
- `no-secrets`: the page and raw directory pass
  `scripts/check-no-board-secrets.sh`.

Not wired into CI or `check-all.sh`; a later item may do so.
