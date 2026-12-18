## Summary of 20 file(s), 848 frames

Times: not measured (summary mode prints no times).

### Agreement classes per family

| family | advise-more-planes | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|---|---|
| alpha0 | 14 | 0 | 0 | 0 | 31 | 45 |
| fill | 7 | 0 | 0 | 0 | 8 | 15 |
| fmt | 0 | 0 | 30 | 16 | 18 | 64 |
| rand | 1 | 26 | 70 | 97 | 6 | 200 |
| scale | 0 | 12 | 0 | 0 | 0 | 12 |
| tie | 2 | 0 | 0 | 0 | 10 | 12 |
| zperm | 381 | 0 | 0 | 0 | 119 | 500 |
| total | 405 | 38 | 100 | 113 | 192 | 848 |

### Agreement classes per file

| file | advise-more-planes | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|---|---|
| result.txt | 14 | 0 | 0 | 0 | 31 | 45 |
| result.txt | 7 | 0 | 0 | 0 | 8 | 15 |
| result.txt | 0 | 0 | 30 | 16 | 18 | 64 |
| result.txt | 0 | 1 | 6 | 5 | 1 | 13 |
| result.txt | 1 | 1 | 3 | 9 | 0 | 14 |
| result.txt | 0 | 1 | 5 | 8 | 0 | 14 |
| result.txt | 0 | 2 | 7 | 7 | 0 | 16 |
| result.txt | 0 | 1 | 10 | 5 | 1 | 17 |
| result.txt | 0 | 4 | 4 | 7 | 1 | 16 |
| result.txt | 0 | 2 | 9 | 7 | 0 | 18 |
| result.txt | 0 | 3 | 4 | 8 | 1 | 16 |
| result.txt | 0 | 6 | 4 | 10 | 1 | 21 |
| result.txt | 0 | 3 | 5 | 8 | 0 | 16 |
| result.txt | 0 | 1 | 5 | 5 | 0 | 11 |
| result.txt | 0 | 0 | 5 | 8 | 1 | 14 |
| result.txt | 0 | 1 | 3 | 10 | 0 | 14 |
| result.txt | 0 | 12 | 0 | 0 | 0 | 12 |
| result.txt | 2 | 0 | 0 | 0 | 10 | 12 |
| result.txt | 188 | 0 | 0 | 0 | 62 | 250 |
| result.txt | 193 | 0 | 0 | 0 | 57 | 250 |
| combined total | 405 | 38 | 100 | 113 | 192 | 848 |

### Kernel refusals of each planner's final request, per family

| planner | refusal | family | frames |
|---|---|---|---|
| engine plan/validate | NoPlane{layer:0;reasons:SCALING\|TRANSFORM} | rand | 2 |
| engine plan/validate | NoPlane{layer:0;reasons:SCALING} | rand | 3 |
| engine plan/validate | NoPlane{layer:0;reasons:SCALING} | scale | 6 |
| engine plan/validate | NoPlane{layer:0;reasons:TRANSFORM} | rand | 3 |
| engine plan/validate | NoPlane{layer:11;reasons:TRANSFORM} | rand | 1 |
| engine plan/validate | NoPlane{layer:1;reasons:SCALING} | rand | 2 |
| engine plan/validate | NoPlane{layer:1;reasons:SCALING} | scale | 6 |
| engine plan/validate | NoPlane{layer:1;reasons:TRANSFORM} | rand | 4 |
| engine plan/validate | NoPlane{layer:2;reasons:SCALING} | rand | 2 |
| engine plan/validate | NoPlane{layer:2;reasons:TRANSFORM} | rand | 2 |
| engine plan/validate | NoPlane{layer:3;reasons:SCALING} | rand | 2 |
| engine plan/validate | NoPlane{layer:3;reasons:TRANSFORM} | rand | 2 |
| engine plan/validate | NoPlane{layer:4;reasons:SCALING} | rand | 3 |
| engine plan/validate | NoPlane{layer:5;reasons:SCALING} | rand | 1 |
| engine plan/validate | NoPlane{layer:7;reasons:TRANSFORM} | rand | 1 |
| total | - | - | 40 |

