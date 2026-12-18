# comp: 852 frames, timeout_ns=1000000000

### classes with liftoff-timeout taken out (comp)

| family | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
|---|---|---|---|---|---|---|---|
| alpha0 | 28 | 2 |  |  |  | 18 | 48 |
| fill | 5 | 2 |  |  |  | 9 | 16 |
| fmt | 18 |  |  | 22 | 24 |  | 64 |
| rand | 5 | 14 |  | 4 | 139 | 38 | 200 |
| scale |  | 12 |  |  |  |  | 12 |
| tie | 10 |  |  |  |  | 2 | 12 |
| zperm | 45 | 54 |  |  |  | 401 | 500 |
| total | 111 | 84 | 0 | 26 | 163 | 468 | 852 |

### `real` class of the liftoff-timeout frames (comp)

- `advise-more-planes`: 376
- `liftoff-more-planes`: 63
- `not-compared(advise-skipped)`: 27
- `same-split`: 2

advise placed minus libliftoff placed on timeout frames: {-8: 1, -4: 4, -3: 2, -2: 30, -1: 26, 0: 2, 1: 376}
comp= on timeout frames: {'91': 468}; comp= on all frames: {'-': 384, '91': 468}
frames with 0.9 s <= apply_ns < 1 s: 29
smallest layer count among timeout frames per family: alpha0 7, fill 6, rand 5, tie 4, zperm 4

### final verdicts per planner (comp)

- advise: `-` 216, `accept` 636
- engine: `-` 216, `accept` 487, `reject:NoPlane{reasons:OUTPUT|IN_USE}` 112, `reject:NoPlane{reasons:OUTPUT|SCALING|TRANSFORM}` 5, `reject:NoPlane{reasons:OUTPUT|SCALING}` 20, `reject:NoPlane{reasons:OUTPUT|TRANSFORM}` 12
- liftoff: `accept` 689, `skipped:unsupported-format` 163
