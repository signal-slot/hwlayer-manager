# am62p-host-reference

Produces the host SCENE/RESULT reference (`host.txt`) that
`am62p-console-compare.py BOARD.txt HOST.txt` compares the board trace with.

    sh scripts/am62p-host-reference.sh host.txt           # write to a file
    sh scripts/am62p-host-reference.sh                    # write to stdout
    sh scripts/am62p-host-reference.sh --from LOG [OUT]   # filter a saved log

It runs `cargo test -p composition-twoplane board_scenes -- --nocapture`
(about 5 s once built) and keeps exactly the lines that start with `SCENE ` or
`RESULT `, in order. `PANEL` and other lines are dropped. It exits 1 if the
cargo test fails, if fewer than 8 SCENE lines appear, or if no RESULT line
appears; 2 on bad usage. With `--from`, cargo is not run and LOG is filtered
instead.

Test: `sh scripts/am62p-host-reference.test.sh` (prints `PASS`). It checks 8
SCENE lines and `RESULT PASS`, file and stdout modes, the compare of the output
against itself, and the failure cases through `--from`.

Host only; no board access. Not wired into check-all.sh or CI.
