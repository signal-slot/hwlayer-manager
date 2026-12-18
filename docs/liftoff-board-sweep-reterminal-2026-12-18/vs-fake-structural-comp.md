# Board class against fake-model prediction

Predicted class: fake model setting `structural` (host). Board class: `real` agreement class (Rust `advise` against libliftoff). Joined by frame name; 852 board frames, 852 with a prediction. No hardware claim is made by this output.

## Family `alpha0`

| predicted \ board | advise-more-planes | liftoff-more-planes | same-split | total |
|---|---|---|---|---|
| both-accept | 3 | 0 | 28 | 31 |
| not-compared(timeout:liftoff) | 15 | 2 | 0 | 17 |

## Family `fill`

| predicted \ board | advise-more-planes | liftoff-more-planes | same-split | total |
|---|---|---|---|---|
| both-accept | 2 | 0 | 5 | 7 |
| not-compared(timeout:liftoff) | 7 | 2 | 0 | 9 |

## Family `fmt`

| predicted \ board | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|
| both-accept | 22 | 24 | 18 | 64 |

## Family `rand`

| predicted \ board | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|---|
| both-accept | 2 | 3 | 9 | 5 | 19 |
| liftoff-only | 16 | 2 | 8 | 0 | 26 |
| not-compared(timeout:liftoff) | 5 | 26 | 122 | 2 | 155 |

## Family `scale`

| predicted \ board | liftoff-more-planes | total |
|---|---|---|
| liftoff-only | 12 | 12 |

## Family `tie`

| predicted \ board | advise-more-planes | same-split | total |
|---|---|---|---|
| both-accept | 2 | 10 | 12 |

## Family `zperm`

| predicted \ board | advise-more-planes | liftoff-more-planes | same-split | total |
|---|---|---|---|---|
| both-accept | 97 | 0 | 45 | 142 |
| both-reject | 0 | 28 | 0 | 28 |
| not-compared(timeout:liftoff) | 250 | 80 | 0 | 330 |

## Frames where predicted and board group differ

Groups: accept (both-accept, same-split, *-more-planes), reject, split (one side accepts), other. 487 frames differ.

| frame | predicted | board | advise | engine | liftoff |
|---|---|---|---|---|---|
| alpha0.0021 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0024 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0025 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0027 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0028 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0030 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0031 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0033 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0034 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0036 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0037 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0039 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0040 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0042 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0043 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| alpha0.0045 | not-compared(timeout:liftoff) | liftoff-more-planes | accept | reject:NoPlane{layer:14;reasons:OUTPUT\|IN_USE} | accept |
| alpha0.0046 | not-compared(timeout:liftoff) | liftoff-more-planes | accept | reject:NoPlane{layer:14;reasons:OUTPUT\|IN_USE} | accept |
| fill.0007 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| fill.0008 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| fill.0009 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| fill.0010 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| fill.0011 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| fill.0012 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| fill.0013 | not-compared(timeout:liftoff) | advise-more-planes | accept | accept | accept |
| fill.0014 | not-compared(timeout:liftoff) | liftoff-more-planes | accept | reject:NoPlane{layer:14;reasons:OUTPUT\|IN_USE} | accept |
| fill.0015 | not-compared(timeout:liftoff) | liftoff-more-planes | accept | reject:NoPlane{layer:14;reasons:OUTPUT\|IN_USE} | accept |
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

447 more not listed (--max-rows 40).
