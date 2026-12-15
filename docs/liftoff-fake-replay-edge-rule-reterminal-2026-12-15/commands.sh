#!/usr/bin/env bash
# Exact commands of the reTerminal replay (host, 2026-12-15). Run from the repository root.
set -u
D=docs/liftoff-fake-replay-edge-rule-reterminal-2026-12-15
XC=tools/liftoff-crosscheck/target/release/liftoff-crosscheck   # cargo build --release in tools/liftoff-crosscheck
DRIVER=${DRIVER:?path of the driver printed by tools/liftoff-crosscheck/build-liftoff.sh}  # shown as <fake-driver> in the raw files
F=tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck
$XC run $F --driver "$DRIVER" >$D/control/reterminal-cm4.out 2>$D/control/reterminal-cm4.err
sed 's/^profile generic$/profile generic edge=accept/' $F >$D/frames-edge-accept/reterminal-cm4.xcheck
$XC run $D/frames-edge-accept/reterminal-cm4.xcheck --driver "$DRIVER" >$D/edge-accept/reterminal-cm4.out 2>$D/edge-accept/reterminal-cm4.err
# afterwards the driver path in *.out was replaced by <fake-driver> (sed)
