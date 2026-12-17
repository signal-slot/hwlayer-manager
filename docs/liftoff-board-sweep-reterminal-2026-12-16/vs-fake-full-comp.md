# Board class against fake-model prediction

Predicted class: fake model setting `full` (host). Board class: `real` agreement class (Rust `advise` against libliftoff). Joined by frame name; 852 board frames, 852 with a prediction. No hardware claim is made by this output.

## Family `alpha0`

| predicted \ board | advise-more-planes | liftoff-more-planes | same-split | total |
|---|---|---|---|---|
| both-accept | 21 | 0 | 20 | 41 |
| both-reject | 0 | 2 | 0 | 2 |
| not-compared(timeout:liftoff) | 5 | 0 | 0 | 5 |

## Family `fill`

| predicted \ board | advise-more-planes | liftoff-more-planes | same-split | total |
|---|---|---|---|---|
| both-accept | 12 | 0 | 2 | 14 |
| both-reject | 0 | 2 | 0 | 2 |

## Family `fmt`

| predicted \ board | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|
| both-accept | 22 | 24 | 18 | 64 |

## Family `rand`

| predicted \ board | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|---|
| both-accept | 3 | 4 | 9 | 6 | 22 |
| both-reject | 12 | 10 | 40 | 6 | 68 |
| not-compared(timeout:liftoff) | 2 | 17 | 90 | 1 | 110 |

## Family `scale`

| predicted \ board | liftoff-more-planes | total |
|---|---|---|
| both-reject | 12 | 12 |

## Family `tie`

| predicted \ board | advise-more-planes | same-split | total |
|---|---|---|---|
| both-accept | 8 | 4 | 12 |

## Family `zperm`

| predicted \ board | advise-more-planes | liftoff-more-planes | same-split | total |
|---|---|---|---|---|
| both-accept | 237 | 0 | 4 | 241 |
| both-reject | 0 | 20 | 0 | 20 |
| not-compared(timeout:liftoff) | 151 | 88 | 0 | 239 |

## Frames where predicted and board group differ

Groups: accept (both-accept, same-split, *-more-planes), reject, split (one side accepts), other. 410 frames differ.

| frame | predicted | board | advise | engine | liftoff |
|---|---|---|---|---|---|
| alpha0.0031 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0033 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0034 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0036 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0037 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0045 | both-reject | liftoff-more-planes | accept | reject:NoPlane{layer:14;reasons:OUTPUT\|IN_USE} | accept |
| alpha0.0046 | both-reject | liftoff-more-planes | accept | reject:NoPlane{layer:14;reasons:OUTPUT\|IN_USE} | accept |
| fill.0014 | both-reject | liftoff-more-planes | accept | reject:NoPlane{layer:14;reasons:OUTPUT\|IN_USE} | accept |
| fill.0015 | both-reject | liftoff-more-planes | accept | reject:NoPlane{layer:14;reasons:OUTPUT\|IN_USE} | accept |
| fmt.0005 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0006 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0007 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0008 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0009 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0010 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0011 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0012 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0013 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0014 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0015 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0020 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0021 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0022 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0023 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0024 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0025 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0026 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0027 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0028 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0029 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0030 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0031 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0037 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0038 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0039 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0040 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0041 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0042 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0043 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0044 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |

370 more not listed (--max-rows 40).
