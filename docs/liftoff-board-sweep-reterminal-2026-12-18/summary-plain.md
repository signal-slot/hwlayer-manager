# plain: 852 frames, timeout_ns=1000000000

### classes with liftoff-timeout taken out (plain)

| family | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
|---|---|---|---|---|---|---|---|
| alpha0 | 32 |  |  |  |  | 16 | 48 |
| fill | 7 |  |  |  |  | 9 | 16 |
| fmt | 18 |  |  | 22 | 24 |  | 64 |
| rand | 5 | 20 |  | 6 | 139 | 30 | 200 |
| scale |  | 12 |  |  |  |  | 12 |
| tie | 12 |  |  |  |  |  | 12 |
| zperm | 97 |  |  |  |  | 403 | 500 |
| total | 171 | 32 | 0 | 28 | 163 | 458 | 852 |

### `real` class of the liftoff-timeout frames (plain)

- `advise-more-planes`: 429
- `liftoff-more-planes`: 4
- `not-compared(advise-skipped)`: 25

advise placed minus libliftoff placed on timeout frames: {-4: 1, -3: 2, -2: 1, 1: 28, 2: 31, 3: 36, 4: 38, 5: 42, 6: 103, 7: 49, 8: 77, 9: 25}
comp= on timeout frames: {'absent': 458}; comp= on all frames: {'absent': 852}
frames with 0.9 s <= apply_ns < 1 s: 0
smallest layer count among timeout frames per family: alpha0 9, fill 8, rand 6, zperm 6

### final verdicts per planner (plain)

- advise: `-` 216, `accept` 636
- engine: `-` 216, `accept` 487, `reject:NoPlane{reasons:OUTPUT|IN_USE}` 112, `reject:NoPlane{reasons:OUTPUT|SCALING|TRANSFORM}` 5, `reject:NoPlane{reasons:OUTPUT|SCALING}` 20, `reject:NoPlane{reasons:OUTPUT|TRANSFORM}` 12
- liftoff: `accept` 689, `skipped:unsupported-format` 163
