# board-regression-am62p

Inputs of the AM62P R5F host self-test in `scripts/board-regression.test.sh`.
They come from the committed run of 2026-11-30 (`docs/m3-am62p-report.md`).
**The self-test is a host self-test, not a hardware result.** It judges
committed files again and runs nothing on a board.

- `console-2026-11-30.txt`: the raw remoteproc trace buffer (`trace0`) of the
  second run, copied from the "Console (trace buffer)" block of the report.
  The self-test checks that it still equals that block.
- `colours-2026-11-30`: the colours file of `board-regression.sh judge --path
  am62p-r5f`. It has the measured red, green, blue and black of the report's
  reference photographs, tolerance 60, and `skip below the rectangle`. The
  photographs end at the panel's lower edge and are stretched about a third
  in height (report, "Framing"), so that region of `am62p-scenes.py expect`
  is outside the picture.
- `corners-2026-11-30`: panel corners (TL, TR, BR, BL, fractions of the
  upright picture) for `--corners`. **They were fitted on the committed
  photographs by this self-test's author**, from the edges of the red
  rectangle in scenes 2 and 4. They were not read in the 2026-11-30 session,
  which used hand-written EXPECTs in photograph coordinates
  (`docs/m3-am62p/expect-N.json`). The bottom corners lie below the picture,
  because the panel's lower quarter is not in it.

The photographs are not copied: the self-test reads
`docs/m3-am62p/sceneN.jpg` in place (with `--rotation 0`: the camera's tool
server had already turned and perspective-corrected them).
