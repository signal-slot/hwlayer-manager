# plain: 848 frames, timeout_ns=1000000000

### classes with liftoff-timeout taken out (plain)

| family | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
|---|---|---|---|---|---|---|---|
| alpha0 | 33 |  |  |  |  | 12 | 45 |
| fill | 8 |  |  |  |  | 7 | 15 |
| fmt | 18 |  |  | 30 | 16 |  | 64 |
| rand | 5 | 19 |  | 23 | 97 | 56 | 200 |
| scale |  | 12 |  |  |  |  | 12 |
| tie | 12 |  |  |  |  |  | 12 |
| zperm | 126 |  |  |  |  | 374 | 500 |
| total | 202 | 31 | 0 | 53 | 113 | 449 | 848 |

### `real` class of the liftoff-timeout frames (plain)

- `advise-more-planes`: 395
- `liftoff-more-planes`: 7
- `not-compared(advise-skipped)`: 47

advise placed minus libliftoff placed on timeout frames: {-6: 1, -5: 3, -4: 1, -3: 2, 1: 33, 2: 37, 3: 41, 4: 45, 5: 49, 6: 53, 7: 54, 8: 26, 9: 28, 10: 29}
comp= on timeout frames: {'absent': 449}; comp= on all frames: {'absent': 848}
frames with 0.9 s <= apply_ns < 1 s: 0
smallest layer count among timeout frames per family: alpha0 10, fill 9, rand 6, zperm 6

### final verdicts per planner (plain)

- advise: `-` 213, `accept` 635
- engine: `-` 213, `accept` 595, `reject:NoPlane{reasons:SCALING|TRANSFORM}` 2, `reject:NoPlane{reasons:SCALING}` 25, `reject:NoPlane{reasons:TRANSFORM}` 13
- liftoff: `accept` 735, `skipped:unsupported-format` 113
