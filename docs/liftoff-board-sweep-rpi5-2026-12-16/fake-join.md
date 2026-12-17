fake structural totals: both-accept 396, both-reject 63, liftoff-only 58, not-compared(timeout:liftoff) 331
fake full totals: both-accept 406, both-reject 143, not-compared(timeout:liftoff) 299

### plain against fake structural

| board (plain) \ fake structural | `both-accept` | `both-reject` | `liftoff-only` | `not-compared(timeout:liftoff)` | total |
|---|---|---|---|---|---|
| `liftoff-more-planes` | 5 |  | 23 |  | 28 |
| `liftoff-timeout` | 192 | 61 | 13 | 256 | 522 |
| `not-compared(advise-skipped)` | 39 |  | 6 |  | 45 |
| `not-compared(liftoff-skipped)` | 20 | 2 | 16 | 75 | 113 |
| `same-split` | 140 |  |  |  | 140 |
| total | 396 | 63 | 58 | 331 | 848 |

### plain against fake full

| board (plain) \ fake full | `both-accept` | `both-reject` | `liftoff-only` | `not-compared(timeout:liftoff)` | total |
|---|---|---|---|---|---|
| `liftoff-more-planes` | 5 | 23 |  |  | 28 |
| `liftoff-timeout` | 202 | 84 |  | 236 | 522 |
| `not-compared(advise-skipped)` | 39 | 6 |  |  | 45 |
| `not-compared(liftoff-skipped)` | 20 | 30 |  | 63 | 113 |
| `same-split` | 140 |  |  |  | 140 |
| total | 406 | 143 | 0 | 299 | 848 |

### comp against fake structural

| board (comp) \ fake structural | `both-accept` | `both-reject` | `liftoff-only` | `not-compared(timeout:liftoff)` | total |
|---|---|---|---|---|---|
| `liftoff-more-planes` | 2 |  | 18 |  | 20 |
| `liftoff-timeout` | 278 | 61 | 24 | 256 | 619 |
| `not-compared(advise-skipped)` | 33 |  |  |  | 33 |
| `not-compared(liftoff-skipped)` | 20 | 2 | 16 | 75 | 113 |
| `same-split` | 63 |  |  |  | 63 |
| total | 396 | 63 | 58 | 331 | 848 |

### comp against fake full

| board (comp) \ fake full | `both-accept` | `both-reject` | `liftoff-only` | `not-compared(timeout:liftoff)` | total |
|---|---|---|---|---|---|
| `liftoff-more-planes` | 2 | 18 |  |  | 20 |
| `liftoff-timeout` | 288 | 95 |  | 236 | 619 |
| `not-compared(advise-skipped)` | 33 |  |  |  | 33 |
| `not-compared(liftoff-skipped)` | 20 | 30 |  | 63 | 113 |
| `same-split` | 63 |  |  |  | 63 |
| total | 406 | 143 | 0 | 299 | 848 |
