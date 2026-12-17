# Board class against fake-model prediction

Predicted class: fake model setting `structural` (host). Board class: `real` agreement class (Rust `advise` against libliftoff). Joined by frame name; 848 board frames, 848 with a prediction. No hardware claim is made by this output.

## Family `alpha0`

| predicted \ board | advise-more-planes | same-split | total |
|---|---|---|---|
| both-accept | 20 | 23 | 43 |
| both-reject | 1 | 0 | 1 |
| not-compared(timeout:liftoff) | 1 | 0 | 1 |

## Family `fill`

| predicted \ board | advise-more-planes | same-split | total |
|---|---|---|---|
| both-accept | 10 | 3 | 13 |
| both-reject | 2 | 0 | 2 |

## Family `fmt`

| predicted \ board | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|
| both-accept | 30 | 16 | 18 | 64 |

## Family `rand`

| predicted \ board | advise-more-planes | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|---|---|
| both-accept | 2 | 2 | 12 | 4 | 6 | 26 |
| both-reject | 0 | 0 | 1 | 2 | 0 | 3 |
| liftoff-only | 0 | 14 | 16 | 16 | 0 | 46 |
| not-compared(timeout:liftoff) | 0 | 8 | 41 | 75 | 1 | 125 |

## Family `scale`

| predicted \ board | liftoff-more-planes | same-split | total |
|---|---|---|---|
| liftoff-only | 11 | 1 | 12 |

## Family `tie`

| predicted \ board | advise-more-planes | same-split | total |
|---|---|---|---|
| both-accept | 6 | 6 | 12 |

## Family `zperm`

| predicted \ board | advise-more-planes | same-split | total |
|---|---|---|---|
| both-accept | 228 | 10 | 238 |
| both-reject | 57 | 0 | 57 |
| not-compared(timeout:liftoff) | 205 | 0 | 205 |

## Frames where predicted and board group differ

Groups: accept (both-accept, same-split, *-more-planes), reject, split (one side accepts), other. 398 frames differ.

| frame | predicted | board | advise | engine | liftoff |
|---|---|---|---|---|---|
| alpha0.0042 | both-reject | advise-more-planes | accept | accept | accept |
| alpha0.0043 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| fill.0013 | both-reject | advise-more-planes | accept | accept | accept |
| fill.0014 | both-reject | advise-more-planes | accept | accept | accept |
| fmt.0004 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0005 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0006 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0007 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0009 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0010 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0011 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0012 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0013 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0014 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0015 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0016 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0017 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0018 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0019 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0024 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0025 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0026 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0027 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0028 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0029 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0030 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0031 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0036 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0037 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0038 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0039 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0041 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0042 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0043 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0044 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0045 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0046 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0047 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0048 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0049 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |

358 more not listed (--max-rows 40).
