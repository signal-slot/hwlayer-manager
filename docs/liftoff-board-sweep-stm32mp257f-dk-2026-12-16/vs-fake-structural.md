# Board class against fake-model prediction

Predicted class: fake model setting `structural` (host). Board class: `real` agreement class (Rust `advise` against libliftoff). Joined by frame name; 376 board frames, 376 with a prediction. No hardware claim is made by this output.

## Family `alpha0`

| predicted \ board | same-split | total |
|---|---|---|
| both-accept | 13 | 13 |
| both-reject | 2 | 2 |

## Family `fill`

| predicted \ board | same-split | total |
|---|---|---|
| both-accept | 3 | 3 |
| both-reject | 2 | 2 |

## Family `fmt`

| predicted \ board | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|
| both-accept | 30 | 4 | 14 | 48 |

## Family `rand`

| predicted \ board | advise-more-planes | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|---|---|
| both-accept | 0 | 4 | 25 | 2 | 35 | 66 |
| both-reject | 9 | 4 | 48 | 26 | 28 | 115 |
| core-only | 0 | 0 | 3 | 0 | 2 | 5 |
| liftoff-only | 1 | 1 | 5 | 4 | 3 | 14 |

## Family `scale`

| predicted \ board | advise-more-planes | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|
| both-accept | 0 | 0 | 6 | 6 |
| liftoff-only | 2 | 2 | 2 | 6 |

## Family `tie`

| predicted \ board | same-split | total |
|---|---|---|
| both-accept | 8 | 8 |
| both-reject | 4 | 4 |

## Family `zperm`

| predicted \ board | same-split | total |
|---|---|---|
| both-accept | 16 | 16 |
| both-reject | 68 | 68 |

## Frames where predicted and board group differ

Groups: accept (both-accept, same-split, *-more-planes), reject, split (one side accepts), other. 277 frames differ.

| frame | predicted | board | advise | engine | liftoff |
|---|---|---|---|---|---|
| alpha0.0012 | both-reject | same-split | accept | reject:NoPlane{layer:3;reasons:IN_USE} | accept |
| alpha0.0013 | both-reject | same-split | accept | reject:NoPlane{layer:3;reasons:IN_USE} | accept |
| fill.0003 | both-reject | same-split | accept | reject:NoPlane{layer:3;reasons:IN_USE} | accept |
| fill.0004 | both-reject | same-split | accept | reject:NoPlane{layer:3;reasons:IN_USE} | accept |
| fmt.0004 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0005 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0006 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0007 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0009 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0010 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0011 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0012 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0013 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0014 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0015 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0016 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0017 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0018 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0019 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0022 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0023 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0028 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0029 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0030 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0031 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0033 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0034 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0035 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0036 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0037 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0038 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0039 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0040 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0041 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0042 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0043 | both-accept | not-compared(advise-skipped) | - | - | accept |
| fmt.0046 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| fmt.0047 | both-accept | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| rand.0000 | both-reject | same-split | accept | reject:NoPlane{layer:3;reasons:IN_USE} | accept |
| rand.0001 | both-reject | not-compared(advise-skipped) | - | - | accept |
| rand.0003 | both-reject | not-compared(advise-skipped) | - | - | accept |
| rand.0006 | both-reject | not-compared(advise-skipped) | - | - | accept |
| rand.0007 | both-reject | same-split | accept | reject:NoPlane{layer:3;reasons:IN_USE} | accept |
| rand.0008 | both-reject | not-compared(advise-skipped) | - | - | accept |
| rand.0009 | both-reject | not-compared(advise-skipped) | - | - | accept |
| rand.0010 | both-reject | not-compared(advise-skipped) | - | - | accept |
| rand.0011 | both-accept | not-compared(advise-skipped) | - | - | accept |
| rand.0012 | core-only | not-compared(advise-skipped) | - | - | accept |
| rand.0013 | both-reject | same-split | accept | reject:NoPlane{layer:2;reasons:IN_USE} | accept |
| rand.0014 | core-only | same-split | accept | reject:NoPlane{layer:0;reasons:TRANSFORM} | accept |
| rand.0017 | both-reject | same-split | accept | reject:NoPlane{layer:2;reasons:IN_USE} | accept |
| rand.0018 | both-reject | advise-more-planes | accept | reject:NoPlane{layer:3;reasons:IN_USE} | accept |
| rand.0019 | both-reject | not-compared(liftoff-skipped) | - | - | skipped:dumb-ENOMEM |
| rand.0022 | both-reject | same-split | accept | reject:NoPlane{layer:1;reasons:IN_USE} | accept |
| rand.0023 | both-accept | not-compared(advise-skipped) | - | - | accept |
| rand.0024 | both-reject | advise-more-planes | accept | reject:NoPlane{layer:3;reasons:IN_USE} | accept |
| rand.0026 | core-only | not-compared(advise-skipped) | - | - | accept |
| rand.0027 | both-reject | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| rand.0028 | both-reject | not-compared(liftoff-skipped) | - | - | skipped:unsupported-format |
| rand.0030 | both-reject | not-compared(advise-skipped) | - | - | accept |

217 more not listed (--max-rows 60).
