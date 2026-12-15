#!/usr/bin/env bash
# Exact commands of the replay of 2026-12-15 (host). Run from the repository root.
# Same as docs/liftoff-fake-replay-edge-rule-2026-12-14/commands.sh, for one board file (the calibration loop is not repeated).
set -u
D=docs/liftoff-fake-replay-edge-rule-verdin-am62p-2026-12-15
XC=tools/liftoff-crosscheck/target/release/liftoff-crosscheck   # cargo build --release (in tools/liftoff-crosscheck)
DRIVER=${DRIVER:?path of the driver printed by build-liftoff.sh}
cd tools/liftoff-crosscheck && bash build-liftoff.sh && cd ../..   # libliftoff c4226a7, libdrm 2.4.124 fake
f=verdin-am62p
F=tools/liftoff-crosscheck/frames/board/$f.xcheck
$XC run $F --driver "$DRIVER" >$D/control/$f.out 2>$D/control/$f.err
sed 's/^profile generic$/profile generic edge=accept/' $F >$D/frames-edge-accept/$f.xcheck
$XC run $D/frames-edge-accept/$f.xcheck --driver "$DRIVER" >$D/edge-accept/$f.out 2>$D/edge-accept/$f.err
# afterwards the driver path in the outputs was replaced by the placeholder <driver>:
sed -i "s#$DRIVER#<driver>#g" $D/*/*.out $D/*/*.err
