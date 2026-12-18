### afbc: 3 runs (runner) + 3 --verbose runs

| frame | name | libliftoff verdict / plane (all runner + verbose runs) | planes with a TEST_ONLY line in the verbose logs | `tests:` | Rust advise (runner) | final TEST_ONLY test_ns, runner runs (us) |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | afbc-up-x1 | accept 1/1 0:33 | 33 success | 1 | skipped=buffer-100-not-made | 27.4 - 28.6 |
| 1 | afbc-up-x2 | accept 1/1 0:33 | 33 success | 1 | skipped=buffer-100-not-made | 27.4 - 28.6 |
| 2 | afbc-up-x4 | accept 1/1 0:33 | 33 success | 1 | skipped=buffer-100-not-made | 27.7 - 29.5 |
| 3 | afbc-up-x5 | accept 1/1 0:33 | 33 success | 1 | skipped=buffer-100-not-made | 26.5 - 28.6 |
| 4 | afbc-up-x8 | accept 1/1 0:33 | 33 success | 1 | skipped=buffer-100-not-made | 27.7 - 28.9 |
| 5 | afbc-down-x2 | accept 1/1 0:33 | 33 success | 1 | skipped=buffer-102-not-made | 28.0 - 29.2 |
| 6 | afbc-down-x4 | accept 1/1 0:33 | 33 success | 1 | skipped=buffer-102-not-made | 27.7 - 29.2 |
| 7 | afbc-down-x5 | accept 1/1 0:33 | 33 success | 1 | skipped=buffer-103-not-made | 9.3 - 28.6 |
| 8 | afbc-down-x8 | accept 1/1 0:33 | 33 success | 1 | skipped=buffer-102-not-made | 7.3 - 29.2 |
| 9 | afbc-xr24-up-x4 | accept 1/1 0:33 | 33 success | 1 | skipped=buffer-101-not-made | 7.0 - 28.6 |
| 10 | linear-up-x4 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 7.9 - 30.0 |

### linear: 3 runs (runner) + 3 --verbose runs

| frame | name | libliftoff verdict / plane (all runner + verbose runs) | planes with a TEST_ONLY line in the verbose logs | `tests:` | Rust advise (runner) | final TEST_ONLY test_ns, runner runs (us) |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | afbc-up-x1 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 28.9 - 29.2 |
| 1 | afbc-up-x2 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 28.6 - 29.2 |
| 2 | afbc-up-x4 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 28.9 - 29.2 |
| 3 | afbc-up-x5 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 29.2 - 29.2 |
| 4 | afbc-up-x8 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 28.0 - 29.2 |
| 5 | afbc-down-x2 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 29.2 - 29.5 |
| 6 | afbc-down-x4 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 9.3 - 31.5 |
| 7 | afbc-down-x5 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 7.9 - 9.9 |
| 8 | afbc-down-x8 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 7.3 - 8.2 |
| 9 | afbc-xr24-up-x4 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 7.0 - 7.3 |
| 10 | linear-up-x4 | accept 1/1 0:75 | 75 success | 1 | advise_planes=0:57 | 7.0 - 7.3 |

