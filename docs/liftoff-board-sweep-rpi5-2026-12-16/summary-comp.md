# comp: 848 frames, timeout_ns=50000000

### classes with liftoff-timeout taken out (comp)

| family | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
|---|---|---|---|---|---|---|---|
| alpha0 | 23 |  |  |  |  | 22 | 45 |
| fill | 3 |  |  |  |  | 12 | 15 |
| fmt | 18 |  |  | 30 | 16 |  | 64 |
| rand | 3 | 9 |  | 3 | 97 | 88 | 200 |
| scale |  | 11 |  |  |  | 1 | 12 |
| tie | 6 |  |  |  |  | 6 | 12 |
| zperm | 10 |  |  |  |  | 490 | 500 |
| total | 63 | 20 | 0 | 33 | 113 | 619 | 848 |

### `real` class of the liftoff-timeout frames (comp)

- `advise-more-planes`: 532
- `liftoff-more-planes`: 15
- `not-compared(advise-skipped)`: 67
- `same-split`: 5

advise placed minus libliftoff placed on timeout frames: {-10: 1, -8: 2, -7: 1, -6: 1, -5: 1, -4: 2, -3: 4, -2: 1, -1: 2, 0: 5, 1: 532}
comp= on timeout frames: {'83': 619}; comp= on all frames: {'-': 229, '83': 619}
frames with 45 ms <= apply_ns < 50 ms: 1
smallest layer count among timeout frames per family: alpha0 5, fill 4, rand 3, scale 2, tie 3, zperm 3

### final verdicts per planner (comp)

- advise: `-` 213, `accept` 635
- engine: `-` 213, `accept` 595, `reject:NoPlane{reasons:SCALING|TRANSFORM}` 2, `reject:NoPlane{reasons:SCALING}` 25, `reject:NoPlane{reasons:TRANSFORM}` 13
- liftoff: `accept` 735, `skipped:unsupported-format` 113
