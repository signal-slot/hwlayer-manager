### plain: liftoff-timeout separated (apply_ns >= timeout_ns), other frames by `real` class

| family | frames | liftoff-timeout | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 48 | 22 | 0 | 0 | 0 | 26 |
| fill | 16 | 12 | 0 | 0 | 0 | 4 |
| fmt | 64 | 0 | 0 | 22 | 24 | 18 |
| rand | 200 | 38 | 14 | 4 | 139 | 5 |
| scale | 12 | 0 | 12 | 0 | 0 | 0 |
| tie | 12 | 0 | 0 | 0 | 0 | 12 |
| zperm | 500 | 442 | 0 | 0 | 0 | 58 |
| total | 852 | 514 | 26 | 26 | 163 | 123 |

plain: final-request verdicts that are reject, per planner:
  engine: static (plan= reject): 149

### comp: liftoff-timeout separated (apply_ns >= timeout_ns), other frames by `real` class

| family | frames | liftoff-timeout | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 48 | 28 | 0 | 0 | 0 | 20 |
| fill | 16 | 14 | 0 | 0 | 0 | 2 |
| fmt | 64 | 0 | 0 | 22 | 24 | 18 |
| rand | 200 | 48 | 5 | 3 | 139 | 5 |
| scale | 12 | 0 | 12 | 0 | 0 | 0 |
| tie | 12 | 8 | 0 | 0 | 0 | 4 |
| zperm | 500 | 496 | 0 | 0 | 0 | 4 |
| total | 852 | 594 | 17 | 25 | 163 | 53 |

comp: final-request verdicts that are reject, per planner:
  engine: static (plan= reject): 149

