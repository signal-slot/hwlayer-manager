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
- `raw-dir`: `docs/<page name without .md>/` exists.
- `images-exist`: every `](path.jpg|png)` link (relative to the page) exists.
- `image-logs`: each linked image lives in the raw directory and has, by
  naming convention, `<step>-camera-check.txt` containing a `VERDICT: ` line
  (camera-check output) and at least one tool log `<step>-*.txt` (other than
  the camera-check file) next to `<step>.jpg`. A picture never stands alone.
- `row-tags`: every table row, except each table's header and separator,
  carries `observed`, `read from source`, `inferred` or `not measured`
  (case-insensitive; fenced code ignored).
- `sections`: headings `Board state afterwards`, `Not measured, with
  reasons`, `Rows for platform-capabilities`.
- `dmesg`: the raw directory has a file with `dmesg` and `before` in its
  name and one with `dmesg` and `after`.
- `no-secrets`: the page and raw directory pass
  `scripts/check-no-board-secrets.sh`.

Not wired into CI or `check-all.sh`; a later item may do so.
