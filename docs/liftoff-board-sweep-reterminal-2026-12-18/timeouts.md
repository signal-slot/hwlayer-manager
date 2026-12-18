## plain

### plain: 1 s bound, liftoff-timeout separated (apply_ns >= timeout_ns), other frames by `real` class

| family | frames | liftoff-timeout | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 48 | 16 | 0 | 0 | 0 | 32 |
| fill | 16 | 9 | 0 | 0 | 0 | 7 |
| fmt | 64 | 0 | 0 | 22 | 24 | 18 |
| rand | 200 | 30 | 20 | 6 | 139 | 5 |
| scale | 12 | 0 | 12 | 0 | 0 | 0 |
| tie | 12 | 0 | 0 | 0 | 0 | 12 |
| zperm | 500 | 403 | 0 | 0 | 0 | 97 |
| total | 852 | 458 | 32 | 28 | 163 | 171 |

plain: final-request verdicts that are reject, per planner:
  engine: static (plan= reject): 149

plain: timeout_ns=1000000000; frames at the bound 458, largest apply 1000.29 ms; slowest frame below the bound 784.85 ms
plain: advise-more-planes frames: {'advise-more-planes at the bound': 429}
plain: frames at the bound per layer count: 1 layers 0/46, 2 layers 0/57, 3 layers 0/32, 4 layers 0/56, 5 layers 0/31, 6 layers 13/36, 7 layers 16/35, 8 layers 33/41, 9 layers 37/40, 10 layers 41/46, 11 layers 44/55, 12 layers 46/54, 13 layers 49/59, 14 layers 57/79, 15 layers 57/81, 16 layers 65/104

### plain: per frame, 2026-12-16 page (50 ms bound) -> this page (1 s bound)

| class at 50 ms | class at 1 s | frames |
|---|---|---|
| liftoff-more-planes | liftoff-more-planes | 26 |
| liftoff-timeout | liftoff-more-planes | 6 |
| liftoff-timeout | liftoff-timeout | 458 |
| liftoff-timeout | not-compared(advise-skipped) | 2 |
| liftoff-timeout | same-split | 48 |
| not-compared(advise-skipped) | not-compared(advise-skipped) | 26 |
| not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | 163 |
| same-split | same-split | 123 |
| total | | 852 |

### plain: per family, reTerminal (this page) against Pi 4 2026-12-16, both at the 1 s bound

| family | class | reTerminal | Pi 4 |
|---|---|---|---|
| alpha0 | liftoff-timeout | 16 | 16 |
| alpha0 | same-split | 32 | 32 |
| fill | liftoff-timeout | 9 | 9 |
| fill | same-split | 7 | 7 |
| fmt | not-compared(advise-skipped) | 22 | 22 |
| fmt | not-compared(liftoff-skipped) | 24 | 24 |
| fmt | same-split | 18 | 18 |
| rand | liftoff-more-planes | 20 | 15 |
| rand | liftoff-timeout | 30 | 27 |
| rand | not-compared(advise-skipped) | 6 | 14 |
| rand | not-compared(liftoff-skipped) | 139 | 138 |
| rand | same-split | 5 | 6 |
| scale | liftoff-more-planes | 12 | 12 |
| tie | same-split | 12 | 12 |
| zperm | liftoff-timeout | 403 | 403 |
| zperm | same-split | 97 | 97 |
| total | liftoff-more-planes | 32 | 27 |
| total | liftoff-timeout | 458 | 455 |
| total | not-compared(advise-skipped) | 28 | 36 |
| total | not-compared(liftoff-skipped) | 163 | 162 |
| total | same-split | 171 | 172 |

## comp

### comp: 1 s bound, liftoff-timeout separated (apply_ns >= timeout_ns), other frames by `real` class

| family | frames | liftoff-timeout | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 48 | 18 | 2 | 0 | 0 | 28 |
| fill | 16 | 9 | 2 | 0 | 0 | 5 |
| fmt | 64 | 0 | 0 | 22 | 24 | 18 |
| rand | 200 | 38 | 14 | 4 | 139 | 5 |
| scale | 12 | 0 | 12 | 0 | 0 | 0 |
| tie | 12 | 2 | 0 | 0 | 0 | 10 |
| zperm | 500 | 401 | 54 | 0 | 0 | 45 |
| total | 852 | 468 | 84 | 26 | 163 | 111 |

comp: final-request verdicts that are reject, per planner:
  engine: static (plan= reject): 149

comp: timeout_ns=1000000000; frames at the bound 468, largest apply 1000.45 ms; slowest frame below the bound 928.87 ms
comp: advise-more-planes frames: {'advise-more-planes at the bound': 376}
comp: frames at the bound per layer count: 1 layers 0/46, 2 layers 0/57, 3 layers 0/32, 4 layers 23/56, 5 layers 11/31, 6 layers 29/36, 7 layers 32/35, 8 layers 35/41, 9 layers 37/40, 10 layers 41/46, 11 layers 44/55, 12 layers 46/54, 13 layers 49/59, 14 layers 57/79, 15 layers 30/81, 16 layers 34/104

### comp: per frame, 2026-12-16 page (50 ms bound) -> this page (1 s bound)

| class at 50 ms | class at 1 s | frames |
|---|---|---|
| liftoff-more-planes | liftoff-more-planes | 17 |
| liftoff-timeout | liftoff-more-planes | 67 |
| liftoff-timeout | liftoff-timeout | 468 |
| liftoff-timeout | not-compared(advise-skipped) | 1 |
| liftoff-timeout | same-split | 58 |
| not-compared(advise-skipped) | not-compared(advise-skipped) | 25 |
| not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | 163 |
| same-split | same-split | 53 |
| total | | 852 |

### comp: per family, reTerminal (this page) against Pi 4 2026-12-16, both at the 1 s bound

| family | class | reTerminal | Pi 4 |
|---|---|---|---|
| alpha0 | liftoff-more-planes | 2 | 0 |
| alpha0 | liftoff-timeout | 18 | 18 |
| alpha0 | same-split | 28 | 30 |
| fill | liftoff-more-planes | 2 | 0 |
| fill | liftoff-timeout | 9 | 9 |
| fill | same-split | 5 | 7 |
| fmt | not-compared(advise-skipped) | 22 | 22 |
| fmt | not-compared(liftoff-skipped) | 24 | 24 |
| fmt | same-split | 18 | 18 |
| rand | liftoff-more-planes | 14 | 13 |
| rand | liftoff-timeout | 38 | 38 |
| rand | not-compared(advise-skipped) | 4 | 6 |
| rand | not-compared(liftoff-skipped) | 139 | 138 |
| rand | same-split | 5 | 5 |
| scale | liftoff-more-planes | 12 | 12 |
| tie | liftoff-timeout | 2 | 2 |
| tie | same-split | 10 | 10 |
| zperm | liftoff-more-planes | 54 | 0 |
| zperm | liftoff-timeout | 401 | 401 |
| zperm | same-split | 45 | 99 |
| total | liftoff-more-planes | 84 | 25 |
| total | liftoff-timeout | 468 | 468 |
| total | not-compared(advise-skipped) | 26 | 28 |
| total | not-compared(liftoff-skipped) | 163 | 162 |
| total | same-split | 111 | 169 |

