# dmesg-ltdc-diff

Host script for Q-08 of `docs/stm32mp257-open-questions.md`: did the A5 modeset
hold show an LTDC underrun or transfer error? It diffs two `dmesg` reads taken
before and after A5 and counts the new LTDC warning lines. Python 3, standard
library only. It reads files only; it never touches a board.

```
python3 -I scripts/dmesg-ltdc-diff.py [--list] BEFORE AFTER
sh scripts/dmesg-ltdc-diff.test.sh
```

Output:

```
ALIGN overlap=N wrapped=yes|no
LTDC transfer_error=N fifo_rotation=N fifo_underrun=N other_drm_warn=N new_lines=N
NEW <redacted line>        (only with --list)
VERDICT none|seen
```

* The three kinds are the `drm_warn` lines of `ltdc_plane_update`
  (`docs/stm32mp257-ltdc-underrun-source.md`, read from source):
  `ltdc transfer error: N`, `ltdc fifo rotation error`,
  `ltdc fifo underrun: please verify display mode`.
* `other_drm_warn` counts other new `[drm]` lines; it is informational and does
  not make the verdict `seen`.
* `VERDICT seen` means at least one of the three messages is new.
* New lines: the longest suffix of BEFORE that is a prefix of AFTER is the
  overlap; the rest is new. If the ring buffer wrapped and dropped the head of
  BEFORE, `wrapped=yes`. If nothing overlaps, all of AFTER counts as new
  (`overlap=0`), and lines lost between the reads cannot be seen.
* CRLF line ends and the `<N>` prefix are ignored. Kernel timestamps are
  compared when every line of both files has one, otherwise ignored.
* `--list` prints the new lines after `redact-board-log.sh` (IP, MAC, serial,
  host, tty). Without it no line text is printed. You can also pipe your own
  output through `scripts/redact-board-log.sh`.

## Limit

**A `none` verdict cannot exclude an underrun.** The IRQ handlers only count;
the message is printed from a plane update, so an underrun with no later plane
update leaves no line (source page, section 2). `none` means no message was
printed in the window, nothing more. A `seen` is a dmesg fact for the window,
not a count of underruns. The result is portability evidence only, never M1,
M2 or M3.
