# plain: 848 frames, timeout_ns=50000000

### classes with liftoff-timeout taken out (plain)

| family | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
|---|---|---|---|---|---|---|---|
| alpha0 | 27 |  |  |  |  | 18 | 45 |
| fill | 5 |  |  |  |  | 10 | 15 |
| fmt | 18 |  |  | 30 | 16 |  | 64 |
| rand | 4 | 16 |  | 15 | 97 | 68 | 200 |
| scale |  | 12 |  |  |  |  | 12 |
| tie | 12 |  |  |  |  |  | 12 |
| zperm | 74 |  |  |  |  | 426 | 500 |
| total | 140 | 28 | 0 | 45 | 113 | 522 | 848 |

### `real` class of the liftoff-timeout frames (plain)

- `advise-more-planes`: 457
- `liftoff-more-planes`: 10
- `not-compared(advise-skipped)`: 55

advise placed minus libliftoff placed on timeout frames: {-4: 3, -3: 4, -2: 2, -1: 1, 1: 26, 2: 29, 3: 33, 4: 37, 5: 42, 6: 44, 7: 49, 8: 53, 9: 57, 10: 58, 11: 29}
comp= on timeout frames: {'absent': 522}; comp= on all frames: {'absent': 848}
frames with 45 ms <= apply_ns < 50 ms: 1
smallest layer count among timeout frames per family: alpha0 7, fill 6, rand 5, zperm 5

### final verdicts per planner (plain)

- advise: `-` 213, `accept` 635
- engine: `-` 213, `accept` 595, `reject:NoPlane{reasons:SCALING|TRANSFORM}` 2, `reject:NoPlane{reasons:SCALING}` 25, `reject:NoPlane{reasons:TRANSFORM}` 13
- liftoff: `accept` 735, `skipped:unsupported-format` 113
