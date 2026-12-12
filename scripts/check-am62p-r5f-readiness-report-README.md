# check-am62p-r5f-readiness-report

`sh scripts/check-am62p-r5f-readiness-report.sh docs/fences/am62p-r5f-readiness-<date>.md`
checks the content the AM62P R5F readiness fences page must have. It prints
`ok`, or one `fail: <reason>` line per problem. Exit 0 ok, 1 fail, 2 usage
(no or several arguments, an option, an unreadable file). POSIX sh and awk.

Checks:

- the file name date is a valid `YYYY-MM-DD` (calendar and leap years);
- at least three lines starting `RESULT` inside code blocks (three runs);
- the cases `ready`, `failed` and `timeout` each appear as a word in a line
  starting `SCENE` inside a code block;
- every line with a figure in cycles or ns (`1200 cycles`, `80ns`,
  `cycles=1200`) carries `observed <file name date>`. A figure line inside a
  code block is also covered when the line before the opening fence, or the
  fence line, carries that tag;
- a paragraph (or list item) with `not measured` names each of DMA-done
  interrupts, display and M3;
- no line claims a milestone reached (`M3 reached`, `M3 passed`, `milestone
  met`; the rule of `check-fence-board-page.sh`). Say "toward M3", not "M3
  reached";
- the last non-blank line (closing code fences ignored) is `TORIZON UP`.

`check-am62p-r5f-readiness-report.test.sh` runs the good fixture and one
fixture per failure from `testdata/check-am62p-r5f-readiness-report/`. Each
fixture directory holds one page named `am62p-r5f-readiness-<date>.md`.
The fixtures are made-up text, not board results.
