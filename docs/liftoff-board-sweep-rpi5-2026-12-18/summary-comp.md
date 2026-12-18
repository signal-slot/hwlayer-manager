# comp: 848 frames, timeout_ns=1000000000

### classes with liftoff-timeout taken out (comp)

| family | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
|---|---|---|---|---|---|---|---|
| alpha0 | 31 |  |  |  |  | 14 | 45 |
| fill | 8 |  |  |  |  | 7 | 15 |
| fmt | 18 |  |  | 30 | 16 |  | 64 |
| rand | 4 | 15 |  | 12 | 97 | 72 | 200 |
| scale |  | 12 |  |  |  |  | 12 |
| tie | 10 |  |  |  |  | 2 | 12 |
| zperm | 119 |  |  |  |  | 381 | 500 |
| total | 190 | 27 | 0 | 42 | 113 | 476 | 848 |

### `real` class of the liftoff-timeout frames (comp)

- `advise-more-planes`: 405
- `liftoff-more-planes`: 11
- `not-compared(advise-skipped)`: 58
- `same-split`: 2

advise placed minus libliftoff placed on timeout frames: {-10: 1, -8: 2, -7: 1, -6: 1, -5: 1, -4: 2, -3: 1, -2: 1, -1: 1, 0: 2, 1: 405}
comp= on timeout frames: {'83': 476}; comp= on all frames: {'-': 372, '83': 476}
frames with 0.9 s <= apply_ns < 1 s: 1
smallest layer count among timeout frames per family: alpha0 8, fill 7, rand 4, tie 4, zperm 4

### final verdicts per planner (comp)

- advise: `-` 213, `accept` 635
- engine: `-` 213, `accept` 595, `reject:NoPlane{reasons:SCALING|TRANSFORM}` 2, `reject:NoPlane{reasons:SCALING}` 25, `reject:NoPlane{reasons:TRANSFORM}` 13
- liftoff: `accept` 735, `skipped:unsupported-format` 113
